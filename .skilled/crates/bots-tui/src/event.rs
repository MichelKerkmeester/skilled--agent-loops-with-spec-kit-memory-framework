// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Events
// ───────────────────────────────────────────────────────────────────

//! The terminal events and the clock.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};

use crate::ids::EpochMs;
use crate::keys::Key;
use crate::state::Msg;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// How much time passes between two ticks while nothing works.
const TICK_INTERVAL: Duration = Duration::from_secs(1);

/// How much time passes between two ticks while the working mark moves, one spinner step.
const WORKING_TICK: Duration = Duration::from_millis(250);

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// A source of messages, run on a thread of its own.
pub trait EventSource: Send {
    /// Sends messages until the source is done.
    fn run(self: Box<Self>, tx: Sender<Msg>);

    /// Hands the source the flag that says whether the working mark is moving, which it reads
    /// before every wait. A source that keeps no clock of its own has no use for it.
    fn watch_working(&mut self, _working: Arc<AtomicBool>) {}
}

/// The clock the event source stamps its ticks with.
pub trait Clock: Send {
    /// Milliseconds since the Unix epoch.
    fn now(&self) -> EpochMs;
}

/// The production clock, read from the system time.
pub struct SystemClock;

/// The production event source, crossterm polled until the next tick.
pub struct TerminalEvents {
    clock: Box<dyn Clock>,
    /// Whether the working mark is moving, set by the draw loop.
    working: Arc<AtomicBool>,
}

/// A source that sends a fixed list of messages, then closes the input.
pub struct ScriptedEvents {
    steps: Vec<Msg>,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Clock for SystemClock {
    fn now(&self) -> EpochMs {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(elapsed) => elapsed.as_millis() as EpochMs,
            Err(_) => 0,
        }
    }
}

