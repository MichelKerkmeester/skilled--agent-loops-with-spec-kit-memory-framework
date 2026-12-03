// ───────────────────────────────────────────────────────────────────
// MODULE: Pseudo-Terminal Smoke Test
// ───────────────────────────────────────────────────────────────────

//! Runs the built `bots-ui` binary in a pseudo-terminal against the crate's fake bots CLI.
//! It presses the keys that approve one inbox item and proves the answer was written, and it
//! proves the terminal title names the screen before the first read, names the waiting count and
//! is put back on exit.

use std::ffi::{CStr, CString};
use std::fs::File;
use std::io::{Read as _, Write as _};
use std::os::fd::{FromRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The columns the pseudo-terminal is set to, so the screen draws a full frame.
const COLS: usize = 80;

/// The rows the pseudo-terminal is set to, so the screen draws a full frame.
const ROWS: usize = 24;

/// How often a wait looks at the screen or at the child.
const POLL: Duration = Duration::from_millis(50);

/// The fake bots CLI the shim hands every call to.
const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bots");

/// The fixture's inbox payload, so the title's count comes from the file the screen reads.
const INBOX: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/payloads/inbox.json"
);

/// The fixture's first open item, so the first Enter selects it.
const ITEM: &str = "20261125T211204Z-7c1e9a40";

/// A spawned screen that is killed and reaped when the test leaves, however it leaves.
struct Running {
    /// The child the test drives.
    child: Child,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// A screen running on a pseudo-terminal, with the handles a test drives it with.
struct Screen {
    /// The child the test drives.
    running: Running,
    /// The key writer, which is the pseudo-terminal master.
    keys: File,
    /// Everything the terminal wrote.
    output: Arc<Mutex<Vec<u8>>>,
    /// The thread that collects the writes.
    reader: std::thread::JoinHandle<()>,
}

/// Opens a pseudo-terminal and returns its master and slave descriptors.
///
/// The slave is opened by path rather than through `openpty`, because `openpty` needs libutil on
/// Linux and this crate links nothing extra.
fn open_pty() -> (RawFd, RawFd) {
    // SAFETY: `posix_openpt` takes flags only and returns a descriptor this function owns.
    let master = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY) };
    assert!(
        master >= 0,
        "posix_openpt failed: {}",
        std::io::Error::last_os_error()
    );

    // SAFETY: `master` is the descriptor `posix_openpt` just returned.
    let granted = unsafe { libc::grantpt(master) };
    assert_eq!(
        granted,
        0,
        "grantpt failed: {}",
        std::io::Error::last_os_error()
    );

    // SAFETY: `master` is the descriptor `posix_openpt` just returned.
    let unlocked = unsafe { libc::unlockpt(master) };
    assert_eq!(
        unlocked,
        0,
        "unlockpt failed: {}",
        std::io::Error::last_os_error()
    );

    // SAFETY: `master` is an unlocked pseudo-terminal master, so `ptsname` returns a pointer to
    // a NUL-terminated path that stays valid until the next call on the same master.
    let name = unsafe { libc::ptsname(master) };
    assert!(
        !name.is_null(),
        "ptsname failed: {}",
        std::io::Error::last_os_error()
    );

    // SAFETY: `name` is a NUL-terminated string owned by the C library and only read here.
    let path = unsafe { CStr::from_ptr(name) }
        .to_string_lossy()
        .into_owned();
    let slave_path = CString::new(path).expect("the slave path holds no NUL");

    // SAFETY: `slave_path` is a NUL-terminated path and the flags ask for a read-write
    // descriptor that does not become this process's controlling terminal.
    let slave = unsafe { libc::open(slave_path.as_ptr(), libc::O_RDWR | libc::O_NOCTTY) };
    assert!(
        slave >= 0,
        "opening the pseudo-terminal slave failed: {}",
        std::io::Error::last_os_error()
    );

    (master, slave)
}

/// Sets the pseudo-terminal to the size the screen reads, so it draws a full frame.
///
/// Without this the screen reads a zero size and draws nothing at all.
fn set_size(slave: RawFd) {
    let size = libc::winsize {
        ws_row: ROWS as libc::c_ushort,
        ws_col: COLS as libc::c_ushort,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: `slave` is an open descriptor and `size` is a live `winsize` that `TIOCSWINSZ`
    // only reads.
    let result = unsafe { libc::ioctl(slave, libc::TIOCSWINSZ as _, &size) };
    assert_eq!(
        result,
        0,
        "TIOCSWINSZ failed: {}",
        std::io::Error::last_os_error()
    );
}

/// Duplicates the slave descriptor into a standard stream the child owns.
fn slave_stdio(slave: RawFd) -> Stdio {
    // SAFETY: `slave` is an open descriptor for the length of the call and `dup` returns a
    // fresh descriptor that nothing else owns.
    let copy = unsafe { libc::dup(slave) };
    assert!(copy >= 0, "dup of the pseudo-terminal slave failed");
    // SAFETY: `copy` is a fresh descriptor from `dup`, so the `OwnedFd` is its only owner.
    Stdio::from(unsafe { OwnedFd::from_raw_fd(copy) })
}

/// Writes the shim that hands every call to the fake bots CLI.
///
/// The two paths are baked into the text, so the screen's one fixed program path reaches the
/// fixture without an environment variable the screen would have to read.
fn write_shim(path: &Path, log: &Path) {
    let fixture = serde_json::to_string(FIXTURE).expect("the fixture path quotes");
    let log = serde_json::to_string(log.to_string_lossy().as_ref()).expect("the log path quotes");
    let text = format!(
        "const {{ spawnSync }} = require('node:child_process');\n\
         const result = spawnSync('bash', [{fixture}, '--fixture-log', {log}, \
         '--fixture-scenario', 'ok', ...process.argv.slice(2)], {{ stdio: 'inherit' }});\n\
         process.exit(result.status === null ? 1 : result.status);\n"
    );
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("the shim folder is created");
    }
    std::fs::write(path, text).expect("the shim is written");
}

