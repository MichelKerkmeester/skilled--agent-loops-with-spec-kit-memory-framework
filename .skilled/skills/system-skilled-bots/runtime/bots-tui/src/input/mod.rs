// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Input Interposer
// ───────────────────────────────────────────────────────────────────

//! A pseudo-terminal in front of crossterm's own event reader, which takes the terminal's
//! colour-scheme reports out of the input before crossterm sees it.
//!
//! crossterm 0.29 reads descriptor 0 when it is a terminal and builds its event source on the first
//! `poll` or `read`, keeping that descriptor. Its parser holds a `CSI ? ... n` sequence until a
//! later `u` or `c` and loses every key typed in between, so the mode-2031 reports a terminal sends
//! when it switches between light and dark must never reach it. `install` keeps the real terminal
//! on a saved descriptor and moves a pseudo-terminal's slave onto descriptor 0 before crossterm's
//! first read. `start` runs a copy thread that reads the real terminal, takes the two reports out
//! through [`Filter`] and writes every other byte, unchanged, to the master, where crossterm's
//! unmodified reader takes it. The editor and every child get the real terminal, the copy thread
//! pauses while another program owns the terminal, and `uninstall` puts descriptor 0 back.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::io;
use std::os::fd::{FromRawFd, OwnedFd, RawFd};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

mod filter;

pub use filter::{Filter, DARK_REPORT, ESC_HOLD, LIGHT_REPORT};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The most bytes one read of the real terminal takes, crossterm's own read size.
const READ_SIZE: usize = 1024;

/// How long a pause waits for the copy thread to say it stopped reading.
const PAUSE_LIMIT: Duration = Duration::from_secs(1);

/// The control byte that pauses the copy thread.
const PAUSE: u8 = b'p';

/// The control byte that resumes the copy thread.
const RESUME: u8 = b'r';

/// The control byte that ends the copy thread.
const QUIT: u8 = b'q';

/// The saved real terminal, or -1 while no interposer is installed.
static REAL: AtomicI32 = AtomicI32::new(-1);

/// Set once the real terminal reached end of file or failed a read, which a hang-up does.
static CLOSED: AtomicBool = AtomicBool::new(false);

/// The installed interposer's descriptors and its copy thread.
static STATE: Mutex<Option<Interposer>> = Mutex::new(None);

/// The callback each report goes to, set by the key loop.
#[allow(clippy::type_complexity)]
static SINK: Mutex<Option<Box<dyn Fn(bool) + Send>>> = Mutex::new(None);

/// Whether reports go to the callback: on only while the screen follows the theme. A screen that
/// does not follow never turns the reports on, and one that reaches it anyway is dropped here.
static FOLLOWING: AtomicBool = AtomicBool::new(false);

/// Reports that arrived before the key loop set its callback, in order.
static PENDING: Mutex<Vec<bool>> = Mutex::new(Vec::new());

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// What an installed interposer holds.
struct Interposer {
    /// The real terminal, the copy thread's source, on a close-on-exec descriptor.
    real: RawFd,
    /// The pseudo-terminal master, the copy thread's sink.
    master: RawFd,
    /// The real terminal's settings at install, put back when raw mode is turned off.
    cooked: libc::termios,
    /// The control pipe's read end, polled by the copy thread.
    control_read: RawFd,
    /// The control pipe's write end.
    control_write: RawFd,
    /// The copy thread, once started.
    thread: Option<JoinHandle<()>>,
    /// The copy thread's answer to a pause.
    paused: Option<Receiver<()>>,
}

/// Uninstalls the interposer when dropped, so every return path of the screen puts descriptor 0
/// back.
#[must_use = "dropping the handle uninstalls the interposer at once"]
pub struct Installed(());

