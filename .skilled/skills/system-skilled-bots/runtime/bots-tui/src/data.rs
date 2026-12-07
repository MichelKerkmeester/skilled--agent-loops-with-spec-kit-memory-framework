// ───────────────────────────────────────────────────────────────────
// MODULE: Data Workers
// ───────────────────────────────────────────────────────────────────

//! The worker thread that runs every read and the one write, and the chat worker that runs each send.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use crate::cli::{self, Program};
use crate::ids::{BotId, ItemId, Surface};
use crate::state::{AnswerError, Effect, FailKind, Msg, ReadError, Scope, Verb};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// One unit of work the worker thread runs.
#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    /// One read of one surface.
    Fetch {
        /// The surface to read.
        surface: Surface,
        /// The chosen bot, present only for the chat surface.
        bot: Option<BotId>,
        /// The generation the read is issued at.
        generation: u64,
    },
    /// One call that reads several surfaces, each with the generation it was issued at.
    FetchRefresh {
        /// The surfaces to read, in the order the call names them.
        reads: Vec<(Surface, u64)>,
    },
    /// One read of a named conversation.
    FetchConversation {
        /// The bot the conversation belongs to.
        bot: BotId,
        /// The named conversation to read.
        conversation: String,
        /// The generation the read is issued at.
        generation: u64,
    },
    /// The one write.
    Answer {
        /// The answered item.
        id: ItemId,
        /// The text the answer carries.
        text: String,
        /// The scope the answer carries.
        scope: Scope,
    },
    /// One operator verb on one bot, a write like the answer.
    Verb {
        /// The verb to run.
        verb: Verb,
        /// The bot the verb acts on.
        bot: BotId,
    },
    /// One read of a bot's conversation list.
    Conversations {
        /// The bot the list belongs to.
        bot: BotId,
    },
    /// One rename of a conversation, a write like the answer.
    Rename {
        /// The bot the conversation belongs to.
        bot: BotId,
        /// The named conversation, absent for the bot's own.
        conversation: Option<String>,
        /// The title as typed.
        title: String,
    },
}

/// The thread that runs every call, so the loop never blocks on one.
pub struct Worker {
    jobs: Option<Sender<Job>>,
    shutting_down: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

/// One chat send the chat worker runs.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatJob {
    /// The bot the send is addressed to.
    pub bot: BotId,
    /// The named conversation, absent for the bot's own.
    pub conversation: Option<String>,
    /// The trimmed draft.
    pub text: String,
}

/// The thread that runs chat sends, so a bot run that lasts minutes never holds a read.
pub struct ChatWorker {
    jobs: Option<Sender<ChatJob>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

/// Reports a thread that died by panicking, so the loop can leave with 1.
pub struct ThreadGuard {
    tx: Sender<Msg>,
    thread: &'static str,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Worker {
    /// Starts the worker thread and returns the handle the loop keeps.
    ///
    /// The thread is named, so a panic report says which one died, and it
    /// holds a guard that reports the loss on the message channel. A thread
    /// that cannot start leaves no handle, and every later submit is dropped
    /// because the job channel has no receiver.
    pub fn spawn(program: Program, tx: Sender<Msg>) -> Worker {
        let (jobs, queue) = mpsc::channel::<Job>();
        let shutting_down = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&shutting_down);
        let handle = std::thread::Builder::new()
            .name("bots-ui-worker".to_string())
            .spawn(move || run(program, queue, tx, flag))
            .ok();
        Worker {
            jobs: Some(jobs),
            shutting_down,
            handle,
        }
    }

