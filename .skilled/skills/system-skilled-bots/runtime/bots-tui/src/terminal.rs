// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Guard
// ───────────────────────────────────────────────────────────────────

//! The terminal guard and the signal handling.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::io::IsTerminal as _;
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The live guard's modes and its restored flag, so the panic hook can reach them.
// One static holds both halves, so the panic hook reads them under a single lock.
#[allow(clippy::type_complexity)]
static ACTIVE: Mutex<Option<(Arc<dyn Modes>, Arc<AtomicBool>)>> = Mutex::new(None);

/// Guards the one-time panic hook install.
static HOOK: Once = Once::new();

/// Whether stdout is a terminal, filled on the first frame that brackets a draw.
static STDOUT_TERMINAL: OnceLock<bool> = OnceLock::new();

/// Whether the installed guard captures the mouse, so every leave turns capture off and a return
/// from a suspend turns it on again. Without `--mouse` it stays false and capture is never on.
static MOUSE: AtomicBool = AtomicBool::new(false);
/// Whether the installed guard turned colour-scheme reports on, so every leave turns them off and
/// a return turns them on again. Off unless the screen follows the terminal's theme.
static SCHEME: AtomicBool = AtomicBool::new(false);
/// Whether the installed guard turned focus reports on, so every leave turns them off and a return
/// turns them on again. A report reaching a shell or an editor after the screen left would type
/// `ESC [ I` into it, so the flag is undone on the same paths as mouse capture.
static FOCUS: AtomicBool = AtomicBool::new(false);
/// Whether a frame's bracket is open, so a leave that interrupts a draw closes it first and a clean
/// leave writes no stray close.
static SYNC_OPEN: AtomicBool = AtomicBool::new(false);
/// The termination signal the handler recorded, or 0 when none is pending.
static SIGNAL: AtomicI32 = AtomicI32::new(0);

/// The start of the terminal's answer: the background colour, then the primary device attributes.
/// Every terminal answers the second query, so its reply marks the end of what the terminal will
/// say about a start and the read can stop there instead of waiting out the whole window.
pub const BG_QUERY: &[u8] = b"\x1b]11;?\x1b\\\x1b[c";

/// How long the start-up query waits for the terminal's answers, counted from the write.
pub const BG_WINDOW: Duration = Duration::from_millis(200);

/// The escape that opens a background colour reply, which is the one the query asks for.
const BG_REPLY_PREFIX: &[u8] = b"\x1b]11;rgb:";

/// The sequence that turns the terminal's colour-scheme reports, mode 2031, on.
pub const SCHEME_REPORTS_ON: &[u8] = b"\x1b[?2031h";

/// The sequence that turns the terminal's colour-scheme reports off.
pub const SCHEME_REPORTS_OFF: &[u8] = b"\x1b[?2031l";

/// The escape that opens a primary device attributes reply, which closes what a start will hear.
const DA_REPLY_PREFIX: &[u8] = b"\x1b[?";

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// One terminal mode the guard turns on and off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Raw input, so a key arrives without a line ending.
    Raw,
    /// The alternate screen, so the shell's scrollback survives.
    AlternateScreen,
    /// Bracketed paste, so a paste arrives as one event.
    BracketedPaste,
    /// Disambiguated keys, so a terminal that supports them reports Shift+Enter apart from Enter.
    /// A terminal that does not ignores both the push and the pop.
    KeyboardEnhancement,
    /// The hidden cursor.
    CursorHidden,
    /// The terminal's own title, saved on entry and restored on exit.
    Title,
    /// Mouse capture, so the wheel and a click arrive as events. On only under `--mouse`.
    MouseCapture,
    /// Synchronized output, opened before a frame is drawn and closed after it, so the terminal
    /// shows the frame whole rather than half painted.
    SyncUpdate,
    /// Colour-scheme reports, mode 2031, so the terminal says when it switches between light and
    /// dark. On only while the screen follows the terminal's theme.
    ColorSchemeReports,
    /// Focus reports, mode 1004, so the terminal says when its window or pane gains or loses
    /// focus. A terminal that does not support them ignores both sequences and never reports.
    FocusChange,
}

/// The terminal mode calls the guard makes.
pub trait Modes: Send + Sync {
    /// Turns one mode on or off.
    fn set(&self, mode: Mode, on: bool) -> std::io::Result<()>;
}

/// The production mode calls, made through crossterm.
pub struct CrosstermModes;

/// Restores every mode it turned on, once, however the loop leaves.
pub struct Guard {
    modes: Arc<dyn Modes>,
    restored: Arc<AtomicBool>,
}

/// Opens and closes the synchronized-output bracket around one frame. It holds its own handle on
/// the modes, so a draw never holds the guard's lock and the panic hook can always take it.
#[derive(Clone)]
pub struct Bracket {
    modes: Arc<dyn Modes>,
}

/// How a start-up read of the terminal's answers ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryEnd {
    /// A device attributes reply arrived, so the terminal has said everything it will say.
    Answered,
    /// The window ended with no device attributes reply.
    TimedOut,
    /// The window ended after a reply escape that no terminator followed.
    TimedOutInsideReply,
}

/// What one start-up read of the terminal's answers found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BgReply {
    /// The page colour the terminal reported, when it reported one.
    pub page: Option<(u8, u8, u8)>,
    /// How the read ended.
    pub end: QueryEnd,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Whether stdout is a terminal, asked of the operating system once because stdout does not change
/// what it is while the screen runs, so one answer serves every frame instead of a check per frame.
fn stdout_is_terminal() -> bool {
    *STDOUT_TERMINAL.get_or_init(|| std::io::stdout().is_terminal())
}

/// Writes one end of a frame's synchronized-output bracket to `out`. Nothing is written to a stream
/// that is not a terminal, because a pipe or a file would keep the bracket bytes as text.
///
/// The open is queued, so it rides in the frame's own flush rather than paying a flush of its own.
/// The close is executed, so it flushes and the terminal shows the frame the open held.
fn write_sync_bracket(
    out: &mut impl std::io::Write,
    on: bool,
    terminal: bool,
) -> std::io::Result<()> {
    // A pipe or a file would keep the bracket bytes as text.
    if !terminal {
        return Ok(());
    }
    if on {
        crossterm::queue!(out, crossterm::terminal::BeginSynchronizedUpdate)
    } else {
        crossterm::execute!(out, crossterm::terminal::EndSynchronizedUpdate)
    }
}