/// Starts the thread that collects everything the terminal writes.
///
/// The master returns an error once the child is gone, so a failed read ends the thread rather
/// than the test.
fn start_reader(master: RawFd, output: Arc<Mutex<Vec<u8>>>) -> std::thread::JoinHandle<()> {
    // SAFETY: `master` is an open descriptor and `dup` returns a fresh one the thread owns.
    let copy = unsafe { libc::dup(master) };
    assert!(copy >= 0, "dup of the pseudo-terminal master failed");
    // SAFETY: `copy` is a fresh descriptor from `dup` and the thread is its only owner.
    let mut reader = unsafe { File::from_raw_fd(copy) };
    std::thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(read) => {
                    let mut bytes = output
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    bytes.extend_from_slice(&chunk[..read]);
                }
                Err(_) => break,
            }
        }
    })
}

/// Writes one key press to the terminal and flushes it, so the screen sees it at once.
fn press(keys: &mut File, bytes: &[u8]) {
    keys.write_all(bytes).expect("the key press is written");
    keys.flush().expect("the key press is flushed");
}

/// Reads one CSI parameter, defaulting to 1 the way a terminal does.
fn number(param: Option<&str>) -> usize {
    param
        .and_then(|text| text.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(1)
}

/// Reads the drawn screen out of the bytes the terminal wrote.
///
/// The model is deliberately small. The crossterm backend moves the cursor with a `CSI`
/// cursor-position sequence whose two parameters are the row and the column, clears with a
/// `CSI 2 J` and styles with a `CSI ... m`, so those three are all a frame needs.
fn screen(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let mut grid = vec![vec![' '; COLS]; ROWS];
    let mut row = 0usize;
    let mut col = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' => match chars.next() {
                Some('[') => {
                    let mut params = String::new();
                    let mut last = None;
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            last = Some(next);
                            break;
                        }
                        params.push(next);
                    }
                    match last {
                        Some('H') | Some('f') => {
                            let mut parts = params.split(';');
                            row = number(parts.next()).saturating_sub(1);
                            col = number(parts.next()).saturating_sub(1);
                        }
                        Some('J') if params == "2" => {
                            grid = vec![vec![' '; COLS]; ROWS];
                        }
                        _ => {}
                    }
                }
                Some(']') => {
                    while let Some(next) = chars.next() {
                        if next == '\x07' {
                            break;
                        }
                        if next == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {}
                None => {}
            },
            '\r' => col = 0,
            '\n' => row = row.saturating_add(1),
            ch if (ch as u32) < 0x20 => {}
            ch => {
                if row < ROWS && col < COLS {
                    grid[row][col] = ch;
                }
                col = col.saturating_add(1);
            }
        }
    }
    grid.into_iter()
        .map(|line| line.into_iter().collect())
        .collect()
}

/// Waits until some row of the drawn screen holds `text`, and returns the screen it found.
///
/// The panic prints every row of the last screen, so a timeout names what was on the screen
/// rather than only what was missing.
fn wait_screen(output: &Arc<Mutex<Vec<u8>>>, text: &str, limit: Duration) -> Vec<String> {
    let started = Instant::now();
    loop {
        let rows = {
            let bytes = output
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            screen(&bytes)
        };
        if rows.iter().any(|row| row.contains(text)) {
            return rows;
        }
        assert!(
            started.elapsed() < limit,
            "the screen never drew {text:?} within {limit:?}. Last screen:\n{}",
            rows.join("\n")
        );
        std::thread::sleep(POLL);
    }
}

/// Waits until some row of the drawn screen holds the composer prompt with `first` and the row
/// under it holds `second`, and returns the screen it found.
///
/// The pair is what a draft holding two lines draws, so a line feed that reached the screen as a
/// send leaves neither row and the panic prints every row of the last screen.
fn wait_draft_rows(
    output: &Arc<Mutex<Vec<u8>>>,
    first: &str,
    second: &str,
    limit: Duration,
) -> Vec<String> {
    let prompt = format!("❯ {first}");
    let started = Instant::now();
    loop {
        let rows = {
            let bytes = output
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            screen(&bytes)
        };
        let drawn = rows
            .windows(2)
            .any(|pair| pair[0].trim() == prompt.as_str() && pair[1].trim() == second);
        if drawn {
            return rows;
        }
        assert!(
            started.elapsed() < limit,
            "the composer never drew {first:?} over {second:?} within {limit:?}. Last screen:\n{}",
            rows.join("\n")
        );
        std::thread::sleep(POLL);
    }
}

/// The offset of the first `needle` in `bytes`, absent when it never appears.
fn find(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    bytes
        .windows(needle.len())
        .position(|window| window == needle)
}