    /// Hands one effect to the worker, when the effect is a call.
    ///
    /// The send never blocks and never starts a thread, so the caller's
    /// thread only ever queues work. A closed channel means the worker has
    /// gone, and that loss reaches the loop through the guard instead.
    pub fn submit(&self, effect: &Effect) {
        let job = match effect {
            Effect::Fetch {
                surface,
                bot,
                generation,
            } => Job::Fetch {
                surface: *surface,
                bot: bot.clone(),
                generation: *generation,
            },
            Effect::FetchRefresh { reads } => Job::FetchRefresh {
                reads: reads.clone(),
            },
            Effect::Answer { id, text, scope } => Job::Answer {
                id: id.clone(),
                text: text.clone(),
                scope: *scope,
            },
            Effect::Verb { verb, bot } => Job::Verb {
                verb: *verb,
                bot: bot.clone(),
            },
            Effect::ChatSend { .. } | Effect::ChatStop => return,
            Effect::FetchConversation {
                bot,
                conversation,
                generation,
            } => Job::FetchConversation {
                bot: bot.clone(),
                conversation: conversation.clone(),
                generation: *generation,
            },
            Effect::ChatSendTo { .. } => return,
            Effect::ListConversations { bot } => Job::Conversations { bot: bot.clone() },
            Effect::RenameConversation {
                bot,
                conversation,
                title,
            } => Job::Rename {
                bot: bot.clone(),
                conversation: conversation.clone(),
                title: title.clone(),
            },
            // The loop clears the terminal itself, so no worker ever runs this effect.
            Effect::Redraw => return,
            // The loop stops the process itself, so no worker ever runs this effect.
            Effect::Suspend => return,
            // The loop hands the terminal to the editor itself.
            Effect::OpenEditor { .. } => return,
            // The loop lists the files on a thread of its own.
            Effect::ListFiles { .. } => return,
            // The loop copies on its own, so a copy never reaches the read worker.
            Effect::Copy { .. } => return,
            Effect::OpenUrl { .. } => return,
            Effect::Quit { .. } => return,
        };
        if let Some(jobs) = &self.jobs {
            let _ = jobs.send(job);
        }
    }

    /// Stops the worker and waits for its thread.
    ///
    /// The flag stops a read that is already running and the dropped sender
    /// ends a thread that is waiting for work. A join error is ignored,
    /// because a panicked worker has already reported itself through its
    /// guard.
    pub fn shutdown(self) {
        self.shutting_down.store(true, Ordering::Relaxed);
        drop(self.jobs);
        if let Some(handle) = self.handle {
            let _ = handle.join();
        }
    }
}

/// The worker thread's whole life, from the first job to the closed channel.
///
/// One job runs at a time, so a reply always describes the state the next job
/// starts from. Every waiting job moves into a local queue before the next one
/// is picked, so a write that arrived while a read ran is seen and taken
/// ahead of the reads behind it.
fn run(program: Program, jobs: Receiver<Job>, tx: Sender<Msg>, shutting_down: Arc<AtomicBool>) {
    let _guard = ThreadGuard::new(tx.clone(), "worker");
    let mut queue: VecDeque<Job> = VecDeque::new();
    // The branch last sent to the loop, so an unchanged branch costs no message. The state starts
    // with none, which is what this starts from too.
    let mut branch: Option<String> = None;
    loop {
        match jobs.recv() {
            Ok(job) => queue.push_back(job),
            // The loop dropped its sender, so no further job can arrive.
            Err(_) => return,
        }
        drain_waiting(&jobs, &mut queue);
        while !queue.is_empty() {
            if shutting_down.load(Ordering::Relaxed) {
                abandon(&program, queue);
                return;
            }
            let index = first_write(&queue);
            if let Some(job) = queue.remove(index) {
                let cycle = reads_status(&job);
                run_job(&program, &tx, &shutting_down, job);
                // Every read cycle reads the status, so the branch is read once a cycle here on
                // the worker and never while a frame draws.
                if cycle {
                    let read = crate::state::read_branch(&program.repo);
                    if read != branch {
                        branch = read.clone();
                        let _ = tx.send(Msg::Branch { name: read });
                    }
                }
            }
            drain_waiting(&jobs, &mut queue);
        }
    }
}

/// Whether a job reads the status surface, which every read cycle does once.
fn reads_status(job: &Job) -> bool {
    match job {
        Job::Fetch { surface, .. } => *surface == Surface::Status,
        Job::FetchRefresh { reads } => reads.iter().any(|(surface, _)| *surface == Surface::Status),
        _ => false,
    }
}

/// Moves every job already waiting into the local queue.
fn drain_waiting(jobs: &Receiver<Job>, queue: &mut VecDeque<Job>) {
    while let Ok(job) = jobs.try_recv() {
        queue.push_back(job);
    }
}

/// The index of the first write in the queue, an answer, a verb or a rename, or the front when
/// none waits.
fn first_write(queue: &VecDeque<Job>) -> usize {
    queue
        .iter()
        .position(|job| {
            matches!(
                job,
                Job::Answer { .. } | Job::Verb { .. } | Job::Rename { .. }
            )
        })
        .unwrap_or(0)
}

