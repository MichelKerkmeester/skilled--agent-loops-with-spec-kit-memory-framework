// ───────────────────────────────────────────────────────────────────
// MODULE: Interposer Restore Tests
// ───────────────────────────────────────────────────────────────────

//! Runs this test binary again as a child on a pseudo-terminal, where it installs the input
//! interposer and the terminal guard the way the screen does, then panics or returns. The parent
//! reads the terminal afterwards: raw mode off, mode 2031 off and the real terminal back on
//! descriptor 0, on a panic as on a clean return.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::ffi::CStr;
use std::fs::File;
use std::io::Read as _;
use std::os::fd::{FromRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt as _;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bots_tui::terminal::{CrosstermModes, Guard};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The variable that turns this binary into the child, naming how it leaves.
const CHILD: &str = "BOTS_INTERPOSER_CHILD";

/// The line the child prints once the interposer runs, with what descriptor 0 then is.
const READY: &str = "child-ready";

/// The line the child prints after a clean return, with what descriptor 0 is again.
const BACK: &str = "child-back";

/// The panic message the child dies with.
const PANIC: &str = "the interposer child panics on purpose";

// ───────────────────────────────────────────────────────────────────
// 3. HELPERS
// ───────────────────────────────────────────────────────────────────

/// The name of the terminal on a descriptor, or an empty string.
fn tty_name(fd: RawFd) -> String {
    // SAFETY: `ttyname` returns a NUL-terminated string owned by the C library, read at once.
    let name = unsafe { libc::ttyname(fd) };
    if name.is_null() {
        return String::new();
    }
    // SAFETY: `name` is a NUL-terminated string from the C library.
    unsafe { CStr::from_ptr(name) }
        .to_string_lossy()
        .into_owned()
}

/// Whether a terminal is in canonical mode with echo, the shell's own settings, rather than raw.
fn is_cooked(fd: RawFd) -> bool {
    // SAFETY: `termios` is a plain C struct, so zeroed memory is a valid value to fill.
    let mut settings: libc::termios = unsafe { std::mem::zeroed() };
    // SAFETY: `settings` is live and the call fills it.
    assert_eq!(unsafe { libc::tcgetattr(fd, &mut settings) }, 0);
    settings.c_lflag & libc::ICANON != 0 && settings.c_lflag & libc::ECHO != 0
}

/// Opens a pseudo-terminal and returns its master, its slave and the slave's path.
fn open_pty() -> (RawFd, RawFd, String) {
    // `ptsname` answers from one buffer the whole process shares, so one case names its slave
    // at a time.
    static NAMING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _naming = NAMING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // Every descriptor here closes on exec, so a child another case starts at the same moment
    // does not inherit this terminal and hold it open.
    // SAFETY: `posix_openpt` takes flags only and returns a descriptor this function owns.
    let master = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC) };
    assert!(master >= 0);
    // SAFETY: `master` is the descriptor `posix_openpt` just returned.
    assert_eq!(unsafe { libc::grantpt(master) }, 0);
    // SAFETY: as above.
    assert_eq!(unsafe { libc::unlockpt(master) }, 0);
    // SAFETY: the master is unlocked, so `ptsname` returns a NUL-terminated path, read at once.
    let path = unsafe { CStr::from_ptr(libc::ptsname(master)) }.to_owned();
    // SAFETY: `path` is NUL-terminated and lives for the call.
    let slave = unsafe {
        libc::open(
            path.as_ptr(),
            libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC,
        )
    };
    assert!(slave >= 0);
    let size = libc::winsize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: `slave` is open and `size` is live for the call, which only reads it.
    unsafe { libc::ioctl(slave, libc::TIOCSWINSZ as _, &size) };
    (master, slave, path.to_string_lossy().into_owned())
}

/// A standard stream the child owns, duplicated from the slave.
fn slave_stdio(slave: RawFd) -> Stdio {
    // SAFETY: the call returns a fresh descriptor that the `OwnedFd` alone owns. It closes on
    // exec, and the child still gets it on its own stream through `dup2`.
    Stdio::from(unsafe { OwnedFd::from_raw_fd(libc::fcntl(slave, libc::F_DUPFD_CLOEXEC, 0)) })
}

/// Runs the child that leaves the way `how` names on a fresh pseudo-terminal, waits for it, and
/// returns every byte it wrote and the slave's path.
fn run_child(how: &str) -> (String, String) {
    run_child_typing(how, |_, _| {})
}

