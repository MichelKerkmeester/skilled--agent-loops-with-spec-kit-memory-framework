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

/// How long a late answer to the start-up background query may still arrive. The read window is
/// short enough that a slow link can deliver the answer after it, and past this the keys are more
/// likely the operator's than the terminal's.
const SWALLOW_LIMIT: Duration = Duration::from_secs(2);

/// The most keys the rule holds while it waits for an answer to prove itself. An answer is 23 keys
/// at most, so a candidate that reaches this is the operator typing, or a terminal that has stopped
/// answering.
const CANDIDATE_LIMIT: usize = 64;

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

/// What the key loop does with a late answer to the start-up background query. crossterm has no
/// parser for the escape sequence the terminal answers with, so an answer that arrives after the
/// read window becomes key presses: Alt+`]` then the digits, the `rgb` letters, the hex digits,
/// `/` and Alt+`\`. The screen would take those as a tab pick, a refresh and a command menu, so
/// the keys are held until they prove to be the answer, and anything that does not prove to be it
/// is replayed, because a key the operator types once the key loop runs must never be lost. A key
/// typed inside the start-up read window itself is dropped by that read on purpose, and this rule
/// does not cover it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Swallow {
    /// Off watches for nothing.
    #[default]
    Off,
    /// Armed watches for one late reply, because the start-up read ended on its timeout.
    Armed,
    /// Open starts already inside a reply, because the read ended after the reply's opener.
    Open,
}

/// The production event source, crossterm polled until the next tick.
pub struct TerminalEvents {
    clock: Box<dyn Clock>,
    /// Whether the working mark is moving, set by the draw loop.
    working: Arc<AtomicBool>,
    /// What to do with a late answer to the start-up background query.
    swallow: Swallow,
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
            swallow: Swallow::Off,
        }
    }

    /// Sets the rule the loop applies to a late answer to the start-up background query, so an
    /// answer that misses the read window is dropped rather than typed.
    pub fn with_swallow(mut self, swallow: Swallow) -> TerminalEvents {
        self.swallow = swallow;
        self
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
            self.swallow,
            SWALLOW_LIMIT,
            crossterm::event::poll,
            crossterm::event::read,
        );
    }
}

/// How long the poll waits for an event, so the wait ends at the next tick.
fn poll_wait(elapsed: Duration, interval: Duration) -> Duration {
    interval.saturating_sub(elapsed)
}

/// Set by the screen's loop just before it asks the terminal for its background again, so the key
/// loop watches for the answer the way it watches for a late start-up answer.
static PROBE_OUT: AtomicBool = AtomicBool::new(false);