/// Runs one job and sends its reply, ignoring a send nobody reads.
fn run_job(program: &Program, tx: &Sender<Msg>, shutting_down: &Arc<AtomicBool>, job: Job) {
    match job {
        Job::Fetch {
            surface,
            bot,
            generation,
        } => {
            // The chat read is the one read that names a bot, so it takes its own call.
            let outcome = match (surface, bot) {
                (Surface::Chat, Some(bot)) => {
                    cli::chat_transcript(program, &bot, shutting_down.as_ref())
                }
                (Surface::Chat, None) => Err(ReadError {
                    kind: FailKind::Spawn,
                    line: "bots-ui: chat --transcript --json needs a bot".to_string(),
                }),
                (surface, _) => cli::read(program, surface, shutting_down.as_ref()),
            };
            let _ = tx.send(Msg::Fetched {
                surface,
                generation,
                outcome,
            });
        }
        Job::FetchRefresh { reads } => {
            let surfaces: Vec<Surface> = reads.iter().map(|(surface, _)| *surface).collect();
            let answered = cli::read_refresh(program, &surfaces, shutting_down.as_ref());
            for ((surface, generation), (_, outcome)) in reads.iter().zip(answered) {
                let _ = tx.send(Msg::Fetched {
                    surface: *surface,
                    generation: *generation,
                    outcome,
                });
            }
        }
        Job::Answer { id, text, scope } => {
            let outcome = cli::answer(program, &id, &text, scope, shutting_down.as_ref());
            let _ = tx.send(Msg::Answered {
                id,
                text,
                scope,
                outcome,
            });
        }
        Job::FetchConversation {
            bot,
            conversation,
            generation,
        } => {
            let outcome =
                cli::chat_transcript_in(program, &bot, &conversation, shutting_down.as_ref());
            let _ = tx.send(Msg::Fetched {
                surface: Surface::Chat,
                generation,
                outcome,
            });
        }
        Job::Verb {
            verb: Verb::Run,
            bot,
        } => {
            // The run gets its own thread, so the worker takes the next job at once.
            let thread_program = program.clone();
            let thread_tx = tx.clone();
            let thread_bot = bot.clone();
            let thread_flag = Arc::clone(shutting_down);
            let started = std::thread::Builder::new()
                .name("bots-ui-run".to_string())
                .spawn(move || {
                    let outcome = cli::send_verb_unbounded(
                        &thread_program,
                        Verb::Run,
                        &thread_bot,
                        &thread_flag,
                    );
                    let _ = thread_tx.send(Msg::VerbSent {
                        verb: Verb::Run,
                        bot: thread_bot,
                        outcome,
                    });
                });
            // A run whose thread cannot start reports at once, so the menu never waits on it.
            if let Err(error) = started {
                let _ = tx.send(Msg::VerbSent {
                    verb: Verb::Run,
                    bot,
                    outcome: Err(AnswerError {
                        kind: FailKind::Spawn,
                        refusal: None,
                        rerun: None,
                        line: format!("bots-ui: run did not start: {error}"),
                    }),
                });
            }
        }
        Job::Verb { verb, bot } => {
            let outcome = cli::send_verb(program, verb, &bot, shutting_down.as_ref());
            let _ = tx.send(Msg::VerbSent { verb, bot, outcome });
        }
        Job::Conversations { bot } => {
            let outcome = cli::chat_list(program, &bot, shutting_down.as_ref());
            let _ = tx.send(Msg::ConversationsListed { bot, outcome });
        }
        Job::Rename {
            bot,
            conversation,
            title,
        } => {
            let outcome = cli::rename(
                program,
                &bot,
                conversation.as_deref(),
                &title,
                shutting_down.as_ref(),
            );
            let _ = tx.send(Msg::Renamed {
                bot,
                conversation,
                title,
                outcome,
            });
        }
    }
}

/// Ends the queue at quit: reads are dropped and writes, answers and verbs, are started detached.
///
/// A detached write is never waited for, because the write outlives the
/// screen and the quit path must not hold it open. A read that is already
/// running is stopped by the flag the call watches, so nothing here waits on
/// one either.
fn abandon(program: &Program, queue: VecDeque<Job>) {
    for job in queue {
        match job {
            Job::Answer { id, text, scope } => {
                let _ = cli::answer_detached(program, &id, &text, scope);
            }
            Job::Verb { verb, bot } => {
                let _ = cli::send_verb_detached(program, verb, &bot);
            }
            // A rename left queued at quit is dropped: a title is the operator's to retype, and a
            // detached rename could land after a later one.
            Job::Fetch { .. }
            | Job::FetchRefresh { .. }
            | Job::FetchConversation { .. }
            | Job::Conversations { .. }
            | Job::Rename { .. } => {}
        }
    }
}