/// How many times `needle` appears in `bytes`.
fn count(bytes: &[u8], needle: &[u8]) -> usize {
    bytes
        .windows(needle.len())
        .filter(|window| *window == needle)
        .count()
}

/// The number of bytes the terminal has written so far, so a later read holds only newer bytes.
fn written(output: &Arc<Mutex<Vec<u8>>>) -> usize {
    output
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .len()
}

/// A copy of the bytes the terminal wrote after `offset`.
fn after(output: &Arc<Mutex<Vec<u8>>>, offset: usize) -> Vec<u8> {
    let bytes = output
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    bytes.get(offset..).unwrap_or_default().to_vec()
}

/// Waits until the bytes written after `offset` hold `needle`, and returns those bytes.
///
/// A timeout prints everything written after `offset`, so the panic names what the terminal drew
/// rather than only the sequence that never came.
fn wait_bytes(
    output: &Arc<Mutex<Vec<u8>>>,
    offset: usize,
    needle: &[u8],
    limit: Duration,
) -> Vec<u8> {
    let started = Instant::now();
    loop {
        let tail = after(output, offset);
        if find(&tail, needle).is_some() {
            return tail;
        }
        let wanted = String::from_utf8_lossy(needle);
        assert!(
            started.elapsed() < limit,
            "the terminal never wrote {wanted:?} within {limit:?}. Wrote:\n{}",
            String::from_utf8_lossy(&tail)
        );
        std::thread::sleep(POLL);
    }
}

/// Waits until the frame drawn from the bytes after `offset` holds `text`, and returns those bytes.
///
/// Only the bytes after `offset` are drawn into a frame, so a text the frame before already held
/// never counts as this frame's text.
fn wait_frame_after(
    output: &Arc<Mutex<Vec<u8>>>,
    offset: usize,
    text: &str,
    limit: Duration,
) -> Vec<u8> {
    let started = Instant::now();
    loop {
        let tail = after(output, offset);
        let rows = screen(&tail);
        if rows.iter().any(|row| row.contains(text)) {
            return tail;
        }
        assert!(
            started.elapsed() < limit,
            "the screen never drew {text:?} within {limit:?}. Wrote:\n{}",
            String::from_utf8_lossy(&tail)
        );
        std::thread::sleep(POLL);
    }
}

/// Answers every cursor position request the screen sends, until the test asks it to stop.
///
/// A real terminal answers that request itself, and a pseudo-terminal leaves it to the test. The
/// screen asks for the cursor before it clears the terminal, so an unanswered request turns its
/// clear into an error and the next frame paints only the cells that changed.
fn answer_cursor_requests(
    output: &Arc<Mutex<Vec<u8>>>,
    keys: &File,
    stop: &Arc<AtomicBool>,
    limit: Duration,
) -> std::thread::JoinHandle<()> {
    let mut writer = keys.try_clone().expect("the key writer clones");
    let output = Arc::clone(output);
    let stop = Arc::clone(stop);
    std::thread::spawn(move || {
        let started = Instant::now();
        let mut answered = 0usize;
        while !stop.load(Ordering::SeqCst) && started.elapsed() < limit {
            let requests = count(&after(&output, 0), b"\x1b[6n");
            while answered < requests {
                if writer.write_all(b"\x1b[1;1R").is_err() || writer.flush().is_err() {
                    return;
                }
                answered += 1;
            }
            std::thread::sleep(POLL);
        }
    })
}

/// The open items the fixture's inbox payload lists, which is the count the title names.
fn fixture_open_items() -> usize {
    let text = std::fs::read_to_string(INBOX).expect("the fixture inbox payload is readable");
    let payload: serde_json::Value =
        serde_json::from_str(&text).expect("the fixture inbox payload parses");
    payload["items"]
        .as_array()
        .expect("the fixture inbox payload lists items")
        .iter()
        .filter(|item| item["state"] == "open")
        .count()
}

/// Starts the screen on a pseudo-terminal over the fixture CLI and returns what drives it.
///
/// The temp folder, the shim, the pseudo-terminal and the reader thread are all set up here, so a
/// test only presses keys and reads the bytes.
fn start_screen(dir: &Path) -> Screen {
    let tree = dir.join("tree");
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("the repo folder is created");
    let log = dir.join("argv.log");
    write_shim(&tree.join(".skilled/bin/bots.cjs"), &log);

    let (master, slave) = open_pty();
    set_size(slave);

    let mut command = Command::new(env!("CARGO_BIN_EXE_bots-ui"));
    command.arg("--repo").arg(&repo);
    command.arg("--skilled-tree").arg(&tree);
    command.stdin(slave_stdio(slave));
    command.stdout(slave_stdio(slave));
    command.stderr(slave_stdio(slave));
    // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
    // two async-signal-safe calls that give the child the slave as its controlling terminal.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("the screen starts");
    let running = Running { child };
    // SAFETY: `slave` is the parent's own copy and the child holds its own duplicates, so
    // closing it here only lets the master read end when the child exits.
    unsafe {
        libc::close(slave);
    }

    let output = Arc::new(Mutex::new(Vec::new()));
    let reader = start_reader(master, Arc::clone(&output));
    // SAFETY: `master` is the descriptor `open_pty` returned and the writer is its only owner.
    let keys = unsafe { File::from_raw_fd(master) };
    Screen {
        running,
        keys,
        output,
        reader,
    }
}