impl TerminalEvents {
    /// Builds the source around the clock its ticks carry.
    pub fn new(clock: Box<dyn Clock>) -> TerminalEvents {
        TerminalEvents {
            clock,
            working: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// The time between two ticks: a spinner step while something works, one second otherwise.
pub fn tick_interval(working: bool) -> Duration {
    if working {
        WORKING_TICK
    } else {
        TICK_INTERVAL
    }
}

impl EventSource for TerminalEvents {
    fn watch_working(&mut self, working: Arc<AtomicBool>) {
        self.working = working;
    }

    fn run(self: Box<Self>, tx: Sender<Msg>) {
        let Ok((cols, rows)) = crossterm::terminal::size() else {
            let _ = tx.send(Msg::InputClosed);
            return;
        };
        if tx.send(Msg::Resize { cols, rows }).is_err() {
            return;
        }
        if tx
            .send(Msg::Tick {
                now: self.clock.now(),
            })
            .is_err()
        {
            return;
        }
        // A screen whose keys arrive from a pipe or a file has no terminal to hang up, so the watch
        // is asked for only when the keys come from a terminal.
        let watched = crate::terminal::input_is_terminal();
        pump(
            &tx,
            self.clock.as_ref(),
            watched,
            &self.working,
            crossterm::event::poll,
            crossterm::event::read,
        );
    }
}

/// How long the poll waits for an event, so the wait ends at the next tick.
fn poll_wait(elapsed: Duration, interval: Duration) -> Duration {
    interval.saturating_sub(elapsed)
}

/// Set while another program reads the terminal, so the loop stops reading keys from it.
static INPUT_PAUSED: AtomicBool = AtomicBool::new(false);

/// Set by the loop once it has seen the pause and started no new read.
static INPUT_IDLE: AtomicBool = AtomicBool::new(false);

/// Stops the loop reading the terminal, waiting at most `limit` for a read in progress to end,
/// so a program run on the terminal next, such as an editor, gets every key typed into it.
/// Returns whether the loop is idle.
pub fn pause_input(limit: Duration) -> bool {
    INPUT_IDLE.store(false, Ordering::SeqCst);
    INPUT_PAUSED.store(true, Ordering::SeqCst);
    let started = Instant::now();
    while !INPUT_IDLE.load(Ordering::SeqCst) {
        if started.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

/// Lets the loop read the terminal again after `pause_input`.
pub fn resume_input() {
    INPUT_PAUSED.store(false, Ordering::SeqCst);
}

/// Runs the loop until the input closes, a signal arrives or the receiver is gone. The poll and the
/// read come in as arguments, so a test can watch how long each wait is.
fn pump(
    tx: &Sender<Msg>,
    clock: &dyn Clock,
    watched: bool,
    working: &AtomicBool,
    mut poll: impl FnMut(Duration) -> std::io::Result<bool>,
    mut read: impl FnMut() -> std::io::Result<Event>,
) {
    // The tick is measured on the monotonic clock, so a wall clock jump cannot stall it
    // or flood it.
    let mut last_tick = Instant::now();
    let mut woke = false;
    loop {
        // While another program reads the terminal the loop reads nothing and sends no tick.
        if INPUT_PAUSED.load(Ordering::SeqCst) {
            INPUT_IDLE.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(10));
            continue;
        }
        let interval = tick_interval(working.load(Ordering::Relaxed));
        if let Some(message) = signal_message() {
            let _ = tx.send(message);
            return;
        }
        // A hung-up terminal leaves the read below spinning forever, so the hang-up is
        // reported as the signal it stands for and the loop ends before that read starts.
        if watched && crate::terminal::hung_up() {
            let _ = tx.send(Msg::Terminate {
                signal: libc::SIGHUP,
            });
            return;
        }
        // The wait ends at the next tick, so the tick timer is the loop's only timer. A
        // due tick makes the wait zero and is sent in this same pass, so a zero wait never
        // spins.
        let mut wait = poll_wait(last_tick.elapsed(), interval);
        // A key can start a send on the draw thread after this pass read the flag, so the
        // wait after an input event ends within one spinner step and the next pass reads
        // the flag again. With no input the wait is unchanged, so an idle screen wakes no
        // more often.
        if woke {
            wait = wait.min(WORKING_TICK);
        }
        woke = false;
        match poll(wait) {
            Ok(true) => {
                let Ok(event) = read() else {
                    let _ = tx.send(Msg::InputClosed);
                    return;
                };
                if map_event(event).is_some_and(|message| tx.send(message).is_err()) {
                    return;
                }
                woke = true;
            }
            Ok(false) => {}
            // A poll error means the terminal went away, so the loop reports closed input.
            Err(_) => {
                let _ = tx.send(Msg::InputClosed);
                return;
            }
        }
        if last_tick.elapsed() >= tick_interval(working.load(Ordering::Relaxed)) {
            if tx.send(Msg::Tick { now: clock.now() }).is_err() {
                return;
            }
            last_tick = Instant::now();
        }
    }
}

impl ScriptedEvents {
    /// Builds the source around the messages it sends in order.
    pub fn new(steps: Vec<Msg>) -> ScriptedEvents {
        ScriptedEvents { steps }
    }
}

impl EventSource for ScriptedEvents {
    fn run(self: Box<Self>, tx: Sender<Msg>) {
        let ScriptedEvents { steps } = *self;
        for step in steps {
            if tx.send(step).is_err() {
                return;
            }
        }
        let _ = tx.send(Msg::InputClosed);
    }
}

/// Maps one crossterm key event to the key the reducer reads.
pub fn map_key(event: KeyEvent) -> Option<Key> {
    // A release arrives only on a terminal that reports event types, and the screen binds
    // presses.
    if matches!(event.kind, KeyEventKind::Release) {
        return None;
    }
    let key = match event.code {
        KeyCode::Char(c) if event.modifiers.contains(KeyModifiers::ALT) => Key::Alt(c),
        // Shift turns Ctrl+C into the copy key. A capital C alone is not taken as Shift, since some
        // terminals send it for a plain Ctrl+C, and a terminal that cannot tell the two apart sends
        // Ctrl+C, which stays the exit key.
        KeyCode::Char('c' | 'C')
            if event
                .modifiers
                .contains(KeyModifiers::CONTROL | KeyModifiers::SHIFT) =>
        {
            Key::CopySelection
        }
        KeyCode::Char(c) if event.modifiers.contains(KeyModifiers::CONTROL) => {
            Key::Ctrl(c.to_ascii_lowercase())
        }
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Enter if event.modifiers.contains(KeyModifiers::SHIFT) => Key::ShiftEnter,
        KeyCode::Enter if event.modifiers.contains(KeyModifiers::ALT) => Key::AltEnter,
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Esc,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        _ => Key::Other,
    };
    Some(key)
}

/// Maps one crossterm event to the message the loop reduces.
pub fn map_event(event: Event) -> Option<Msg> {
    match event {
        Event::Key(key) => map_key(key).map(Msg::Key),
        // A paste stays one message, so a pasted line feed cannot open a row and a pasted y
        // cannot approve.
        Event::Paste(text) => Some(Msg::Paste(text)),
        Event::Resize(cols, rows) => Some(Msg::Resize { cols, rows }),
        // Mouse events arrive only while `--mouse` turned capture on.
        Event::Mouse(mouse) => match mouse.kind {
            MouseEventKind::ScrollUp => Some(Msg::Wheel { up: true }),
            MouseEventKind::ScrollDown => Some(Msg::Wheel { up: false }),
            // Cmd-click on macOS and Ctrl-click elsewhere open a link; a terminal reports Cmd as
            // Super where it reports it at all, so either modifier is taken on every platform.
            MouseEventKind::Down(MouseButton::Left)
                if mouse
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::SUPER) =>
            {
                Some(Msg::OpenAt {
                    column: mouse.column,
                    row: mouse.row,
                })
            }
            MouseEventKind::Down(MouseButton::Left) => Some(Msg::Click {
                column: mouse.column,
                row: mouse.row,
            }),
            MouseEventKind::Drag(MouseButton::Left) => Some(Msg::Drag {
                column: mouse.column,
                row: mouse.row,
            }),
            MouseEventKind::Up(MouseButton::Left) => Some(Msg::Release),
            _ => None,
        },
        _ => None,
    }
}

/// The message a termination signal turns into, when one is pending.
pub fn signal_message() -> Option<Msg> {
    crate::terminal::take_signal().map(|signal| Msg::Terminate { signal })
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pf_12_the_wait_ends_at_the_next_tick() {
        assert_eq!(
            poll_wait(Duration::ZERO, TICK_INTERVAL),
            Duration::from_secs(1)
        );
        assert_eq!(
            poll_wait(Duration::from_millis(700), TICK_INTERVAL),
            Duration::from_millis(300)
        );
        assert_eq!(
            poll_wait(Duration::from_secs(2), TICK_INTERVAL),
            Duration::ZERO
        );
    }

    #[test]
    fn pf_12_the_loop_waits_until_the_next_tick() {
        // The loop reads the process-wide signal flag, so it must not run beside a test that
        // raises one.
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (tx, rx) = std::sync::mpsc::channel();
        let waits = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let recorded = std::sync::Arc::clone(&waits);
        let poll = move |wait: Duration| -> std::io::Result<bool> {
            recorded.lock().unwrap().push(wait);
            std::thread::sleep(wait);
            Ok(false)
        };
        let read = || -> std::io::Result<Event> { Err(std::io::Error::other("no input")) };
        let idle = std::sync::Arc::new(AtomicBool::new(false));
        let flag = std::sync::Arc::clone(&idle);
        let source = std::thread::spawn(move || pump(&tx, &SystemClock, false, &flag, poll, read));
        let mut ticks = 0;
        while ticks < 2 {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Msg::Tick { .. }) => ticks += 1,
                Ok(_) => {}
                Err(_) => panic!("the loop did not tick twice within five seconds"),
            }
        }
        drop(rx);
        source.join().unwrap();
        // A loop that went back to a fixed short poll would record many waits of that short length.
        let waits = waits.lock().unwrap();
        assert!(!waits.is_empty());
        assert!(waits.iter().all(|wait| *wait > Duration::from_millis(500)));
        assert!(waits.len() <= 4);
    }

    #[test]
    fn tx_07_the_loop_ticks_a_quarter_second_while_something_works() {
        // The loop reads the process-wide signal flag, so it must not run beside a test that
        // raises one.
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (tx, rx) = std::sync::mpsc::channel();
        let waits = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let recorded = std::sync::Arc::clone(&waits);
        let poll = move |wait: Duration| -> std::io::Result<bool> {
            recorded.lock().unwrap().push(wait);
            std::thread::sleep(wait);
            Ok(false)
        };
        let read = || -> std::io::Result<Event> { Err(std::io::Error::other("no input")) };
        let working = std::sync::Arc::new(AtomicBool::new(true));
        let flag = std::sync::Arc::clone(&working);
        let source = std::thread::spawn(move || pump(&tx, &SystemClock, false, &flag, poll, read));
        let mut ticks = 0;
        while ticks < 3 {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Msg::Tick { .. }) => ticks += 1,
                Ok(_) => {}
                Err(_) => panic!("the loop did not tick three times within five seconds"),
            }
        }
        drop(rx);
        source.join().unwrap();
        // A wait near a whole second would mean the loop kept the idle tick while something worked.
        let waits = waits.lock().unwrap();
        assert!(!waits.is_empty());
        assert!(waits.iter().all(|wait| *wait <= Duration::from_millis(250)));
        assert!(waits.iter().any(|wait| *wait > Duration::from_millis(100)));
        assert_eq!(tick_interval(true), Duration::from_millis(250));
        assert_eq!(tick_interval(false), Duration::from_secs(1));
    }

    /// A key that starts a send is answered by the draw thread a moment after the pump sent it, so
    /// the pump's next wait must end within one spinner step and read the flag again, or the first
    /// step would wait out the idle second.
    #[test]
    fn tx_07_the_first_step_comes_a_quarter_second_after_the_key() {
        // The loop reads the process-wide signal flag, so it must not run beside a test that
        // raises one.
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (tx, rx) = std::sync::mpsc::channel();
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = std::sync::Arc::clone(&calls);
        let poll = move |wait: Duration| -> std::io::Result<bool> {
            if counted.fetch_add(1, Ordering::Relaxed) == 0 {
                std::thread::sleep(Duration::from_millis(50));
                return Ok(true);
            }
            std::thread::sleep(wait);
            Ok(false)
        };
        let read = || -> std::io::Result<Event> {
            Ok(Event::Key(KeyEvent::new(
                KeyCode::Enter,
                KeyModifiers::NONE,
            )))
        };
        let working = std::sync::Arc::new(AtomicBool::new(false));
        let flag = std::sync::Arc::clone(&working);
        let source = std::thread::spawn(move || pump(&tx, &SystemClock, false, &flag, poll, read));
        let pressed = loop {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Msg::Key(Key::Enter)) => break Instant::now(),
                Ok(Msg::Tick { .. }) => panic!("a tick came before the key"),
                Ok(_) => {}
                Err(_) => panic!("the key did not arrive within five seconds"),
            }
        };
        // The draw thread takes a moment to handle the key and mark the send as working.
        std::thread::sleep(Duration::from_millis(20));
        working.store(true, Ordering::Relaxed);
        let stepped = loop {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Msg::Tick { .. }) => break pressed.elapsed(),
                Ok(_) => {}
                Err(_) => panic!("the first step did not arrive within five seconds"),
            }
        };
        drop(rx);
        source.join().unwrap();
        assert!(
            stepped <= Duration::from_millis(500),
            "the first step came {stepped:?} after the key"
        );
    }

    #[test]
    fn tx_07_the_terminal_source_keeps_the_flag_it_is_handed() {
        // The pump reads the source's own flag, so a source that drops the one the loop hands it
        // would tick once a second while a send is out.
        let flag = std::sync::Arc::new(AtomicBool::new(false));
        let mut source = TerminalEvents::new(Box::new(SystemClock));
        assert!(!std::sync::Arc::ptr_eq(&source.working, &flag));
        source.watch_working(std::sync::Arc::clone(&flag));
        assert!(std::sync::Arc::ptr_eq(&source.working, &flag));
    }

    #[test]
    fn closed_input_is_one_event() {
        let (tx, rx) = std::sync::mpsc::channel();
        Box::new(ScriptedEvents::new(vec![])).run(tx);
        let got: Vec<Msg> = rx.try_iter().collect();
        assert_eq!(got, vec![Msg::InputClosed]);

        let (tx, rx) = std::sync::mpsc::channel();
        Box::new(ScriptedEvents::new(vec![Msg::Key(Key::Down)])).run(tx);
        let got: Vec<Msg> = rx.try_iter().collect();
        assert_eq!(got, vec![Msg::Key(Key::Down), Msg::InputClosed]);
    }

    #[test]
    fn paste_is_one_event() {
        let event = Event::Paste("y\nline two".to_string());
        assert_eq!(
            map_event(event),
            Some(Msg::Paste("y\nline two".to_string()))
        );
    }

    #[test]
    fn keys_map_to_the_table_keys() {
        let alt_two = KeyEvent::new(KeyCode::Char('2'), KeyModifiers::ALT);
        assert_eq!(map_key(alt_two), Some(Key::Alt('2')));

        let ctrl_c = KeyEvent::new(KeyCode::Char('C'), KeyModifiers::CONTROL);
        assert_eq!(map_key(ctrl_c), Some(Key::Ctrl('c')));

        let plain_y = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE);
        assert_eq!(map_key(plain_y), Some(Key::Char('y')));

        let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(map_key(enter), Some(Key::Enter));

        let f5 = KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE);
        assert_eq!(map_key(f5), Some(Key::Other));
    }

    #[test]
    fn release_is_ignored() {
        let event = KeyEvent::new_with_kind(
            KeyCode::Char('y'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        );
        assert_eq!(map_key(event), None);
    }

    /// Under capture the wheel maps to a wheel step and a left press to a click at its cell, and
    /// other mouse events map to nothing.
    #[test]
    fn tx_26_mouse_events_map_to_wheel_steps_and_clicks() {
        use crossterm::event::{KeyModifiers, MouseEvent};
        let at = |kind| {
            Event::Mouse(MouseEvent {
                kind,
                column: 7,
                row: 0,
                modifiers: KeyModifiers::NONE,
            })
        };
        assert_eq!(
            map_event(at(MouseEventKind::ScrollDown)),
            Some(Msg::Wheel { up: false })
        );
        assert_eq!(
            map_event(at(MouseEventKind::ScrollUp)),
            Some(Msg::Wheel { up: true })
        );
        assert_eq!(
            map_event(at(MouseEventKind::Down(MouseButton::Left))),
            Some(Msg::Click { column: 7, row: 0 })
        );
        assert_eq!(map_event(at(MouseEventKind::Moved)), None);
        assert_eq!(
            map_event(at(MouseEventKind::Down(MouseButton::Right))),
            None
        );
    }
}