impl Modes for CrosstermModes {
    fn set(&self, mode: Mode, on: bool) -> std::io::Result<()> {
        match (mode, on) {
            // crossterm sets raw mode on descriptor 0, which is the interposer's pseudo-terminal
            // while the screen follows the theme, so the real terminal behind it is set too.
            (Mode::Raw, true) => {
                crossterm::terminal::enable_raw_mode()?;
                crate::input::set_real_raw(true)
            }
            (Mode::Raw, false) => {
                let slave = crossterm::terminal::disable_raw_mode();
                let real = crate::input::set_real_raw(false);
                slave.and(real)
            }
            (Mode::AlternateScreen, true) => {
                crossterm::execute!(std::io::stdout(), crossterm::terminal::EnterAlternateScreen)
            }
            (Mode::AlternateScreen, false) => {
                crossterm::execute!(std::io::stdout(), crossterm::terminal::LeaveAlternateScreen)
            }
            (Mode::BracketedPaste, true) => {
                crossterm::execute!(std::io::stdout(), crossterm::event::EnableBracketedPaste)
            }
            (Mode::BracketedPaste, false) => {
                crossterm::execute!(std::io::stdout(), crossterm::event::DisableBracketedPaste)
            }
            (Mode::KeyboardEnhancement, true) => crossterm::execute!(
                std::io::stdout(),
                crossterm::event::PushKeyboardEnhancementFlags(
                    crossterm::event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                )
            ),
            (Mode::KeyboardEnhancement, false) => crossterm::execute!(
                std::io::stdout(),
                crossterm::event::PopKeyboardEnhancementFlags
            ),
            (Mode::CursorHidden, true) => {
                crossterm::execute!(std::io::stdout(), crossterm::cursor::Hide)
            }
            (Mode::CursorHidden, false) => {
                crossterm::execute!(std::io::stdout(), crossterm::cursor::Show)
            }
            // The terminal keeps the title stack itself, so the two sequences are written raw.
            (Mode::Title, true) => {
                let mut out = std::io::stdout();
                out.write_all(b"\x1b[22;0t")?;
                out.flush()
            }
            (Mode::Title, false) => {
                let mut out = std::io::stdout();
                out.write_all(b"\x1b[23;0t")?;
                out.flush()
            }
            (Mode::MouseCapture, true) => {
                crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)
            }
            (Mode::MouseCapture, false) => {
                crossterm::execute!(std::io::stdout(), crossterm::event::DisableMouseCapture)
            }
            (Mode::FocusChange, true) => {
                crossterm::execute!(std::io::stdout(), crossterm::event::EnableFocusChange)
            }
            (Mode::FocusChange, false) => {
                crossterm::execute!(std::io::stdout(), crossterm::event::DisableFocusChange)
            }
            (Mode::SyncUpdate, true) => {
                write_sync_bracket(&mut std::io::stdout(), on, stdout_is_terminal())
            }
            (Mode::SyncUpdate, false) => {
                write_sync_bracket(&mut std::io::stdout(), on, stdout_is_terminal())
            }
            // crossterm has no command for mode 2031, so the two sequences are written raw.
            (Mode::ColorSchemeReports, on) => {
                let mut out = std::io::stdout();
                out.write_all(if on {
                    SCHEME_REPORTS_ON
                } else {
                    SCHEME_REPORTS_OFF
                })?;
                out.flush()
            }
        }
    }
}

/// Turns every mode off in the order that leaves the terminal usable, and ignores each error so
/// one failure cannot skip the rest.
fn leave_all(modes: &dyn Modes) {
    // A frame cut off mid-draw ends its bracket before any other mode, so the terminal shows what it
    // holds.
    if SYNC_OPEN.swap(false, Ordering::SeqCst) {
        let _ = modes.set(Mode::SyncUpdate, false);
    }
    // The reports are the last mode on, so they are the first one off, and only when they were
    // turned on, so no report reaches a shell or an editor that would type it.
    if SCHEME.load(Ordering::SeqCst) {
        let _ = modes.set(Mode::ColorSchemeReports, false);
    }
    // Focus reports go on after capture, so they go off before it, and only when they were on.
    if FOCUS.load(Ordering::SeqCst) {
        let _ = modes.set(Mode::FocusChange, false);
    }
    // Capture is on after the rest, so it goes off before them, and only when it was turned on.
    if MOUSE.load(Ordering::SeqCst) {
        let _ = modes.set(Mode::MouseCapture, false);
    }
    for mode in [
        Mode::Title,
        Mode::CursorHidden,
        Mode::KeyboardEnhancement,
        Mode::BracketedPaste,
        Mode::AlternateScreen,
        Mode::Raw,
    ] {
        let _ = modes.set(mode, false);
    }
}

/// Restores from the panic hook. `try_lock` rather than `lock` keeps a panic that interrupts a
/// restore from deadlocking on the lock that restore already holds. It reports whether the screen
/// held the terminal: `false` while the lock is held, because a stop or an editor has it then.
fn restore_active() -> bool {
    let active = match ACTIVE.try_lock() {
        Ok(active) => active,
        Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => return false,
    };
    if let Some((modes, restored)) = active.as_ref() {
        if !restored.swap(true, Ordering::SeqCst) {
            leave_all(modes.as_ref());
        }
    }
    true
}

/// The panic hook's restore: the modes go off, then the real terminal goes back on descriptor 0
/// before the previous hook prints on it. While a stop or an editor has the terminal, both are
/// left alone: crossterm's reader is registered on the pseudo-terminal, and swapping descriptor 0
/// under it would leave the screen with no keys once the terminal comes back. The interposer then
/// comes out when the screen's own handle drops.
fn panic_restore() {
    if restore_active() {
        crate::input::uninstall();
    }
}

impl Guard {
    /// Turns the modes on and returns the guard that turns them off.
    ///
    /// # Errors
    ///
    /// Returns an error when a mode cannot be turned on or the signal handler cannot be installed.
    pub fn install(modes: Arc<dyn Modes>) -> std::io::Result<Guard> {
        Guard::install_with(modes, false)
    }

    /// Turns the modes on, and mouse capture too when `mouse` is set, and returns the guard that
    /// turns them all off.
    ///
    /// # Errors
    ///
    /// Returns an error when a mode cannot be turned on or the signal handler cannot be installed.
    pub fn install_with(modes: Arc<dyn Modes>, mouse: bool) -> std::io::Result<Guard> {
        Guard::install_following(modes, mouse, false)
    }

    /// Turns the modes on as `install_with` does, and colour-scheme reports last when `scheme` is
    /// set, and returns the guard that turns them all off.
    ///
    /// # Errors
    ///
    /// Returns an error when a mode cannot be turned on or the signal handler cannot be installed.
    pub fn install_following(
        modes: Arc<dyn Modes>,
        mouse: bool,
        scheme: bool,
    ) -> std::io::Result<Guard> {
        Guard::install_reporting(modes, mouse, false, scheme)
    }

