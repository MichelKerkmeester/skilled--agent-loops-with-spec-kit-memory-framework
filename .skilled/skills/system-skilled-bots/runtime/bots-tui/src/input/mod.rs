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

/// The longest the bytes after a released lone escape wait for crossterm to read the escape. Its
/// reader takes a byte within a millisecond when the key loop is idle, so this bound only matters
/// when the screen is busy, and it stays well under a frame.
const ESC_SETTLE: Duration = Duration::from_millis(10);

/// The longest raw mode waits for the interposer's state, which a pause holds for at most its own
/// limit.
const RAW_LOCK_LIMIT: Duration = Duration::from_millis(1500);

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
    /// Whether the pause byte reached the copy thread's pipe, answered in time or not.
    written: bool,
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
        .spawn(move || copy(real, master, 0, control, &said))?;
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
    // The panic hook turns raw mode off too, and the panic may have come while this thread held
    // the lock, so the wait for it is bounded rather than a plain `lock`.
    let started = Instant::now();
    let guard = loop {
        match STATE.try_lock() {
            Ok(guard) => break guard,
            Err(std::sync::TryLockError::Poisoned(poisoned)) => break poisoned.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) if started.elapsed() < RAW_LOCK_LIMIT => {
                std::thread::sleep(Duration::from_millis(1));
            }
            Err(std::sync::TryLockError::WouldBlock) => {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "the interposer's state stayed locked",
                ));
            }
        }
    };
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
        return Paused { written: false };
    };
    let Some(answers) = interposer.paused.as_ref() else {
        return Paused { written: false };
    };
    Paused {
        written: pause_on(interposer.control_write, answers, PAUSE_LIMIT),
    }
}

/// Writes the pause byte and waits at most `limit` for the thread's answer. It reports whether
/// the byte was written.
fn pause_on(control: RawFd, answers: &Receiver<()>, limit: Duration) -> bool {
    // A stale answer from an earlier pause is dropped, so this wait reads this pause's answer.
    while answers.try_recv().is_ok() {}
    if !write_control(control, PAUSE) {
        return false;
    }
    let _ = answers.recv_timeout(limit);
    true
}

/// Ends one pause: the resume byte goes out after every pause byte that was written.
fn resume_on(control: RawFd, written: bool) {
    // A pause the thread answered late still reaches it, so the resume follows every pause byte
    // written, and a resume to a running thread changes nothing.
    if written {
        write_control(control, RESUME);
    }
}