/// Starts an interactive shell on a pseudo-terminal over the same fixture the screen reads.
///
/// The shell holds job control over the terminal, so a screen it starts as a job is a child the
/// shell can stop and continue, which is the only way a `Ctrl+Z` press reaches a shell. The temp
/// folder, the shim, the pseudo-terminal and the reader thread are set up here, so a test only
/// types a command line and reads the bytes.
fn start_shell(dir: &Path) -> Screen {
    let tree = dir.join("tree");
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("the repo folder is created");
    let log = dir.join("argv.log");
    write_shim(&tree.join(".skilled/bin/bots.cjs"), &log);

    let (master, slave) = open_pty();
    set_size(slave);

    let mut command = Command::new("bash");
    command.arg("--norc");
    command.arg("--noprofile");
    command.arg("-i");
    // The environment is cleared and then filled with the few values the shell needs, so a job it
    // starts finds the tools on disk, writes its history under the temp folder and draws on the
    // pseudo-terminal rather than on whatever the machine's own settings name.
    command.env_clear();
    command.env("PATH", std::env::var("PATH").unwrap_or_default());
    command.env("HOME", dir);
    command.env("TERM", "xterm-256color");
    command.env("PS1", "$ ");
    command.stdin(slave_stdio(slave));
    command.stdout(slave_stdio(slave));
    command.stderr(slave_stdio(slave));
    // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
    // two async-signal-safe calls that give the child the slave as its controlling terminal.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("the shell starts");
    let running = Running { child };
    // SAFETY: `slave` is the parent's own copy and the child holds its own duplicates, so
    // closing it here only lets the master read end when the child exits.
    unsafe {
        libc::close(slave);
    }

    let output = Arc::new(Mutex::new(Vec::new()));
    let reader = start_reader(master, Arc::clone(&output));
    // SAFETY: `master` is the descriptor `open_pty` returned and the writer is its only owner.
    let keys = unsafe { File::from_raw_fd(master) };
    Screen {
        running,
        keys,
        output,
        reader,
    }
}

/// Types `line` at a fresh shell's prompt and presses Ctrl+Z, then proves the job it starts stops,
/// leaves the alternate screen and is named stopped by the shell.
///
/// A `fg` after that must draw the frame whole again, and the presses that follow must leave the
/// screen with the shell's prompt written once more. `answer` says whether a thread answers the
/// screen's cursor position requests, so a test can leave them unanswered the way a terminal that
/// never reports its cursor would.
fn suspend_the_job_and_continue_it(dir: &Path, line: &str, answer: bool) {
    let mut session = start_shell(dir);
    let stop = Arc::new(AtomicBool::new(false));
    let answering = answer.then(|| {
        answer_cursor_requests(
            &session.output,
            &session.keys,
            &stop,
            Duration::from_secs(120),
        )
    });

    // The prompt is the shell's own first write, so waiting for it proves the shell reads a
    // command line before the typed line reaches it.
    wait_bytes(&session.output, 0, b"$ ", Duration::from_secs(15));
    press(&mut session.keys, line.as_bytes());

    // The banner's count comes from the inbox read, so waiting for it proves the first frame
    // landed.
    wait_screen(&session.output, "pending approval", Duration::from_secs(15));

    let pressed = written(&session.output);
    press(&mut session.keys, &[0x1a]);
    let left = wait_bytes(
        &session.output,
        pressed,
        b"\x1b[?1049l",
        Duration::from_secs(5),
    );
    assert!(
        find(&left, b"\x1b[?1049l").is_some(),
        "the stopped screen never left the alternate screen"
    );
    // The shell names the job it stopped, so the word proves the press reached the job control a
    // shell holds and not only the screen's own process.
    wait_bytes(&session.output, pressed, b"Stopped", Duration::from_secs(5));

    let continued = written(&session.output);
    press(&mut session.keys, b"fg\n");
    let redrawn = wait_frame_after(
        &session.output,
        continued,
        "pending approval",
        Duration::from_secs(10),
    );
    assert!(
        find(&redrawn, b"\x1b[?1049h").is_some(),
        "the continued screen never took the alternate screen again. Wrote:\n{}",
        String::from_utf8_lossy(&redrawn)
    );

    // The title stack was popped on the way out, so the count is written again on the way back.
    let titled = wait_bytes(
        &session.output,
        continued,
        b"\x1b]2;",
        Duration::from_secs(5),
    );
    assert!(
        find(&titled, b"\x1b]2;").is_some(),
        "the continued screen never wrote its title again, so the count was lost. Wrote:\n{}",
        String::from_utf8_lossy(&titled)
    );

    // The first press draws the exit hint, and the second one leaves.
    let exiting = written(&session.output);
    press(&mut session.keys, b"\x04");
    std::thread::sleep(Duration::from_millis(200));
    press(&mut session.keys, b"\x04");
    // The shell draws its prompt once the job ends, so a prompt after the presses proves the
    // terminal came back to the shell rather than leaving it with a screen that is gone.
    wait_bytes(&session.output, exiting, b"$ ", Duration::from_secs(10));
    press(&mut session.keys, b"exit\n");

    let started = Instant::now();
    while !session.reader.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the shell did not exit after the exit line"
        );
        std::thread::sleep(POLL);
    }
    let _ = session.reader.join();
    stop.store(true, Ordering::SeqCst);
    if let Some(answering) = answering {
        let _ = answering.join();
    }
}

