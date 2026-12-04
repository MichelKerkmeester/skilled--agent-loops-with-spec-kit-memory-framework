// ───────────────────────────────────────────────────────────────────
// MODULE: Bots CLI Client
// ───────────────────────────────────────────────────────────────────

//! Runs the bots verbs as child processes, the two chat calls included.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::model::{
    ActivityPayload, ConversationList, InboxPayload, RoutinesPayload, StatusPayload, Transcript,
};
use crate::state::{
    AnswerError, AnswerOk, BotId, ChatError, ChatOk, FailKind, ItemId, Payload, Read, ReadError,
    Scope, Surface, Verb,
};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The number of chat sends this process has started, so two sends never share a stderr file.
static CHAT_SEND_COUNT: AtomicU64 = AtomicU64::new(0);

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The program and the arguments every call starts with.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    /// The program to run.
    pub program: PathBuf,
    /// The arguments that come before the verb.
    pub leading: Vec<String>,
    /// The checkout passed as `--repo` on every call.
    pub repo: PathBuf,
    /// How long a read may run.
    pub read_timeout: Duration,
    /// How long a write may run.
    pub answer_timeout: Duration,
}

/// How one child stopped.
enum Stop {
    /// The child exited with this code, -1 when a signal ended it.
    Exited(i32),
    /// The deadline passed first.
    Timeout,
    /// The quit flag was set first.
    Cancel,
}

/// One read child's output and how it stopped.
struct ReadOutput {
    /// Everything the child wrote to stdout.
    stdout: String,
    /// Everything the child wrote to stderr.
    stderr: String,
    /// How the child stopped.
    stop: Stop,
}

/// The document one refresh call prints: the inbox part and one part per named verb.
#[derive(Debug, Deserialize)]
struct RefreshDocument {
    /// The document contract major.
    version: u32,
    /// One part per verb name, the inbox part included.
    parts: HashMap<String, RefreshPart>,
}

/// One part of a refresh document: what that verb's own call would print and exit with.
#[derive(Debug, Deserialize)]
struct RefreshPart {
    /// The exit code that call would give.
    code: i32,
    /// The stdout that call would print.
    #[serde(default)]
    stdout: String,
    /// The stderr that call would write.
    #[serde(default)]
    stderr: String,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Program {
    /// The production program, the bots CLI inside the skilled tree.
    pub fn production(skilled_tree: &Path, repo: &Path) -> Program {
        Program {
            program: PathBuf::from("node"),
            leading: vec![skilled_tree
                .join(".skilled/bin/bots.cjs")
                .to_string_lossy()
                .into_owned()],
            repo: repo.to_path_buf(),
            read_timeout: Duration::from_secs(10),
            answer_timeout: Duration::from_secs(30),
        }
    }

    /// The argv of one read.
    pub fn read_argv(&self, surface: Surface) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push(verb(surface).to_string());
        argv.push("--json".to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv
    }

    /// The argv of one write.
    pub fn answer_argv(&self, id: &ItemId, text: &str, scope: Scope) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("answer".to_string());
        argv.push("--scope".to_string());
        argv.push(scope_word(scope).to_string());
        // A standing grant always names its length, because the runtime refuses one that does not.
        if let Scope::Always(hours) = scope {
            argv.push("--expires".to_string());
            argv.push(hours.to_string());
        }
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(id.0.clone());
        argv.push(text.to_string());
        argv
    }