/// Resumes the copy thread when dropped, after a pause that stopped it.
#[must_use = "dropping the handle resumes the copy thread at once"]
pub struct Paused {
    /// Whether this pause stopped a running copy thread.
    stopped: bool,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The state lock, taken even after a panic poisoned it, because the restore must still run.
fn state() -> std::sync::MutexGuard<'static, Option<Interposer>> {
    STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The last OS error.
fn last_error() -> io::Error {
    io::Error::last_os_error()
}

/// Marks a descriptor close-on-exec, so no child the screen starts holds it.
fn close_on_exec(fd: RawFd) {
    // SAFETY: the calls read and set the descriptor flags of an open descriptor and touch no memory.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFD);
        libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC);
    }
}

/// Makes a descriptor non-blocking.
fn non_blocking(fd: RawFd) {
    // SAFETY: the calls read and set the status flags of an open descriptor and touch no memory.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFL);
        libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
    }
}

/// Closes a descriptor the interposer made.
fn close(fd: RawFd) {
    if fd >= 0 {
        // SAFETY: the interposer made this descriptor and closes it once.
        unsafe {
            libc::close(fd);
        }
    }
}

/// Opens a pseudo-terminal pair by path rather than through `openpty`, which needs libutil on
/// Linux, and returns the master and the slave.
fn open_pair() -> io::Result<(RawFd, RawFd)> {
    // SAFETY: `posix_openpt` takes flags only and returns a descriptor this function owns.
    let master = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY) };
    if master < 0 {
        return Err(last_error());
    }
    close_on_exec(master);
    // SAFETY: `master` is the descriptor `posix_openpt` just returned.
    if unsafe { libc::grantpt(master) } != 0 || unsafe { libc::unlockpt(master) } != 0 {
        let error = last_error();
        close(master);
        return Err(error);
    }
    let mut name = [0 as libc::c_char; 128];
    // SAFETY: `name` is a live buffer and its length is passed, so the call writes inside it.
    #[cfg(target_os = "linux")]
    let named = unsafe { libc::ptsname_r(master, name.as_mut_ptr(), name.len()) } == 0;
    #[cfg(not(target_os = "linux"))]
    let named = {
        // SAFETY: the master is unlocked, so `ptsname` returns a NUL-terminated path that stays
        // valid until the next call, and it is copied out at once. The one caller outside the
        // tests holds the state lock, so no second call races it.
        let path = unsafe { libc::ptsname(master) };
        if path.is_null() {
            false
        } else {
            // SAFETY: `path` is NUL-terminated and `name` is long enough for a device path.
            let bytes = unsafe { std::ffi::CStr::from_ptr(path) }.to_bytes_with_nul();
            if bytes.len() > name.len() {
                false
            } else {
                for (slot, byte) in name.iter_mut().zip(bytes) {
                    *slot = *byte as libc::c_char;
                }
                true
            }
        }
    };
    if !named {
        let error = last_error();
        close(master);
        return Err(error);
    }
    // SAFETY: `name` holds a NUL-terminated device path.
    let slave = unsafe { libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY) };
    if slave < 0 {
        let error = last_error();
        close(master);
        return Err(error);
    }
    close_on_exec(slave);
    Ok((master, slave))
}

