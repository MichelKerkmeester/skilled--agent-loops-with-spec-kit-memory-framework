// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Guard
// ───────────────────────────────────────────────────────────────────

//! The terminal guard and the signal handling.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::io::Write as _;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, Once};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The live guard's modes and its restored flag, so the panic hook can reach them.
// One static holds both halves, so the panic hook reads them under a single lock.
#[allow(clippy::type_complexity)]
static ACTIVE: Mutex<Option<(Arc<dyn Modes>, Arc<AtomicBool>)>> = Mutex::new(None);

/// Guards the one-time panic hook install.
static HOOK: Once = Once::new();

/// Whether the installed guard captures the mouse, so every leave turns capture off and a return
/// from a suspend turns it on again. Without `--mouse` it stays false and capture is never on.
static MOUSE: AtomicBool = AtomicBool::new(false);
/// The termination signal the handler recorded, or 0 when none is pending.
static SIGNAL: AtomicI32 = AtomicI32::new(0);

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

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Modes for CrosstermModes {
    fn set(&self, mode: Mode, on: bool) -> std::io::Result<()> {
        match (mode, on) {
            (Mode::Raw, true) => crossterm::terminal::enable_raw_mode(),
            (Mode::Raw, false) => crossterm::terminal::disable_raw_mode(),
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
        }
    }
}

/// Turns every mode off in the order that leaves the terminal usable, and ignores each error so
/// one failure cannot skip the rest.
fn leave_all(modes: &dyn Modes) {
    // Capture is the last mode on, so it is the first one off, and only when it was turned on.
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
/// restore from deadlocking on the lock that restore already holds.
fn restore_active() {
    let active = match ACTIVE.try_lock() {
        Ok(active) => active,
        Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => return,
    };
    if let Some((modes, restored)) = active.as_ref() {
        if !restored.swap(true, Ordering::SeqCst) {
            leave_all(modes.as_ref());
        }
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
        MOUSE.store(false, Ordering::SeqCst);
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
                restore_active();
                // The previous hook runs after the restore, so the backtrace prints on a usable
                // terminal.
                previous(info);
            }));
        });

        Ok(Guard { modes, restored })
    }

    /// Turns the modes off, at most once.
    pub fn restore(&self) {
        if !self.restored.swap(true, Ordering::SeqCst) {
            leave_all(self.modes.as_ref());
            MOUSE.store(false, Ordering::SeqCst);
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
    leave_all(modes.as_ref());
    // SAFETY: a group id of 0 names this process's own group, which installs no handler for a
    // stop signal, so the default action stops every member until the shell continues it.
    unsafe {
        libc::kill(0, libc::SIGTSTP);
    }
    enter_all(modes.as_ref());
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
    leave_all(modes.as_ref());
    let out = f();
    enter_all(modes.as_ref());
    out
}

/// Turns every mode on again after a stop, capture last and only when the guard turned it on.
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
    let mut polled = libc::pollfd {
        fd: 0,
        events: libc::POLLHUP,
        revents: 0,
    };
    // SAFETY: `polled` is one live `pollfd` and the call reads and writes only it. A timeout of 0
    // asks what is ready now and returns at once.
    let ready = unsafe { libc::poll(&mut polled, 1, 0) };
    ready > 0 && polled.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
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
        let log = crate::cli::test_dir("signal_becomes_terminate_event").join("argv.log");
        let code = crate::app::run(
            &mut terminal,
            Box::new(crate::event::ScriptedEvents::new(vec![message.unwrap()])),
            crate::cli::test_program(&log, "ok"),
            crate::Options::default(),
            false,
        );
        assert_eq!(code, 128 + libc::SIGTERM);
    }
}