/// Proves the built binary answers one inbox item when it runs on a real terminal.
#[test]
fn answers_one_item_in_a_pseudo_terminal() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");
    let tree = dir.join("tree");
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("the repo folder is created");
    let log = dir.join("argv.log");
    write_shim(&tree.join(".skilled/bin/bots.cjs"), &log);

    let (master, slave) = open_pty();
    set_size(slave);

    let mut command = Command::new(env!("CARGO_BIN_EXE_bots-ui"));
    command.arg("--repo").arg(&repo);
    command.arg("--skilled-tree").arg(&tree);
    command.stdin(slave_stdio(slave));
    command.stdout(slave_stdio(slave));
    command.stderr(slave_stdio(slave));
    // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
    // two async-signal-safe calls that give the child the slave as its controlling terminal.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("the screen starts");
    let mut running = Running { child };
    // SAFETY: `slave` is the parent's own copy and the child holds its own duplicates, so
    // closing it here only lets the master read end when the child exits.
    unsafe {
        libc::close(slave);
    }

    let output = Arc::new(Mutex::new(Vec::new()));
    let reader = start_reader(master, Arc::clone(&output));
    // SAFETY: `master` is the descriptor `open_pty` returned and the writer is its only owner.
    let mut keys = unsafe { File::from_raw_fd(master) };

    wait_screen(&output, "hello", Duration::from_secs(15));
    press(&mut keys, b"]");
    wait_screen(&output, "Ship the release?", Duration::from_secs(10));
    press(&mut keys, b"\r");
    wait_screen(&output, "Approval", Duration::from_secs(10));
    press(&mut keys, b"y");
    wait_screen(&output, "approved", Duration::from_secs(15));

    let written = std::fs::read_to_string(&log).expect("the fixture log is readable");
    let answers: Vec<&str> = written
        .lines()
        .filter(|line| line.starts_with("answer"))
        .collect();
    assert_eq!(answers.len(), 1, "one answer is written, log:\n{written}");
    assert_eq!(
        answers[0],
        format!(
            "answer --scope once --repo {} -- {ITEM} approve",
            repo.display()
        )
    );

    // The first press draws the exit hint, and the second one leaves.
    press(&mut keys, b"\x04");
    press(&mut keys, b"\x04");
    let started = Instant::now();
    let status = loop {
        match running.child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => panic!("waiting for the screen failed: {error}"),
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    };
    assert_eq!(status.code(), Some(0), "the screen exits cleanly");

    let _ = reader.join();
    drop(keys);
    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves the screen saves the terminal title, names itself before the first read, names the