/// Installs the interposer: the real terminal moves to a saved descriptor and a raw pseudo-terminal
/// slave of the same size takes descriptor 0. It must run before crossterm's first event read, so
/// crossterm's reader registers the slave. The copy thread starts later, in `start`.
///
/// # Errors
///
/// Returns an error when descriptor 0 is no terminal or a pseudo-terminal cannot be made; nothing
/// is changed then.
pub fn install() -> io::Result<Installed> {
    let mut guard = state();
    if guard.is_some() {
        return Ok(Installed(()));
    }
    // SAFETY: `isatty` reads the flags of descriptor 0 and touches no memory.
    if unsafe { libc::isatty(0) } != 1 {
        return Err(io::Error::other("descriptor 0 is no terminal"));
    }
    // SAFETY: `termios` is a plain C struct, so zeroed memory is a valid value for `tcgetattr`
    // to fill.
    let mut cooked: libc::termios = unsafe { std::mem::zeroed() };
    // SAFETY: `cooked` is live and the call fills it.
    if unsafe { libc::tcgetattr(0, &mut cooked) } != 0 {
        return Err(last_error());
    }
    // SAFETY: `winsize` is a plain C struct of integers, so zeroed memory is a valid value.
    let mut size: libc::winsize = unsafe { std::mem::zeroed() };
    // SAFETY: `size` is live and `TIOCGWINSZ` fills it.
    unsafe {
        libc::ioctl(0, libc::TIOCGWINSZ as _, &mut size);
    }
    let (master, slave) = open_pair()?;
    let mut raw = cooked;
    // SAFETY: `raw` is a live copy of the real terminal's settings, which `cfmakeraw` edits.
    unsafe {
        libc::cfmakeraw(&mut raw);
    }
    // SAFETY: `slave` is open, `raw` and `size` are live, and both calls only read them. The slave
    // stays raw for its whole life, so crossterm's own raw mode saves and restores a raw slave and
    // no echo ever runs on it.
    let set = unsafe {
        libc::tcsetattr(slave, libc::TCSANOW, &raw) == 0
            && libc::ioctl(slave, libc::TIOCSWINSZ as _, &size) == 0
    };
    let mut ends = [0 as libc::c_int; 2];
    // SAFETY: `ends` is two live integers, which `pipe` fills.
    let piped = unsafe { libc::pipe(ends.as_mut_ptr()) } == 0;
    // SAFETY: `fcntl` with `F_DUPFD_CLOEXEC` copies descriptor 0 to a fresh close-on-exec one.
    let real = unsafe { libc::fcntl(0, libc::F_DUPFD_CLOEXEC, 3) };
    if !set || !piped || real < 0 {
        let error = last_error();
        close(master);
        close(slave);
        close(real);
        if piped {
            close(ends[0]);
            close(ends[1]);
        }
        return Err(error);
    }
    close_on_exec(ends[0]);
    close_on_exec(ends[1]);
    // SAFETY: both descriptors are open; `dup2` points descriptor 0 at the slave.
    if unsafe { libc::dup2(slave, 0) } < 0 {
        let error = last_error();
        for fd in [master, slave, real, ends[0], ends[1]] {
            close(fd);
        }
        return Err(error);
    }
    close(slave);
    non_blocking(master);
    CLOSED.store(false, Ordering::SeqCst);
    REAL.store(real, Ordering::SeqCst);
    *guard = Some(Interposer {
        real,
        master,
        cooked,
        control_read: ends[0],
        control_write: ends[1],
        thread: None,
        paused: None,
    });
    Ok(Installed(()))
}

/// Starts the copy thread. It runs after the start-up background query has read its answer off the
/// real terminal, so that answer never reaches crossterm.
///
/// # Errors
///
/// Returns an error when no interposer is installed or the thread cannot be spawned.
pub fn start() -> io::Result<()> {
    let mut guard = state();
    let Some(interposer) = guard.as_mut() else {
        return Err(io::Error::other("no interposer is installed"));
    };
    if interposer.thread.is_some() {
        return Ok(());
    }
    let (said, paused) = std::sync::mpsc::channel();
    let (real, master, control) = (interposer.real, interposer.master, interposer.control_read);
    let thread = std::thread::Builder::new()
        .name("bots-ui-input".to_string())
        .spawn(move || copy(real, master, control, &said))?;
    interposer.thread = Some(thread);
    interposer.paused = Some(paused);
    Ok(())
}

/// The real terminal's descriptor while an interposer is installed.
pub fn real_fd() -> Option<RawFd> {
    match REAL.load(Ordering::SeqCst) {
        fd if fd >= 0 => Some(fd),
        _ => None,
    }
}

/// Whether the copy thread saw the real terminal end or fail, which a hang-up does.
pub fn real_closed() -> bool {
    CLOSED.load(Ordering::SeqCst)
}

