// ───────────────────────────────────────────────────────────────────
// MODULE: Child Processes
// ───────────────────────────────────────────────────────────────────

//! Starts, waits for and kills a child process.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::io::Read as _;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::state::{FailKind, ReadError};

use super::argv::Program;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The number of chat sends this process has started, so two sends never share a stderr file.
pub(super) static CHAT_SEND_COUNT: AtomicU64 = AtomicU64::new(0);

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// How one child stopped.
pub(super) enum Stop {
    /// The child exited with this code, -1 when a signal ended it.
    Exited(i32),
    /// The deadline passed first.
    Timeout,
    /// The quit flag was set first.
    Cancel,
}

/// One read child's output and how it stopped.
pub(super) struct ReadOutput {
    /// Everything the child wrote to stdout.
    pub(super) stdout: String,
    /// Everything the child wrote to stderr.
    pub(super) stderr: String,
    /// How the child stopped.
    pub(super) stop: Stop,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Builds the one command every call starts from.
///
/// The environment is inherited unchanged, so the child reads the same
/// variables the screen does, and stdin is null so no call can wait on a
/// terminal the screen already owns.
pub(super) fn command(program: &Program, argv: &[String]) -> Command {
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
pub(super) fn poll_step(round: u32) -> Duration {
    match round {
        0 => Duration::from_millis(10),
        1 => Duration::from_millis(25),
        _ => Duration::from_millis(50),
    }
}

/// Waits for one child, polling so a deadline and a quit flag are both seen.
pub(super) fn wait_for(child: &mut Child, timeout: Duration, cancel: &AtomicBool) -> Stop {
    wait_with(child, timeout, cancel, std::thread::sleep)
}

/// The same wait, with the sleep passed in so a test can see each step.
pub(super) fn wait_with(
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
pub(super) fn kill_tree(child: &mut Child) {
    let group = child.id() as i32;
    // SAFETY: the child leads the process group it was spawned into, so the
    // negated id names that group and nothing else.
    unsafe {
        libc::kill(-group, libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Asks one child to end on its own, with SIGTERM to that child alone.
///
/// The child is the bots CLI, which ends the run it started and records the stop before it
/// leaves, so its executor gets no signal from here and is never cut off mid-record.
pub(super) fn terminate(child: &Child) {
    // SAFETY: the id is the live child this process spawned and has not reaped yet.
    unsafe {
        libc::kill(child.id() as i32, libc::SIGTERM);
    }
}

/// Spawns one read, waits for it under the read deadline and drains both pipes.
///
/// Every read shares this path, so a deadline, a quit and a killed process
/// group behave the same for a refresh as for one surface. The spawn line
/// names the whole call.
pub(super) fn read_output(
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
