// ───────────────────────────────────────────────────────────────────
// MODULE: Bots CLI Writes
// ───────────────────────────────────────────────────────────────────

//! The write calls: answers, operator verbs and the chat send.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::ids::{BotId, ItemId};
use crate::state::{AnswerError, AnswerOk, ChatError, ChatOk, FailKind, Scope, Verb};

use super::argv::{rerun_command, Program};
use super::child::{command, kill_tree, terminate, wait_for, Stop, CHAT_SEND_COUNT};
use super::{exit_line, first_line, refusal_name};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Runs one write and reports whether it landed, with every composed line naming `call`.
///
/// Both write calls share this path, so the deadline, the quit flag and the stderr line behave
/// the same for an answer as for an operator verb. A call given no deadline waits until its
/// child exits or the screen quits.
///
/// The child is left running when the deadline passes or the screen quits,
/// because a kill could land between the item write and the print and turn a
/// landed answer into a reported failure.
///
/// # Errors
///
/// Returns an error when the child does not start or exits non-zero. A write that passes its
/// deadline, or one given no deadline that sees the quit flag set, fails with a line that says
/// it may have landed, and the error carries the command that re-runs it.
#[allow(clippy::zombie_processes)]
fn write_call(
    program: &Program,
    argv: &[String],
    call: &str,
    deadline: Option<Duration>,
    cancel: &AtomicBool,
) -> Result<AnswerOk, AnswerError> {
    let mut child = command(program, argv)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|error| AnswerError {
            kind: FailKind::Spawn,
            refusal: None,
            rerun: None,
            line: format!("bots-ui: {call} did not start: {error}"),
        })?;

    let stderr_pipe = child.stderr.take();

    // A plain thread rather than a scoped one, so this call can return while
    // the child still runs. Stdout is null because nothing reads it. Stderr
    // keeps its reader because a refused answer's line is the child's first
    // stderr line.
    let stderr_reader = stderr_pipe.map(|mut pipe| {
        std::thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = pipe.read_to_end(&mut buffer);
            buffer
        })
    });

    // A call given no deadline waits until its child exits, so it only ever stops at quit.
    let timeout = deadline.unwrap_or(Duration::MAX);
    match wait_for(&mut child, timeout, cancel) {
        Stop::Timeout => Err(AnswerError {
            kind: FailKind::Timeout,
            refusal: None,
            rerun: Some(rerun_command(program, argv)),
            line: format!(
                "bots-ui: {call} timed out after {}s, it may have landed",
                timeout.as_secs()
            ),
        }),
        Stop::Cancel => Err(AnswerError {
            kind: FailKind::Timeout,
            refusal: None,
            rerun: Some(rerun_command(program, argv)),
            line: match deadline {
                Some(_) => format!(
                    "bots-ui: {call} timed out after {}s, it may have landed",
                    timeout.as_secs()
                ),
                None => format!(
                    "bots-ui: {call} was left running when the screen quit, it may have landed"
                ),
            },
        }),
        Stop::Exited(code) => {
            let stderr = stderr_reader
                .map(|reader| reader.join().unwrap_or_default())
                .unwrap_or_default();
            let stderr = String::from_utf8_lossy(&stderr).into_owned();
            if code == 0 {
                Ok(AnswerOk {
                    warning: first_line(&stderr),
                })
            } else {
                Err(AnswerError {
                    kind: FailKind::Exit(code),
                    refusal: first_line(&stderr).as_deref().and_then(refusal_name),
                    rerun: None,
                    line: match first_line(&stderr) {
                        Some(line) => line,
                        None => format!("bots-ui: {call} exited {code}"),
                    },
                })
            }
        }
    }
}

/// Runs one write and reports whether it landed.
///
/// The child is left running when the deadline passes or the screen quits,
/// because a kill could land between the item write and the print and turn a
/// landed answer into a reported failure.
///
/// # Errors
///
/// Returns an error when the child does not start or exits non-zero. A write that passes its
/// deadline or sees the quit flag set fails with a line that says it may have landed, and the
/// error carries the command that re-runs it.
pub fn answer(
    program: &Program,
    id: &ItemId,
    text: &str,
    scope: Scope,
    cancel: &AtomicBool,
) -> Result<AnswerOk, AnswerError> {
    let argv = program.answer_argv(id, text, scope);
    write_call(
        program,
        &argv,
        "answer",
        Some(program.answer_timeout),
        cancel,
    )
}