/// Turns the real terminal's raw mode on or off. crossterm's own raw mode lands on the slave on
/// descriptor 0, so the real terminal is set here: raw from its saved settings, or those settings
/// put back. Without an interposer it does nothing.
///
/// # Errors
///
/// Returns an error when the terminal refuses the settings.
pub fn set_real_raw(on: bool) -> io::Result<()> {
    let guard = state();
    let Some(interposer) = guard.as_ref() else {
        return Ok(());
    };
    let mut settings = interposer.cooked;
    if on {
        // SAFETY: `settings` is a live copy, which `cfmakeraw` edits.
        unsafe {
            libc::cfmakeraw(&mut settings);
        }
    }
    // SAFETY: the descriptor is open and `settings` is live for the call, which only reads it.
    if unsafe { libc::tcsetattr(interposer.real, libc::TCSANOW, &settings) } != 0 {
        return Err(last_error());
    }
    Ok(())
}

/// Copies the real terminal's size onto the pseudo-terminal, so the two never disagree.
pub fn sync_size() {
    let guard = state();
    let Some(interposer) = guard.as_ref() else {
        return;
    };
    // SAFETY: `winsize` is a plain C struct of integers, so zeroed memory is a valid value.
    let mut size: libc::winsize = unsafe { std::mem::zeroed() };
    // SAFETY: both descriptors are open and `size` is live; the first call fills it and the second
    // only reads it.
    unsafe {
        if libc::ioctl(interposer.real, libc::TIOCGWINSZ as _, &mut size) == 0 {
            libc::ioctl(interposer.master, libc::TIOCSWINSZ as _, &size);
        }
    }
}

/// Stops the copy thread reading the real terminal until the handle drops, so a program that owns
/// the terminal next, an editor or the shell after a stop, gets every byte typed into it. It waits
/// for the thread to say it stopped. Without a running copy thread it does nothing.
pub fn pause() -> Paused {
    let guard = state();
    let Some(interposer) = guard.as_ref() else {
        return Paused { stopped: false };
    };
    let Some(paused) = interposer.paused.as_ref() else {
        return Paused { stopped: false };
    };
    // A stale answer from an earlier pause is dropped, so this wait reads this pause's answer.
    while paused.try_recv().is_ok() {}
    if !write_control(interposer.control_write, PAUSE) {
        return Paused { stopped: false };
    }
    let stopped = paused.recv_timeout(PAUSE_LIMIT).is_ok();
    Paused { stopped }
}

impl Drop for Paused {
    fn drop(&mut self) {
        if !self.stopped {
            return;
        }
        if let Some(interposer) = state().as_ref() {
            write_control(interposer.control_write, RESUME);
        }
    }
}

/// Writes one control byte, and reports whether it went.
fn write_control(fd: RawFd, byte: u8) -> bool {
    // SAFETY: `byte` lives for the call and the count is one.
    unsafe { libc::write(fd, (&byte as *const u8).cast(), 1) == 1 }
}

/// Sets the callback each report goes to, and hands it the reports that came before it.
pub fn set_report_sink(sink: Box<dyn Fn(bool) + Send>) {
    let mut slot = SINK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut pending = PENDING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for dark in pending.drain(..) {
        sink(dark);
    }
    *slot = Some(sink);
}

/// Says whether the screen follows the theme, so reports reach the key loop.
pub fn set_following(on: bool) {
    FOLLOWING.store(on, Ordering::SeqCst);
}

/// Hands one report to the callback, or keeps it until a callback is set. A report that reaches a
/// screen that does not follow is dropped.
fn deliver(dark: bool) {
    if !FOLLOWING.load(Ordering::SeqCst) {
        return;
    }
    let slot = SINK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    match slot.as_ref() {
        Some(sink) => sink(dark),
        None => PENDING
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(dark),
    }
}