/// Tells the key loop a live background probe is going out, before the probe is written, so an
/// answer that comes at once still finds the loop watching for it.
pub fn probe_sent() {
    PROBE_OUT.store(true, Ordering::SeqCst);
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
/// read come in as arguments, so a test can watch how long each wait is. So do the swallow rule and
/// its deadline, so a test can watch the keys a late answer turns into.
// Every outside piece the loop uses arrives as an argument, so a test swaps the poll, the read and
// the rule without a second copy of the loop.
#[allow(clippy::too_many_arguments)]
fn pump(
    tx: &Sender<Msg>,
    clock: &dyn Clock,
    watched: bool,
    working: &AtomicBool,
    mut swallow: Swallow,
    disarm_after: Duration,
    mut poll: impl FnMut(Duration) -> std::io::Result<bool>,
    mut read: impl FnMut() -> std::io::Result<Event>,
) {
    // The tick is measured on the monotonic clock, so a wall clock jump cannot stall it
    // or flood it.
    let started = Instant::now();
    let mut last_tick = started;
    // When the rule last started watching, so each answer it waits for has its own deadline.
    let mut armed_at = started;
    let mut woke = false;
    // The keys held while they may still prove to be a late answer to the start-up query.
    let mut candidate: Vec<KeyEvent> = Vec::new();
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
        // Past the deadline the held keys are the operator's own, so they go out before the rule
        // stops watching.
        arm_for_probe(&mut swallow, &mut armed_at);
        if swallow != Swallow::Off && armed_at.elapsed() >= disarm_after {
            if !replay(tx, &mut candidate) {
                return;
            }
            swallow = Swallow::Off;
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
        // A held candidate waits for the deadline itself, so a lone Alt+`]` is replayed there even
        // when no further key arrives.
        if swallow != Swallow::Off {
            wait = wait.min(disarm_after.saturating_sub(armed_at.elapsed()));
        }
        match poll(wait) {
            Ok(true) => {
                let Ok(event) = read() else {
                    let _ = tx.send(Msg::InputClosed);
                    return;
                };
                // A probe written while the poll waited is answered by this very event at the
                // earliest, so the rule is armed before the event is weighed.
                arm_for_probe(&mut swallow, &mut armed_at);
                if !admit(tx, event, &mut swallow, &mut candidate) {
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

/// Arms the rule for a live probe's answer when one went out, unless it already watches for one.
fn arm_for_probe(swallow: &mut Swallow, armed_at: &mut Instant) {
    if PROBE_OUT.swap(false, Ordering::SeqCst) && *swallow == Swallow::Off {
        *swallow = Swallow::Armed;
        *armed_at = Instant::now();
    }
}

/// The background a whole answer names, read from the keys that carried it. An answer whose opener
/// was read in the start-up window has lost its leading part, so it names none.
fn answered_page(keys: &[KeyEvent], open: bool) -> Option<(u8, u8, u8)> {
    if open {
        return None;
    }
    let body: String = keys
        .get(1..keys.len().saturating_sub(1))?
        .iter()
        .filter_map(plain_char)
        .collect();
    crate::terminal::parse_bg_reply(format!("\x1b]{body}\x1b\\").as_bytes())
}

/// How the keys held so far read against the answer the terminal sends for its background.
enum Shape {
    /// Fits the answer so far, so more keys are needed.
    Partial,
    /// The whole answer, terminator and all.
    Complete,
    /// Cannot be the answer.
    Mismatch,
}

/// Applies the swallow rule to one event: holds a key that may be part of a late answer, sends
/// every message the screen must see, and reports whether the loop can go on.
fn admit(
    tx: &Sender<Msg>,
    event: Event,
    rule: &mut Swallow,
    candidate: &mut Vec<KeyEvent>,
) -> bool {
    match *rule {
        Swallow::Off => send_event(tx, event),
        // Nothing is held yet, so only an opener can start a candidate. Any other event is the
        // operator's and goes on at once.
        Swallow::Armed if candidate.is_empty() => match event {
            Event::Key(key) if is_alt_bracket(&key) => {
                candidate.push(key);
                true
            }
            other => send_event(tx, other),
        },
        // A candidate is open. Keys are held until they prove to be the answer or prove not to be,
        // and an event that says nothing either way goes on while the candidate stays open.
        Swallow::Armed | Swallow::Open => {
            let open = *rule == Swallow::Open;
            match event {
                Event::Key(key) => {
                    candidate.push(key);
                    match reply_shape(candidate, open) {
                        // The whole answer is the late reply the screen must not type, and the
                        // background it names goes to the screen instead.
                        Shape::Complete => {
                            let page = answered_page(candidate, open);
                            candidate.clear();
                            *rule = Swallow::Off;
                            page.is_none_or(|page| tx.send(Msg::Background { page }).is_ok())
                        }
                        Shape::Partial if candidate.len() < CANDIDATE_LIMIT => true,
                        // What was held was the operator typing after all, so it goes out in the
                        // order it came.
                        Shape::Partial | Shape::Mismatch => {
                            let sent = replay(tx, candidate);
                            *rule = Swallow::Armed;
                            sent
                        }
                    }
                }
                // No paste is part of an answer, so the held keys were the operator's.
                Event::Paste(text) => {
                    let sent = replay(tx, candidate);
                    *rule = Swallow::Armed;
                    sent && send_event(tx, Event::Paste(text))
                }
                other => send_event(tx, other),
            }
        }
    }
}

/// Sends what one event stands for, and reports whether the receiver is still there.
fn send_event(tx: &Sender<Msg>, event: Event) -> bool {
    map_event(event).is_none_or(|message| tx.send(message).is_ok())
}

/// Hands held keys back to the screen in the order they came, and reports whether the receiver is
/// still there.
fn replay(tx: &Sender<Msg>, candidate: &mut Vec<KeyEvent>) -> bool {
    candidate
        .drain(..)
        .all(|key| send_event(tx, Event::Key(key)))
}

/// Reads the held keys against the answer shape. `open` says the buffer starts after the answer's
/// opener, because the start-up read ended inside it, so the leading part of the answer is gone.
fn reply_shape(keys: &[KeyEvent], open: bool) -> Shape {
    if open {
        open_shape(keys)
    } else {
        armed_shape(keys)
    }
}

/// The opener, then `11`, then `rgb:` one character per key, three channels of one to four hex
/// digits joined by `/`, then the terminator.
fn armed_shape(keys: &[KeyEvent]) -> Shape {
    let Some(first) = keys.first() else {
        return Shape::Partial;
    };
    if !is_alt_bracket(first) {
        return Shape::Mismatch;
    }
    let mut at = 1;
    for expected in "11;rgb:".chars() {
        let Some(key) = keys.get(at) else {
            return Shape::Partial;
        };
        if plain_char(key) != Some(expected) {
            return Shape::Mismatch;
        }
        at += 1;
    }
    channels(&keys[at..])
}

/// Three channels of one to four hex digits joined by `/`, then the terminator.
fn channels(keys: &[KeyEvent]) -> Shape {
    let mut at = 0;
    let mut digits = 0;
    let mut slashes = 0;
    while let Some(key) = keys.get(at) {
        at += 1;
        if is_reply_end(key) {
            return if slashes == 2 && digits > 0 {
                Shape::Complete
            } else {
                Shape::Mismatch
            };
        }
        match plain_char(key) {
            Some(c) if c.is_ascii_hexdigit() => {
                digits += 1;
                if digits > 4 {
                    return Shape::Mismatch;
                }
            }
            Some('/') if slashes < 2 && digits > 0 => {
                slashes += 1;
                digits = 0;
            }
            _ => return Shape::Mismatch,
        }
    }
    Shape::Partial
}

/// The answer's own characters up to the terminator. The opener and any leading part of it were
/// left in the start-up window, so only the character class can be checked.
fn open_shape(keys: &[KeyEvent]) -> Shape {
    for key in keys {
        if is_reply_end(key) {
            return Shape::Complete;
        }
        if !plain_char(key).is_some_and(|c| c.is_ascii_hexdigit() || ";:/rgb".contains(c)) {
            return Shape::Mismatch;
        }
    }
    Shape::Partial
}

/// The character a key event types when no modifier is held. The body of an answer is plain
/// characters, so a modified key there is never part of it.
fn plain_char(key: &KeyEvent) -> Option<char> {
    if matches!(key.kind, KeyEventKind::Release) || !key.modifiers.is_empty() {
        return None;
    }
    match key.code {
        KeyCode::Char(c) => Some(c),
        _ => None,
    }
}

/// Whether a key event is the `ESC ]` that opens an answer, which crossterm reports as one Alt+`]`
/// press.
fn is_alt_bracket(key: &KeyEvent) -> bool {
    !matches!(key.kind, KeyEventKind::Release)
        && key.code == KeyCode::Char(']')
        && key.modifiers == KeyModifiers::ALT
}

/// Whether a key event ends an answer: `ESC \`, the string terminator, or BEL, which crossterm
/// reports as Ctrl+`g`.
fn is_reply_end(key: &KeyEvent) -> bool {
    if matches!(key.kind, KeyEventKind::Release) {
        return false;
    }
    match key.code {
        KeyCode::Char('\\') => key.modifiers == KeyModifiers::ALT,
        KeyCode::Char('g') => key.modifiers == KeyModifiers::CONTROL,
        _ => false,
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
        let source = std::thread::spawn(move || {
            pump(
                &tx,
                &SystemClock,
                false,
                &flag,
                Swallow::Off,
                Duration::from_secs(2),
                poll,
                read,
            )
        });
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
        let source = std::thread::spawn(move || {
            pump(
                &tx,
                &SystemClock,
                false,
                &flag,
                Swallow::Off,
                Duration::from_secs(2),
                poll,
                read,
            )
        });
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
        let source = std::thread::spawn(move || {
            pump(
                &tx,
                &SystemClock,
                false,
                &flag,
                Swallow::Off,
                Duration::from_secs(2),
                poll,
                read,
            )
        });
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

    /// One key press of a scripted input.
    fn press(c: char, modifiers: KeyModifiers) -> Event {
        Event::Key(KeyEvent::new(KeyCode::Char(c), modifiers))
    }

    /// The events crossterm reports for the terminal's answer to the background query: the opener
    /// and the terminator as Alt presses, every character of the body as a plain key.
    fn late_reply(rgb: &str) -> Vec<Event> {
        let mut events = vec![press(']', KeyModifiers::ALT)];
        events.extend(
            format!("11;rgb:{rgb}")
                .chars()
                .map(|c| press(c, KeyModifiers::NONE)),
        );
        events.push(press('\\', KeyModifiers::ALT));
        events
    }

    /// The messages the operator's own input produced, in order: keys and pastes.
    fn typed(messages: &[Msg]) -> Vec<Msg> {
        messages
            .iter()
            .filter(|message| matches!(message, Msg::Key(_) | Msg::Paste(_)))
            .cloned()
            .collect()
    }

    /// Spawns a pump over a scripted input. Every poll is ready at once and the read closes the
    /// input after the last event, so the script is the loop's only input.
    fn spawn_scripted(
        swallow: Swallow,
        disarm_after: Duration,
        events: Vec<Event>,
    ) -> (std::sync::mpsc::Receiver<Msg>, std::thread::JoinHandle<()>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let queue = std::sync::Mutex::new(std::collections::VecDeque::from(events));
        let read = move || -> std::io::Result<Event> {
            match queue.lock().unwrap().pop_front() {
                Some(event) => Ok(event),
                None => Err(std::io::Error::other("no input")),
            }
        };
        let idle = std::sync::Arc::new(AtomicBool::new(false));
        let source = std::thread::spawn(move || {
            pump(
                &tx,
                &SystemClock,
                false,
                &idle,
                swallow,
                disarm_after,
                |_wait: Duration| -> std::io::Result<bool> { Ok(true) },
                read,
            )
        });
        (rx, source)
    }

    /// A reply that misses the read window is the terminal's, not the operator's, so not one of its
    /// keys reaches the screen and no tab opens and no menu opens.
    #[test]
    fn dl_02_a_late_reply_is_not_typed() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (rx, source) = spawn_scripted(
            Swallow::Armed,
            Duration::from_secs(2),
            late_reply("1e1e/1e1e/1e1e"),
        );
        source.join().unwrap();
        let got: Vec<Msg> = rx.try_iter().collect();
        assert!(typed(&got).is_empty(), "{got:?}");
    }

    /// A reply terminated by BEL instead of `ESC \` is still the terminal's: crossterm reports the
    /// BEL as Ctrl+g, so that press ends the answer rather than being replayed as a typed key.
    #[test]
    fn dl_02_a_late_reply_ending_in_bel_is_not_typed() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let mut events = late_reply("1e1e/1e1e/1e1e");
        events.pop();
        events.push(press('g', KeyModifiers::CONTROL));
        let (rx, source) = spawn_scripted(Swallow::Armed, Duration::from_secs(2), events);
        source.join().unwrap();
        let got: Vec<Msg> = rx.try_iter().collect();
        assert!(typed(&got).is_empty(), "{got:?}");
    }

    /// A real Alt+] followed by an ordinary key cannot become a reply, so both keys go out as soon
    /// as the second one settles it, without waiting for the deadline.
    #[test]
    fn dl_02_a_typed_alt_bracket_is_replayed() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (rx, source) = spawn_scripted(
            Swallow::Armed,
            Duration::from_secs(30),
            vec![
                press(']', KeyModifiers::ALT),
                press('r', KeyModifiers::NONE),
            ],
        );
        let mut got = Vec::new();
        while got.len() < 2 {
            match rx.recv_timeout(Duration::from_secs(2)) {
                Ok(message @ Msg::Key(_)) => got.push(message),
                Ok(_) => {}
                Err(_) => panic!("the keys did not arrive within two seconds"),
            }
        }
        drop(rx);
        source.join().unwrap();
        assert_eq!(got, vec![Msg::Key(Key::Alt(']')), Msg::Key(Key::Char('r'))]);
    }

    /// A lone Alt+] with no reply behind it is a key after all, and the wait for it ends at the
    /// deadline rather than whenever the next key happens to come.
    #[test]
    fn dl_02_a_lone_alt_bracket_is_delivered_when_the_rule_disarms() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (tx, rx) = std::sync::mpsc::channel();
        let offered = std::sync::Arc::new(AtomicBool::new(true));
        let first = std::sync::Arc::clone(&offered);
        let poll = move |wait: Duration| -> std::io::Result<bool> {
            // The opener is ready at once, then the terminal says nothing more.
            if first.swap(false, Ordering::SeqCst) {
                return Ok(true);
            }
            std::thread::sleep(wait);
            Ok(false)
        };
        let read = || -> std::io::Result<Event> { Ok(press(']', KeyModifiers::ALT)) };
        let idle = std::sync::Arc::new(AtomicBool::new(false));
        let started = Instant::now();
        let source = std::thread::spawn(move || {
            pump(
                &tx,
                &SystemClock,
                false,
                &idle,
                Swallow::Armed,
                Duration::from_millis(50),
                poll,
                read,
            )
        });
        // Ticks keep arriving, so only an overall deadline can end a broken wait.
        let deadline = Instant::now() + Duration::from_secs(5);
        let message = loop {
            if Instant::now() >= deadline {
                panic!("the key did not arrive within five seconds");
            }
            match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Msg::Key(key)) => break key,
                Ok(_) => {}
                Err(_) => panic!("the key did not arrive within five seconds"),
            }
        };
        let waited = started.elapsed();
        drop(rx);
        source.join().unwrap();
        assert_eq!(message, Key::Alt(']'));
        assert!(
            waited >= Duration::from_millis(40),
            "the key came {waited:?} after the loop started"
        );
    }

    /// A resize lands between two keys of a late reply, and the rule keeps waiting for the answer
    /// across it rather than taking the resize as its end.
    #[test]
    fn dl_02_a_resize_inside_a_late_reply_does_not_break_the_swallow() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let mut events = vec![press(']', KeyModifiers::ALT)];
        events.extend("11;rgb:1e".chars().map(|c| press(c, KeyModifiers::NONE)));
        events.push(Event::Resize(80, 24));
        events.extend("1e/1e1e/1e1e".chars().map(|c| press(c, KeyModifiers::NONE)));
        events.push(press('\\', KeyModifiers::ALT));
        let (rx, source) = spawn_scripted(Swallow::Armed, Duration::from_secs(2), events);
        source.join().unwrap();
        let got: Vec<Msg> = rx.try_iter().collect();
        let resized: Vec<Msg> = got
            .iter()
            .filter(|message| matches!(message, Msg::Resize { .. }))
            .cloned()
            .collect();
        assert_eq!(resized, vec![Msg::Resize { cols: 80, rows: 24 }]);
        assert!(typed(&got).is_empty(), "{got:?}");
    }

    /// A paste is never part of a reply, so a candidate holding an Alt+] ends as a mismatch and the
    /// key goes out before the paste.
    #[test]
    fn dl_02_a_paste_inside_a_candidate_replays_it() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (rx, source) = spawn_scripted(
            Swallow::Armed,
            Duration::from_secs(2),
            vec![press(']', KeyModifiers::ALT), Event::Paste("y".to_string())],
        );
        source.join().unwrap();
        let got: Vec<Msg> = rx.try_iter().collect();
        assert_eq!(
            typed(&got),
            vec![Msg::Key(Key::Alt(']')), Msg::Paste("y".to_string())]
        );
    }

    /// The rule drops one answer only, so a second one in the same window is the operator's keys and
    /// reaches the screen.
    #[test]
    fn dl_02_only_one_sequence_is_swallowed() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let second = late_reply("ffff/ffff/ffff");
        let mut events = late_reply("1e1e/1e1e/1e1e");
        events.extend(second.clone());
        let (rx, source) = spawn_scripted(Swallow::Armed, Duration::from_secs(2), events);
        source.join().unwrap();
        let got: Vec<Msg> = rx.try_iter().collect();
        let expected: Vec<Msg> = second.into_iter().filter_map(map_event).collect();
        assert_eq!(typed(&got), expected);
    }

    /// A start-up read that ended inside a reply leaves the rule open, so the rest of that reply is
    /// dropped even though its opener was never read as a key.
    #[test]
    fn dl_02_a_window_that_ended_inside_a_reply_starts_open() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let mut events: Vec<Event> = "1e/1e1e"
            .chars()
            .map(|c| press(c, KeyModifiers::NONE))
            .collect();
        events.push(press('\\', KeyModifiers::ALT));
        let (rx, source) = spawn_scripted(Swallow::Open, Duration::from_secs(2), events);
        source.join().unwrap();
        let got: Vec<Msg> = rx.try_iter().collect();
        assert!(typed(&got).is_empty(), "{got:?}");
    }

    /// With the rule off every key goes out as it comes.
    #[test]
    fn dl_02_off_passes_every_key() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (rx, source) = spawn_scripted(
            Swallow::Off,
            Duration::from_secs(2),
            vec![
                press(']', KeyModifiers::ALT),
                press('1', KeyModifiers::NONE),
            ],
        );
        source.join().unwrap();
        let got: Vec<Msg> = rx.try_iter().collect();
        assert_eq!(
            typed(&got),
            vec![Msg::Key(Key::Alt(']')), Msg::Key(Key::Char('1'))]
        );
    }

    /// The pump over a script whose reply openers arrive after the screen asked for its
    /// background again, as a live probe does: the read marks the probe sent just before it hands
    /// over each opener, the order the screen's write and the terminal's answer take.
    fn spawn_probed(
        events: Vec<Event>,
    ) -> (std::sync::mpsc::Receiver<Msg>, std::thread::JoinHandle<()>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let queue = std::sync::Mutex::new(std::collections::VecDeque::from(events));
        let read = move || -> std::io::Result<Event> {
            match queue.lock().unwrap().pop_front() {
                Some(event) => {
                    if matches!(&event, Event::Key(key) if is_alt_bracket(key)) {
                        probe_sent();
                    }
                    Ok(event)
                }
                None => Err(std::io::Error::other("no input")),
            }
        };
        let idle = std::sync::Arc::new(AtomicBool::new(false));
        let source = std::thread::spawn(move || {
            pump(
                &tx,
                &SystemClock,
                false,
                &idle,
                Swallow::Off,
                Duration::from_secs(2),
                |_wait: Duration| -> std::io::Result<bool> { Ok(true) },
                read,
            )
        });
        (rx, source)
    }

    /// A wheel step under capture, the mouse event a scripted input carries.
    fn wheel() -> Event {
        use crossterm::event::MouseEvent;
        Event::Mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 3,
            row: 4,
            modifiers: KeyModifiers::NONE,
        })
    }

    /// The answers to live background probes become one background message each, and keys, pastes
    /// and mouse events around them, and a mouse event and a resize inside one, reach the screen
    /// whole and in the order they came.
    #[test]
    fn a_live_probe_answer_turns_into_a_background_and_keeps_input_whole() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let mut events = vec![
            press('j', KeyModifiers::NONE),
            Event::Paste("one".to_string()),
            wheel(),
        ];
        events.extend(late_reply("ffff/ffff/ffff"));
        events.push(press('k', KeyModifiers::NONE));
        events.push(Event::Paste("two".to_string()));
        let mut dark = late_reply("1e1e/1e1e/1e1e");
        dark.insert(5, wheel());
        dark.insert(9, Event::Resize(100, 30));
        events.extend(dark);
        events.push(press(']', KeyModifiers::ALT));
        events.push(press('x', KeyModifiers::NONE));
        let (rx, source) = spawn_probed(events);
        source.join().unwrap();
        let got: Vec<Msg> = rx.try_iter().collect();
        let input: Vec<Msg> = got
            .iter()
            .filter(|message| {
                matches!(
                    message,
                    Msg::Key(_)
                        | Msg::Paste(_)
                        | Msg::Wheel { .. }
                        | Msg::Resize { cols: 100, .. }
                        | Msg::Background { .. }
                )
            })
            .cloned()
            .collect();
        assert_eq!(
            input,
            vec![
                Msg::Key(Key::Char('j')),
                Msg::Paste("one".to_string()),
                Msg::Wheel { up: false },
                Msg::Background {
                    page: (255, 255, 255)
                },
                Msg::Key(Key::Char('k')),
                Msg::Paste("two".to_string()),
                Msg::Wheel { up: false },
                Msg::Resize {
                    cols: 100,
                    rows: 30
                },
                Msg::Background { page: (30, 30, 30) },
                Msg::Key(Key::Alt(']')),
                Msg::Key(Key::Char('x')),
            ],
            "{got:?}"
        );
    }

    /// With no probe out, the keys an answer is made of are the operator's own and go out as typed.
    #[test]
    fn no_probe_out_means_no_background_is_read() {
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let events = late_reply("ffff/ffff/ffff");
        let (rx, source) = spawn_scripted(Swallow::Off, Duration::from_secs(2), events.clone());
        source.join().unwrap();
        let got: Vec<Msg> = rx.try_iter().collect();
        assert!(
            !got.iter()
                .any(|message| matches!(message, Msg::Background { .. })),
            "{got:?}"
        );
        let expected: Vec<Msg> = events.into_iter().filter_map(map_event).collect();
        assert_eq!(typed(&got), expected);
    }
}