impl ChatWorker {
    /// Starts the chat worker thread beside the read worker.
    ///
    /// The thread is named and holds a guard that reports a panic on the message channel, as the
    /// read worker does.
    pub fn spawn(program: Program, tx: Sender<Msg>) -> ChatWorker {
        let (jobs, queue) = mpsc::channel::<ChatJob>();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let handle = std::thread::Builder::new()
            .name("bots-ui-chat".to_string())
            .spawn(move || run_chat(program, queue, tx, &flag))
            .ok();
        ChatWorker {
            jobs: Some(jobs),
            stop,
            handle,
        }
    }

    /// Hands one chat send to the chat worker, or asks the send in flight to stop, and ignores
    /// every other effect.
    pub fn submit(&self, effect: &Effect) {
        let job = match effect {
            Effect::ChatStop => {
                self.stop.store(true, Ordering::Relaxed);
                return;
            }
            Effect::ChatSend { bot, text } => ChatJob {
                bot: bot.clone(),
                conversation: None,
                text: text.clone(),
            },
            Effect::ChatSendTo {
                bot,
                conversation,
                text,
            } => ChatJob {
                bot: bot.clone(),
                conversation: Some(conversation.clone()),
                text: text.clone(),
            },
            _ => return,
        };
        if let Some(jobs) = &self.jobs {
            let _ = jobs.send(job);
        }
    }

    /// Drops the job sender and returns at once, without joining the thread.
    ///
    /// A send in flight runs on in its own process group and appends its reply to the
    /// conversation file, so quitting never waits for it.
    pub fn shutdown(self) {
        drop(self.jobs);
        drop(self.handle);
    }
}

/// How long a stopped send's CLI has to end its run and record the stop before the screen kills
/// its group. The run's control timer looks for the stop once a second, and its executor then has
/// five seconds after SIGTERM, so this leaves room for both and the record.
const CHAT_STOP_GRACE: Duration = Duration::from_secs(10);

/// The chat worker thread's whole life: one send at a time until the job channel closes.
///
/// Each send starts with the stop flag down, so a stop asked for an earlier send never ends the
/// next one.
fn run_chat(program: Program, jobs: Receiver<ChatJob>, tx: Sender<Msg>, stop: &AtomicBool) {
    let _guard = ThreadGuard::new(tx.clone(), "chat");
    while let Ok(job) = jobs.recv() {
        stop.store(false, Ordering::Relaxed);
        let outcome = cli::chat_send_watched(
            &program,
            &job.bot,
            job.conversation.as_deref(),
            &job.text,
            stop,
            CHAT_STOP_GRACE,
            &mut |step: &str| {
                let _ = tx.send(Msg::ChatProgress {
                    bot: job.bot.clone(),
                    step: step.to_string(),
                });
            },
        );
        let _ = tx.send(Msg::ChatSent {
            bot: job.bot,
            conversation: job.conversation,
            text: job.text,
            outcome,
        });
    }
}

impl ThreadGuard {
    /// Builds the guard around the channel and the thread's name.
    pub fn new(tx: Sender<Msg>, thread: &'static str) -> ThreadGuard {
        ThreadGuard { tx, thread }
    }
}

impl Drop for ThreadGuard {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let _ = self.tx.send(Msg::ThreadLost {
                thread: self.thread,
            });
        }
    }
}

/// The deepest folder level the walk outside a git repository reads, the start folder being one.
const WALK_DEPTH: usize = 4;

/// How long `git ls-files` or the walk may run before the list is given up as empty.
const LIST_LIMIT: std::time::Duration = std::time::Duration::from_secs(2);

/// The files the at-sign list offers from `dir`, as paths relative to it, sorted, with every path
/// that has a part starting with `.` left out. Every path is kept, since the list narrows on the
/// typed text and caps only the matches it shows. No file is opened.
///
/// Inside a git repository the paths come from one `git ls-files --cached --others
/// --exclude-standard`, run with stdin closed and a two-second limit; a run past the limit or a
/// non-zero exit gives an empty list. Outside one, no `git` runs: the folder is walked four levels
/// deep, leaving out dot entries, under the same two-second limit, and a walk past it gives an
/// empty list too.
pub fn list_files(dir: &std::path::Path) -> Vec<String> {
    let mut paths = if in_git_repo(dir) {
        git_files(std::ffi::OsStr::new("git"), dir).unwrap_or_default()
    } else {
        walk_files(dir, LIST_LIMIT).unwrap_or_default()
    };
    paths.retain(|path| !path.split('/').any(|part| part.starts_with('.')));
    paths.sort();
    paths.dedup();
    paths
}

/// Whether `dir` or a folder above it holds a `.git` entry.
fn in_git_repo(dir: &std::path::Path) -> bool {
    dir.ancestors().any(|folder| folder.join(".git").exists())
}