impl Drop for Paused {
    fn drop(&mut self) {
        if let Some(interposer) = state().as_ref() {
            resume_on(interposer.control_write, self.written);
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
    empty_queues(0);
    // SAFETY: both descriptors are open; `dup2` points descriptor 0 at the real terminal again.
    unsafe {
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

/// Says whether an interposer is installed.
#[cfg(test)]
pub(crate) fn installed() -> bool {
    STATE
        .try_lock()
        .map(|guard| guard.is_some())
        .unwrap_or(true)
}

/// Installs a stand-in with no pseudo-terminal and no thread, for the restore cases: its real
/// terminal is a copy of descriptor 0, so putting it back changes nothing, and its other ends are
/// pipes.
#[cfg(test)]
pub(crate) fn install_stand_in() -> bool {
    let mut pipe = [0 as libc::c_int; 2];
    let mut control = [0 as libc::c_int; 2];
    // SAFETY: each array is two live integers, which `pipe` fills; `fcntl` copies descriptor 0 to
    // a fresh one; `termios` is a plain C struct, so zeroed memory is a valid value.
    let (real, cooked) = unsafe {
        if libc::pipe(pipe.as_mut_ptr()) != 0 || libc::pipe(control.as_mut_ptr()) != 0 {
            return false;
        }
        close(pipe[1]);
        (libc::fcntl(0, libc::F_DUPFD_CLOEXEC, 3), std::mem::zeroed())
    };
    if real < 0 {
        return false;
    }
    *state() = Some(Interposer {
        real,
        master: pipe[0],
        cooked,
        control_read: control[0],
        control_write: control[1],
        thread: None,
        paused: None,
    });
    true
}

/// Discards both queues of a pseudo-terminal slave, so a close has nothing left to drain.
fn empty_queues(slave: RawFd) {
    // SAFETY: `tcflush` discards the queues of an open terminal descriptor and touches no memory.
    unsafe {
        libc::tcflush(slave, libc::TCIOFLUSH);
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
fn copy(real: RawFd, master: RawFd, slave: RawFd, control: RawFd, said: &Sender<()>) {
    let mut filter = Filter::default();
    let mut out: Vec<u8> = Vec::new();
    let mut reports: Vec<bool> = Vec::new();
    let mut buffer = [0u8; READ_SIZE];
    let mut reading = true;
    let mut paused = false;
    let mut held_since: Option<Instant> = None;
    // Where in `out` a released lone escape ends, and until when the bytes after one written wait
    // for crossterm to read it.
    let mut cuts: Vec<usize> = Vec::new();
    let mut settling: Option<Instant> = None;
    loop {
        if settling.is_some_and(|until| Instant::now() >= until || !readable(slave)) {
            settling = None;
        }
        let wait = match (paused, filter.hold(), held_since) {
            (false, Some(limit), Some(since)) => {
                let left = limit.saturating_sub(since.elapsed());
                i32::try_from(left.as_micros().div_ceil(1000)).unwrap_or(i32::MAX)
            }
            _ => -1,
        };
        let wait = if settling.is_some() && !out.is_empty() {
            if wait < 0 {
                1
            } else {
                wait.min(1)
            }
        } else {
            wait
        };
        let writing = !out.is_empty() && settling.is_none();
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
                events: libc::POLLIN | if writing { libc::POLLOUT } else { 0 },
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
                    // A held lone escape was typed before the pause, so it goes to the screen. A
                    // report prefix is dropped: its tail goes to the program that has the terminal
                    // next, and crossterm would wait on it.
                    filter.ready_for_pause(&mut out);
                    cuts.extend(filter.take_cuts());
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
                cuts.extend(filter.take_cuts());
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
                cuts.extend(filter.take_cuts());
                reading = false;
                CLOSED.store(true, Ordering::SeqCst);
            }
        }
        match (filter.hold(), held_since) {
            (None, _) => held_since = None,
            (Some(_), None) => held_since = Some(Instant::now()),
            (Some(limit), Some(since)) if !paused && since.elapsed() >= limit => {
                filter.flush(&mut out);
                cuts.extend(filter.take_cuts());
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
        if !out.is_empty() && settling.is_none() {
            // A released lone escape goes in a write of its own, and the bytes after it wait until
            // crossterm has read it, so its parser sees the Esc key and not the start of one
            // sequence with the next.
            let upto = cuts.first().copied().unwrap_or(out.len()).min(out.len());
            // SAFETY: `out` is live and the count is at most its length. The master does not block.
            let wrote = unsafe { libc::write(master, out.as_ptr().cast(), upto) };
            if wrote > 0 {
                let wrote = wrote as usize;
                out.drain(..wrote);
                for cut in &mut cuts {
                    *cut = cut.saturating_sub(wrote);
                }
                if cuts.first() == Some(&0) {
                    cuts.remove(0);
                    settling = Some(Instant::now() + ESC_SETTLE);
                }
            }
        }
    }
}

/// Whether a descriptor has bytes to read now, without reading them.
fn readable(fd: RawFd) -> bool {
    let mut asked = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one live `pollfd`; a zero timeout asks what is ready now.
    unsafe { libc::poll(&mut asked, 1, 0) > 0 && asked.revents & libc::POLLIN != 0 }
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
        assert!(!pause().written);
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
        let thread = std::thread::spawn(move || copy(src, master, slave, ctl, &said));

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

    /// A copy thread on a fresh pseudo-terminal pair, fed through a pipe, for the cases below.
    struct Rig {
        master: RawFd,
        slave: RawFd,
        source: [RawFd; 2],
        control: [RawFd; 2],
        answers: Receiver<()>,
        thread: Option<JoinHandle<()>>,
    }

    impl Rig {
        /// Opens the pair raw, makes the pipes and starts the copy thread.
        fn start() -> Rig {
            let (master, slave) = open_pair().expect("a pseudo-terminal opens");
            // SAFETY: `termios` is a plain C struct; zeroed memory is a valid value to fill.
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
            let (said, answers) = std::sync::mpsc::channel();
            let (src, ctl) = (source[0], control[0]);
            let thread = std::thread::spawn(move || copy(src, master, slave, ctl, &said));
            Rig {
                master,
                slave,
                source,
                control,
                answers,
                thread: Some(thread),
            }
        }

        /// Types bytes on the real terminal's side.
        fn type_bytes(&self, bytes: &[u8]) {
            let mut at = 0;
            while at < bytes.len() {
                // SAFETY: the rest of `bytes` lives for the call and the count is its length.
                let wrote = unsafe {
                    libc::write(
                        self.source[1],
                        bytes[at..].as_ptr().cast(),
                        bytes.len() - at,
                    )
                };
                assert!(wrote > 0, "the source pipe refused a write");
                at += wrote as usize;
            }
        }

        /// Sends one control byte.
        fn control(&self, byte: u8) {
            assert!(write_control(self.control[1], byte));
        }

        /// What crossterm would read on the slave: up to `want` bytes within `limit`.
        fn read_slave(&self, want: usize, limit: Duration) -> Vec<u8> {
            let mut got = Vec::new();
            let started = Instant::now();
            while got.len() < want && started.elapsed() < limit {
                let mut chunk = [0u8; 4096];
                let mut asked = libc::pollfd {
                    fd: self.slave,
                    events: libc::POLLIN,
                    revents: 0,
                };
                // SAFETY: one live `pollfd`, and a live buffer whose length is passed.
                unsafe {
                    if libc::poll(&mut asked, 1, 20) > 0 {
                        let n = libc::read(self.slave, chunk.as_mut_ptr().cast(), chunk.len());
                        if n > 0 {
                            got.extend_from_slice(&chunk[..n as usize]);
                        }
                    }
                }
            }
            got
        }
    }

    impl Drop for Rig {
        fn drop(&mut self) {
            write_control(self.control[1], QUIT);
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
            for fd in [
                self.master,
                self.slave,
                self.source[0],
                self.source[1],
                self.control[0],
                self.control[1],
            ] {
                close(fd);
            }
            set_following(false);
            *SINK.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        }
    }

    /// A report prefix held when a pause comes is dropped: its tail goes to the program that holds
    /// the terminal, and passed on with the next key it would leave crossterm waiting for a final
    /// byte and losing every key in between.
    #[test]
    fn a_pause_drops_a_held_report_prefix() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let rig = Rig::start();
        rig.type_bytes(b"\x1b[?99");
        std::thread::sleep(Duration::from_millis(50));
        rig.control(PAUSE);
        assert_eq!(rig.answers.recv_timeout(Duration::from_secs(2)), Ok(()));
        assert!(
            rig.read_slave(1, Duration::from_millis(200)).is_empty(),
            "the pause passed a held report prefix to crossterm"
        );
        // The report's tail went to the program that held the terminal, so the first keys after
        // the resume must reach crossterm alone.
        rig.control(RESUME);
        rig.type_bytes(b"zab");
        assert_eq!(
            rig.read_slave(3, Duration::from_secs(2)),
            b"zab",
            "a prefix held across the pause reached crossterm with the next keys"
        );
    }

    /// A paste far larger than the pseudo-terminal's input queue, escapes inside it, reaches the
    /// slave byte for byte while crossterm reads it.
    #[test]
    fn a_paste_bigger_than_the_input_queue_passes_whole() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let rig = Rig::start();
        let mut paste = b"\x1b[200~".to_vec();
        for line in 0..4096 {
            paste.extend_from_slice(
                format!("line {line:05} \x1b[A \x1b\x1b[?997;1n ok\n").as_bytes(),
            );
        }
        paste.extend_from_slice(b"\x1b[201~");
        assert!(paste.len() > 64 * 1024);
        let feed = paste.clone();
        let writer = {
            let fd = rig.source[1];
            std::thread::spawn(move || {
                let mut at = 0;
                while at < feed.len() {
                    // SAFETY: the rest of `feed` lives for the call and the count is its length.
                    let wrote =
                        unsafe { libc::write(fd, feed[at..].as_ptr().cast(), feed.len() - at) };
                    assert!(wrote > 0);
                    at += wrote as usize;
                }
            })
        };
        let got = rig.read_slave(paste.len(), Duration::from_secs(20));
        writer.join().expect("the writer ends");
        assert_eq!(got.len(), paste.len(), "the paste arrived short");
        assert!(got == paste, "the paste arrived changed");
    }

    /// The copy thread alone keeps the slave's output queue empty: a writer on the slave never
    /// finds it full, however much it writes, because the thread reads and drops it.
    #[test]
    fn the_copy_thread_drains_what_the_slave_writes() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let rig = Rig::start();
        // SAFETY: `fcntl` copies an open descriptor to a fresh one this test owns.
        let writer = unsafe { libc::fcntl(rig.slave, libc::F_DUPFD_CLOEXEC, 3) };
        non_blocking(writer);
        let block = [b'x'; 1024];
        let mut wrote = 0usize;
        let started = Instant::now();
        while wrote < 64 * 1024 {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "the slave's output queue filled after {wrote} bytes: nothing drains it"
            );
            // SAFETY: `block` is live and the count is its own length.
            let n = unsafe { libc::write(writer, block.as_ptr().cast(), block.len()) };
            if n > 0 {
                wrote += n as usize;
            } else {
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        close(writer);
    }

    /// The restore's emptying alone leaves the slave nothing a close would wait for. On macOS the
    /// slave keeps an output queue that a close drains, so the bytes nobody read must be gone
    /// afterwards. A Linux slave keeps no such queue: its writes land in the master's read buffer,
    /// which a flush on the slave leaves alone, and its close never waits for a reader. There the
    /// close itself must return promptly, and it runs on a helper thread so a hang fails the case
    /// instead of holding the suite.
    #[test]
    fn emptying_the_queues_leaves_a_close_nothing_to_wait_for() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (master, slave) = open_pair().expect("a pseudo-terminal opens");
        // SAFETY: `termios` is a plain C struct; zeroed memory is a valid value to fill.
        let mut raw: libc::termios = unsafe { std::mem::zeroed() };
        // The master is readable while the slave's output queue holds bytes. `FIONREAD` on a macOS
        // master reads 0 even then, so readiness is asked instead.
        let pending = readable;
        // SAFETY: `slave` is open and `raw` is live; the write's bytes live for the call.
        unsafe {
            libc::tcgetattr(slave, &mut raw);
            libc::cfmakeraw(&mut raw);
            libc::tcsetattr(slave, libc::TCSANOW, &raw);
            assert_eq!(libc::write(slave, b"leftover".as_ptr().cast(), 8), 8);
        }
        std::thread::sleep(Duration::from_millis(20));
        assert!(
            pending(master),
            "the write left nothing in the slave's output queue"
        );
        empty_queues(slave);
        if cfg!(target_os = "macos") {
            assert!(
                !pending(master),
                "the slave's output queue still holds bytes"
            );
            close(slave);
        } else {
            let (closed, done) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                close(slave);
                let _ = closed.send(());
            });
            assert!(
                done.recv_timeout(Duration::from_secs(2)).is_ok(),
                "closing the slave still waited after its queues were emptied"
            );
        }
        close(master);
    }

    /// A pause whose answer comes after the limit is still followed by a resume, so the copy
    /// thread never stays paused and the keys typed after it reach crossterm.
    #[test]
    fn a_late_pause_answer_is_still_followed_by_a_resume() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let rig = Rig::start();
        let written = pause_on(rig.control[1], &rig.answers, Duration::ZERO);
        assert!(written);
        std::thread::sleep(Duration::from_millis(50));
        resume_on(rig.control[1], written);
        rig.type_bytes(b"z");
        assert_eq!(
            rig.read_slave(1, Duration::from_secs(2)),
            b"z",
            "the copy thread stayed paused after a late answer"
        );
    }
}