/// waiting count in it and restores it.
#[test]
fn ui_16_the_title_names_the_waiting_count_and_exit_restores_it() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-title-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut session = start_screen(&dir);

    let open = fixture_open_items();
    assert!(
        open >= 1,
        "the fixture lists an open item, so the title names a count"
    );
    // The banner counts the same rows the title does, so waiting for it proves the inbox read
    // landed and the title was written before the quit.
    wait_screen(&session.output, "pending approval", Duration::from_secs(15));
    // The first press draws the exit hint, and the second one leaves.
    press(&mut session.keys, b"\x04");
    press(&mut session.keys, b"\x04");
    let started = Instant::now();
    let status = loop {
        match session.running.child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => panic!("waiting for the screen failed: {error}"),
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    };
    assert_eq!(status.code(), Some(0), "the screen exits cleanly");

    let _ = session.reader.join();
    let bytes = session
        .output
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();

    let title = format!("\x1b]2;! {open} waiting - bots\x1b\\");
    let saved = find(&bytes, b"\x1b[22;0t").expect("the title is saved on entry");
    let start = find(&bytes, b"\x1b]2;bots\x1b\\").unwrap_or_else(|| {
        panic!(
            "the title never named the screen before the first read. Captured bytes:\n{}",
            String::from_utf8_lossy(&bytes)
        )
    });
    let named = find(&bytes, title.as_bytes()).unwrap_or_else(|| {
        panic!(
            "the title never read {title:?}. Captured bytes:\n{}",
            String::from_utf8_lossy(&bytes)
        )
    });
    let restored = find(&bytes, b"\x1b[23;0t").expect("the title is restored on exit");
    assert!(saved < start, "the title is saved before it is set");
    assert!(
        start < named,
        "the screen names itself before the first read names the count"
    );
    assert!(named < restored, "the title is restored after it is set");

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves Ctrl+Z hands the terminal back: a screen running as a job of an interactive shell stops
/// through the shell's own job control, leaves the alternate screen and draws the tab whole again
/// on a continue.
#[test]
fn ui_32_ctrl_z_stops_the_screen_and_a_continue_redraws_it() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-suspend-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let repo = dir.join("repo");
    let tree = dir.join("tree");
    let line = format!(
        "'{}' --repo '{}' --skilled-tree '{}'\n",
        env!("CARGO_BIN_EXE_bots-ui"),
        repo.display(),
        tree.display(),
    );
    suspend_the_job_and_continue_it(&dir, &line, true);

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a terminal that never answers a cursor position request still gets the whole frame back
/// after a continue, because the repaint asks the terminal nothing.
#[test]
fn ui_32_a_terminal_that_never_answers_still_gets_its_frame_back() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-silent-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let repo = dir.join("repo");
    let tree = dir.join("tree");
    let line = format!(
        "'{}' --repo '{}' --skilled-tree '{}'\n",
        env!("CARGO_BIN_EXE_bots-ui"),
        repo.display(),
        tree.display(),
    );
    suspend_the_job_and_continue_it(&dir, &line, false);

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves Ctrl+Z stops the screen's whole process group, so a launcher parent that shares the
/// group stops with it and the shell gets the terminal back.
///
/// A parent in the screen's group stands in for the node launcher. The typed line runs the screen
/// under `sh -c` and its trailing `:` keeps `sh` from replacing itself with the screen, so `sh`
/// stays that parent in the same group.
#[test]
fn ui_32_ctrl_z_stops_a_launcher_parent_with_the_screen() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-launcher-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let repo = dir.join("repo");
    let tree = dir.join("tree");
    let screen = format!(
        "'{}' --repo '{}' --skilled-tree '{}'",
        env!("CARGO_BIN_EXE_bots-ui"),
        repo.display(),
        tree.display(),
    );
    // The outer quotes are single, so every quote the screen's own line holds is closed, escaped
    // and opened again, and `sh` reads back the same command line.
    let quoted = screen.replace('\'', r"'\''");
    let line = format!("sh -c '{quoted}; :'\n");
    suspend_the_job_and_continue_it(&dir, &line, true);

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a screen that leads its own session keeps running after Ctrl+Z, because no shell holds
/// job control over it and a stop nothing could continue would freeze the screen.
#[test]
fn ui_32_an_orphaned_screen_keeps_running_after_ctrl_z() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-orphan-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut session = start_screen(&dir);
    let pid = session.running.child.id() as libc::pid_t;
    let stop = Arc::new(AtomicBool::new(false));
    let answering = answer_cursor_requests(
        &session.output,
        &session.keys,
        &stop,
        Duration::from_secs(60),
    );

    // The banner's count comes from the inbox read, so waiting for it proves the first frame
    // landed.
    wait_screen(&session.output, "pending approval", Duration::from_secs(15));
    press(&mut session.keys, &[0x1a]);
    // The status row carries the screen's own word that it found no shell to stop to, so waiting
    // for it proves the press was handled before the process is inspected.
    wait_screen(
        &session.output,
        "no shell to suspend to",
        Duration::from_secs(10),
    );

    let mut status = 0;
    // SAFETY: `status` is a live integer and `pid` is the child this test spawned, so the call
    // writes only into `status` and reaps nothing while the child runs.
    let waited = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG | libc::WUNTRACED) };
    assert_eq!(
        waited, 0,
        "the screen stopped or exited although no shell could continue it, status {status}"
    );

    // The first press draws the exit hint, and the second one leaves.
    press(&mut session.keys, b"\x04");
    std::thread::sleep(Duration::from_millis(200));
    press(&mut session.keys, b"\x04");
    let started = Instant::now();
    while !session.reader.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    }
    let _ = session.reader.join();
    stop.store(true, Ordering::SeqCst);
    let _ = answering.join();

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves `Ctrl+J` reaches the screen as its own key: in raw mode the terminal sends byte 0x0A and
/// the key map reads that byte as `Ctrl+J`, so the key types a second draft row instead of sending
/// the first one.
#[test]
fn ui_19_ctrl_j_reaches_the_screen_as_its_own_key() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-ctrl-j-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");
    let log = dir.join("argv.log");

    let mut session = start_screen(&dir);

    // The banner's count comes from the inbox read, so waiting for it proves the first frame
    // landed and the status read named the bots the Chat tab picks from.
    wait_screen(&session.output, "pending approval", Duration::from_secs(15));
    // A terminal sends Alt+4 as Esc then the digit, and the fixture lists more than one bot, so
    // the Chat tab opens the picker on its first row, archive. Two Downs reach hello, the bot whose
    // transcript the fixture prints, and Enter keeps it.
    press(&mut session.keys, b"\x1b4");
    wait_screen(&session.output, "choose a bot", Duration::from_secs(10));
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\x1b[B");
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter to type", Duration::from_secs(10));
    press(&mut session.keys, b"\r");
    wait_screen(&session.output, "Enter sends", Duration::from_secs(10));

    // The three bytes are the one key, a line feed and the next character. A line feed read as
    // Enter would send "a" and clear the draft, so the two rows would never be drawn.
    press(&mut session.keys, b"a");
    press(&mut session.keys, b"\n");
    press(&mut session.keys, b"b");
    wait_draft_rows(&session.output, "a", "b", Duration::from_secs(10));

    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    let sent: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains("chat --message"))
        .collect();
    assert!(
        sent.is_empty(),
        "Ctrl+J sent a message instead of typing a line feed: {sent:?}"
    );

    // The first press draws the exit hint, and the second one leaves.
    press(&mut session.keys, b"\x04");
    std::thread::sleep(Duration::from_millis(200));
    press(&mut session.keys, b"\x04");
    let started = Instant::now();
    while !session.reader.is_finished() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the screen did not exit after Ctrl+D"
        );
        std::thread::sleep(POLL);
    }
    let _ = session.reader.join();

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves `--version` still exits cleanly when nothing is left to read its output.
///
/// The reader is dropped before the child starts, so the child's one write finds no reader and
/// fails. A version request that panics on that failure exits 101 rather than 0.
#[test]
fn version_exits_cleanly_when_the_reader_is_gone() {
    let (reader, writer) = std::io::pipe().expect("the pipe opens");
    drop(reader);

    let status = Command::new(env!("CARGO_BIN_EXE_bots-ui"))
        .arg("--version")
        .stdout(Stdio::from(writer))
        .status()
        .expect("the version request runs");

    assert_eq!(status.code(), Some(0), "the version request exits cleanly");
}