/// Runs one operator verb on one bot as a write, with the deadline, quit flag and stderr line an answer has.
///
/// # Errors
///
/// Returns an error when the child does not start or exits non-zero. A write that passes its
/// deadline or sees the quit flag set fails with a line that says it may have landed, and the
/// error carries the command that re-runs it.
pub fn send_verb(
    program: &Program,
    verb: Verb,
    bot: &BotId,
    cancel: &AtomicBool,
) -> Result<AnswerOk, AnswerError> {
    let argv = program.verb_argv(verb, bot);
    write_call(
        program,
        &argv,
        verb.word(),
        Some(program.answer_timeout),
        cancel,
    )
}

/// Renames one conversation of a bot, its own when no conversation is named.
///
/// The rename is a write with the write bound, and the CLI's refusal comes back as its first
/// stderr line, so the screen draws the CLI's own words: `title-too-long`, `title-secret`,
/// `conversation-missing` or the usage line an empty title gives.
///
/// # Errors
///
/// Returns an error when the child does not start, exits non-zero or passes the write bound.
pub fn rename(
    program: &Program,
    bot: &BotId,
    conversation: Option<&str>,
    title: &str,
    cancel: &AtomicBool,
) -> Result<AnswerOk, AnswerError> {
    let argv = program.chat_rename_argv(bot, conversation, title);
    write_call(
        program,
        &argv,
        "chat --rename",
        Some(program.answer_timeout),
        cancel,
    )
}

/// Runs one operator verb on one bot with no deadline, so a run that outlasts the write bound still reports.
///
/// A bot run lasts as long as its own bound, so the call waits with no
/// deadline and returns on the quit flag with the child left running.
///
/// # Errors
///
/// Returns an error when the child does not start or exits non-zero. A call that sees the quit
/// flag set fails with a line that says it may have landed, and the error carries the command
/// that re-runs it.
pub fn send_verb_unbounded(
    program: &Program,
    verb: Verb,
    bot: &BotId,
    cancel: &AtomicBool,
) -> Result<AnswerOk, AnswerError> {
    let argv = program.verb_argv(verb, bot);
    write_call(program, &argv, verb.word(), None, cancel)
}

/// Runs one write on a thread of its own, so a closed overlay still completes it.
///
/// The child is never waited for, because the write outlives the screen and a
/// wait here would hold the quit path open.
///
/// # Errors
///
/// Returns an error when the child cannot be spawned.
#[allow(clippy::zombie_processes)]
pub fn answer_detached(
    program: &Program,
    id: &ItemId,
    text: &str,
    scope: Scope,
) -> std::io::Result<()> {
    let argv = program.answer_argv(id, text, scope);
    command(program, &argv)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;
    Ok(())
}

/// Runs one operator verb on a thread of its own, so a closed overlay still completes it.
///
/// The child is never waited for, because the write outlives the screen and a
/// wait here would hold the quit path open.
///
/// # Errors
///
/// Returns an error when the child cannot be spawned.
#[allow(clippy::zombie_processes)]
pub fn send_verb_detached(program: &Program, verb: Verb, bot: &BotId) -> std::io::Result<()> {
    let argv = program.verb_argv(verb, bot);
    command(program, &argv)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;
    Ok(())
}

/// The stderr file path one chat send writes, unique across processes and calls.
fn chat_stderr_path() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let count = CHAT_SEND_COUNT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "bots-ui-chat-{}-{}-{}.err",
        std::process::id(),
        nanos,
        count
    ));
    #[cfg(test)]
    LAST_CHAT_STDERR.with(|last| *last.borrow_mut() = Some(path.clone()));
    path
}