    /// Turns the modes on as `install_following` does, and focus reports after mouse capture when
    /// `focus` is set, and returns the guard that turns them all off.
    ///
    /// Focus reports sit between capture and the scheme reports, so the scheme reports stay the
    /// last mode on and the first one off.
    ///
    /// # Errors
    ///
    /// Returns an error when a mode cannot be turned on or the signal handler cannot be installed.
    pub fn install_reporting(
        modes: Arc<dyn Modes>,
        mouse: bool,
        focus: bool,
        scheme: bool,
    ) -> std::io::Result<Guard> {
        MOUSE.store(false, Ordering::SeqCst);
        FOCUS.store(false, Ordering::SeqCst);
        SCHEME.store(false, Ordering::SeqCst);
        SYNC_OPEN.store(false, Ordering::SeqCst);
        for mode in [
            Mode::Raw,
            Mode::AlternateScreen,
            Mode::BracketedPaste,
            Mode::KeyboardEnhancement,
            Mode::CursorHidden,
            Mode::Title,
        ] {
            if let Err(error) = modes.set(mode, true) {
                leave_all(modes.as_ref());
                return Err(error);
            }
        }
        if mouse {
            MOUSE.store(true, Ordering::SeqCst);
            if let Err(error) = modes.set(Mode::MouseCapture, true) {
                leave_all(modes.as_ref());
                MOUSE.store(false, Ordering::SeqCst);
                return Err(error);
            }
        }
        if focus {
            FOCUS.store(true, Ordering::SeqCst);
            if let Err(error) = modes.set(Mode::FocusChange, true) {
                leave_all(modes.as_ref());
                MOUSE.store(false, Ordering::SeqCst);
                FOCUS.store(false, Ordering::SeqCst);
                return Err(error);
            }
        }
        if scheme {
            SCHEME.store(true, Ordering::SeqCst);
            if let Err(error) = modes.set(Mode::ColorSchemeReports, true) {
                leave_all(modes.as_ref());
                MOUSE.store(false, Ordering::SeqCst);
                FOCUS.store(false, Ordering::SeqCst);
                SCHEME.store(false, Ordering::SeqCst);
                return Err(error);
            }
        }

        if let Err(error) = install_signal_handler() {
            leave_all(modes.as_ref());
            return Err(error);
        }

        let restored = Arc::new(AtomicBool::new(false));
        {
            let mut active = match ACTIVE.lock() {
                Ok(active) => active,
                Err(poisoned) => poisoned.into_inner(),
            };
            *active = Some((Arc::clone(&modes), Arc::clone(&restored)));
        }

        HOOK.call_once(|| {
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                panic_restore();
                // The previous hook runs after the restore, so the backtrace prints on a usable
                // terminal.
                previous(info);
            }));
        });

        Ok(Guard { modes, restored })
    }

    /// Returns the handle that brackets one frame's draw through the guard's modes.
    pub fn bracket(&self) -> Bracket {
        Bracket::new(Arc::clone(&self.modes))
    }

    /// Turns the modes off, at most once.
    pub fn restore(&self) {
        if !self.restored.swap(true, Ordering::SeqCst) {
            leave_all(self.modes.as_ref());
            MOUSE.store(false, Ordering::SeqCst);
            FOCUS.store(false, Ordering::SeqCst);
            SCHEME.store(false, Ordering::SeqCst);
        }

        let mut active = match ACTIVE.lock() {
            Ok(active) => active,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mine = match active.as_ref() {
            Some((_, flag)) => Arc::ptr_eq(flag, &self.restored),
            None => false,
        };
        if mine {
            *active = None;
        }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.restore();
    }
}

impl Bracket {
    /// Holds the modes one frame's bracket is written through.
    pub fn new(modes: Arc<dyn Modes>) -> Bracket {
        Bracket { modes }
    }

    /// Opens the bracket, so the terminal holds the frame's bytes until the close arrives.
    pub fn begin(&self) {
        SYNC_OPEN.store(true, Ordering::SeqCst);
        let _ = self.modes.set(Mode::SyncUpdate, true);
    }

    /// Closes the bracket, when one is open, so the terminal shows the frame it holds.
    pub fn end(&self) {
        if SYNC_OPEN.swap(false, Ordering::SeqCst) {
            let _ = self.modes.set(Mode::SyncUpdate, false);
        }
    }
}

/// Stops the whole process group so the shell that started the screen takes the terminal back,
/// and turns the modes on again on return. Reports whether it stopped anything.
///
/// The signal goes to the group rather than to this process, so a parent that started the screen,
/// such as the node launcher, stops with it and the shell gets the terminal back. The write
/// children lead their own groups, so they keep running. A screen whose group leads its own
/// session has no shell holding job control over it and the kernel would drop the stop, so such
/// a screen stops nothing and leaves every mode on. A screen that installed no guard holds no
/// mode to turn off, so it stops nothing either and a test without a terminal stays up.
pub fn suspend() -> bool {
    let active = match ACTIVE.lock() {
        Ok(active) => active,
        Err(poisoned) => poisoned.into_inner(),
    };
    let Some((modes, _)) = active.as_ref() else {
        return false;
    };
    // SAFETY: both calls take no pointer and read this process's own session and group ids only.
    let orphaned = unsafe { libc::getsid(0) == libc::getpgrp() };
    if orphaned {
        return false;
    }
    // The interposer's copy thread stops reading first, so no byte typed at the shell is taken.
    let paused = crate::input::pause();
    leave_all(modes.as_ref());
    // SAFETY: a group id of 0 names this process's own group, which installs no handler for a
    // stop signal, so the default action stops every member until the shell continues it.
    unsafe {
        libc::kill(0, libc::SIGTSTP);
    }
    enter_all(modes.as_ref());
    drop(paused);
    true
}

/// Runs `f` with the terminal handed back to the shell's own modes, as a stop does, and turns
/// every mode on again after it, so a program `f` starts on the terminal, such as an editor,
/// inherits no mode of the screen. Without an installed guard `f` simply runs.
pub fn run_outside<T>(f: impl FnOnce() -> T) -> T {
    let active = match ACTIVE.lock() {
        Ok(active) => active,
        Err(poisoned) => poisoned.into_inner(),
    };
    let Some((modes, _)) = active.as_ref() else {
        drop(active);
        return f();
    };
    // The interposer's copy thread stops reading first, so every byte typed reaches the program.
    let paused = crate::input::pause();
    leave_all(modes.as_ref());
    let out = f();
    enter_all(modes.as_ref());
    drop(paused);
    out
}