    /// The argv of one operator verb. The `--` ends the options, so a bot id is never read as a flag.
    pub fn verb_argv(&self, verb: Verb, bot: &BotId) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push(verb.word().to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of the chat transcript read. The `--` ends the options, so a bot id is never read as a flag.
    pub fn chat_transcript_argv(&self, bot: &BotId) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--transcript".to_string());
        argv.push("--json".to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of a read of one named conversation of a bot. The `--` ends the options, so a bot id is never read as a flag.
    pub fn chat_transcript_in_argv(&self, bot: &BotId, conversation: &str) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--transcript".to_string());
        argv.push("--json".to_string());
        argv.push("--conversation".to_string());
        argv.push(conversation.to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of the chat conversation list read. The `--` ends the options, so a bot id is never read as a flag.
    pub fn chat_list_argv(&self, bot: &BotId) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--list".to_string());
        argv.push("--json".to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of one chat send. `--message -` reads the text from stdin, so the draft is never in a process table.
    pub fn chat_send_argv(&self, bot: &BotId) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--message".to_string());
        argv.push("-".to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of one chat send to a named conversation. `--message -` reads the text from stdin, so the draft is never in a process table.
    pub fn chat_send_in_argv(&self, bot: &BotId, conversation: &str) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--message".to_string());
        argv.push("-".to_string());
        argv.push("--conversation".to_string());
        argv.push(conversation.to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }
}

/// The verb one surface reads.
pub fn verb(surface: Surface) -> &'static str {
    match surface {
        Surface::Status => "status",
        Surface::Activity => "activity",
        Surface::Inbox => "inbox",
        Surface::Routines => "routines",
        Surface::Chat => "chat",
    }
}

/// The word `--scope` carries.
fn scope_word(scope: Scope) -> &'static str {
    match scope {
        Scope::Once => "once",
        Scope::Deny => "deny",
        Scope::Always(_) => "always",
    }
}

/// One argument as a shell word, quoted only when it has to be.
///
/// A word of ASCII letters, digits and the punctuation a path or a flag carries is written
/// bare. Any other word is wrapped in single quotes, with each single quote inside it written
/// as `'\''`, so the whole line can be pasted back into a shell unchanged.
fn shell_word(argument: &str) -> String {
    let bare = !argument.is_empty()
        && argument
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:@=+,%".contains(c));
    if bare {
        argument.to_string()
    } else {
        format!("'{}'", argument.replace('\'', r"'\''"))
    }
}

/// The command that re-runs one write, as the operator would type it.
///
/// The program's own leading arguments are dropped, so the line names the `bots` verb and its
/// arguments rather than the interpreter that runs them.
fn rerun_command(program: &Program, argv: &[String]) -> String {
    let mut words = vec!["bots".to_string()];
    words.extend(
        argv.iter()
            .skip(program.leading.len())
            .map(|argument| shell_word(argument)),
    );
    words.join(" ")
}

/// Builds the one command every call starts from.
///
/// The environment is inherited unchanged, so the child reads the same
/// variables the screen does, and stdin is null so no call can wait on a
/// terminal the screen already owns.
fn command(program: &Program, argv: &[String]) -> Command {
    let mut command = Command::new(&program.program);
    command.args(argv);
    command.stdin(Stdio::null());
    command
}

/// How long the wait loop sleeps before it looks at a child again.
///
/// The wait backs off because a read that lasts a few hundred milliseconds is
/// checked fewer times, while the first checks stay quick for a child that ends
/// at once.
fn poll_step(round: u32) -> Duration {
    match round {
        0 => Duration::from_millis(10),
        1 => Duration::from_millis(25),
        _ => Duration::from_millis(50),
    }
}

/// Waits for one child, polling so a deadline and a quit flag are both seen.
fn wait_for(child: &mut Child, timeout: Duration, cancel: &AtomicBool) -> Stop {
    wait_with(child, timeout, cancel, std::thread::sleep)
}

/// The same wait, with the sleep passed in so a test can see each step.
fn wait_with(
    child: &mut Child,
    timeout: Duration,
    cancel: &AtomicBool,
    mut sleep: impl FnMut(Duration),
) -> Stop {
    let started = Instant::now();
    let mut round = 0;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Stop::Exited(status.code().unwrap_or(-1)),
            Ok(None) => {}
            Err(_) => {
                // A wait that fails leaves the child's state unknown, so it is
                // killed and reported as the no-code exit rather than leaked.
                let _ = child.kill();
                let _ = child.wait();
                return Stop::Exited(-1);
            }
        }
        if cancel.load(Ordering::Relaxed) {
            return Stop::Cancel;
        }
        let elapsed = started.elapsed();
        if elapsed >= timeout {
            return Stop::Timeout;
        }
        // A round never sleeps past the deadline, so a kill lands within one
        // step of it rather than a whole step after it.
        sleep(poll_step(round).min(timeout - elapsed));
        round = round.saturating_add(1);
    }
}

/// Kills one read and everything it started.
///
/// The child leads its own process group, so the group kill reaches a
/// grandchild that still holds the pipes open. Without it the readers would
/// stay blocked until that grandchild exited on its own.
fn kill_tree(child: &mut Child) {
    let group = child.id() as i32;
    // SAFETY: the child leads the process group it was spawned into, so the
    // negated id names that group and nothing else.
    unsafe {
        libc::kill(-group, libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Spawns one read, waits for it under the read deadline and drains both pipes.
///
/// Every read shares this path, so a deadline, a quit and a killed process
/// group behave the same for a refresh as for one surface. The spawn line
/// names the whole call.
fn read_output(
    program: &Program,
    argv: &[String],
    call: &str,
    cancel: &AtomicBool,
) -> Result<ReadOutput, ReadError> {
    let mut child = command(program, argv)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|error| ReadError {
            kind: FailKind::Spawn,
            line: format!("bots-ui: {call} did not start: {error}"),
        })?;

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let (stdout, stderr, stop) = std::thread::scope(|scope| {
        // One reader per pipe, each draining to the end, so a payload larger
        // than the pipe buffer cannot block the child while it writes.
        let stdout_reader = stdout_pipe.map(|mut pipe| {
            scope.spawn(move || {
                let mut buffer = Vec::new();
                let _ = pipe.read_to_end(&mut buffer);
                buffer
            })
        });
        let stderr_reader = stderr_pipe.map(|mut pipe| {
            scope.spawn(move || {
                let mut buffer = Vec::new();
                let _ = pipe.read_to_end(&mut buffer);
                buffer
            })
        });

        let stop = wait_for(&mut child, program.read_timeout, cancel);
        if !matches!(stop, Stop::Exited(_)) {
            kill_tree(&mut child);
        }

        let stdout = stdout_reader
            .map(|reader| reader.join().unwrap_or_default())
            .unwrap_or_default();
        let stderr = stderr_reader
            .map(|reader| reader.join().unwrap_or_default())
            .unwrap_or_default();
        (stdout, stderr, stop)
    });

    Ok(ReadOutput {
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
        stop,
    })
}

/// Runs one read on the read worker and parses its payload.
///
/// Both reads share this path, so a deadline, a quit and a killed process
/// group behave the same for the transcript as for a surface. The spawn and
/// exit lines name the whole call, the timeout and quit lines name its verb.
fn read_call<F>(
    program: &Program,
    argv: Vec<String>,
    call: &str,
    verb: &str,
    cancel: &AtomicBool,
    parse: F,
) -> Result<Read, ReadError>
where
    F: FnOnce(&str) -> Result<Payload, String>,
{
    let output = read_output(program, &argv, call, cancel)?;

    match output.stop {
        Stop::Timeout => Err(ReadError {
            kind: FailKind::Timeout,
            line: format!(
                "bots-ui: {verb} timed out after {}s",
                program.read_timeout.as_secs()
            ),
        }),
        Stop::Cancel => Err(ReadError {
            kind: FailKind::Cancelled,
            line: format!("bots-ui: {verb} stopped at quit"),
        }),
        Stop::Exited(0) => match parse(&output.stdout) {
            Ok(payload) => Ok(Read {
                payload,
                warning: first_line(&output.stderr),
            }),
            Err(line) => Err(ReadError {
                kind: FailKind::Parse,
                line,
            }),
        },
        Stop::Exited(code) => Err(ReadError {
            kind: FailKind::Exit(code),
            line: exit_line(call, code, &output.stderr),
        }),
    }
}

/// Runs one read and parses its payload.
///
/// # Errors
///
/// Returns an error when the surface is the chat surface, which names no bot.
/// Returns an error when the child does not start. A read that passes its deadline or sees
/// the quit flag set fails, and so does a child that exits non-zero or prints a payload that
/// does not parse.
pub fn read(program: &Program, surface: Surface, cancel: &AtomicBool) -> Result<Read, ReadError> {
    // The chat read names one bot, so the surface alone cannot build its call.
    if surface == Surface::Chat {
        return Err(ReadError {
            kind: FailKind::Spawn,
            line: "bots-ui: chat --transcript --json needs a bot".to_string(),
        });
    }
    let verb = verb(surface);
    read_call(
        program,
        program.read_argv(surface),
        &format!("{verb} --json"),
        verb,
        cancel,
        |stdout| parse_payload(surface, stdout),
    )
}

/// Runs one refresh read: the inbox call that answers every surface it names.
///
/// The surfaces are in the order inbox first, then the others, and the chat surface never
/// appears because it is read for one bot. One child answers them all, so a refresh costs one
/// process rather than one per surface. A child that fails, or a document that does not parse,
/// gives every surface the same error, because none of them was answered. A merged read that
/// passes its deadline reads the inbox alone once, because a slow part must not keep needs-you
/// items off the inbox.
pub fn read_refresh(
    program: &Program,
    surfaces: &[Surface],
    cancel: &AtomicBool,
) -> Vec<(Surface, Result<Read, ReadError>)> {
    debug_assert!(
        !surfaces.contains(&Surface::Chat),
        "the chat surface is read for one bot"
    );
    let names = surfaces
        .iter()
        .skip(1)
        .map(|surface| verb(*surface))
        .collect::<Vec<&str>>()
        .join(",");
    let call = format!("inbox --json --with {names}");
    let mut argv = program.leading.clone();
    argv.push("inbox".to_string());
    argv.push("--json".to_string());
    argv.push("--with".to_string());
    argv.push(names);
    argv.push("--repo".to_string());
    argv.push(program.repo.to_string_lossy().into_owned());

    let failed = |error: ReadError| -> Vec<(Surface, Result<Read, ReadError>)> {
        surfaces
            .iter()
            .map(|surface| (*surface, Err(error.clone())))
            .collect()
    };

    let output = match read_output(program, &argv, &call, cancel) {
        Ok(output) => output,
        Err(error) => return failed(error),
    };

    match output.stop {
        Stop::Timeout => {
            let error = ReadError {
                kind: FailKind::Timeout,
                line: format!(
                    "bots-ui: inbox timed out after {}s",
                    program.read_timeout.as_secs()
                ),
            };
            // A slow part must not keep needs-you items off the inbox, so the inbox is read
            // alone once when the merged read times out.
            surfaces
                .iter()
                .map(|surface| {
                    let outcome = if *surface == Surface::Inbox {
                        read(program, Surface::Inbox, cancel)
                    } else {
                        Err(error.clone())
                    };
                    (*surface, outcome)
                })
                .collect()
        }
        Stop::Cancel => failed(ReadError {
            kind: FailKind::Cancelled,
            line: "bots-ui: inbox stopped at quit".to_string(),
        }),
        Stop::Exited(0) => match parse_refresh(&call, &output.stdout) {
            Ok(document) => match missing_part(&call, surfaces, &document) {
                Some(line) => failed(ReadError {
                    kind: FailKind::Parse,
                    line,
                }),
                None => surfaces
                    .iter()
                    .map(|surface| {
                        let part = document
                            .parts
                            .get(verb(*surface))
                            .expect("every requested part was checked");
                        (*surface, part_read(*surface, part))
                    })
                    .collect(),
            },
            Err(line) => failed(ReadError {
                kind: FailKind::Parse,
                line,
            }),
        },
        Stop::Exited(code) => failed(ReadError {
            kind: FailKind::Exit(code),
            line: exit_line(&call, code, &output.stderr),
        }),
    }
}

/// Parses one refresh document and checks its version.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as the document or speaks a contract
/// version newer than this build reads.
fn parse_refresh(call: &str, stdout: &str) -> Result<RefreshDocument, String> {
    let document: RefreshDocument =
        serde_json::from_str(stdout).map_err(|error| no_payload_for(call, &error))?;
    check_version_for(call, document.version)?;
    Ok(document)
}

/// The line a refresh document composes when it omits a requested part.
fn missing_part(call: &str, surfaces: &[Surface], document: &RefreshDocument) -> Option<String> {
    surfaces
        .iter()
        .map(|surface| verb(*surface))
        .find(|name| !document.parts.contains_key(*name))
        .map(|name| format!("bots-ui: {call} printed no {name} part"))
}

/// The result one surface takes from its part of a refresh document.
///
/// A part is the answer that verb's own call would give, so a zero code parses the payload and
/// keeps the first stderr line as its warning, and a non-zero code composes the exit line.
fn part_read(surface: Surface, part: &RefreshPart) -> Result<Read, ReadError> {
    let verb = verb(surface);
    if part.code == 0 {
        match parse_payload(surface, &part.stdout) {
            Ok(payload) => Ok(Read {
                payload,
                warning: first_line(&part.stderr),
            }),
            Err(line) => Err(ReadError {
                kind: FailKind::Parse,
                line,
            }),
        }
    } else {
        Err(ReadError {
            kind: FailKind::Exit(part.code),
            line: exit_line(&format!("{verb} --json"), part.code, &part.stderr),
        })
    }
}

/// Reads the chosen bot's conversation on the read worker, under the read deadline.
///
/// # Errors
///
/// Returns an error when the child does not start. A read that passes its deadline or sees
/// the quit flag set fails, and so does a child that exits non-zero or prints a transcript
/// that does not parse or names another conversation.
pub fn chat_transcript(
    program: &Program,
    bot: &BotId,
    cancel: &AtomicBool,
) -> Result<Read, ReadError> {
    read_call(
        program,
        program.chat_transcript_argv(bot),
        "chat --transcript --json",
        "chat",
        cancel,
        |stdout| parse_transcript(bot, stdout),
    )
}

/// Reads one named conversation of the chosen bot on the read worker, under the read deadline.
///
/// # Errors
///
/// Returns an error when the child does not start. A read that passes its deadline or sees
/// the quit flag set fails, and so does a child that exits non-zero or prints a transcript
/// that does not parse or names another conversation.
pub fn chat_transcript_in(
    program: &Program,
    bot: &BotId,
    conversation: &str,
    cancel: &AtomicBool,
) -> Result<Read, ReadError> {
    read_call(
        program,
        program.chat_transcript_in_argv(bot, conversation),
        "chat --transcript --json",
        "chat",
        cancel,
        |stdout| parse_transcript_as(conversation, stdout),
    )
}

/// Reads one bot's conversation list on the read worker, under the read deadline.
///
/// # Errors
///
/// Returns an error when the child does not start. A read that passes its deadline or sees
/// the quit flag set fails, and so does a child that exits non-zero or prints a list
/// that does not parse or names another bot.
pub fn chat_list(program: &Program, bot: &BotId, cancel: &AtomicBool) -> Result<Read, ReadError> {
    read_call(
        program,
        program.chat_list_argv(bot),
        "chat --list --json",
        "chat",
        cancel,
        |stdout| parse_conversations(bot, stdout),
    )
}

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
    static LAST_CHAT_STDERR: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// The stderr a chat send leaves once the progress line it prints before the drain is dropped.
///
/// The screen draws that line itself, so reading it back would put the progress text in the
/// status row. The executor's audit note is dropped too: it says how much child output the run
/// kept back, which is a diagnostic of a send that went through and never a failure to show.
fn without_progress(stderr: &str) -> String {
    stderr
        .lines()
        .filter(|line| {
            let line = line.trim();
            let progress = line.starts_with("· ") && line.ends_with(" · working…");
            !(progress || line.starts_with("[executor-audit]"))
        })
        .collect::<Vec<&str>>()
        .join("\n")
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
/// stdin as one line. Its stderr goes to a temporary file that is read after it exits and then
/// removed, so no pipe reader has to outlive the screen.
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
    let stderr_path = chat_stderr_path();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stderr_path)
        .map_err(|error| ChatError {
            kind: FailKind::Spawn,
            line: format!("bots-ui: chat send did not start: {error}"),
        })?;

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
        Err(error) => {
            let _ = std::fs::remove_file(&stderr_path);
            return Err(ChatError {
                kind: FailKind::Spawn,
                line: format!("bots-ui: chat send did not start: {error}"),
            });
        }
    };

    // The draft goes in as one line and stdin is then dropped, so the child reads it and sees EOF.
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(format!("{text}\n").as_bytes());
    }