#[cfg(test)]
thread_local! {
    /// The stderr path the last chat send on this thread made, so a test checks its own file
    /// and never another test's send still in flight.
    pub(super) static LAST_CHAT_STDERR: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// The step a send's progress line names, from `· <bot> · <step>…`, or none for any other line.
///
/// The send writes one such line before its run and one each time the run reaches a new step, and
/// the step comes from the run's event type, never from its output text.
pub(super) fn progress_step(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix("· ")?.strip_suffix('…')?;
    let (_, step) = rest.split_once(" · ")?;
    (!step.is_empty()).then_some(step)
}

/// The stderr a chat send leaves once its progress lines are dropped.
///
/// The screen draws the step itself, so reading the lines back would put the progress text in the
/// status row. The executor's audit note is dropped too: it says how much child output the run
/// kept back, which is a diagnostic of a send that went through and never a failure to show.
pub(super) fn without_progress(stderr: &str) -> String {
    stderr
        .lines()
        .filter(|line| {
            let line = line.trim();
            progress_step(line).is_none() && !line.starts_with("[executor-audit]")
        })
        .collect::<Vec<&str>>()
        .join("\n")
}

/// The CLI stderr line the screen should carry, preferring a quarantine reason
/// to an earlier warning.
///
/// A send drains a run, and the executor's stderr is echoed onto the same stream. That chatter
/// reads like a warning, so only CLI lines beginning with `bots: ` are candidates.
pub(super) fn cli_line(stderr: &str) -> Option<String> {
    let mut first = None;

    for line in stderr.lines().map(str::trim) {
        if !line.starts_with("bots: ") {
            continue;
        }

        if first.is_none() {
            first = Some(line);
        }
        if line.contains(" quarantined: ") {
            return Some(line.to_string());
        }
    }

    first.map(str::to_string)
}

/// Runs one chat send to the bot's own conversation and waits for it with no deadline, because a bot run lasts as long as its own bound.
///
/// # Errors
///
/// Returns an error when the stderr file cannot be created or the child does not start, and
/// when the child exits 2 or 4, which are the usage and refusal codes.
pub fn chat_send(program: &Program, bot: &BotId, text: &str) -> Result<ChatOk, ChatError> {
    chat_send_in(program, bot, None, text)
}

/// Runs one chat send to the bot's own conversation or to the named one the caller chose. The send
/// is waited for with no deadline, because a bot run lasts as long as its own bound.
///
/// The child leads its own process group, so a signal to the screen's group does not stop the
/// run. Its stdout is null, because the reply is read from the transcript. The draft goes to its
/// stdin as one line. Its stderr goes to a temporary file that is read after it exits, so no pipe
/// reader has to outlive the screen. The file's name is removed as soon as the send holds it open,
/// so a screen that quits or dies mid-send leaves nothing behind. The executor's own stderr is
/// echoed onto that same file. Chat notices prefer a CLI `bots:` line over executor chatter. A
/// child that exits 6 saved the line and queued it behind a bot busy with another run, so that
/// line comes back as the notice rather than a composed exit line.
///
/// # Errors
///
/// Returns an error when the stderr file cannot be created or the child does not start, and
/// when the child exits 2 or 4, which are the usage and refusal codes.
pub fn chat_send_in(
    program: &Program,
    bot: &BotId,
    conversation: Option<&str>,
    text: &str,
) -> Result<ChatOk, ChatError> {
    let never = AtomicBool::new(false);
    chat_send_watched(
        program,
        bot,
        conversation,
        text,
        &never,
        Duration::ZERO,
        &mut |_step: &str| {},
    )
}

/// The notice a parked send draws. The line waits on another run until the operator answers it,
/// so the sentence names the key that reaches the waiting item rather than the CLI's own command.
const WAITING_SENTENCE: &str = "This run waits on you: Alt+N opens the next waiting item.";

/// Runs one chat send as `chat_send_in` does, watching it while it runs.
///
/// The wait polls, so each new step the send's progress lines name reaches `on_step` while the
/// run works. Setting `stop` sends SIGTERM to the child alone, and the CLI then ends its own run
/// and records the stop. A child still running `grace` after that signal is killed with its
/// whole group, so a send that ignores the stop never outlives it.
///
/// # Errors
///
/// The same as `chat_send_in`.
pub fn chat_send_watched(
    program: &Program,
    bot: &BotId,
    conversation: Option<&str>,
    text: &str,
    stop: &AtomicBool,
    grace: Duration,
    on_step: &mut dyn FnMut(&str),
) -> Result<ChatOk, ChatError> {
    let stderr_path = chat_stderr_path();
    let not_started = |error: std::io::Error| ChatError {
        kind: FailKind::Spawn,
        line: format!("bots-ui: chat send did not start: {error}"),
    };
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stderr_path)
        .map_err(not_started)?;
    let reader = std::fs::File::open(&stderr_path);
    // The child writes through its handle and the screen reads through its own, so the name is
    // no longer needed. Removing it now means a quit, which returns without waiting for the send
    // and ends this thread with the process, leaves no file in the temp folder.
    let _ = std::fs::remove_file(&stderr_path);
    let mut reader = reader.map_err(not_started)?;

    // Only a named send carries `--conversation`, so the bot's own conversation keeps the argv it had.
    let argv = match conversation {
        Some(conversation) => program.chat_send_in_argv(bot, conversation),
        None => program.chat_send_argv(bot),
    };
    let mut child = match command(program, &argv)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::from(file))
        .process_group(0)
        .spawn()
    {
        Ok(child) => child,
        Err(error) => return Err(not_started(error)),
    };

    // The draft goes in as one line and stdin is then dropped, so the child reads it and sees EOF.
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(format!("{text}\n").as_bytes());
    }

    let code = watch_send(&mut child, &mut reader, stop, grace, on_step);

    let stderr = read_whole(&mut reader)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    let stderr = without_progress(&stderr);
    let cli = cli_line(&stderr);
    let first = first_line(&stderr);

    match code {
        2 | 4 => Err(ChatError {
            kind: FailKind::Exit(code),
            line: match cli.or(first) {
                Some(line) => line,
                None => format!("bots-ui: chat --message exited {code}"),
            },
        }),
        // A send that exits 6 saved its line and queued it behind a bot busy with another run, so
        // the CLI's own sentence is the notice the row draws and the exit line is never composed.
        // A send that exits 5 is parked behind a run that waits on the operator, so the screen
        // names the key that reaches that run rather than relaying a shell command.
        0 | 6 => Ok(ChatOk { code, warning: cli }),
        5 => Ok(ChatOk {
            code,
            warning: Some(WAITING_SENTENCE.to_string()),
        }),
        // Any other code composes its exit line from the same line, so the executor chatter that
        // stands before the CLI's own never becomes the failure.
        _ => Ok(ChatOk {
            code,
            warning: Some(exit_line(
                "chat --message",
                code,
                cli.or(first).as_deref().unwrap_or_default(),
            )),
        }),
    }
}

