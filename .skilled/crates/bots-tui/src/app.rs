// ───────────────────────────────────────────────────────────────────
// MODULE: Draw Loop
// ───────────────────────────────────────────────────────────────────

//! The loop that draws a frame and reads the next message.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ratatui::backend::{Backend, ClearType};
use ratatui::Terminal;

use crate::cli::Program;
use crate::data::{ChatWorker, ThreadGuard, Worker};
use crate::event::EventSource;
use crate::notify_osc::OscBackend;
use crate::state::{Effect, Msg, Source, State, StatusLine};
use crate::Options;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The loop's own state, its channel ends and the worker it hands effects to.
pub struct App<'t, B: Backend> {
    terminal: &'t mut Terminal<B>,
    /// Everything the reducer reads and the view draws.
    pub state: State,
    rx: Receiver<Msg>,
    tx: Sender<Msg>,
    worker: Option<Worker>,
    chat: Option<ChatWorker>,
    opts: Options,
    bell: bool,
    /// The desktop notification a rise in the open count posts, or `None` for the plain bell.
    notifier: Option<OscBackend>,
    /// The open count the title last named, so a count that did not change writes nothing.
    title: Option<usize>,
    out: Box<dyn std::io::Write + Send>,
    /// Whether the working mark is moving, shared with the event source so it ticks faster only
    /// then.
    working: Arc<AtomicBool>,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The terminal title for a count of open items.
pub fn title_text(open: usize) -> String {
    if open == 0 {
        "bots".to_string()
    } else {
        format!("! {open} waiting - bots")
    }
}

impl<'t, B: Backend> App<'t, B> {
    /// Builds the loop and starts its worker.
    pub fn new(terminal: &'t mut Terminal<B>, program: Program, opts: Options) -> App<'t, B> {
        let (tx, rx) = mpsc::channel::<Msg>();
        // The checkout names this screen's own identity, so it is read before the program moves on.
        let state = State {
            checkout: Some(program.repo.to_string_lossy().into_owned()),
            // Every clock the screen draws reads the machine's own zone, because a routine's next
            // fire is a time the operator has to act on.
            local_offset: crate::local_offset,
            mouse: opts.mouse,
            ..State::default()
        };
        // The loop thread never starts a process, so every read and write goes to the read worker
        // and every chat send to the chat worker.
        let chat = ChatWorker::spawn(program.clone(), tx.clone());
        let worker = Worker::spawn(program, tx.clone());
        App {
            terminal,
            state,
            rx,
            tx,
            worker: Some(worker),
            chat: Some(chat),
            opts,
            bell: false,
            notifier: None,
            title: None,
            out: Box::new(std::io::stdout()),
            working: Arc::new(AtomicBool::new(false)),
        }
    }

    /// A second sender, for the event source and the worker.
    pub fn sender(&self) -> Sender<Msg> {
        self.tx.clone()
    }

    /// The flag the event source reads to tick faster while the working mark moves.
    pub fn working(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.working)
    }

    /// Turns the bell on or off.
    pub fn set_bell(&mut self, on: bool) {
        self.bell = on;
    }

    /// Sets the desktop notification a rise in the open count posts, or `None` for the plain bell.
    pub fn set_notifier(&mut self, notifier: Option<OscBackend>) {
        self.notifier = notifier;
    }

    /// Replaces the sink the screen writes outside the frame.
    pub fn set_out(&mut self, out: Box<dyn std::io::Write + Send>) {
        self.out = out;
    }

    /// Writes the terminal title for a count of open items and remembers the count it named.
    ///
    /// The title goes through the sink, so a test can read it, and a write that fails is dropped,
    /// so a screen whose reader has gone never turns a title into a failure.
    pub fn write_title(&mut self, open: usize) {
        let _ = write!(self.out, "\x1b]2;{}\x1b\\", title_text(open));
        let _ = self.out.flush();
        self.title = Some(open);
    }

    /// Paints every cell of the next frame again without asking the terminal anything.
    ///
    /// The clear asks for no cursor position and leaves both buffers blank, so a terminal that
    /// never answers a cursor request still gets every cell back rather than the cells that
    /// changed.
    fn repaint(&mut self) {
        let _ = self.terminal.backend_mut().clear_region(ClearType::All);
        self.terminal.swap_buffers();
    }