    // A wait that fails leaves the exit unknown, so it is reported as the no-code exit.
    let code = match child.wait() {
        Ok(status) => status.code().unwrap_or(-1),
        Err(_) => -1,
    };

    let stderr = std::fs::read(&stderr_path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    let _ = std::fs::remove_file(&stderr_path);
    let stderr = without_progress(&stderr);

    match code {
        2 | 4 => Err(ChatError {
            kind: FailKind::Exit(code),
            line: match first_line(&stderr) {
                Some(line) => line,
                None => format!("bots-ui: chat --message exited {code}"),
            },
        }),
        0 | 5 => Ok(ChatOk {
            code,
            warning: first_line(&stderr),
        }),
        _ => Ok(ChatOk {
            code,
            warning: Some(exit_line("chat --message", code, &stderr)),
        }),
    }
}

/// Parses one read's stdout into the payload its surface carries.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as the surface's payload or speaks a
/// contract version newer than this build reads. The chat surface is an error too, because
/// it is read for one bot.
pub fn parse_payload(surface: Surface, stdout: &str) -> Result<Payload, String> {
    let verb = verb(surface);
    match surface {
        Surface::Status => {
            let payload: StatusPayload =
                serde_json::from_str(stdout).map_err(|error| no_payload(verb, &error))?;
            check_version(verb, payload.version)?;
            Ok(Payload::Status(payload))
        }
        Surface::Activity => {
            let payload: ActivityPayload =
                serde_json::from_str(stdout).map_err(|error| no_payload(verb, &error))?;
            check_version(verb, payload.version)?;
            Ok(Payload::Activity(payload.groups))
        }
        Surface::Inbox => {
            let payload: InboxPayload =
                serde_json::from_str(stdout).map_err(|error| no_payload(verb, &error))?;
            check_version(verb, payload.version)?;
            Ok(Payload::Inbox(payload.items))
        }
        Surface::Routines => {
            let payload: RoutinesPayload =
                serde_json::from_str(stdout).map_err(|error| no_payload(verb, &error))?;
            check_version(verb, payload.version)?;
            Ok(Payload::Routines(payload.routines))
        }
        Surface::Chat => Err(
            "bots-ui: chat --transcript --json is read for one bot, not as a surface".to_string(),
        ),
    }
}

/// Parses the transcript payload and checks it is the chosen bot's conversation in a version this build reads.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as a transcript or speaks a contract
/// version newer than this build reads. A transcript that names another conversation is an
/// error too.
pub fn parse_transcript(bot: &BotId, stdout: &str) -> Result<Payload, String> {
    parse_transcript_as(&bot.0, stdout)
}

/// Parses the transcript payload of one named conversation and checks it is that conversation in
/// a version this build reads.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as a transcript or speaks a contract
/// version newer than this build reads. A transcript that names another conversation is an
/// error too.
pub fn parse_transcript_as(conversation: &str, stdout: &str) -> Result<Payload, String> {
    let payload: Transcript =
        serde_json::from_str(stdout).map_err(|error| no_payload("chat --transcript", &error))?;
    check_version("chat --transcript", payload.version)?;
    if payload.conversation_id != conversation {
        return Err(format!(
            "bots-ui: chat --transcript --json printed conversation {}, not {}",
            payload.conversation_id, conversation
        ));
    }
    Ok(Payload::Chat(payload))
}

/// Parses the conversation list payload and checks it is the chosen bot's list in a version this build reads.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as a conversation list or speaks a contract
/// version newer than this build reads. A list that names another bot is an error too.
pub fn parse_conversations(bot: &BotId, stdout: &str) -> Result<Payload, String> {
    let payload: ConversationList =
        serde_json::from_str(stdout).map_err(|error| no_payload("chat --list", &error))?;
    check_version("chat --list", payload.version)?;
    if payload.bot_id != bot.0 {
        return Err(format!(
            "bots-ui: chat --list --json printed bot {}, not {}",
            payload.bot_id, bot.0
        ));
    }
    Ok(Payload::Conversations(payload.conversations))
}

/// The line a read composes when its stdout does not parse.
fn no_payload(verb: &str, error: &serde_json::Error) -> String {
    no_payload_for(&format!("{verb} --json"), error)
}

/// The line a call composes when its stdout does not parse, named by its whole call.
fn no_payload_for(call: &str, error: &serde_json::Error) -> String {
    format!("bots-ui: {call} printed no payload: {error}")
}

/// Rejects a payload whose contract major is newer than this build reads.
fn check_version(verb: &str, version: u32) -> Result<(), String> {
    check_version_for(&format!("{verb} --json"), version)
}

/// Rejects a document whose contract major is newer than this build reads, named by its whole call.
fn check_version_for(call: &str, version: u32) -> Result<(), String> {
    if version > crate::CONTRACT {
        Err(format!(
            "bots-ui: {call} speaks version {version}, the screen reads version {}",
            crate::CONTRACT
        ))
    } else {
        Ok(())
    }
}

/// The failure line one call composes from its exit code and its stderr.
fn exit_line(call: &str, code: i32, stderr: &str) -> String {
    match first_line(stderr) {
        Some(line) => {
            let rest = line.strip_prefix("bots: ").unwrap_or(line.as_str());
            format!("bots: {call} exited {code}: {rest}")
        }
        None => format!("bots: {call} exited {code}"),
    }
}

/// Runs a helper outside the bots CLI, such as a clipboard tool or a link opener, with `input` on
/// its stdin when given, and waits for it. The error names the program: not found, or the exit it
/// ended with.
pub fn run_helper(program: &str, args: &[String], input: Option<&str>) -> Result<(), String> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command.spawn().map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => format!("{program} not found"),
        _ => format!("{program} did not start"),
    })?;
    if let (Some(text), Some(mut stdin)) = (input, child.stdin.take()) {
        let _ = stdin.write_all(text.as_bytes());
    }
    let status = child
        .wait()
        .map_err(|_| format!("{program} did not finish"))?;
    match status.code() {
        Some(0) => Ok(()),
        Some(code) => Err(format!("{program} exited {code}")),
        None => Err(format!("{program} was stopped")),
    }
}