/// How long the screen may take to quit after its terminal hangs up or a signal arrives.
const HANGUP_LIMIT: Duration = Duration::from_secs(3);

/// A screen running on a pseudo-terminal whose master one holder thread owns alone.
struct HeldScreen {
    /// The child the test drives.
    running: Running,
    /// Everything the terminal wrote.
    output: Arc<Mutex<Vec<u8>>>,
    /// Set when the test wants the holder to end, which closes the master.
    stop: Arc<AtomicBool>,
    /// The thread that owns the master and answers the screen's cursor requests.
    holder: std::thread::JoinHandle<()>,
}

/// Starts the screen on a pseudo-terminal over the fixture CLI and returns what drives it.
///
/// The master has one holder and no other copy, so ending the holder thread hangs the terminal
/// up the way a closed terminal does. The temp folder, the shim, the pseudo-terminal and the
/// holder thread are all set up here, so a test only waits for a frame and then hangs up.
///
/// `stderr_on_terminal` puts stderr on the pseudo-terminal too, so a case can prove nothing
/// written on the way out panics on the hung-up terminal. `own_session` gives the child a session
/// of its own with the slave as its controlling terminal, so the kernel sends the hang-up signal
/// itself. A child left in the test's own session takes no signal from the hang-up, so only the
/// screen's own watch on its input can end it.
fn start_held_screen(dir: &Path, stderr_on_terminal: bool, own_session: bool) -> HeldScreen {
    let tree = dir.join("tree");
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("the repo folder is created");
    let log = dir.join("argv.log");
    write_shim(&tree.join(".skilled/bin/bots.cjs"), &log);

    let (master, slave) = open_pty();
    // The master must have one holder only, so no child may inherit a copy that would keep the
    // terminal from hanging up when the holder closes it.
    // SAFETY: `master` is the descriptor `open_pty` just returned and `F_SETFD` only sets its
    // close-on-exec flag.
    let flagged = unsafe { libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC) };
    assert_eq!(
        flagged,
        0,
        "setting close-on-exec on the pseudo-terminal master failed: {}",
        std::io::Error::last_os_error()
    );
    set_size(slave);

    let mut command = Command::new(env!("CARGO_BIN_EXE_bots-ui"));
    command.arg("--repo").arg(&repo);
    command.arg("--skilled-tree").arg(&tree);
    command.stdin(slave_stdio(slave));
    command.stdout(slave_stdio(slave));
    // Stderr is not the terminal unless a case asks for it, so a write on the way out cannot
    // panic on the hung-up terminal and change the exit code a case reads.
    if stderr_on_terminal {
        command.stderr(slave_stdio(slave));
    } else {
        command.stderr(Stdio::null());
    }
    if own_session {
        // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
        // two async-signal-safe calls that give the child the slave as its controlling terminal.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    let child = command.spawn().expect("the screen starts");
    let running = Running { child };
    // SAFETY: `slave` is the parent's own copy and the child holds its own duplicates, so
    // closing it here only lets the master read end when the child exits.
    unsafe {
        libc::close(slave);
    }

    let output = Arc::new(Mutex::new(Vec::new()));
    let stop = Arc::new(AtomicBool::new(false));
    // SAFETY: `master` is the descriptor `open_pty` returned and the holder thread is its only
    // owner.
    let mut file = unsafe { File::from_raw_fd(master) };
    let holder = {
        let output = Arc::clone(&output);
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            let mut chunk = [0u8; 4096];
            let mut answered = 0usize;
            'holder: loop {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let mut polled = libc::pollfd {
                    fd: master,
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: `polled` is one live `pollfd` and the call reads and writes only it.
                let ready = unsafe { libc::poll(&mut polled, 1, 50) };
                if ready < 0 {
                    break;
                }
                if polled.revents != 0 {
                    match file.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(read) => {
                            let mut bytes = output
                                .lock()
                                .unwrap_or_else(|poisoned| poisoned.into_inner());
                            bytes.extend_from_slice(&chunk[..read]);
                        }
                        Err(_) => break,
                    }
                }
                let requests = {
                    let bytes = output
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    count(&bytes, b"\x1b[6n")
                };
                while answered < requests {
                    if file.write_all(b"\x1b[1;1R").is_err() || file.flush().is_err() {
                        break 'holder;
                    }
                    answered += 1;
                }
            }
        })
    };

    HeldScreen {
        running,
        output,
        stop,
        holder,
    }
}

/// Waits until the screen exits, and returns its status, or `None` when `limit` passes first.
fn wait_exit(running: &mut Running, limit: Duration) -> Option<ExitStatus> {
    let started = Instant::now();
    loop {
        match running.child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) => {}
            Err(error) => panic!("waiting for the screen failed: {error}"),
        }
        if started.elapsed() >= limit {
            return None;
        }
        std::thread::sleep(POLL);
    }
}