    /// Reduces one message, hands off its effects and reports a quit.
    pub fn handle(&mut self, msg: Msg) -> Option<i32> {
        let before = self.state.open_count;
        let effects = crate::state::update(&mut self.state, msg);
        // The event source ticks faster only while the working mark moves, so the flag follows
        // every message that can start or end a send.
        self.working
            .store(crate::state::spinner_moving(&self.state), Ordering::Relaxed);
        self.ring_on_rise(before);
        self.retitle();
        for effect in effects {
            match effect {
                // A quit ends the loop at once, so nothing queued behind it is sent.
                Effect::Quit { code } => {
                    self.shutdown();
                    return Some(code);
                }
                // The repaint leaves both buffers blank, so the next draw paints every cell.
                Effect::Redraw => self.repaint(),
                // The modes are off across the stop, so the screen is repainted and the tab read
                // again once the shell hands it back. A screen with no shell to stop to says so
                // and keeps drawing, because nothing would continue a screen that stopped itself.
                Effect::Suspend => {
                    if crate::terminal::suspend() {
                        self.repaint();
                        // Leaving the modes popped the title the screen pushed, so write it again.
                        if let Some(open) = self.title {
                            self.write_title(open);
                        }
                        for effect in crate::state::refresh(&mut self.state) {
                            if let Some(worker) = &self.worker {
                                worker.submit(&effect);
                            }
                        }
                    } else {
                        self.state.last_error = Some(StatusLine {
                            source: Source::Shell,
                            text: "Ctrl+Z: no shell to suspend to".to_string(),
                        });
                    }
                }
                Effect::Fetch { .. }
                | Effect::FetchRefresh { .. }
                | Effect::FetchConversation { .. }
                | Effect::Answer { .. }
                | Effect::Verb { .. }
                | Effect::ListConversations { .. } => {
                    if let Some(worker) = &self.worker {
                        worker.submit(&effect);
                    }
                }
                Effect::ChatSend { .. } | Effect::ChatSendTo { .. } => {
                    if let Some(chat) = &self.chat {
                        chat.submit(&effect);
                    }
                }
            }
        }
        None
    }

    /// Posts one desktop notification naming the open count when a read found more open items
    /// than the read before, or rings the plain bell on a terminal that shows no notification.
    /// Inside tmux it does both.
    ///
    /// A write that fails is dropped, so a screen whose reader has gone never turns a bell into a
    /// failure.
    fn ring_on_rise(&mut self, before: Option<usize>) {
        if !self.bell {
            return;
        }
        let (Some(before), Some(after)) = (before, self.state.open_count) else {
            return;
        };
        if after <= before {
            return;
        }
        if let Some(notifier) = self.notifier.as_mut() {
            let _ = notifier.notify(&mut self.out, &format!("bots: {after} waiting"));
            // tmux drops the wrapped sequence by default and while the pane is hidden, so the
            // plain bell follows it there and the flag always alerts something.
            if !notifier.passes_through_tmux() {
                return;
            }
        }
        let _ = self.out.write_all(&[0x07]);
        let _ = self.out.flush();
    }

    /// Rewrites the terminal title when the count of open items changed.
    ///
    /// The count is compared with the one the title already names, so the start write of `bots`
    /// is not repeated by a first read that finds nothing open.
    fn retitle(&mut self) {
        let Some(after) = self.state.open_count else {
            return;
        };
        if self.title == Some(after) {
            return;
        }
        self.write_title(after);
    }

    /// Handles worker replies, a Msg::ChatSent from the chat worker included, until nothing is in flight, false on timeout.
    pub fn settle(&mut self, deadline: Duration) -> bool {
        let started = Instant::now();
        loop {
            if self.idle() {
                return true;
            }
            let Some(left) = deadline.checked_sub(started.elapsed()) else {
                return false;
            };
            match self.rx.recv_timeout(left) {
                Ok(msg) => {
                    if self.handle(msg).is_some() {
                        return true;
                    }
                }
                Err(_) => return false,
            }
        }
    }

    /// Draws one frame from the state.
    pub fn draw(&mut self) {
        let _ = self.try_draw();
    }