/// How long a watched send sleeps before it looks at its child and its stderr file again.
const SEND_POLL: Duration = Duration::from_millis(100);

/// Waits for one chat send's child, reporting its steps and acting on the stop flag.
///
/// Returns the child's exit code, -1 when a signal ended it or the wait failed.
fn watch_send(
    child: &mut std::process::Child,
    stderr: &mut std::fs::File,
    stop: &AtomicBool,
    grace: Duration,
    on_step: &mut dyn FnMut(&str),
) -> i32 {
    let mut shown: Option<String> = None;
    let mut signalled: Option<Instant> = None;
    let mut killed = false;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.code().unwrap_or(-1),
            Ok(None) => {}
            Err(_) => {
                // A wait that fails leaves the exit unknown, so the group is ended and the send
                // is reported as the no-code exit rather than leaked.
                kill_tree(child);
                return -1;
            }
        }
        if let Some(step) = last_step(stderr) {
            if shown.as_deref() != Some(step.as_str()) {
                on_step(&step);
                shown = Some(step);
            }
        }
        match signalled {
            None if stop.load(Ordering::Relaxed) => {
                terminate(child);
                signalled = Some(Instant::now());
            }
            Some(at) if !killed && at.elapsed() >= grace => {
                kill_tree(child);
                killed = true;
            }
            _ => {}
        }
        std::thread::sleep(SEND_POLL);
    }
}

/// The step the last progress line in a send's stderr file names, or none before the first.
fn last_step(stderr: &mut std::fs::File) -> Option<String> {
    let bytes = read_whole(stderr).ok()?;
    let stderr = String::from_utf8_lossy(&bytes);
    stderr
        .lines()
        .rev()
        .find_map(progress_step)
        .map(str::to_string)
}

/// Everything a send's stderr file holds so far, read from its start through the screen's own
/// handle, which moves only its own offset and never the child's.
fn read_whole(stderr: &mut std::fs::File) -> std::io::Result<Vec<u8>> {
    stderr.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    stderr.read_to_end(&mut bytes)?;
    Ok(bytes)
}