/// The first line of a stderr stream, when it holds one.
pub fn first_line(stderr: &str) -> Option<String> {
    stderr
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

/// The refusal name a stderr line carries, when it names one.
pub fn refusal_name(line: &str) -> Option<String> {
    let rest = line.strip_prefix("bots: ")?;
    let name = match rest.find(':') {
        Some(index) => &rest[..index],
        None => rest,
    }
    .trim();
    let parts: Vec<&str> = name.split('-').collect();
    if parts.len() < 2 {
        return None;
    }
    let shaped = parts.iter().all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
    });
    if shaped {
        Some(name.to_string())
    } else {
        None
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

/// A fresh temporary directory for one test.
#[cfg(test)]
// Not every test module calls this helper.
#[allow(dead_code)]
pub(crate) fn test_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("bots-tui-{}-{}", std::process::id(), name));
    if path.exists() {
        let _ = std::fs::remove_dir_all(&path);
    }
    let _ = std::fs::create_dir_all(&path);
    path
}

/// The fixture program one test runs, with its log path and its scenario.
#[cfg(test)]
// Not every test module calls this helper.
#[allow(dead_code)]
pub(crate) fn test_program(log: &Path, scenario: &str) -> Program {
    Program {
        program: PathBuf::from("bash"),
        leading: vec![
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bots").to_string(),
            "--fixture-log".to_string(),
            log.display().to_string(),
            "--fixture-scenario".to_string(),
            scenario.to_string(),
        ],
        repo: PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        read_timeout: Duration::from_secs(10),
        answer_timeout: Duration::from_secs(30),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expected argv, so a comparison reads as the command line it names.
    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn program_defaults_to_node_and_bots_cjs() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        assert_eq!(program.program, PathBuf::from("node"));
        assert_eq!(program.leading, strings(&["/s/.skilled/bin/bots.cjs"]));
        assert_eq!(program.read_timeout, Duration::from_secs(10));
        assert_eq!(program.answer_timeout, Duration::from_secs(30));
        assert_eq!(
            program.read_argv(Surface::Status),
            strings(&[
                "/s/.skilled/bin/bots.cjs",
                "status",
                "--json",
                "--repo",
                "/r"
            ])
        );
    }

    #[test]
    fn answer_argv_carries_scope() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        let once = program.answer_argv(&ItemId("x".into()), "hold", Scope::Once);
        assert_eq!(
            &once[once.len() - 8..],
            strings(&["answer", "--scope", "once", "--repo", "/r", "--", "x", "hold"]).as_slice()
        );
        let deny = program.answer_argv(&ItemId("x".into()), "hold", Scope::Deny);
        assert_eq!(
            &deny[deny.len() - 8..],
            strings(&["answer", "--scope", "deny", "--repo", "/r", "--", "x", "hold"]).as_slice()
        );
    }

    /// A standing grant names its length, so the runtime never refuses the answer for a missing expiry.
    #[test]
    fn ui_30_answer_argv_carries_the_standing_scope_and_its_hours() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        let always = program.answer_argv(&ItemId("x".into()), "approve", Scope::Always(1));
        assert_eq!(
            &always[always.len() - 10..],
            strings(&[
                "answer",
                "--scope",
                "always",
                "--expires",
                "1",
                "--repo",
                "/r",
                "--",
                "x",
                "approve"
            ])
            .as_slice()
        );
    }

    #[test]
    fn child_stdin_is_null() {
        const SCRIPT: &str = r#"if [ -t 0 ]; then echo "bots: stdin is a terminal" >&2; exit 3; fi; if IFS= read -r -t 2 line; then echo "bots: stdin had data" >&2; exit 3; fi; printf '{"version":1,"rows":[]}'"#;
        let program = Program {
            program: PathBuf::from("bash"),
            leading: strings(&["-c", SCRIPT, "bots"]),
            repo: PathBuf::from("/r"),
            read_timeout: Duration::from_secs(10),
            answer_timeout: Duration::from_secs(30),
        };
        let cancel = AtomicBool::new(false);
        let outcome = read(&program, Surface::Status, &cancel);
        assert!(outcome.is_ok(), "{outcome:?}");
    }

    #[test]
    fn argv_never_carries_as() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        for surface in [
            Surface::Status,
            Surface::Activity,
            Surface::Inbox,
            Surface::Routines,
        ] {
            let argv = program.read_argv(surface);
            assert!(!argv.iter().any(|item| item == "--as"), "{argv:?}");
        }
        for scope in [Scope::Once, Scope::Deny, Scope::Always(1)] {
            let argv = program.answer_argv(&ItemId("x".into()), "hold", scope);
            assert!(!argv.iter().any(|item| item == "--as"), "{argv:?}");
        }
    }

    #[test]
    fn read_parses_the_fixture() {
        let dir = test_dir("read-parses-the-fixture");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let cancel = AtomicBool::new(false);
        let outcome = read(&program, Surface::Status, &cancel).expect("the fixture answers");
        assert_eq!(outcome.warning, None);
        match outcome.payload {
            Payload::Status(payload) => assert_eq!(payload.rows.len(), 7),
            other => panic!("expected a status payload, got {other:?}"),
        }
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let expected = format!("status --json --repo {}", program.repo.display());
        assert!(calls.lines().any(|line| line == expected), "{calls}");
    }

    #[test]
    fn read_failure_composes_the_line() {
        let dir = test_dir("read-failure-composes-the-line");
        let program = test_program(&dir.join("calls.log"), "fail-status");
        let cancel = AtomicBool::new(false);
        let error = read(&program, Surface::Status, &cancel).expect_err("the fixture fails");
        assert_eq!(error.kind, FailKind::Exit(1));
        assert_eq!(error.line, "bots: status --json exited 1: index locked");
    }

    #[test]
    fn read_warning_keeps_the_payload() {
        let dir = test_dir("read-warning-keeps-the-payload");
        let program = test_program(&dir.join("calls.log"), "warn");
        let cancel = AtomicBool::new(false);
        let outcome = read(&program, Surface::Inbox, &cancel).expect("the fixture answers");
        assert_eq!(
            outcome.warning,
            Some("bots: read failed: item 20261124T090000Z-0badf00d".to_string())
        );
        match outcome.payload {
            Payload::Inbox(items) => assert_eq!(items.len(), 3),
            other => panic!("expected an inbox payload, got {other:?}"),
        }
    }

    #[test]
    fn read_past_timeout_is_killed() {
        let dir = test_dir("read-past-timeout-is-killed");
        let mut program = test_program(&dir.join("calls.log"), "slow");
        program.read_timeout = Duration::from_secs(1);
        let cancel = AtomicBool::new(false);
        let started = Instant::now();
        let error = read(&program, Surface::Status, &cancel).expect_err("the fixture is slow");
        let elapsed = started.elapsed();
        assert_eq!(error.kind, FailKind::Timeout);
        assert_eq!(error.line, "bots-ui: status timed out after 1s");
        assert!(elapsed < Duration::from_millis(1900), "{elapsed:?}");
    }

    /// One refresh call answers every surface it names, and the call is logged once.
    #[test]
    fn pf_06_refresh_reads_every_part() {
        let dir = test_dir("pf-06-refresh-reads-every-part");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let reads = read_refresh(&program, &surfaces, &cancel);
        assert_eq!(reads.len(), 3);
        let mut answered = Vec::new();
        for (surface, outcome) in reads {
            answered.push(surface);
            let read = outcome.expect("the fixture answers every part");
            match (surface, read.payload) {
                (Surface::Inbox, Payload::Inbox(items)) => assert_eq!(items.len(), 3),
                (Surface::Activity, Payload::Activity(groups)) => assert_eq!(groups.len(), 7),
                (Surface::Status, Payload::Status(payload)) => assert_eq!(payload.rows.len(), 7),
                (surface, payload) => panic!("expected a {surface:?} payload, got {payload:?}"),
            }
        }
        assert_eq!(
            answered,
            vec![Surface::Inbox, Surface::Activity, Surface::Status]
        );
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let lines: Vec<&str> = calls.lines().collect();
        assert_eq!(lines.len(), 1, "{calls}");
        assert!(
            lines[0].starts_with("inbox --json --with activity,status"),
            "{calls}"
        );
    }

    /// A part that fails keeps its failure on its own surface, and the others still land.
    #[test]
    fn pf_06_refresh_part_failure_stays_on_its_surface() {
        let dir = test_dir("pf-06-refresh-part-failure-stays-on-its-surface");
        let program = test_program(&dir.join("calls.log"), "fail-status");
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let reads = read_refresh(&program, &surfaces, &cancel);
        assert_eq!(reads.len(), 3);
        assert!(reads[0].1.is_ok(), "{:?}", reads[0].1);
        assert!(reads[1].1.is_ok(), "{:?}", reads[1].1);
        let error = reads[2].1.as_ref().expect_err("the status part fails");
        assert_eq!(error.kind, FailKind::Exit(1));
        assert_eq!(error.line, "bots: status --json exited 1: index locked");
    }

    /// A document that is not JSON fails every surface, because none of them was answered.
    #[test]
    fn pf_06_refresh_bad_document_fails_every_surface() {
        let dir = test_dir("pf-06-refresh-bad-document-fails-every-surface");
        let program = test_program(&dir.join("calls.log"), "refresh-garbage");
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let reads = read_refresh(&program, &surfaces, &cancel);
        assert_eq!(reads.len(), 3);
        let mut lines = Vec::new();
        for (_, outcome) in reads {
            let error = outcome.expect_err("the document does not parse");
            assert_eq!(error.kind, FailKind::Parse);
            lines.push(error.line);
        }
        assert_eq!(lines.len(), 3);
        assert!(lines.windows(2).all(|pair| pair[0] == pair[1]), "{lines:?}");
        assert!(
            lines[0]
                .starts_with("bots-ui: inbox --json --with activity,status printed no payload:"),
            "{}",
            lines[0]
        );
    }

    /// A refresh that passes the read deadline fails every surface when the inbox read alone also passes it.
    #[test]
    fn pf_06_refresh_timeout_fails_every_surface() {
        let dir = test_dir("pf-06-refresh-timeout-fails-every-surface");
        let mut program = test_program(&dir.join("calls.log"), "slow");
        program.read_timeout = Duration::from_secs(1);
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let started = Instant::now();
        let reads = read_refresh(&program, &surfaces, &cancel);
        let elapsed = started.elapsed();
        assert_eq!(reads.len(), 3);
        for (_, outcome) in reads {
            let error = outcome.expect_err("the fixture is slow");
            assert_eq!(error.kind, FailKind::Timeout);
            assert_eq!(error.line, "bots-ui: inbox timed out after 1s");
        }
        assert!(elapsed < Duration::from_millis(2900), "{elapsed:?}");
    }

    /// A refresh that times out still reads the inbox alone, so needs-you items still reach it.
    #[test]
    fn pf_06_refresh_timeout_still_reads_the_inbox() {
        let dir = test_dir("pf-06-refresh-timeout-still-reads-the-inbox");
        let log = dir.join("calls.log");
        let mut program = test_program(&log, "refresh-slow");
        program.read_timeout = Duration::from_secs(1);
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let reads = read_refresh(&program, &surfaces, &cancel);
        assert_eq!(reads.len(), 3);
        let answered: Vec<Surface> = reads.iter().map(|(surface, _)| *surface).collect();
        assert_eq!(
            answered,
            vec![Surface::Inbox, Surface::Activity, Surface::Status]
        );
        let inbox = reads[0].1.as_ref().expect("the inbox answers at once");
        match &inbox.payload {
            Payload::Inbox(items) => assert_eq!(items.len(), 3),
            payload => panic!("expected an inbox payload, got {payload:?}"),
        }
        for (_, outcome) in &reads[1..] {
            let error = outcome.as_ref().expect_err("the slow part fails");
            assert_eq!(error.kind, FailKind::Timeout);
            assert_eq!(error.line, "bots-ui: inbox timed out after 1s");
        }
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its calls");
        let lines: Vec<&str> = calls.lines().collect();
        assert_eq!(lines.len(), 2, "{calls}");
        assert!(
            lines[0].starts_with("inbox --json --with activity,status"),
            "{calls}"
        );
        assert!(lines[1].starts_with("inbox --json"), "{calls}");
        assert!(!lines[1].contains("--with"), "{calls}");
    }

    #[test]
    fn pf_13_the_wait_backs_off_from_ten_to_fifty_milliseconds() {
        assert_eq!(poll_step(0), Duration::from_millis(10));
        assert_eq!(poll_step(1), Duration::from_millis(25));
        assert_eq!(poll_step(2), Duration::from_millis(50));
        assert_eq!(poll_step(9), Duration::from_millis(50));
    }

    /// A wait that went back to a fixed sleep would record the same short step every round.
    #[test]
    fn pf_13_the_child_wait_sleeps_by_the_back_off() {
        let mut child = std::process::Command::new("sleep")
            .arg("0.3")
            .spawn()
            .expect("the test spawns a child to wait on");
        let mut steps = Vec::new();
        let stop = wait_with(
            &mut child,
            Duration::from_secs(10),
            &AtomicBool::new(false),
            |step| {
                steps.push(step);
                std::thread::sleep(step);
            },
        );
        assert!(
            matches!(stop, Stop::Exited(0)),
            "the wait reports the child's own exit"
        );
        assert!(steps.len() >= 3, "{steps:?}");
        assert_eq!(steps[0], Duration::from_millis(10));
        assert_eq!(steps[1], Duration::from_millis(25));
        for step in &steps[2..] {
            assert_eq!(*step, Duration::from_millis(50));
        }
    }

    #[test]
    fn answer_refusal_names_the_reason() {
        let dir = test_dir("answer-refusal-names-the-reason");
        let program = test_program(&dir.join("calls.log"), "refuse-item-expired");
        let cancel = AtomicBool::new(false);
        let error = answer(&program, &ItemId("x".into()), "hold", Scope::Once, &cancel)
            .expect_err("the fixture refuses");
        assert_eq!(error.kind, FailKind::Exit(4));
        assert_eq!(error.refusal, Some("item-expired".to_string()));
        assert_eq!(error.line, "bots: item-expired");
    }

    #[test]
    fn answer_failure_without_stderr_names_the_exit() {
        let program = Program {
            program: "bash".into(),
            leading: vec!["-c".into(), "exit 3".into()],
            repo: test_dir("answer-failure-without-stderr-names-the-exit"),
            read_timeout: Duration::from_secs(10),
            answer_timeout: Duration::from_secs(30),
        };
        let cancel = AtomicBool::new(false);
        let error = answer(&program, &ItemId("x".into()), "hold", Scope::Once, &cancel)
            .expect_err("the program exits without a line");
        assert_eq!(error.kind, FailKind::Exit(3));
        assert_eq!(error.refusal, None);
        assert_eq!(error.line, "bots-ui: answer exited 3");
    }

    #[test]
    fn answer_success_is_ok() {
        let dir = test_dir("answer-success-is-ok");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let cancel = AtomicBool::new(false);
        let id = ItemId("20261124T090000Z-0badf00d".to_string());
        let outcome = answer(&program, &id, "deny", Scope::Deny, &cancel);
        assert!(outcome.is_ok(), "{outcome:?}");
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let expected = format!(
            "answer --scope deny --repo {} -- {} deny",
            program.repo.display(),
            id.0
        );
        assert!(calls.lines().any(|line| line == expected), "{calls}");
    }

    #[test]
    fn refusal_name_reads_only_kebab_names() {
        assert_eq!(
            refusal_name("bots: item-expired"),
            Some("item-expired".to_string())
        );
        assert_eq!(
            refusal_name("bots: answer-not-approver: detail"),
            Some("answer-not-approver".to_string())
        );
        assert_eq!(refusal_name("bots: index locked"), None);
        assert_eq!(refusal_name("bots: --as needs a tty"), None);
        assert_eq!(refusal_name("item-expired"), None);
    }

    #[test]
    fn newer_version_is_a_failed_read() {
        let error = parse_payload(Surface::Inbox, r#"{"version":2,"items":[]}"#)
            .expect_err("version 2 is newer than this build reads");
        assert_eq!(
            error,
            "bots-ui: inbox --json speaks version 2, the screen reads version 1"
        );
    }

    #[test]
    fn chat_argv_keeps_the_draft_out() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        let bot = BotId("hello".to_string());
        let send = program.chat_send_argv(&bot);
        assert_eq!(
            &send[send.len() - 7..],
            strings(&["chat", "--message", "-", "--repo", "/r", "--", "hello"]).as_slice()
        );
        let transcript = program.chat_transcript_argv(&bot);
        assert_eq!(
            &transcript[transcript.len() - 7..],
            strings(&[
                "chat",
                "--transcript",
                "--json",
                "--repo",
                "/r",
                "--",
                "hello"
            ])
            .as_slice()
        );
        assert!(!send.iter().any(|item| item == "--as"), "{send:?}");
        assert!(
            !transcript.iter().any(|item| item == "--as"),
            "{transcript:?}"
        );
    }

    #[test]
    fn chat_transcript_reads_the_fixture() {
        let dir = test_dir("chat-transcript-reads-the-fixture");
        let program = test_program(&dir.join("calls.log"), "ok");
        let cancel = AtomicBool::new(false);
        let bot = BotId("hello".to_string());
        let outcome = chat_transcript(&program, &bot, &cancel).expect("the fixture answers");
        assert_eq!(outcome.warning, None);
        match outcome.payload {
            Payload::Chat(transcript) => assert_eq!(transcript.messages.len(), 4),
            other => panic!("expected a chat payload, got {other:?}"),
        }
    }

    #[test]
    fn chat_transcript_refuses_another_conversation() {
        let dir = test_dir("chat-transcript-refuses-another-conversation");
        let program = test_program(&dir.join("calls.log"), "ok");
        let cancel = AtomicBool::new(false);
        let bot = BotId("digest".to_string());
        let error = chat_transcript(&program, &bot, &cancel).expect_err("the fixture prints hello");
        assert_eq!(error.kind, FailKind::Parse);
        assert!(
            error
                .line
                .ends_with("printed conversation hello, not digest"),
            "{}",
            error.line
        );
    }

    #[test]
    fn chat_transcript_failure_composes_the_line() {
        let dir = test_dir("chat-transcript-failure-composes-the-line");
        let program = test_program(&dir.join("calls.log"), "fail-chat");
        let cancel = AtomicBool::new(false);
        let bot = BotId("hello".to_string());
        let error = chat_transcript(&program, &bot, &cancel).expect_err("the fixture fails");
        assert_eq!(error.kind, FailKind::Exit(1));
        assert_eq!(
            error.line,
            "bots: chat --transcript --json exited 1: index locked"
        );
    }

    #[test]
    fn chat_read_of_the_surface_starts_nothing() {
        let dir = test_dir("chat-read-of-the-surface-starts-nothing");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let cancel = AtomicBool::new(false);
        let error = read(&program, Surface::Chat, &cancel).expect_err("the surface names no bot");
        assert_eq!(error.kind, FailKind::Spawn);
        assert_eq!(error.line, "bots-ui: chat --transcript --json needs a bot");
        assert!(!log.exists(), "the fixture was started");
    }

    #[test]
    fn chat_send_writes_the_draft_on_stdin() {
        let dir = test_dir("chat-send-writes-the-draft-on-stdin");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let bot = BotId("hello".to_string());
        let outcome = chat_send(&program, &bot, "hello there").expect("the fixture answers");
        assert_eq!(outcome.code, 0);
        assert_eq!(outcome.warning, None);
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let expected = format!(
            "chat --message - --repo {} -- hello",
            program.repo.display()
        );
        assert!(calls.lines().any(|line| line == expected), "{calls}");
        assert!(
            calls
                .lines()
                .any(|line| line == "fixture-chat-stdin hello there"),
            "{calls}"
        );
        assert!(
            calls
                .lines()
                .any(|line| line == "fixture-chat-fds stdout=null"),
            "{calls}"
        );
        let carrying: Vec<&str> = calls
            .lines()
            .filter(|line| line.contains("hello there"))
            .collect();
        assert_eq!(carrying, vec!["fixture-chat-stdin hello there"], "{calls}");
    }

    #[test]
    fn chat_send_routes_each_code() {
        let bot = BotId("hello".to_string());

        let dir = test_dir("chat-send-routes-each-code-park");
        let program = test_program(&dir.join("calls.log"), "chat-park");
        let outcome = chat_send(&program, &bot, "ship it").expect("exit 5 appended a reply");
        assert_eq!(outcome.code, 5);
        assert_eq!(outcome.warning, None);

        let dir = test_dir("chat-send-routes-each-code-fail");
        let program = test_program(&dir.join("calls.log"), "chat-fail");
        let outcome = chat_send(&program, &bot, "ship it").expect("exit 1 appended a reply");
        assert_eq!(outcome.code, 1);
        assert_eq!(
            outcome.warning,
            Some("bots: chat --message exited 1: executor exited 1".to_string())
        );

        let dir = test_dir("chat-send-routes-each-code-refuse");
        let program = test_program(&dir.join("calls.log"), "chat-refuse-bot-unknown");
        let error = chat_send(&program, &bot, "ship it").expect_err("exit 4 appended nothing");
        assert_eq!(error.kind, FailKind::Exit(4));
        assert_eq!(error.line, "bots: bot-unknown");

        let dir = test_dir("chat-send-routes-each-code-usage");
        let program = test_program(&dir.join("calls.log"), "chat-usage");
        let error = chat_send(&program, &bot, "ship it").expect_err("exit 2 appended nothing");
        assert_eq!(error.kind, FailKind::Exit(2));
        assert_eq!(error.line, "bots: chat: the message is empty");
    }

    #[test]
    fn progress_line_never_becomes_the_warning() {
        let only_progress = without_progress("· hello · working…\n");
        assert_eq!(first_line(&only_progress), None);

        let with_failure = without_progress("· hello · working…\nbots: x\n");
        assert_eq!(first_line(&with_failure), Some("bots: x".to_string()));
    }

    /// The executor's audit note on stderr is a diagnostic of a send that went through, so it is
    /// never the warning a notice draws in the failure ink.
    #[test]
    fn tx_00_an_executor_audit_line_is_not_a_warning() {
        let only_audit = without_progress("[executor-audit] child stdout 812 bytes, not echoed\n");
        assert_eq!(first_line(&only_audit), None);

        let with_failure =
            without_progress("[executor-audit] child stdout 812 bytes, not echoed\nbots: x\n");
        assert_eq!(first_line(&with_failure), Some("bots: x".to_string()));
    }

    #[test]
    fn chat_send_drops_the_progress_line() {
        let dir = test_dir("chat-send-drops-the-progress-line");
        let program = test_program(&dir.join("calls.log"), "ok");
        let bot = BotId("hello".to_string());
        let outcome = chat_send(&program, &bot, "ship it").expect("the fixture answers");
        assert_eq!(outcome.code, 0);
        assert_eq!(outcome.warning, None);
    }

    #[test]
    fn chat_send_failure_warning_has_no_progress_line() {
        let dir = test_dir("chat-send-failure-warning-has-no-progress-line");
        let program = test_program(&dir.join("calls.log"), "chat-fail");
        let bot = BotId("hello".to_string());
        let outcome = chat_send(&program, &bot, "ship it").expect("exit 1 appended a reply");
        let warning = outcome.warning.expect("the failure names a line");
        assert!(!warning.contains("working…"), "{warning}");
    }

    #[test]
    fn chat_send_outlives_the_read_deadline() {
        let dir = test_dir("chat-send-outlives-the-read-deadline");
        let log = dir.join("calls.log");
        let mut program = test_program(&log, "chat-slow");
        program.read_timeout = Duration::from_secs(1);
        program.answer_timeout = Duration::from_secs(1);
        let bot = BotId("hello".to_string());
        let started = Instant::now();
        let outcome = chat_send(&program, &bot, "ship it").expect("the fixture answers");
        let elapsed = started.elapsed();
        assert_eq!(outcome.code, 0);
        assert!(elapsed >= Duration::from_secs(2), "{elapsed:?}");
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        assert!(
            calls.lines().any(|line| line == "fixture-chat-done"),
            "{calls}"
        );
    }

    #[test]
    fn chat_send_leaves_no_stderr_file() {
        let dir = test_dir("chat-send-leaves-no-stderr-file");
        let program = test_program(&dir.join("calls.log"), "chat-fail");
        let bot = BotId("hello".to_string());
        let _ = chat_send(&program, &bot, "ship it");
        // Only the file this send made is checked, so another test's send still in flight in
        // this process cannot fail it.
        let own = LAST_CHAT_STDERR
            .with(|last| last.borrow().clone())
            .expect("the send made a stderr file");
        assert!(own.starts_with(std::env::temp_dir()), "{own:?}");
        assert!(!own.exists(), "{own:?} was left behind");
    }

    /// A list payload that omits the version and carries an unknown key still parses, so a newer
    /// bots build's extra field never blanks the picker. A payload with no conversations key
    /// parses as an empty list, so a bot with no conversation still opens its picker.
    #[test]
    fn io_33_chat_list_tolerates_missing_and_unknown_keys() {
        let bot = BotId("hello".to_string());
        let payload = parse_conversations(
            &bot,
            r#"{"botId":"hello","extra":1,"conversations":[{"conversationId":"a"}]}"#,
        )
        .expect("the payload parses");
        match payload {
            Payload::Conversations(list) => {
                assert_eq!(list.len(), 1);
                assert_eq!(list[0].conversation_id, "a");
                assert!(list[0].last_message_at.is_empty());
            }
            other => panic!("expected a conversation list, got {other:?}"),
        }
        // A payload with no conversations key is read as an empty list.
        let empty = parse_conversations(&BotId("hello".to_string()), r#"{"botId":"hello"}"#)
            .expect("the payload parses");
        match empty {
            Payload::Conversations(list) => assert!(list.is_empty(), "{list:?}"),
            other => panic!("expected a conversation list, got {other:?}"),
        }
    }
}