    /// Stops both workers, once, however the loop leaves. The chat worker is let go, never joined.
    fn shutdown(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.shutdown();
        }
        if let Some(chat) = self.chat.take() {
            chat.shutdown();
        }
    }

    /// Whether no read is out, no answer is waiting for its reply, no verb is waiting for its
    /// reply and no chat send or conversation list read is out.
    fn idle(&self) -> bool {
        !self.state.status.in_flight
            && !self.state.activity.in_flight
            && !self.state.inbox.in_flight
            && !self.state.routines.in_flight
            && !self.state.chat.in_flight
            && !self.state.chat_view.listing
            && self.state.chat_view.sending.is_none()
            && self.state.pending_answers.is_empty()
            && self.state.pending_verbs.is_empty()
    }

    /// Draws one frame and reports a terminal that refused it.
    fn try_draw(&mut self) -> std::io::Result<()> {
        let state = &self.state;
        let opts = &self.opts;
        match self
            .terminal
            .draw(|frame| crate::screens::draw(frame, state, opts))
        {
            Ok(_) => Ok(()),
            Err(error) => Err(std::io::Error::other(error.to_string())),
        }
    }
}

impl<'t, B: Backend> Drop for App<'t, B> {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// The notifier a start takes. The detection reads `TERM_PROGRAM` and `TMUX`, which only a
/// `--bell` start uses, so a start without the flag never reads them.
fn notifier_for(bell: bool, detect: impl FnOnce() -> Option<OscBackend>) -> Option<OscBackend> {
    if bell {
        detect()
    } else {
        None
    }
}

/// Runs the loop until it quits and returns its exit code.
pub fn run<B: Backend>(
    terminal: &mut Terminal<B>,
    mut events: Box<dyn EventSource>,
    program: Program,
    opts: Options,
    bell: bool,
) -> i32 {
    let mut app = App::new(terminal, program, opts);
    app.set_bell(bell);
    app.set_notifier(notifier_for(bell, OscBackend::detect));
    // The guard has entered title mode, so the screen names itself before the first read lands.
    app.write_title(0);
    let tx = app.sender();
    // A terminal that hangs up leaves no message behind, so the loop watches its own input when
    // the keys arrive from a terminal.
    let watched = crate::terminal::input_is_terminal();
    // The event source ticks faster while a send is out, so it reads the flag the loop sets.
    events.watch_working(app.working());
    // The input thread ends with the process, so it is never joined.
    let input = std::thread::Builder::new()
        .name("bots-ui-input".to_string())
        .spawn(move || {
            let _guard = ThreadGuard::new(tx.clone(), "input");
            events.run(tx);
        });
    if input.is_err() {
        app.shutdown();
        return 1;
    }
    if app.try_draw().is_err() {
        app.shutdown();
        return 1;
    }
    loop {
        // A hung-up terminal can leave the input thread stuck inside its read, so the loop wakes
        // on its own and takes a pending termination signal itself. A hang-up that arrives with no
        // signal is taken as the hang-up signal, because nothing else would end the screen.
        let msg = match app.rx.recv_timeout(Duration::from_millis(250)) {
            Ok(msg) => msg,
            Err(mpsc::RecvTimeoutError::Timeout) => match crate::event::signal_message() {
                Some(msg) => msg,
                None if watched && crate::terminal::hung_up() => Msg::Terminate {
                    signal: libc::SIGHUP,
                },
                None => continue,
            },
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                app.shutdown();
                return 1;
            }
        };
        if let Some(code) = app.handle(msg) {
            return code;
        }
        // A burst of replies costs one draw, so every waiting message is taken before it.
        while let Ok(msg) = app.rx.try_recv() {
            if let Some(code) = app.handle(msg) {
                return code;
            }
        }
        // A message handled just before a hang-up draws on the dead terminal, so a pending signal
        // or the hang-up itself names the exit before the failed draw does.
        if app.try_draw().is_err() {
            let ended = match crate::event::signal_message() {
                Some(msg) => Some(msg),
                None if watched && crate::terminal::hung_up() => Some(Msg::Terminate {
                    signal: libc::SIGHUP,
                }),
                None => None,
            };
            if let Some(code) = ended.and_then(|msg| app.handle(msg)) {
                return code;
            }
            app.shutdown();
            return 1;
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{test_dir, test_program};
    use crate::event::ScriptedEvents;
    use crate::keys::Key;
    use crate::state::{BotId, ChatMode, Tab};
    use ratatui::backend::TestBackend;

    /// A terminal the loop can draw into without a real screen.
    fn test_terminal() -> Terminal<TestBackend> {
        Terminal::new(TestBackend::new(80, 24)).expect("the test terminal starts")
    }

    /// The calls the fixture logged, one per line.
    fn logged(log: &std::path::Path) -> String {
        std::fs::read_to_string(log).unwrap_or_default()
    }

    #[test]
    fn closed_input_writes_nothing() {
        // The main loop reads the process-wide signal flag, so it must not run
        // beside a test that raises one.
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let dir = test_dir("closed-input-writes-nothing");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let mut terminal = test_terminal();
        let mut app = App::new(&mut terminal, program, Options::default());

        assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
        assert_eq!(
            app.handle(Msg::Tick {
                now: 1_795_641_244_000
            }),
            None
        );
        assert!(app.settle(Duration::from_secs(10)));
        assert_eq!(app.state.inbox.rows.len(), 3);

        app.state.active_tab = Tab::Inbox;
        let first = app.state.inbox.rows[0].id.clone();
        app.state.inbox_view.selected = Some(first);

        assert_eq!(app.handle(Msg::InputClosed), Some(0));

        let calls = logged(&log);
        assert!(
            calls.lines().any(|line| line.starts_with("inbox --json")),
            "{calls}"
        );
        assert!(
            calls.lines().any(|line| line.starts_with("status --json")),
            "{calls}"
        );
        assert!(
            !calls.lines().any(|line| line.starts_with("answer")),
            "{calls}"
        );

        let dir = test_dir("closed-input-writes-nothing-run");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let mut terminal = test_terminal();
        let events = Box::new(ScriptedEvents::new(vec![
            Msg::Resize { cols: 80, rows: 24 },
            Msg::Tick {
                now: 1_795_641_244_000,
            },
        ]));
        assert_eq!(
            run(&mut terminal, events, program, Options::default(), false),
            0
        );
        let calls = logged(&log);
        assert!(
            !calls.lines().any(|line| line.starts_with("answer")),
            "{calls}"
        );
    }

    #[test]
    fn empty_frame_draws() {
        let dir = test_dir("empty-frame-draws");
        let program = test_program(&dir.join("argv.log"), "ok");
        let mut terminal = test_terminal();
        {
            let mut app = App::new(&mut terminal, program, Options::default());
            app.draw();
        }
        let buffer = terminal.backend().buffer();
        for cell in buffer.content() {
            assert_eq!(cell.symbol(), " ");
        }
    }

    #[test]
    fn esc_writes_nothing() {
        let dir = test_dir("esc-writes-nothing");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let mut terminal = test_terminal();
        let mut app = App::new(&mut terminal, program, Options::default());

        assert_eq!(app.handle(Msg::Key(Key::Esc)), None);
        assert!(app.settle(Duration::from_secs(10)));

        let calls = logged(&log);
        assert!(
            !calls.lines().any(|line| line.starts_with("answer")),
            "{calls}"
        );
    }

    #[test]
    fn run_returns_the_quit_code() {
        // The main loop reads the process-wide signal flag, so it must not run
        // beside a test that raises one.
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let dir = test_dir("run-returns-the-quit-code");
        let log = dir.join("argv.log");

        let program = test_program(&log, "ok");
        let mut terminal = test_terminal();
        let events = Box::new(ScriptedEvents::new(vec![Msg::Terminate { signal: 15 }]));
        assert_eq!(
            run(&mut terminal, events, program, Options::default(), false),
            143
        );

        let program = test_program(&log, "ok");
        let mut terminal = test_terminal();
        let events = Box::new(ScriptedEvents::new(vec![Msg::ThreadLost {
            thread: "input",
        }]));
        assert_eq!(
            run(&mut terminal, events, program, Options::default(), false),
            1
        );
    }

    #[test]
    fn chat_send_does_not_hold_the_quit() {
        let dir = test_dir("chat-send-does-not-hold-the-quit");
        let log = dir.join("argv.log");
        let program = test_program(&log, "chat-slow");
        let mut terminal = test_terminal();
        let mut app = App::new(&mut terminal, program, Options::default());

        // A key resolves against the size, so the terminal is sized before one is sent.
        assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
        app.state.active_tab = Tab::Chat;
        app.state.chat_view.bot = Some(BotId("hello".into()));
        app.state.chat_view.mode = ChatMode::Typing;
        app.state.chat_view.draft = "hi".into();
        assert_eq!(app.handle(Msg::Key(Key::Enter)), None);
        // Long enough for the send to be out and the fixture to be sleeping on it.
        std::thread::sleep(Duration::from_millis(300));

        // The first press draws the exit hint, and the second one leaves at once.
        assert_eq!(app.handle(Msg::Key(Key::Ctrl('d'))), None);
        let started = Instant::now();
        assert_eq!(app.handle(Msg::Key(Key::Ctrl('d'))), Some(0));
        let elapsed = started.elapsed();
        assert!(elapsed < Duration::from_millis(500), "{elapsed:?}");

        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline && !logged(&log).contains("fixture-chat-done") {
            std::thread::sleep(Duration::from_millis(100));
        }
        let calls = logged(&log);
        assert!(calls.contains("fixture-chat-done"), "{calls}");
    }

    /// A chat send turns the event source's fast tick on and its reply turns it off, through the
    /// flag the App shares.
    #[test]
    fn tx_07_a_chat_send_sets_the_working_flag_and_its_reply_clears_it() {
        let dir = test_dir("a-chat-send-sets-the-working-flag-and-its-reply-clears-it");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let mut terminal = test_terminal();
        let mut app = App::new(&mut terminal, program, Options::default());

        // A key resolves against the size, so the terminal is sized before one is sent.
        assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
        app.state.active_tab = Tab::Chat;
        app.state.chat_view.bot = Some(BotId("hello".into()));
        app.state.chat_view.mode = ChatMode::Typing;
        app.state.chat_view.draft = "hi".into();
        assert_eq!(app.handle(Msg::Key(Key::Enter)), None);
        assert!(app.working().load(Ordering::Relaxed));
        assert!(app.settle(Duration::from_secs(10)));
        assert!(!app.working().load(Ordering::Relaxed));
    }

    /// The loop gives its working flag to the event source, so the source that ticks is the one
    /// the loop sets.
    #[test]
    fn tx_07_the_loop_hands_its_working_flag_to_the_event_source() {
        // The main loop reads the process-wide signal flag, so it must not run
        // beside a test that raises one.
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let seen = Arc::new(std::sync::Mutex::new(false));
        struct Probe {
            seen: Arc<std::sync::Mutex<bool>>,
        }
        impl EventSource for Probe {
            fn watch_working(&mut self, _working: Arc<AtomicBool>) {
                *self.seen.lock().unwrap() = true;
            }

            fn run(self: Box<Self>, tx: Sender<Msg>) {
                let _ = tx.send(Msg::InputClosed);
            }
        }
        let dir = test_dir("the-loop-hands-its-working-flag-to-the-event-source");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let mut terminal = test_terminal();
        assert_eq!(
            run(
                &mut terminal,
                Box::new(Probe {
                    seen: Arc::clone(&seen),
                }),
                program,
                Options::default(),
                false
            ),
            0
        );
        assert!(*seen.lock().unwrap());
    }

    /// A terminal whose first frame lands and whose later frames fail. The failing draw raises
    /// SIGTERM first, so the signal is pending when the loop reads the failure.
    struct FailingBackend {
        inner: TestBackend,
        frames: usize,
    }

    impl Backend for FailingBackend {
        type Error = std::io::Error;

        fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
        where
            I: Iterator<Item = (u16, u16, &'a ratatui::buffer::Cell)>,
        {
            self.frames += 1;
            if self.frames > 1 {
                // SAFETY: the installed handler only stores the number into an atomic, so raising
                // the signal records it instead of ending the test process.
                unsafe {
                    libc::raise(libc::SIGTERM);
                }
                return Err(std::io::Error::other("the terminal refused the frame"));
            }
            let Ok(()) = self.inner.draw(content);
            Ok(())
        }

        fn hide_cursor(&mut self) -> Result<(), Self::Error> {
            let Ok(()) = self.inner.hide_cursor();
            Ok(())
        }

        fn show_cursor(&mut self) -> Result<(), Self::Error> {
            let Ok(()) = self.inner.show_cursor();
            Ok(())
        }

        fn get_cursor_position(&mut self) -> Result<ratatui::layout::Position, Self::Error> {
            let Ok(position) = self.inner.get_cursor_position();
            Ok(position)
        }

        fn set_cursor_position<P: Into<ratatui::layout::Position>>(
            &mut self,
            position: P,
        ) -> Result<(), Self::Error> {
            let Ok(()) = self.inner.set_cursor_position(position);
            Ok(())
        }

        fn clear(&mut self) -> Result<(), Self::Error> {
            let Ok(()) = self.inner.clear();
            Ok(())
        }

        fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
            let Ok(()) = self.inner.clear_region(clear_type);
            Ok(())
        }

        fn size(&self) -> Result<ratatui::layout::Size, Self::Error> {
            let Ok(size) = self.inner.size();
            Ok(size)
        }

        fn window_size(&mut self) -> Result<ratatui::backend::WindowSize, Self::Error> {
            let Ok(size) = self.inner.window_size();
            Ok(size)
        }

        fn flush(&mut self) -> Result<(), Self::Error> {
            let Ok(()) = self.inner.flush();
            Ok(())
        }
    }

    /// A draw that fails inside the loop leaves through the termination signal waiting behind it,
    /// so the exit code names the signal rather than the failed draw.
    #[test]
    fn a_failed_draw_with_a_pending_sigterm_exits_143() {
        // The main loop reads the process-wide signal flag, so it must not run
        // beside a test that raises one.
        let _serial = crate::terminal::TEST_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        crate::terminal::install_signal_handler().expect("the signal handler installs");
        // A signal left by an earlier test would otherwise be the one this test reads.
        let _ = crate::terminal::take_signal();

        /// Sends one tick and leaves the channel open, so the loop handles it and then draws.
        struct OneTick;
        impl EventSource for OneTick {
            fn run(self: Box<Self>, tx: Sender<Msg>) {
                let _ = tx.send(Msg::Tick { now: 0 });
            }
        }

        let dir = test_dir("a-failed-draw-with-a-pending-sigterm-exits-143");
        let log = dir.join("argv.log");
        let program = test_program(&log, "ok");
        let mut terminal = Terminal::new(FailingBackend {
            inner: TestBackend::new(80, 24),
            frames: 0,
        })
        .expect("the failing terminal starts");
        let code = run(
            &mut terminal,
            Box::new(OneTick),
            program,
            Options::default(),
            false,
        );
        assert_eq!(code, 128 + libc::SIGTERM);
        assert!(terminal.backend().frames >= 2, "the loop never drew again");
        assert_eq!(crate::terminal::take_signal(), None);
    }

    /// A start without `--bell` never asks for the terminal variables, and a start with it does.
    #[test]
    fn tx_01_only_a_bell_start_detects_the_notifier() {
        let mut asked = false;
        assert!(notifier_for(false, || {
            asked = true;
            None
        })
        .is_none());
        assert!(!asked, "a start without --bell read the terminal variables");

        let found = notifier_for(true, || {
            crate::notify_osc::NotificationCapabilities::from_env(
                true,
                Some(std::ffi::OsStr::new("iTerm.app")),
                None,
            )
            .map(OscBackend::new)
        });
        assert!(
            found.is_some(),
            "a --bell start keeps what the detection found"
        );
    }

    #[test]
    fn ui_16_title_text_reads_bots_or_the_waiting_count() {
        assert_eq!(title_text(0), "bots");
        assert_eq!(title_text(1), "! 1 waiting - bots");
        for open in [0, 1, 12] {
            let text = title_text(open);
            assert!(
                text.bytes().all(|byte| byte < 0x80),
                "{text} holds a byte at or above 0x80"
            );
        }
    }
}