/// Kills the screen and fails the test, so the test never leaves a spinning screen behind and
/// never hangs the suite.
fn kill_and_fail(running: &mut Running, what: &str) -> ! {
    // SAFETY: `running.child.id()` is the pid of the child this test spawned and `SIGKILL` only
    // ends that process.
    unsafe {
        libc::kill(running.child.id() as libc::pid_t, libc::SIGKILL);
    }
    let _ = running.child.wait();
    panic!("the screen was still running {HANGUP_LIMIT:?} after {what} and was killed");
}

/// Proves the screen quits by itself within three seconds once its terminal hangs up, with no
/// SIGTERM needed.
#[test]
fn hangup_the_screen_exits_when_its_terminal_hangs_up() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-hangup-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut held = start_held_screen(&dir, false, true);

    // The banner's count comes from the inbox read, so the first frame has landed.
    wait_screen(&held.output, "pending approval", Duration::from_secs(15));

    // The start-up reads must land before the hang-up, so no late reply fails a draw on the dead
    // terminal, and the next poll is five seconds away.
    std::thread::sleep(Duration::from_secs(1));

    // The holder owned the only copy of the master, so ending it closes the master and the
    // kernel hangs the terminal up.
    held.stop.store(true, Ordering::SeqCst);
    held.holder.join().expect("the holder thread ends");

    let Some(status) = wait_exit(&mut held.running, HANGUP_LIMIT) else {
        kill_and_fail(&mut held.running, "its terminal hung up")
    };
    assert_eq!(
        status.code(),
        Some(128 + libc::SIGHUP),
        "the screen quits through the hang-up signal"
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a SIGTERM still ends the screen while its terminal stays open.
#[test]
fn hangup_a_sigterm_with_the_terminal_open_still_ends_the_screen() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-sigterm-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut held = start_held_screen(&dir, false, true);

    // The banner's count comes from the inbox read, so the first frame has landed.
    wait_screen(&held.output, "pending approval", Duration::from_secs(15));

    // SAFETY: `held.running.child.id()` is the pid of the child this test spawned and `SIGTERM`
    // only asks that process to end.
    let sent = unsafe { libc::kill(held.running.child.id() as libc::pid_t, libc::SIGTERM) };
    assert_eq!(
        sent,
        0,
        "the SIGTERM is sent: {}",
        std::io::Error::last_os_error()
    );

    let Some(status) = wait_exit(&mut held.running, HANGUP_LIMIT) else {
        kill_and_fail(&mut held.running, "a SIGTERM")
    };
    assert_eq!(
        status.code(),
        Some(128 + libc::SIGTERM),
        "the screen quits with the signal's code"
    );

    held.stop.store(true, Ordering::SeqCst);
    held.holder.join().expect("the holder thread ends");

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a hang-up still ends the screen with the hang-up signal's code when stderr is the
/// hung-up terminal too, so no write on the way out panics and turns the code into 101.
#[test]
fn hangup_with_stderr_on_the_terminal_still_quits_with_the_hangup_code() {
    let dir =
        std::env::temp_dir().join(format!("bots-tui-pty-hangup-stderr-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut held = start_held_screen(&dir, true, true);

    // The banner's count comes from the inbox read, so the first frame has landed.
    wait_screen(&held.output, "pending approval", Duration::from_secs(15));

    // The start-up reads must land before the hang-up, so no late reply fails a draw on the dead
    // terminal, and the next poll is five seconds away.
    std::thread::sleep(Duration::from_secs(1));

    // The holder owned the only copy of the master, so ending it closes the master and the
    // kernel hangs the terminal up.
    held.stop.store(true, Ordering::SeqCst);
    held.holder.join().expect("the holder thread ends");

    let Some(status) = wait_exit(&mut held.running, HANGUP_LIMIT) else {
        kill_and_fail(&mut held.running, "its terminal hung up")
    };
    assert_eq!(
        status.code(),
        Some(128 + libc::SIGHUP),
        "the screen quits through the hang-up signal, not through a panic on the dead terminal"
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}

/// Proves a closed terminal ends the screen with the hang-up code even when the kernel sends no
/// signal, because the child keeps the test's own session and only the screen's own watch sees it.
#[test]
fn pf_01_a_closed_terminal_without_a_signal_ends_the_screen() {
    let dir = std::env::temp_dir().join(format!("bots-tui-pty-closed-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old temp folder is removed");
    }
    std::fs::create_dir_all(&dir).expect("the temp folder is created");

    let mut held = start_held_screen(&dir, false, false);

    // The banner's count comes from the inbox read, so the first frame has landed.
    wait_screen(&held.output, "pending approval", Duration::from_secs(15));

    // The start-up reads must land before the hang-up, so no late reply fails a draw on the dead
    // terminal.
    std::thread::sleep(Duration::from_secs(1));

    // The holder owned the only copy of the master, so ending it closes the master and the
    // terminal hangs up with no signal, because the child never left the test's own session.
    held.stop.store(true, Ordering::SeqCst);
    held.holder.join().expect("the holder thread ends");

    let Some(status) = wait_exit(&mut held.running, HANGUP_LIMIT) else {
        kill_and_fail(&mut held.running, "its terminal closed without a signal")
    };
    assert_eq!(
        status.code(),
        Some(128 + libc::SIGHUP),
        "the screen quits through its own hang-up watch"
    );

    std::fs::remove_dir_all(&dir).expect("the temp folder is removed");
}