/// The stdin a program that takes the terminal gets: a copy of the real terminal while an
/// interposer is installed, so the editor never reads the pseudo-terminal, and the screen's own
/// stdin otherwise.
pub fn terminal_stdin() -> std::process::Stdio {
    let Some(real) = real_fd() else {
        return std::process::Stdio::inherit();
    };
    // SAFETY: `fcntl` with `F_DUPFD_CLOEXEC` copies an open descriptor to a fresh one this function
    // owns. The child's own copy on its descriptor 0 is made by the spawn and is not close-on-exec.
    let copy = unsafe { libc::fcntl(real, libc::F_DUPFD_CLOEXEC, 3) };
    if copy < 0 {
        return std::process::Stdio::inherit();
    }
    // SAFETY: `copy` is a fresh descriptor and the `OwnedFd` is its only owner.
    std::process::Stdio::from(unsafe { OwnedFd::from_raw_fd(copy) })
}

/// Uninstalls the interposer, at most once: the copy thread ends, the real terminal goes back on
/// descriptor 0 and the pseudo-terminal closes. The panic hook calls it too, so it never waits on a
/// lock a panic left held, and it never joins the thread it runs on.
pub fn uninstall() {
    let taken = match STATE.try_lock() {
        Ok(mut guard) => guard.take(),
        Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner().take(),
        Err(std::sync::TryLockError::WouldBlock) => return,
    };
    let Some(mut interposer) = taken else {
        return;
    };
    if let Some(thread) = interposer.thread.take() {
        write_control(interposer.control_write, QUIT);
        if thread.thread().id() != std::thread::current().id() {
            let _ = thread.join();
        }
    }
    REAL.store(-1, Ordering::SeqCst);
    // Closing a pseudo-terminal slave waits until its output queue has drained to the master, and
    // with the copy thread gone nothing reads the master any more, so a byte left there would hold
    // the close below in the kernel for good. Both queues are emptied first.
    // SAFETY: descriptor 0 is the open slave; `tcflush` discards its queues and touches no memory,
    // and `dup2` then points descriptor 0 at the real terminal again.
    unsafe {
        libc::tcflush(0, libc::TCIOFLUSH);
        libc::dup2(interposer.real, 0);
    }
    for fd in [
        interposer.real,
        interposer.master,
        interposer.control_read,
        interposer.control_write,
    ] {
        close(fd);
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        uninstall();
    }
}