/// Turns every mode on again after a stop, capture, then focus reports, then the scheme reports
/// last, each only when the guard turned it on.
///
/// The shell may have changed the modes while the screen was stopped, so every mode is set again
/// in the order the guard installs them, and one failure cannot skip the rest.
fn enter_all(modes: &dyn Modes) {
    for mode in [
        Mode::Raw,
        Mode::AlternateScreen,
        Mode::BracketedPaste,
        Mode::KeyboardEnhancement,
        Mode::CursorHidden,
        Mode::Title,
    ] {
        let _ = modes.set(mode, true);
    }
    if MOUSE.load(Ordering::SeqCst) {
        let _ = modes.set(Mode::MouseCapture, true);
    }
    if FOCUS.load(Ordering::SeqCst) {
        let _ = modes.set(Mode::FocusChange, true);
    }
    if SCHEME.load(Ordering::SeqCst) {
        let _ = modes.set(Mode::ColorSchemeReports, true);
    }
}

/// Records the signal number and returns. It writes nothing to the terminal, because a handler
/// that wrote while the UI thread holds the output lock could deadlock.
extern "C" fn on_signal(signal: libc::c_int) {
    SIGNAL.store(signal, Ordering::SeqCst);
}

/// Installs the handler that records a termination signal.
///
/// # Errors
///
/// Returns an error when the operating system refuses to install the handler for a signal.
pub fn install_signal_handler() -> std::io::Result<()> {
    for signal in [libc::SIGTERM, libc::SIGHUP, libc::SIGINT] {
        // SAFETY: `sigaction` is a plain C struct of integers and a handler pointer, so an
        // all-zero value is a valid starting point and every field is set before the call.
        let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
        action.sa_sigaction = on_signal as usize;
        // SAFETY: `sa_mask` is a live `sigset_t` inside `action`, and `sigemptyset` writes only
        // into the pointer it is given.
        unsafe {
            libc::sigemptyset(&mut action.sa_mask);
        }
        action.sa_flags = 0;
        // SAFETY: `action` outlives the call and names a handler with the C calling convention,
        // and the null old-action pointer tells `sigaction` to write nothing back.
        let result = unsafe { libc::sigaction(signal, &action, std::ptr::null_mut()) };
        if result != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Takes the pending termination signal, when one arrived.
pub fn take_signal() -> Option<i32> {
    // Reading clears the flag, so one signal turns into one message.
    match SIGNAL.swap(0, Ordering::SeqCst) {
        0 => None,
        signal => Some(signal),
    }
}

/// Forgets an interrupt that arrived while another program held the terminal.
///
/// With raw mode off the terminal turns a typed `Ctrl+C` into an interrupt for the whole
/// foreground group, so the one meant for an editor reaches the screen too. A hang-up or a
/// terminate stays pending.
pub fn drop_interrupt() {
    let _ = SIGNAL.compare_exchange(libc::SIGINT, 0, Ordering::SeqCst, Ordering::SeqCst);
}

/// Whether the screen's keys arrive from a terminal rather than a pipe or a file.
pub fn input_is_terminal() -> bool {
    // SAFETY: `isatty` reads the flags of descriptor 0 and touches no memory.
    unsafe { libc::isatty(0) == 1 }
}

/// Whether the terminal the screen's keys arrive from has hung up.
///
/// macOS reports the hang-up only when `POLLHUP` is one of the asked-for events, so it is named in
/// `events` rather than left to `revents`. The read loop of the terminal library never ends on a
/// hang-up, so the screen has to notice it from its own watch instead of waiting for that read to
/// return.
pub fn hung_up() -> bool {
    // Behind the interposer descriptor 0 is a pseudo-terminal that never hangs up, so the real
    // terminal is asked, and the copy thread's record of its end counts too.
    if crate::input::real_closed() {
        return true;
    }
    let mut polled = libc::pollfd {
        fd: crate::input::real_fd().unwrap_or(0),
        events: libc::POLLHUP,
        revents: 0,
    };
    // SAFETY: `polled` is one live `pollfd` and the call reads and writes only it. A timeout of 0
    // asks what is ready now and returns at once.
    let ready = unsafe { libc::poll(&mut polled, 1, 0) };
    ready > 0 && polled.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
}

/// The index of `needle` in `bytes`, which is how a reply's escapes are found.
fn position_of(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    bytes
        .windows(needle.len())
        .position(|window| window == needle)
}

/// The index of the last `needle` in `bytes`, which is where the last reply opened.
fn last_position_of(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    bytes
        .windows(needle.len())
        .rposition(|window| window == needle)
}

/// One hex digit's value, or `None` for any other byte.
fn hex_value(digit: u8) -> Option<u32> {
    match digit {
        b'0'..=b'9' => Some(u32::from(digit - b'0')),
        b'a'..=b'f' => Some(u32::from(digit - b'a') + 10),
        b'A'..=b'F' => Some(u32::from(digit - b'A') + 10),
        _ => None,
    }
}

/// One colour group scaled to 8 bits.
///
/// A terminal writes a group at one of four widths, so each group is stretched over the full 8-bit
/// range at its own width before rounding, which makes `f`, `ff`, `fff` and `ffff` one colour.
fn group_value(digits: &[u8]) -> Option<u8> {
    if digits.is_empty() || digits.len() > 4 {
        return None;
    }
    let mut value = 0;
    for &digit in digits {
        value = value * 16 + hex_value(digit)?;
    }
    let full = (1u32 << (4 * digits.len())) - 1;
    u8::try_from((value * 255 + full / 2) / full).ok()
}

/// One `/` separated group of a colour reply and the bytes after it.
fn rgb_group(rest: &[u8]) -> Option<(u8, &[u8])> {
    let end = rest.iter().position(|byte| !byte.is_ascii_hexdigit())?;
    if rest.get(end) != Some(&b'/') {
        return None;
    }
    Some((group_value(&rest[..end])?, &rest[end + 1..]))
}

/// The three groups of one colour reply and the terminator after them.
///
/// A reply that names `rgba:`, writes a group as anything but one to four hex digits or carries no
/// terminator is no reply at all, so it reads as `None` rather than as a guessed colour.
fn rgb_reply(rest: &[u8]) -> Option<(u8, u8, u8)> {
    let (red, rest) = rgb_group(rest)?;
    let (green, rest) = rgb_group(rest)?;
    let end = rest.iter().position(|byte| !byte.is_ascii_hexdigit())?;
    let blue = group_value(&rest[..end])?;
    match &rest[end..] {
        [0x07, ..] | [0x1b, b'\\', ..] => Some((red, green, blue)),
        _ => None,
    }
}

/// The background colour a terminal reported at start, when the bytes hold a whole reply.
///
/// A terminal answers with an escape naming `rgb:` and three groups, then a terminator, so a reply
/// whose shape differs at all is refused instead of being read as some colour it never named.
pub fn parse_bg_reply(bytes: &[u8]) -> Option<(u8, u8, u8)> {
    let mut at = 0;
    while let Some(found) = position_of(&bytes[at..], BG_REPLY_PREFIX) {
        if let Some(page) = rgb_reply(&bytes[at + found + BG_REPLY_PREFIX.len()..]) {
            return Some(page);
        }
        at += found + 1;
    }
    None
}

/// Whether one stretch after a device attributes escape is its settings: numbers written as digits,
/// separated by ';' when there are several.
///
/// A terminal may name a single setting, such as one feature number, so a body with no separator is
/// a whole reply. Requiring a separator would leave such a terminal looking as though it never
/// answered.
fn is_device_attributes_body(body: &[u8]) -> bool {
    body.iter().any(u8::is_ascii_digit)
        && body
            .iter()
            .all(|byte| byte.is_ascii_digit() || *byte == b';')
}

/// Whether the bytes hold a primary device attributes reply.
///
/// Every terminal answers that query, so its reply is what tells the read that the terminal has
/// said everything it will say about a start.
fn holds_device_attributes(bytes: &[u8]) -> bool {
    let mut at = 0;
    while let Some(found) = position_of(&bytes[at..], DA_REPLY_PREFIX) {
        let rest = &bytes[at + found + DA_REPLY_PREFIX.len()..];
        if let Some(end) = rest.iter().position(|byte| *byte == b'c') {
            if is_device_attributes_body(&rest[..end]) {
                return true;
            }
        }
        at += found + 1;
    }
    false
}

/// Whether the last reply escape in the bytes has no terminator after it.
///
/// That shape says the window closed while a reply was still arriving, which is a different answer
/// from a terminal that said nothing at all.
fn ends_inside_reply(bytes: &[u8]) -> bool {
    let Some(start) = last_position_of(bytes, b"\x1b]") else {
        return false;
    };
    let tail = &bytes[start + 2..];
    !tail.contains(&0x07) && position_of(tail, b"\x1b\\").is_none()
}

/// What a start-up query's window collected: the page colour and how the read ended.
pub fn scan_bg_window(bytes: &[u8]) -> BgReply {
    let page = parse_bg_reply(bytes);
    let end = if holds_device_attributes(bytes) {
        QueryEnd::Answered
    } else if ends_inside_reply(bytes) {
        QueryEnd::TimedOutInsideReply
    } else {
        QueryEnd::TimedOut
    };
    BgReply { page, end }
}

/// Writes the start-up query in full, giving up at the first error so a terminal that refuses the
/// write costs no wait.
fn write_bg_query() {
    let mut written = 0;
    while written < BG_QUERY.len() {
        let rest = &BG_QUERY[written..];
        // SAFETY: `rest` is a live slice and the count is its own length, so the write reads only
        // those bytes from the pointer.
        let count = unsafe { libc::write(1, rest.as_ptr().cast(), rest.len()) };
        if count <= 0 {
            return;
        }
        written += count as usize;
    }
}

/// Asks the terminal for its background colour and reads the answers for one window.
///
/// The read stops at the device attributes reply or at the end of the window, whichever comes
/// first, and everything read by then is scanned. Bytes that are no reply are dropped on purpose: a
/// key pressed in the first moments of a start arrives here, and a start that acted on it would
/// take a key the operator meant for the screen.
pub fn query_background(window: Duration) -> BgReply {
    // The answer is read off the real terminal, which sits behind the interposer once it is in.
    let fd = crate::input::real_fd().unwrap_or(0);
    write_bg_query();
    read_window(
        window,
        |wait| {
            let mut asked = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: `asked` is one live `pollfd` and the call reads and writes only it.
            let ready = unsafe { libc::poll(&mut asked, 1, wait) };
            ready > 0
        },
        |buffer| {
            // SAFETY: `buffer` is a live slice and the count is its own length, so the read writes
            // no further than the end of that slice.
            unsafe { libc::read(fd, buffer.as_mut_ptr().cast(), buffer.len()) }
        },
    )
}

/// Reads one start-up window, stopping at the first moment the terminal has nothing more to say.
///
/// The poll and read calls come from the caller, so the shape of the read can be exercised without
/// a terminal: `poll` reports whether input is ready within the wait it was given and `read`
/// returns how many bytes it filled.
fn read_window(
    window: Duration,
    mut poll: impl FnMut(i32) -> bool,
    mut read: impl FnMut(&mut [u8]) -> isize,
) -> BgReply {
    let started = Instant::now();
    let mut buffer = [0u8; 256];
    let mut filled = 0;
    loop {
        if filled == buffer.len() || holds_device_attributes(&buffer[..filled]) {
            break;
        }
        let left = window.saturating_sub(started.elapsed());
        // `poll` takes whole milliseconds, so a window shorter than one asks for no wait and takes
        // only what the terminal has already written.
        let wait = i32::try_from(left.as_millis()).unwrap_or(i32::MAX);
        if !poll(wait) {
            break;
        }
        let count = read(&mut buffer[filled..]);
        if count <= 0 {
            break;
        }
        filled += count as usize;
    }
    scan_bg_window(&buffer[..filled])
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

/// The panic hook, `ACTIVE` and the signal flag are process-wide, so every test that touches
/// them or runs the main loop takes this lock and runs alone.
#[cfg(test)]
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Msg;

    struct RecordingModes {
        log: Mutex<Vec<(Mode, bool)>>,
        fail_on: Option<Mode>,
    }

    impl RecordingModes {
        fn new(fail_on: Option<Mode>) -> Self {
            Self {
                log: Mutex::new(Vec::new()),
                fail_on,
            }
        }

        fn entries(&self) -> Vec<(Mode, bool)> {
            self.log
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .clone()
        }

        fn offs(&self) -> Vec<(Mode, bool)> {
            self.entries().into_iter().filter(|(_, on)| !on).collect()
        }
    }

    impl Modes for RecordingModes {
        fn set(&self, mode: Mode, on: bool) -> std::io::Result<()> {
            self.log
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .push((mode, on));
            if on && self.fail_on == Some(mode) {
                return Err(std::io::Error::other("recording modes refused"));
            }
            Ok(())
        }
    }

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn clear_active() {
        let mut active = ACTIVE.lock().unwrap_or_else(|error| error.into_inner());
        *active = None;
    }

    fn six_offs() -> Vec<(Mode, bool)> {
        vec![
            (Mode::Title, false),
            (Mode::CursorHidden, false),
            (Mode::KeyboardEnhancement, false),
            (Mode::BracketedPaste, false),
            (Mode::AlternateScreen, false),
            (Mode::Raw, false),
        ]
    }

    #[test]
    fn restore_runs_on_exit() {
        let _serial = serial();
        clear_active();
        let modes = Arc::new(RecordingModes::new(None));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        let guard = Guard::install(dyn_modes).unwrap();
        drop(guard);
        assert_eq!(
            modes.entries(),
            vec![
                (Mode::Raw, true),
                (Mode::AlternateScreen, true),
                (Mode::BracketedPaste, true),
                (Mode::KeyboardEnhancement, true),
                (Mode::CursorHidden, true),
                (Mode::Title, true),
                (Mode::Title, false),
                (Mode::CursorHidden, false),
                (Mode::KeyboardEnhancement, false),
                (Mode::BracketedPaste, false),
                (Mode::AlternateScreen, false),
                (Mode::Raw, false),
            ]
        );
    }

    /// A frame's bracket goes through the modes like any other, and a leave that interrupts a draw
    /// closes it before the rest, while a return to the screen never reopens it.
    #[test]
    fn dl_03_the_bracket_goes_through_modes_and_leave_all_ends_it() {
        let _serial = serial();
        clear_active();
        let modes = Arc::new(RecordingModes::new(None));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        let guard = Guard::install(dyn_modes).unwrap();
        let bracket = guard.bracket();
        bracket.begin();
        bracket.end();
        bracket.begin();
        drop(guard);
        let mut expected = vec![
            (Mode::SyncUpdate, true),
            (Mode::SyncUpdate, false),
            (Mode::SyncUpdate, true),
            (Mode::SyncUpdate, false),
        ];
        expected.extend(six_offs());
        let entries = modes.entries();
        assert_eq!(entries[6..].to_vec(), expected, "{entries:?}");

        clear_active();
        let later = Arc::new(RecordingModes::new(None));
        let dyn_later: Arc<dyn Modes> = later.clone();
        let guard = Guard::install(dyn_later).unwrap();
        let bracket = guard.bracket();
        bracket.begin();
        bracket.end();
        run_outside(|| ());
        drop(guard);
        let entries = later.entries();
        let closed = entries
            .iter()
            .position(|entry| *entry == (Mode::SyncUpdate, false))
            .expect("the bracket end writes a close");
        assert!(
            !entries[closed + 1..].contains(&(Mode::SyncUpdate, true)),
            "{entries:?}"
        );
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.0 == Mode::SyncUpdate)
                .count(),
            2,
            "{entries:?}"
        );
    }

    /// The stream one bracket write lands in: the bytes it took and how often it was flushed.
    #[derive(Default)]
    struct BracketRecorder {
        bytes: Vec<u8>,
        flushes: usize,
    }

    impl std::io::Write for BracketRecorder {
        fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
            self.bytes.extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }

    /// Opening a frame's bracket writes its bytes without flushing, so the open rides in the frame's
    /// own flush and a frame pays no flush of its own for it. Closing executes, so the frame the
    /// terminal held becomes visible, and a stream that is not a terminal takes no bracket at all.
    #[test]
    fn dl_03_the_open_rides_in_the_frames_flush() {
        let mut open = BracketRecorder::default();
        write_sync_bracket(&mut open, true, true).unwrap();
        assert_eq!(open.bytes, b"\x1b[?2026h");
        assert_eq!(open.flushes, 0, "the open flushed on its own");

        let mut close = BracketRecorder::default();
        write_sync_bracket(&mut close, false, true).unwrap();
        assert_eq!(close.bytes, b"\x1b[?2026l");
        assert!(close.flushes >= 1, "the close never flushed");

        let mut piped_open = BracketRecorder::default();
        write_sync_bracket(&mut piped_open, true, false).unwrap();
        let mut piped_close = BracketRecorder::default();
        write_sync_bracket(&mut piped_close, false, false).unwrap();
        assert!(piped_open.bytes.is_empty(), "{:?}", piped_open.bytes);
        assert!(piped_close.bytes.is_empty(), "{:?}", piped_close.bytes);
    }

    /// A panic inside a draw goes through the hook, which ends the frame's bracket before it turns
    /// any other mode off.
    #[test]
    fn dl_03_a_panic_inside_the_draw_ends_the_bracket_first() {
        let _serial = serial();
        clear_active();
        let modes = Arc::new(RecordingModes::new(None));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        let guard = Guard::install(dyn_modes).unwrap();
        let bracket = guard.bracket();
        bracket.begin();
        let _ = std::panic::catch_unwind(|| panic!("a draw that panics"));
        let mut expected = vec![(Mode::SyncUpdate, false)];
        expected.extend(six_offs());
        assert_eq!(modes.offs(), expected);
        drop(guard);
    }

    /// Without the flag the guard never turns capture on or off, so native selection stays.
    #[test]
    fn tx_26_the_guard_never_captures_the_mouse_without_the_flag() {
        let _serial = serial();
        clear_active();
        let modes = Arc::new(RecordingModes::new(None));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        drop(Guard::install_with(dyn_modes, false).unwrap());
        assert!(
            !modes
                .entries()
                .iter()
                .any(|(mode, _)| *mode == Mode::MouseCapture),
            "{:?}",
            modes.entries()
        );
    }

    /// With the flag the guard turns capture on last and off first, once each.
    #[test]
    fn tx_26_the_guard_captures_the_mouse_under_the_flag_and_releases_it() {
        let _serial = serial();
        clear_active();
        let modes = Arc::new(RecordingModes::new(None));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        let guard = Guard::install_with(dyn_modes, true).unwrap();
        guard.restore();
        drop(guard);
        let entries = modes.entries();
        assert_eq!(entries[6], (Mode::MouseCapture, true), "{entries:?}");
        assert_eq!(entries[7], (Mode::MouseCapture, false), "{entries:?}");
        assert_eq!(entries[8..].to_vec(), six_offs(), "{entries:?}");
        assert_eq!(entries.len(), 14, "{entries:?}");
        // A guard installed after it without the flag starts with capture off.
        clear_active();
        let later = Arc::new(RecordingModes::new(None));
        let dyn_later: Arc<dyn Modes> = later.clone();
        drop(Guard::install_with(dyn_later, false).unwrap());
        assert!(!later
            .entries()
            .iter()
            .any(|(mode, _)| *mode == Mode::MouseCapture));
    }

    /// After a stop the modes come back as the guard set them: capture last under the flag, and
    /// never without it.
    #[test]
    fn tx_26_a_return_from_a_stop_captures_the_mouse_again_only_under_the_flag() {
        let _serial = serial();
        for mouse in [true, false] {
            clear_active();
            let modes = Arc::new(RecordingModes::new(None));
            let dyn_modes: Arc<dyn Modes> = modes.clone();
            let guard = Guard::install_with(dyn_modes, mouse).unwrap();
            let installed = modes.entries();
            leave_all(modes.as_ref());
            let left = modes.entries().len();
            enter_all(modes.as_ref());
            let back = modes.entries()[left..].to_vec();
            assert_eq!(back, installed, "mouse {mouse}");
            drop(guard);
        }
    }

    /// Under the follow the guard turns scheme reports on after the other modes and off before
    /// them on a quit, around the editor, across a stop and on a panic, and turns them on again
    /// once the screen has the terminal back. Without the follow it never names them.
    #[test]
    fn scheme_reports_are_off_on_every_way_out_and_back_on_after() {
        let _serial = serial();
        let reports = |entries: &[(Mode, bool)]| -> Vec<bool> {
            entries
                .iter()
                .filter(|(mode, _)| *mode == Mode::ColorSchemeReports)
                .map(|(_, on)| *on)
                .collect()
        };
        clear_active();
        let modes = Arc::new(RecordingModes::new(None));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        let guard = Guard::install_following(dyn_modes, false, true).unwrap();
        assert_eq!(
            modes.entries().last(),
            Some(&(Mode::ColorSchemeReports, true)),
            "the reports go on last"
        );
        run_outside(|| ());
        assert_eq!(reports(&modes.entries()), vec![true, false, true]);
        leave_all(modes.as_ref());
        assert_eq!(
            modes.entries()[modes.entries().len() - 7],
            (Mode::ColorSchemeReports, false),
            "the reports go off before the other modes"
        );
        enter_all(modes.as_ref());
        assert_eq!(
            reports(&modes.entries()),
            vec![true, false, true, false, true]
        );
        let result = std::panic::catch_unwind(|| panic!("guard test panic"));
        assert!(result.is_err());
        assert_eq!(reports(&modes.entries()).last(), Some(&false));
        drop(guard);
        assert_eq!(
            reports(&modes.entries()),
            vec![true, false, true, false, true, false]
        );

        clear_active();
        let quit = Arc::new(RecordingModes::new(None));
        let dyn_quit: Arc<dyn Modes> = quit.clone();
        drop(Guard::install_following(dyn_quit, true, true).unwrap());
        assert_eq!(reports(&quit.entries()), vec![true, false]);

        clear_active();
        let plain = Arc::new(RecordingModes::new(None));
        let dyn_plain: Arc<dyn Modes> = plain.clone();
        let guard = Guard::install_following(dyn_plain, false, false).unwrap();
        run_outside(|| ());
        drop(guard);
        assert!(reports(&plain.entries()).is_empty());
    }

    /// With focus reports the guard turns them on after capture and before the scheme reports, off
    /// before capture on a quit, around the editor, across a stop and on a panic, and on again once
    /// the screen has the terminal back. A refused report undoes every mode, and a guard installed
    /// without them never names the mode.
    #[test]
    fn focus_reports_are_off_on_every_way_out_and_back_on_after() {
        let _serial = serial();
        let focus = |entries: &[(Mode, bool)]| -> Vec<bool> {
            entries
                .iter()
                .filter(|(mode, _)| *mode == Mode::FocusChange)
                .map(|(_, on)| *on)
                .collect()
        };
        clear_active();
        let modes = Arc::new(RecordingModes::new(None));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        let guard = Guard::install_reporting(dyn_modes, true, true, true).unwrap();
        let entries = modes.entries();
        assert_eq!(
            entries[6..].to_vec(),
            vec![
                (Mode::MouseCapture, true),
                (Mode::FocusChange, true),
                (Mode::ColorSchemeReports, true),
            ],
            "{entries:?}"
        );
        run_outside(|| ());
        assert_eq!(focus(&modes.entries()), vec![true, false, true]);
        let left = modes.entries().len();
        leave_all(modes.as_ref());
        let mut expected = vec![
            (Mode::ColorSchemeReports, false),
            (Mode::FocusChange, false),
            (Mode::MouseCapture, false),
        ];
        expected.extend(six_offs());
        assert_eq!(modes.entries()[left..].to_vec(), expected);
        enter_all(modes.as_ref());
        assert_eq!(
            focus(&modes.entries()),
            vec![true, false, true, false, true]
        );
        let result = std::panic::catch_unwind(|| panic!("guard test panic"));
        assert!(result.is_err());
        assert_eq!(focus(&modes.entries()).last(), Some(&false));
        drop(guard);
        assert_eq!(
            focus(&modes.entries()),
            vec![true, false, true, false, true, false]
        );

        clear_active();
        let quit = Arc::new(RecordingModes::new(None));
        let dyn_quit: Arc<dyn Modes> = quit.clone();
        drop(Guard::install_reporting(dyn_quit, false, true, false).unwrap());
        assert_eq!(focus(&quit.entries()), vec![true, false]);

        clear_active();
        let refused = Arc::new(RecordingModes::new(Some(Mode::FocusChange)));
        let dyn_refused: Arc<dyn Modes> = refused.clone();
        assert!(Guard::install_reporting(dyn_refused, true, true, true).is_err());
        let mut undone = vec![(Mode::FocusChange, false), (Mode::MouseCapture, false)];
        undone.extend(six_offs());
        assert_eq!(refused.offs(), undone);
        assert!(!refused
            .entries()
            .contains(&(Mode::ColorSchemeReports, true)));

        clear_active();
        let plain = Arc::new(RecordingModes::new(None));
        let dyn_plain: Arc<dyn Modes> = plain.clone();
        let guard = Guard::install_following(dyn_plain, true, true).unwrap();
        run_outside(|| ());
        drop(guard);
        assert!(focus(&plain.entries()).is_empty());
    }

    #[test]
    fn restore_runs_on_panic() {
        let _serial = serial();
        clear_active();
        let modes = Arc::new(RecordingModes::new(None));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        let guard = Guard::install(dyn_modes).unwrap();
        let result = std::panic::catch_unwind(|| panic!("guard test panic"));
        assert!(result.is_err());
        assert_eq!(modes.offs(), six_offs());
        drop(guard);
        assert_eq!(modes.offs().len(), 6);
    }

    #[test]
    fn restore_is_idempotent() {
        let _serial = serial();
        clear_active();
        let modes = Arc::new(RecordingModes::new(None));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        let guard = Guard::install(dyn_modes).unwrap();
        guard.restore();
        guard.restore();
        drop(guard);
        assert_eq!(modes.offs().len(), 6);
    }

    #[test]
    fn enter_failure_restores() {
        let _serial = serial();
        clear_active();
        let modes = Arc::new(RecordingModes::new(Some(Mode::BracketedPaste)));
        let dyn_modes: Arc<dyn Modes> = modes.clone();
        let result = Guard::install(dyn_modes);
        assert!(result.is_err());
        assert_eq!(
            modes.entries(),
            vec![
                (Mode::Raw, true),
                (Mode::AlternateScreen, true),
                (Mode::BracketedPaste, true),
                (Mode::Title, false),
                (Mode::CursorHidden, false),
                (Mode::KeyboardEnhancement, false),
                (Mode::BracketedPaste, false),
                (Mode::AlternateScreen, false),
                (Mode::Raw, false),
            ]
        );
    }

    #[test]
    fn signal_becomes_terminate_event() {
        let _serial = serial();
        install_signal_handler().unwrap();
        // A signal left by an earlier test would otherwise be the one this test reads.
        let _ = take_signal();
        // SAFETY: the handler only stores the number into an atomic, so raising the signal
        // records it instead of ending the test process.
        unsafe {
            libc::raise(libc::SIGTERM);
        }
        let message = crate::event::signal_message();
        assert_eq!(
            message,
            Some(Msg::Terminate {
                signal: libc::SIGTERM
            })
        );
        assert_eq!(take_signal(), None);

        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        let dir = crate::cli::test_dir("signal_becomes_terminate_event");
        let log = dir.join("argv.log");
        let code = crate::app::run(
            &mut terminal,
            Box::new(crate::event::ScriptedEvents::new(vec![message.unwrap()])),
            crate::cli::test_program(&log, "ok"),
            crate::Options::default(),
            false,
        );
        assert_eq!(code, 128 + libc::SIGTERM);
    }

    /// Every width a terminal writes a colour group at lands on one 8-bit value, and a reply whose
    /// shape is not the one the query asks for is refused rather than guessed.
    #[test]
    fn dl_02_reply_parses_to_rgb() {
        type Case<'a> = (&'a [u8], (u8, u8, u8));
        let cases: &[Case] = &[
            (b"\x1b]11;rgb:ffff/ffff/ffff\x1b\\", (255, 255, 255)),
            (b"\x1b]11;rgb:8080/8080/8080\x1b\\", (128, 128, 128)),
            (b"\x1b]11;rgb:1e1e/1e1e/1e1e\x1b\\", (30, 30, 30)),
            (b"\x1b]11;rgb:f/f/f\x1b\\", (255, 255, 255)),
            (b"\x1b]11;rgb:1e/1e/1e\x07", (30, 30, 30)),
        ];
        for (reply, page) in cases {
            assert_eq!(parse_bg_reply(reply), Some(*page), "{reply:?}");
        }
        for reply in [
            b"\x1b]11;rgba:ffff/ffff/ffff/ffff\x1b\\".as_slice(),
            b"\x1b]11;rgb:ffff/ffff/ffff".as_slice(),
            b"\x1b]11;rgb:12345/0/0\x07".as_slice(),
        ] {
            assert_eq!(parse_bg_reply(reply), None, "{reply:?}");
        }
    }

    /// A terminal that answered is told apart from one that said nothing and from one whose answer
    /// was cut off inside a reply, which is why the scan names how it ended. An answer naming a
    /// single setting is still an answer, so it ends the read the way a longer list does.
    #[test]
    fn dl_02_the_window_scan_names_how_it_ended() {
        assert_eq!(
            scan_bg_window(b"\x1b]11;rgb:1e1e/1e1e/1e1e\x1b\\\x1b[?62;22c"),
            BgReply {
                page: Some((30, 30, 30)),
                end: QueryEnd::Answered,
            }
        );
        assert_eq!(
            scan_bg_window(b"\x1b[?6c"),
            BgReply {
                page: None,
                end: QueryEnd::Answered,
            }
        );
        assert_eq!(
            scan_bg_window(b"\x1b[?62c"),
            BgReply {
                page: None,
                end: QueryEnd::Answered,
            }
        );
        assert_eq!(
            scan_bg_window(b""),
            BgReply {
                page: None,
                end: QueryEnd::TimedOut,
            }
        );
        assert_eq!(
            scan_bg_window(b"\x1b]11;rgb:1e1e/1e"),
            BgReply {
                page: None,
                end: QueryEnd::TimedOutInsideReply,
            }
        );
    }

    /// An answering terminal must not pay the whole window: the device attributes reply every
    /// terminal sends ends the read there, so a start costs a round trip instead of the deadline.
    #[test]
    fn dl_02_a_reply_closes_the_window_early() {
        let reply = b"\x1b]11;rgb:1e1e/1e1e/1e1e\x1b\\\x1b[?62;22c";
        let mut polls = 0;
        let mut reads = 0;
        let started = Instant::now();
        let answer = read_window(
            Duration::from_secs(10),
            |wait| {
                polls += 1;
                if polls == 1 {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(wait as u64));
                false
            },
            |buffer| {
                reads += 1;
                if reads == 1 {
                    buffer[..reply.len()].copy_from_slice(reply);
                    return reply.len() as isize;
                }
                0
            },
        );
        let elapsed = started.elapsed();
        assert_eq!(answer.page, Some((30, 30, 30)));
        assert_eq!(answer.end, QueryEnd::Answered);
        assert!(elapsed < Duration::from_secs(1), "{elapsed:?}");
    }

    /// A panic while the terminal is lent to an editor or a shell leaves descriptor 0 and the
    /// interposer alone, so crossterm's reader still works when the screen takes the terminal back.
    #[test]
    fn a_panic_while_the_terminal_is_lent_leaves_the_interposer_in() {
        let _serial = serial();
        clear_active();
        assert!(crate::input::install_stand_in(), "the stand-in installs");
        let lent = std::thread::spawn(|| {
            let modes: Arc<dyn Modes> = Arc::new(RecordingModes::new(None));
            *ACTIVE.lock().unwrap_or_else(|error| error.into_inner()) =
                Some((modes, Arc::new(AtomicBool::new(false))));
            run_outside(|| {
                let other = std::thread::spawn(panic_restore);
                other.join().expect("the restore ran");
                crate::input::installed()
            })
        });
        let still_in = lent.join().expect("the lent run ended");
        clear_active();
        crate::input::uninstall();
        assert!(
            still_in,
            "a panic while the terminal was lent took the interposer out"
        );
    }
}