/// The paths `git ls-files` prints for `dir`, absent on a non-zero exit, a failed start or a run
/// past the limit. The paths are split on NUL, so a space or a non-ASCII name arrives whole.
///
/// The program is an argument so a test can stand a slow one in for `git`.
fn git_files(git: &std::ffi::OsStr, dir: &std::path::Path) -> Option<Vec<String>> {
    use std::io::Read as _;
    let mut child = std::process::Command::new(git)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    // The output is read on a thread of its own, so a long listing never fills the pipe while
    // the wait below watches the clock.
    let mut stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = stdout.read_to_end(&mut bytes);
        bytes
    });
    let started = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < LIST_LIMIT => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let bytes = reader.join().ok()?;
    if !status.success() {
        return None;
    }
    Some(
        bytes
            .split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
            .map(|path| String::from_utf8_lossy(path).into_owned())
            .collect(),
    )
}

/// The files under `dir` to four levels deep, leaving out dot entries, absent once the walk runs
/// past `limit`, as a slow `git ls-files` is. The limit is an argument so a test can set it short.
fn walk_files(dir: &std::path::Path, limit: std::time::Duration) -> Option<Vec<String>> {
    let started = std::time::Instant::now();
    let mut found = Vec::new();
    let mut folders = VecDeque::from([(dir.to_path_buf(), String::new(), 1usize)]);
    while let Some((folder, prefix, depth)) = folders.pop_front() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            if started.elapsed() >= limit {
                return None;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = format!("{prefix}{name}");
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                if depth < WALK_DEPTH {
                    folders.push_back((entry.path(), format!("{path}/"), depth + 1));
                }
            } else {
                found.push(path);
            }
        }
    }
    Some(found)
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{test_dir, test_program};
    use crate::state::{ChatOk, FailKind};
    use std::path::Path;
    use std::time::{Duration, Instant};

    /// The verbs the fixture logged, in the order it logged them.
    fn logged_verbs(log: &Path) -> Vec<String> {
        std::fs::read_to_string(log)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.split_whitespace().next().map(str::to_string))
            .collect()
    }

    /// The next message the worker sends, or a panic when none arrives.
    fn next(rx: &Receiver<Msg>) -> Msg {
        rx.recv_timeout(Duration::from_secs(15))
            .expect("the worker replies")
    }

    /// The next reply that is not a step report, since a send may report its step before it ends.
    fn next_reply(rx: &Receiver<Msg>) -> Msg {
        loop {
            let msg = next(rx);
            if !matches!(msg, Msg::ChatProgress { .. }) {
                return msg;
            }
        }
    }

    #[test]
    fn answer_jumps_queued_reads() {
        let dir = test_dir("answer-jumps-queued-reads");
        let log = dir.join("argv.log");
        let program = test_program(&log, "slow");
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        worker.submit(&Effect::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 1,
        });
        // Long enough for the worker to have started the status read, so the
        // three jobs below are queued behind a read that is already running.
        std::thread::sleep(Duration::from_millis(300));
        worker.submit(&Effect::Fetch {
            surface: Surface::Activity,
            bot: None,
            generation: 1,
        });
        worker.submit(&Effect::Fetch {
            surface: Surface::Inbox,
            bot: None,
            generation: 1,
        });
        worker.submit(&Effect::Answer {
            id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
            text: "approve".to_string(),
            scope: Scope::Once,
        });

        let first = next(&rx);
        assert!(
            matches!(
                &first,
                Msg::Fetched {
                    surface: Surface::Status,
                    generation: 1,
                    ..
                }
            ),
            "{first:?}"
        );
        let second = next(&rx);
        assert!(matches!(&second, Msg::Answered { .. }), "{second:?}");
        let third = next(&rx);
        assert!(
            matches!(
                &third,
                Msg::Fetched {
                    surface: Surface::Activity,
                    ..
                }
            ),
            "{third:?}"
        );
        let fourth = next(&rx);
        assert!(
            matches!(
                &fourth,
                Msg::Fetched {
                    surface: Surface::Inbox,
                    ..
                }
            ),
            "{fourth:?}"
        );

        assert_eq!(
            logged_verbs(&log),
            vec!["status", "answer", "activity", "inbox"]
        );
        worker.shutdown();
    }

    /// A run waits on its own thread, so a read submitted behind it is answered first.
    #[test]
    fn io_12_a_read_behind_a_run_is_answered_first() {
        let dir = test_dir("io_12_a_read_behind_a_run_is_answered_first");
        let log = dir.join("argv.log");
        let mut program = test_program(&log, "run-slow");
        program.answer_timeout = Duration::from_secs(1);
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        worker.submit(&Effect::Verb {
            verb: Verb::Run,
            bot: BotId("digest".to_string()),
        });
        // Long enough for the worker to have started the run on its own thread, so
        // the read below is queued behind a run that is already in flight.
        std::thread::sleep(Duration::from_millis(300));
        worker.submit(&Effect::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 1,
        });

        let first = next(&rx);
        assert!(
            matches!(
                &first,
                Msg::Fetched {
                    surface: Surface::Status,
                    ..
                }
            ),
            "{first:?}"
        );
        let second = next(&rx);
        assert!(
            matches!(
                &second,
                Msg::VerbSent {
                    verb: Verb::Run,
                    outcome: Ok(_),
                    ..
                }
            ),
            "{second:?}"
        );
        worker.shutdown();
    }

    /// A verb is a write, so it is taken ahead of a read that waits in front of it.
    #[test]
    fn io_12_first_write_takes_a_verb_ahead_of_a_read() {
        let mut queue: VecDeque<Job> = VecDeque::new();
        queue.push_back(Job::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 1,
        });
        queue.push_back(Job::Verb {
            verb: Verb::Pause,
            bot: BotId("digest".to_string()),
        });

        assert_eq!(first_write(&queue), 1);
    }

    /// A verb still queued at quit is started detached, so it outlives the worker that took it.
    #[test]
    fn io_12_a_pause_queued_at_shutdown_still_runs() {
        let dir = test_dir("io_12_a_pause_queued_at_shutdown_still_runs");
        let log = dir.join("argv.log");
        let program = test_program(&log, "slow");
        let (tx, _rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        worker.submit(&Effect::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 1,
        });
        // Long enough for the status read to be running, so the pause below is
        // still waiting when the worker is told to quit.
        std::thread::sleep(Duration::from_millis(300));
        worker.submit(&Effect::Verb {
            verb: Verb::Pause,
            bot: BotId("digest".to_string()),
        });
        worker.shutdown();

        // The detached write outlives the worker, so its line lands after the shutdown returned.
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let ran = logged_verbs(&log).iter().any(|verb| verb == "pause");
            if ran {
                break;
            }
            assert!(Instant::now() < deadline, "the pause never ran");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// The named read passes `--conversation`, so a swap to the bot's own read fails here.
    #[test]
    fn io_33_the_worker_reads_the_named_conversation() {
        let dir = test_dir("io_33_the_worker_reads_the_named_conversation");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        worker.submit(&Effect::FetchConversation {
            bot: BotId("digest".to_string()),
            conversation: "standup".to_string(),
            generation: 1,
        });
        let _ = next(&rx);

        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let named = calls.lines().find(|line| {
            let verb = line.find("chat");
            let flag = line.find("--conversation standup");
            matches!((verb, flag), (Some(verb), Some(flag)) if verb < flag)
        });
        assert!(named.is_some(), "{calls}");
        worker.shutdown();
    }

    #[test]
    fn child_past_timeout_is_killed() {
        let dir = test_dir("child-past-timeout-is-killed");
        let log = dir.join("argv.log");
        let mut program = test_program(&log, "slow");
        program.read_timeout = Duration::from_secs(1);
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        let started = Instant::now();
        worker.submit(&Effect::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 1,
        });
        let reply = next(&rx);
        let elapsed = started.elapsed();

        match reply {
            Msg::Fetched {
                surface,
                generation,
                outcome,
            } => {
                assert_eq!(surface, Surface::Status);
                assert_eq!(generation, 1);
                let error = outcome.expect_err("the slow read is killed at its deadline");
                assert_eq!(error.kind, FailKind::Timeout);
            }
            other => panic!("expected a fetch reply, got {other:?}"),
        }
        assert!(elapsed < Duration::from_millis(1900), "{elapsed:?}");
        worker.shutdown();
    }

    #[test]
    fn loop_thread_spawns_nothing() {
        let dir = test_dir("loop-thread-spawns-nothing");
        let log = dir.join("argv.log");
        let program = test_program(&log, "slow");
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        let started = Instant::now();
        worker.submit(&Effect::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 1,
        });
        let elapsed = started.elapsed();
        assert!(elapsed < Duration::from_millis(100), "{elapsed:?}");

        let reply = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("the worker replies");
        match reply {
            Msg::Fetched {
                surface, outcome, ..
            } => {
                assert_eq!(surface, Surface::Status);
                assert!(outcome.is_ok(), "{outcome:?}");
            }
            other => panic!("expected a fetch reply, got {other:?}"),
        }
        worker.shutdown();
    }

    #[test]
    fn shutdown_drops_queued_reads() {
        let dir = test_dir("shutdown-drops-queued-reads");
        let log = dir.join("argv.log");
        let program = test_program(&log, "slow");
        let (tx, _rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        worker.submit(&Effect::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 1,
        });
        worker.submit(&Effect::Fetch {
            surface: Surface::Activity,
            bot: None,
            generation: 1,
        });
        // Long enough for the status read to be running and the activity read
        // to be waiting behind it.
        std::thread::sleep(Duration::from_millis(300));

        let started = Instant::now();
        worker.shutdown();
        let elapsed = started.elapsed();

        assert!(elapsed < Duration::from_millis(1500), "{elapsed:?}");
        assert_eq!(logged_verbs(&log), vec!["status"]);
    }

    #[test]
    fn chat_job_replies_with_its_outcome() {
        let dir = test_dir("chat-job-replies-with-its-outcome");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = ChatWorker::spawn(program, tx);

        worker.submit(&Effect::ChatSend {
            bot: BotId("hello".to_string()),
            text: "hi".to_string(),
        });

        assert_eq!(
            next_reply(&rx),
            Msg::ChatSent {
                bot: BotId("hello".to_string()),
                conversation: None,
                text: "hi".to_string(),
                outcome: Ok(ChatOk {
                    code: 0,
                    warning: None,
                }),
            }
        );
        worker.shutdown();
    }

    #[test]
    fn chat_job_reply_names_the_conversation_it_was_sent_in() {
        // The failed-line restore compares this field with the open conversation,
        // so a reply that drops it hands the line back to the wrong draft.
        let dir = test_dir("chat-job-reply-names-the-conversation");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = ChatWorker::spawn(program, tx);

        worker.submit(&Effect::ChatSendTo {
            bot: BotId("hello".to_string()),
            conversation: "side".to_string(),
            text: "hi".to_string(),
        });

        match next_reply(&rx) {
            Msg::ChatSent { conversation, .. } => assert_eq!(
                conversation.as_deref(),
                Some("side"),
                "the send result lost the conversation it was written in"
            ),
            other => panic!("expected a chat result, got {other:?}"),
        }
        worker.shutdown();
    }

    /// A send reports its step while it runs, and a stop handed to the worker ends that send,
    /// which replies with the exit of a run the operator stopped.
    #[test]
    fn chat_stop_ends_the_send_after_its_step_arrives() {
        let dir = test_dir("chat-stop-ends-the-send-after-its-step-arrives");
        let program = test_program(&dir.join("argv.log"), "chat-stoppable");
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = ChatWorker::spawn(program, tx);

        worker.submit(&Effect::ChatSend {
            bot: BotId("hello".to_string()),
            text: "hi".to_string(),
        });
        assert_eq!(
            next(&rx),
            Msg::ChatProgress {
                bot: BotId("hello".to_string()),
                step: "working".to_string(),
            }
        );
        worker.submit(&Effect::ChatStop);

        match next(&rx) {
            Msg::ChatSent { outcome, .. } => {
                assert_eq!(outcome.expect("a stopped send still appended").code, 1)
            }
            other => panic!("expected a chat result, got {other:?}"),
        }
        worker.shutdown();
    }

    #[test]
    fn chat_shutdown_returns_while_a_send_runs() {
        let dir = test_dir("chat-shutdown-returns-while-a-send-runs");
        let log = dir.join("argv.log");
        let program = test_program(&log, "chat-slow");
        let (tx, _rx) = mpsc::channel::<Msg>();
        let worker = ChatWorker::spawn(program, tx);

        worker.submit(&Effect::ChatSend {
            bot: BotId("hello".to_string()),
            text: "hi".to_string(),
        });
        // Long enough for the chat worker to have started the send.
        std::thread::sleep(Duration::from_millis(300));

        let started = Instant::now();
        worker.shutdown();
        let elapsed = started.elapsed();
        assert!(elapsed < Duration::from_millis(200), "{elapsed:?}");

        // The send outlives the worker, so its own line lands after the shutdown returned.
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let done = std::fs::read_to_string(&log)
                .unwrap_or_default()
                .lines()
                .any(|line| line == "fixture-chat-done");
            if done {
                break;
            }
            assert!(Instant::now() < deadline, "the send never finished");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// A status read reads the checkout's branch on the worker after it, and sends it once it
    /// differs from the last one sent, so the loop thread never starts git and an unchanged branch
    /// costs no message.
    #[test]
    fn a_status_read_sends_the_branch_once_it_changes() {
        let dir = test_dir("a-status-read-sends-the-branch");
        let log = dir.join("argv.log");
        let repo = dir.join("checkout");
        std::fs::create_dir_all(&repo).expect("the checkout folder is made");
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args([
                    "-c",
                    "user.name=bots",
                    "-c",
                    "user.email=bots@example.invalid",
                ])
                .args(args)
                .current_dir(&repo)
                .output()
                .is_ok_and(|output| output.status.success())
        };
        // A machine with no git reads no branch, which the state's own case holds.
        if !git(&["init", "-q", "-b", "trunk"]) {
            return;
        }
        assert!(git(&["commit", "-q", "--allow-empty", "-m", "one"]));
        let mut program = test_program(&log, "ok");
        program.repo = repo.clone();
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        worker.submit(&Effect::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 1,
        });
        assert!(matches!(next(&rx), Msg::Fetched { .. }));
        assert_eq!(
            next(&rx),
            Msg::Branch {
                name: Some("trunk".to_string())
            }
        );

        // The same branch on the next read sends nothing, so the next message is the read alone.
        worker.submit(&Effect::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 2,
        });
        worker.submit(&Effect::Fetch {
            surface: Surface::Inbox,
            bot: None,
            generation: 3,
        });
        assert!(matches!(next(&rx), Msg::Fetched { generation: 2, .. }));
        assert!(matches!(next(&rx), Msg::Fetched { generation: 3, .. }));
        worker.shutdown();
    }

    #[test]
    fn chat_read_goes_to_the_transcript_call() {
        let dir = test_dir("chat-read-goes-to-the-transcript-call");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        worker.submit(&Effect::Fetch {
            surface: Surface::Chat,
            bot: Some(BotId("hello".to_string())),
            generation: 1,
        });

        match next(&rx) {
            Msg::Fetched {
                surface,
                generation,
                outcome,
            } => {
                assert_eq!(surface, Surface::Chat);
                assert_eq!(generation, 1);
                assert!(outcome.is_ok(), "{outcome:?}");
            }
            other => panic!("expected a fetch reply, got {other:?}"),
        }

        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let first = calls.lines().next().expect("the fixture logged one call");
        assert!(first.starts_with("chat --transcript --json"), "{first}");
        assert!(first.ends_with("-- hello"), "{first}");
        worker.shutdown();
    }

    #[test]
    fn chat_read_without_a_bot_is_refused() {
        let dir = test_dir("chat-read-without-a-bot-is-refused");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let (tx, rx) = mpsc::channel::<Msg>();
        let worker = Worker::spawn(program, tx);

        worker.submit(&Effect::Fetch {
            surface: Surface::Chat,
            bot: None,
            generation: 1,
        });

        match next(&rx) {
            Msg::Fetched {
                surface,
                generation,
                outcome,
            } => {
                assert_eq!(surface, Surface::Chat);
                assert_eq!(generation, 1);
                let error = outcome.expect_err("a chat read needs a bot");
                assert_eq!(error.kind, FailKind::Spawn);
            }
            other => panic!("expected a fetch reply, got {other:?}"),
        }

        let calls = std::fs::read_to_string(&log).unwrap_or_default();
        assert!(calls.is_empty(), "{calls}");
        worker.shutdown();
    }

    /// A walk outside a repository that runs past its limit is given up as an empty list, as a
    /// slow `git ls-files` is, so a huge start folder never keeps the list waiting. The stand-in
    /// folder is walked with a limit already spent, and with time to spare it lists every file.
    #[test]
    fn tx_28_a_walk_past_the_limit_gives_no_files() {
        let dir = test_dir("files-slow-walk");
        for at in 0..50 {
            std::fs::write(dir.join(format!("f{at:02}.rs")), "").expect("a file is written");
        }
        assert_eq!(walk_files(&dir, Duration::ZERO), None);
        let listed = walk_files(&dir, LIST_LIMIT).expect("the walk ends inside the limit");
        assert_eq!(listed.len(), 50);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A `git ls-files` that runs past the two-second limit is given up, so the list is empty
    /// and the wait ends long before the slow program would.
    #[test]
    fn tx_28_a_git_past_the_limit_gives_no_files() {
        let dir = test_dir("files-slow-git");
        let git = dir.join("git");
        std::fs::write(&git, "#!/bin/sh\nexec sleep 5\n").expect("the fake git is written");
        let status = std::process::Command::new("chmod")
            .arg("755")
            .arg(&git)
            .status()
            .expect("chmod runs");
        assert!(status.success());
        let started = Instant::now();
        assert_eq!(git_files(git.as_os_str(), &dir), None);
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "the listing waited {:?}",
            started.elapsed()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