/// The copy thread: reads the real terminal, takes the reports out and writes every other byte to
/// the master, holding a report prefix no longer than its hold. It answers the control pipe at every
/// turn, so a pause or the end never waits on a read or a full master.
fn copy(real: RawFd, master: RawFd, control: RawFd, said: &Sender<()>) {
    let mut filter = Filter::default();
    let mut out: Vec<u8> = Vec::new();
    let mut reports: Vec<bool> = Vec::new();
    let mut buffer = [0u8; READ_SIZE];
    let mut reading = true;
    let mut paused = false;
    let mut held_since: Option<Instant> = None;
    loop {
        let wait = match (paused, filter.hold(), held_since) {
            (false, Some(limit), Some(since)) => {
                let left = limit.saturating_sub(since.elapsed());
                i32::try_from(left.as_micros().div_ceil(1000)).unwrap_or(i32::MAX)
            }
            _ => -1,
        };
        let mut asked = [
            libc::pollfd {
                fd: control,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: if reading && !paused { real } else { -1 },
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: master,
                // Whatever the slave writes is read and dropped, so its output queue never fills:
                // a slave whose queue holds bytes nobody reads cannot be closed.
                events: libc::POLLIN | if out.is_empty() { 0 } else { libc::POLLOUT },
                revents: 0,
            },
        ];
        // SAFETY: `asked` is three live `pollfd`s and the count says three. A negative descriptor
        // is skipped by `poll`.
        let ready = unsafe { libc::poll(asked.as_mut_ptr(), 3, wait) };
        if ready < 0 {
            if last_error().kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return;
        }
        if asked[0].revents & libc::POLLIN != 0 {
            let mut byte = 0u8;
            // SAFETY: `byte` is live and the count is one.
            let got = unsafe { libc::read(control, (&mut byte as *mut u8).cast(), 1) };
            match (got, byte) {
                (1, PAUSE) => {
                    // The held bytes were typed before the pause, so they go to the screen.
                    filter.flush(&mut out);
                    held_since = None;
                    paused = true;
                    let _ = said.send(());
                }
                (1, RESUME) => paused = false,
                (1, QUIT) | (0, _) => return,
                _ => {}
            }
        }
        let gone = libc::POLLIN | libc::POLLHUP | libc::POLLERR | libc::POLLNVAL;
        if reading && !paused && asked[1].revents & gone != 0 {
            // SAFETY: the buffer is live and the count is its own length.
            let got = unsafe { libc::read(real, buffer.as_mut_ptr().cast(), buffer.len()) };
            if got > 0 {
                filter.feed(&buffer[..got as usize], &mut out, &mut reports);
                for dark in reports.drain(..) {
                    deliver(dark);
                }
            } else if got == 0
                || !matches!(
                    last_error().kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
                )
            {
                // A hang-up: the master stays open, so crossterm's reader never spins on a closed
                // slave, and the screen's own watch sees the record.
                filter.flush(&mut out);
                reading = false;
                CLOSED.store(true, Ordering::SeqCst);
            }
        }
        match (filter.hold(), held_since) {
            (None, _) => held_since = None,
            (Some(_), None) => held_since = Some(Instant::now()),
            (Some(limit), Some(since)) if !paused && since.elapsed() >= limit => {
                filter.flush(&mut out);
                held_since = None;
            }
            _ => {}
        }
        if asked[2].revents & libc::POLLIN != 0 {
            let mut sink = [0u8; READ_SIZE];
            // SAFETY: `sink` is live and the count is its own length. The master does not block.
            unsafe {
                libc::read(master, sink.as_mut_ptr().cast(), sink.len());
            }
        }
        if !out.is_empty() {
            // SAFETY: `out` is live and the count is its own length. The master does not block.
            let wrote = unsafe { libc::write(master, out.as_ptr().cast(), out.len()) };
            if wrote > 0 {
                out.drain(..wrote as usize);
            }
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Reports that arrive before the key loop sets its callback are kept and handed to it in
    /// order, and later reports go to it at once. A report while the screen does not follow is
    /// dropped.
    #[test]
    fn reports_before_the_sink_reach_it_in_order() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        *SINK.lock().unwrap() = None;
        PENDING.lock().unwrap().clear();
        set_following(false);
        deliver(true);
        set_following(true);
        deliver(false);
        deliver(true);
        let (tx, rx) = std::sync::mpsc::channel();
        set_report_sink(Box::new(move |dark| {
            let _ = tx.send(dark);
        }));
        deliver(false);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), vec![false, true, false]);
        set_following(false);
        *SINK.lock().unwrap() = None;
    }

    /// Without an installed interposer every call is a no-op: no real descriptor, no pause, raw
    /// mode untouched and the editor inheriting the screen's own stdin.
    #[test]
    fn without_an_interposer_nothing_changes() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        assert_eq!(real_fd(), None);
        assert!(!pause().stopped);
        assert!(set_real_raw(true).is_ok());
        sync_size();
        uninstall();
        assert!(start().is_err());
    }

    /// The pseudo-terminal's two ends are close-on-exec, so no child the screen starts holds one.
    #[test]
    fn the_pair_is_close_on_exec() {
        // `ptsname` keeps one buffer per process, so the cases that open a pair run alone.
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (master, slave) = open_pair().expect("a pseudo-terminal opens");
        for fd in [master, slave] {
            // SAFETY: `fcntl` reads the descriptor flags of an open descriptor.
            let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
            assert_ne!(flags & libc::FD_CLOEXEC, 0, "descriptor {fd} is inherited");
            close(fd);
        }
    }

    /// The copy thread takes a report out, passes the keys around it to the master in order, holds
    /// a lone escape no longer than its hold, pauses without reading and ends on the quit byte.
    #[test]
    fn the_copy_thread_filters_holds_pauses_and_ends() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (master, slave) = open_pair().expect("a pseudo-terminal opens");
        let mut raw: libc::termios = unsafe { std::mem::zeroed() };
        // SAFETY: `slave` is open and `raw` is live for both calls.
        unsafe {
            libc::tcgetattr(slave, &mut raw);
            libc::cfmakeraw(&mut raw);
            libc::tcsetattr(slave, libc::TCSANOW, &raw);
        }
        non_blocking(master);
        let mut source = [0 as libc::c_int; 2];
        let mut control = [0 as libc::c_int; 2];
        // SAFETY: each array is two live integers, which `pipe` fills.
        unsafe {
            assert_eq!(libc::pipe(source.as_mut_ptr()), 0);
            assert_eq!(libc::pipe(control.as_mut_ptr()), 0);
        }
        let write = |fd: RawFd, bytes: &[u8]| {
            // SAFETY: `bytes` lives for the call and the count is its own length.
            let wrote = unsafe { libc::write(fd, bytes.as_ptr().cast(), bytes.len()) };
            assert_eq!(wrote, bytes.len() as isize);
        };
        let read_slave = |want: usize, limit: Duration| -> Vec<u8> {
            let mut got = Vec::new();
            let started = Instant::now();
            while got.len() < want && started.elapsed() < limit {
                let mut chunk = [0u8; 64];
                let mut asked = libc::pollfd {
                    fd: slave,
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: one live `pollfd`, and a live buffer whose length is passed.
                unsafe {
                    if libc::poll(&mut asked, 1, 50) > 0 {
                        let n = libc::read(slave, chunk.as_mut_ptr().cast(), chunk.len());
                        if n > 0 {
                            got.extend_from_slice(&chunk[..n as usize]);
                        }
                    }
                }
            }
            got
        };
        *SINK.lock().unwrap() = None;
        PENDING.lock().unwrap().clear();
        let (tx, rx) = std::sync::mpsc::channel();
        set_report_sink(Box::new(move |dark| {
            let _ = tx.send(dark);
        }));
        set_following(true);
        let (said, paused) = std::sync::mpsc::channel();
        let (src, ctl) = (source[0], control[0]);
        let thread = std::thread::spawn(move || copy(src, master, ctl, &said));

        write(source[1], b"ab\x1b[?997;2ncd");
        assert_eq!(read_slave(4, Duration::from_secs(2)), b"abcd");
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)), Ok(false));

        let started = Instant::now();
        write(source[1], b"\x1b");
        assert_eq!(read_slave(1, Duration::from_secs(2)), b"\x1b");
        assert!(
            started.elapsed() >= ESC_HOLD,
            "the lone escape was not held"
        );

        write(source[1], b"\x1b[?99");
        std::thread::sleep(Duration::from_millis(120));
        write(source[1], b"7;1nq");
        assert_eq!(read_slave(1, Duration::from_secs(2)), b"q");
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)), Ok(true));

        write(control[1], &[PAUSE]);
        assert_eq!(paused.recv_timeout(Duration::from_secs(2)), Ok(()));
        write(source[1], b"zz");
        assert!(
            read_slave(1, Duration::from_millis(200)).is_empty(),
            "the paused thread read a byte"
        );
        write(control[1], &[RESUME]);
        assert_eq!(read_slave(2, Duration::from_secs(2)), b"zz");

        write(control[1], &[QUIT]);
        thread.join().expect("the copy thread ends");
        for fd in [master, slave, source[0], source[1], control[0], control[1]] {
            close(fd);
        }
        set_following(false);
        *SINK.lock().unwrap() = None;
    }
}