/// Runs the child as `run_child` does and, once it runs, hands `typing` the master to type on and
/// the bytes the child wrote so far.
fn run_child_typing(
    how: &str,
    typing: impl FnOnce(RawFd, &Arc<Mutex<Vec<u8>>>),
) -> (String, String) {
    let (master, slave, path) = open_pty();
    let mut command = Command::new(std::env::current_exe().expect("the test binary is known"));
    command.args([
        "--exact",
        "interposer_child",
        "--nocapture",
        "--test-threads=1",
    ]);
    command.env(CHILD, how);
    command.env("RUST_BACKTRACE", "0");
    command.stdin(slave_stdio(slave));
    command.stdout(slave_stdio(slave));
    command.stderr(slave_stdio(slave));
    // SAFETY: the closure runs in the child between `fork` and `exec`, and it only makes the
    // two async-signal-safe calls that give the child the slave as its controlling terminal.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().expect("the child starts");
    // The command still owns the three slave handles it gave the child. Left open here, they
    // keep a Linux master readable-but-empty after the child ends, so the collector never ends.
    drop(command);
    let output = Arc::new(Mutex::new(Vec::new()));
    // SAFETY: `dup` returns a fresh descriptor the reader alone owns.
    let mut reader = unsafe { File::from_raw_fd(libc::fcntl(master, libc::F_DUPFD_CLOEXEC, 0)) };
    let sink = Arc::clone(&output);
    let collector = std::thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        while let Ok(read) = reader.read(&mut chunk) {
            if read == 0 {
                break;
            }
            sink.lock().unwrap().extend_from_slice(&chunk[..read]);
        }
    });
    typing(master, &output);
    let started = Instant::now();
    loop {
        if child.try_wait().expect("the child is waited for").is_some() {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "the child never ended"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // SAFETY: the parent's own copies, closed once, so the collector reads to the end.
    unsafe {
        libc::close(slave);
        libc::close(master);
    }
    let _ = collector.join();
    let bytes = output.lock().unwrap().clone();
    (String::from_utf8_lossy(&bytes).into_owned(), path)
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

/// The child's body, which does nothing unless the parent started it. It installs the interposer
/// and the guard with the reports on, starts the copy thread and lets crossterm's reader register
/// descriptor 0, then panics or returns cleanly.
#[test]
fn interposer_child() {
    let Ok(how) = std::env::var(CHILD) else {
        return;
    };
    if how == "events" {
        events_child();
        return;
    }
    let installed = bots_tui::input::install().expect("the interposer installs");
    let guard = Guard::install_following(Arc::new(CrosstermModes), false, true)
        .expect("the guard installs");
    bots_tui::input::start().expect("the copy thread starts");
    let _ = crossterm::event::poll(Duration::from_millis(20));
    println!("{READY} fd0={} raw={}\r", tty_name(0), !is_cooked(0));
    if how == "panic" {
        // The guard and the interposer are leaked, so only the panic hook can restore. The panic
        // runs on a thread of its own, so this thread lives on to report what the hook left.
        std::mem::forget(guard);
        std::mem::forget(installed);
        let died = std::thread::spawn(|| panic!("{PANIC}")).join();
        assert!(died.is_err(), "the thread did not panic");
    } else {
        if how == "written" {
            // Bytes written to descriptor 0 land in the slave's output queue. Closing a slave
            // waits for that queue to drain, so the restore must not leave it holding them.
            // SAFETY: the bytes live for the call and the count is their own length.
            unsafe { libc::write(0, b"leftover".as_ptr().cast(), 8) };
            std::thread::sleep(Duration::from_millis(50));
        }
        drop(guard);
        drop(installed);
    }
    println!("{BACK} fd0={} cooked={}", tty_name(0), is_cooked(0));
}

/// A panic with the interposer in leaves the terminal as the shell had it: mode 2031 turned off
/// after it was turned on, the panic printed after that, and the real terminal back on descriptor
/// 0 with raw mode off.
#[test]
fn a_panic_restores_the_real_terminal() {
    let (out, path) = run_child("panic");
    let ready = out
        .find(READY)
        .unwrap_or_else(|| panic!("the child never ran:\n{out}"));
    assert!(
        !out[ready..].starts_with(&format!("{READY} fd0={path} ")),
        "descriptor 0 was the real terminal under the interposer:\n{out}"
    );
    let on = out.find("\x1b[?2031h").expect("mode 2031 was turned on");
    let off = out.rfind("\x1b[?2031l").expect("mode 2031 was turned off");
    assert!(
        on < off,
        "mode 2031 was not turned off after it was turned on"
    );
    let died = out.find(PANIC).expect("the child panicked");
    assert!(
        off < died,
        "the panic printed before the terminal was restored"
    );
    assert!(
        out.contains(&format!("{BACK} fd0={path} cooked=true")),
        "the panic left descriptor 0 off the real terminal or the terminal raw:\n{out}"
    );
}

/// A clean return puts the real terminal back on descriptor 0, cooked, with mode 2031 off.
#[test]
fn a_clean_return_puts_the_real_terminal_back() {
    let (out, path) = run_child("return");
    assert!(
        out.contains(&format!("{READY} fd0=")) && out.contains("raw=true"),
        "the child never ran raw under the interposer:\n{out}"
    );
    assert!(
        out.contains(&format!("{BACK} fd0={path} cooked=true")),
        "descriptor 0 is not the real terminal, cooked, after the return:\n{out}"
    );
    assert!(out.rfind("\x1b[?2031l") > out.find("\x1b[?2031h"));
}

/// Bytes left in the pseudo-terminal's output queue do not hold the restore: the child that wrote
/// to descriptor 0 still puts the real terminal back and returns.
#[test]
fn bytes_written_to_stdin_do_not_hold_the_restore() {
    let (out, path) = run_child("written");
    assert!(
        out.contains(&format!("{BACK} fd0={path} cooked=true")),
        "the restore did not finish after bytes were written to descriptor 0:\n{out}"
    );
}

/// The child body for the event cases: the interposer in, raw mode on both ends, the copy thread
/// running, and crossterm's own reader printing every event it reports until input stays quiet.
fn events_child() {
    let installed = bots_tui::input::install().expect("the interposer installs");
    crossterm::terminal::enable_raw_mode().expect("raw mode on the pseudo-terminal");
    bots_tui::input::set_real_raw(true).expect("raw mode on the real terminal");
    bots_tui::input::start().expect("the copy thread starts");
    let _ = crossterm::event::poll(Duration::from_millis(20));
    println!("{READY}\r");
    let mut quiet = Instant::now();
    while quiet.elapsed() < Duration::from_millis(1500) {
        if crossterm::event::poll(Duration::from_millis(100)).unwrap_or(false) {
            if let Ok(event) = crossterm::event::read() {
                println!("event: {event:?}\r");
                quiet = Instant::now();
            }
        }
    }
    let _ = crossterm::terminal::disable_raw_mode();
    let _ = bots_tui::input::set_real_raw(false);
    drop(installed);
    println!("{BACK}\r");
}

/// Writes bytes to the master.
fn type_bytes(master: RawFd, bytes: &[u8]) {
    // SAFETY: `bytes` lives for the call and the count is its own length.
    let wrote = unsafe { libc::write(master, bytes.as_ptr().cast(), bytes.len()) };
    assert_eq!(wrote, bytes.len() as isize);
}

/// The events the child printed, one per line, in order.
fn events_of(out: &str) -> Vec<String> {
    out.lines()
        .filter_map(|line| line.trim().strip_prefix("event: "))
        .map(str::to_string)
        .collect()
}

/// An Esc press followed within a few milliseconds by another sequence, a mouse report, an arrow
/// key and the start of a paste, reaches crossterm's own reader as Esc and that sequence whole,
/// never as Esc and the sequence's bytes typed as keys.
#[test]
fn an_esc_then_a_sequence_reaches_crossterm_as_two_events() {
    let (out, _) = run_child_typing("events", |master, output| {
        let started = Instant::now();
        while !String::from_utf8_lossy(&output.lock().unwrap()).contains(READY) {
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "the child never ran"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        for sequence in [&b"\x1b[<35;10;5M"[..], b"\x1b[A", b"\x1b[200~hi\x1b[201~"] {
            type_bytes(master, b"\x1b");
            std::thread::sleep(Duration::from_millis(5));
            type_bytes(master, sequence);
            std::thread::sleep(Duration::from_millis(200));
        }
    });
    let events = events_of(&out);
    let esc = "Key(KeyEvent { code: Esc, modifiers: KeyModifiers(0x0), kind: Press, state: KeyEventState(0x0) })";
    assert_eq!(
        events.len(),
        6,
        "crossterm did not report six events:\n{}",
        events.join("\n")
    );
    assert_eq!(events[0], esc, "{events:#?}");
    assert!(
        events[1].starts_with("Mouse(MouseEvent { kind: Moved, column: 9, row: 4"),
        "{events:#?}"
    );
    assert_eq!(events[2], esc, "{events:#?}");
    assert!(
        events[3].starts_with("Key(KeyEvent { code: Up"),
        "{events:#?}"
    );
    assert_eq!(events[4], esc, "{events:#?}");
    assert_eq!(events[5], "Paste(\"hi\")", "{events:#?}");
    assert!(out.contains(BACK), "the child did not restore:\n{out}");
}
