// ───────────────────────────────────────────────────────────────────
// MODULE: End-to-End Tests
// ───────────────────────────────────────────────────────────────────

//! The scripted loop, from the fake CLI to a drawn frame, compared cell for cell with the design.
mod common;
#[path = "panes/support.rs"]
mod support;

use std::ffi::OsStr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ratatui::backend::{Backend, CrosstermBackend, TestBackend};
use ratatui::buffer::Cell;
use ratatui::layout::Rect;
use ratatui::{Terminal, TerminalOptions, Viewport};

use bots_tui::app::App;
use bots_tui::ids::{ItemId, Surface};
use bots_tui::keys::Key;
use bots_tui::model::{InboxItem, ItemState};
use bots_tui::notify_osc::{NotificationCapabilities, OscBackend};
use bots_tui::state::{Msg, Payload, Read};
use bots_tui::Options;

/// The zone every clock a frame draws is read in, so the same frame draws on every host and the
/// rows compared here are the rows the design fixes.
fn utc(_: i64) -> i64 {
    0
}

/// The rows a terminal's buffer holds, each row's cell symbols joined.
fn buffer_rows(terminal: &Terminal<TestBackend>, cols: u16, rows: u16) -> Vec<String> {
    let buffer = terminal.backend().buffer();
    (0..rows)
        .map(|y| (0..cols).map(|x| buffer[(x, y)].symbol()).collect())
        .collect()
}

/// Proves the loop's first frame, drawn from the fake CLI's reads, is the design's frame one.
#[test]
fn scripted_loop_draws_frame_one() {
    for (cols, rows) in [(80u16, 24u16), (120, 40)] {
        let fx = common::fixture::fixture(&format!("e2e-frame-one-{cols}x{rows}"), "ok");
        let mut terminal =
            Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
        {
            let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
            // The design's frame is the Activity tab, so the case moves off the Chat start.
            app.state.active_tab = bots_tui::ids::Tab::Activity;
            app.state.start_on_chat = false;
            app.state.local_offset = utc;
            assert_eq!(app.handle(Msg::Resize { cols, rows }), None);
            assert_eq!(
                app.handle(Msg::Tick {
                    now: support::now()
                }),
                None
            );
            assert!(app.settle(Duration::from_secs(10)), "the first reads land");
            app.draw();
        }

        let drawn = buffer_rows(&terminal, cols, rows);
        // The writer runs first, so a write pass compares against the rows it just wrote.
        support::write_frame(
            "Shell, Activity tab, rows",
            &format!("{cols}x{rows}"),
            &drawn,
            0..=usize::from(rows) - 1,
        );
        let expected =
            support::expected_frame("Shell, Activity tab, rows", &format!("{cols}x{rows}"));
        for row in 0..usize::from(rows) {
            assert_eq!(
                drawn[row], expected[row],
                "frame 1 at {cols}x{rows} row {row}"
            );
        }
    }
}

/// Proves the loop's answer writes one argv and draws the design's answered frame.
#[test]
fn scripted_answer_draws_frame_27() {
    for (cols, rows) in [(80u16, 24u16), (120, 40)] {
        let fx = common::fixture::fixture(&format!("e2e-frame-27-{cols}x{rows}"), "ok");
        let mut terminal =
            Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
        {
            let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
            // The design's frame is the Activity tab, so the case moves off the Chat start.
            app.state.active_tab = bots_tui::ids::Tab::Activity;
            app.state.start_on_chat = false;
            app.state.local_offset = utc;
            assert_eq!(app.handle(Msg::Resize { cols, rows }), None);
            assert_eq!(
                app.handle(Msg::Tick {
                    now: support::now()
                }),
                None
            );
            assert!(app.settle(Duration::from_secs(10)), "the first reads land");
            assert_eq!(app.handle(Msg::Key(Key::Alt('2'))), None);
            assert!(app.settle(Duration::from_secs(10)), "the inbox read lands");
            assert_eq!(app.handle(Msg::Key(Key::Enter)), None);
            assert_eq!(app.handle(Msg::Key(Key::Char('y'))), None);
            assert!(app.settle(Duration::from_secs(10)), "the answer lands");
            app.draw();
        }

        let answers: Vec<String> = fx
            .logged()
            .into_iter()
            .filter(|line| line.starts_with("answer"))
            .collect();
        assert_eq!(
            answers,
            vec![format!(
                "answer --scope once --repo {} -- 20261125T211204Z-7c1e9a40 approve",
                fx.dir.display()
            )]
        );

        let drawn = buffer_rows(&terminal, cols, rows);
        // The writer runs first, so a write pass compares against the rows it just wrote.
        support::write_frame(
            "Inbox, answered row",
            &format!("{cols}x{rows}"),
            &drawn,
            0..=usize::from(rows) - 1,
        );
        let expected = support::expected_frame("Inbox, answered row", &format!("{cols}x{rows}"));
        for row in 0..usize::from(rows) {
            assert_eq!(
                drawn[row], expected[row],
                "frame 27 at {cols}x{rows} row {row}"
            );
        }
    }
}

/// A writer that keeps every byte the screen writes outside the frame.
struct Sink(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .expect("the sink lock is not poisoned")
            .extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// One inbox item in the open state, so the Inbox tab counts it.
fn open_item(id: &str) -> InboxItem {
    InboxItem {
        id: ItemId(id.to_string()),
        bot_id: "hello".to_string(),
        question: "Ship it?".to_string(),
        state: ItemState::Open,
        ..InboxItem::default()
    }
}

/// Lands one inbox read at the generation the app holds, as a refresh would.
fn land_inbox(app: &mut App<'_, TestBackend>, items: Vec<InboxItem>) {
    let generation = app.state.inbox.generation;
    assert_eq!(
        app.handle(Msg::Fetched {
            surface: Surface::Inbox,
            generation,
            outcome: Ok(Read {
                payload: Payload::Inbox(items),
                warning: None,
            }),
        }),
        None
    );
}

/// The bell bytes a sink holds.
fn bells(bytes: &Arc<Mutex<Vec<u8>>>) -> usize {
    bytes
        .lock()
        .expect("the sink lock is not poisoned")
        .iter()
        .filter(|byte| **byte == 0x07)
        .count()
}

/// Every byte a sink holds, as text.
fn written(bytes: &Arc<Mutex<Vec<u8>>>) -> String {
    let held = bytes.lock().expect("the sink lock is not poisoned").clone();
    String::from_utf8(held).expect("the title is ASCII")
}

/// Proves the bell rings once per rise in the open count and never without the flag.
#[test]
fn ui_10_bell_rings_once_when_the_open_count_rises() {
    let fx = common::fixture::fixture("ui-10-bell", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");

    let bytes = Arc::new(Mutex::new(Vec::new()));
    {
        let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
        app.set_bell(true);
        app.set_out(Box::new(Sink(Arc::clone(&bytes))));

        land_inbox(&mut app, vec![open_item("a")]);
        assert_eq!(bells(&bytes), 0, "the first read sets the count");

        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        assert_eq!(bells(&bytes), 1, "the rise rings once");

        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        assert_eq!(bells(&bytes), 1, "a level count rings nothing");
    }

    let quiet = Arc::new(Mutex::new(Vec::new()));
    {
        let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
        app.set_out(Box::new(Sink(Arc::clone(&quiet))));

        land_inbox(&mut app, vec![open_item("a")]);
        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        assert_eq!(bells(&quiet), 0, "the flag is off by default");
    }
}

/// While the terminal has focus a new waiting item rings nothing, and a later focus loss posts
/// nothing late for it; once focus is lost the next new item rings. A terminal that never reported
/// focus rings as it always did.
#[test]
fn focus_the_bell_waits_for_the_terminal_to_lose_focus() {
    let fx = common::fixture::fixture("focus-bell", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");

    let bytes = Arc::new(Mutex::new(Vec::new()));
    {
        let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
        app.set_bell(true);
        app.set_out(Box::new(Sink(Arc::clone(&bytes))));
        assert_eq!(app.handle(Msg::Focus { focused: true }), None);
        land_inbox(&mut app, vec![open_item("a")]);
        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        assert_eq!(bells(&bytes), 0, "a focused terminal rang");
        assert_eq!(app.handle(Msg::Focus { focused: false }), None);
        assert_eq!(bells(&bytes), 0, "the item rang late on a focus loss");
        land_inbox(
            &mut app,
            vec![open_item("a"), open_item("b"), open_item("c")],
        );
        assert_eq!(bells(&bytes), 1, "an unfocused terminal did not ring");
    }

    let unknown = Arc::new(Mutex::new(Vec::new()));
    {
        let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
        app.set_bell(true);
        app.set_out(Box::new(Sink(Arc::clone(&unknown))));
        land_inbox(&mut app, vec![open_item("a")]);
        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        assert_eq!(bells(&unknown), 1, "unknown focus changed the bell");
    }
}

/// The notification sequences a sink holds, wrapped for tmux or not.
fn notices(bytes: &Arc<Mutex<Vec<u8>>>) -> usize {
    written(bytes).matches("]9;").count()
}

/// An app under `--bell` whose notifications go to a sink, posting them as these capabilities
/// allow.
fn notifying_app<'t>(
    terminal: &'t mut Terminal<TestBackend>,
    fx: &common::fixture::Fixture,
    capabilities: Option<NotificationCapabilities>,
    bytes: &Arc<Mutex<Vec<u8>>>,
) -> App<'t, TestBackend> {
    let mut app = App::new(terminal, fx.program.clone(), Options::default());
    app.set_bell(true);
    app.set_notifier(capabilities.map(OscBackend::new));
    app.set_out(Box::new(Sink(Arc::clone(bytes))));
    app
}

/// On a listed terminal a read that lists a new waiting item posts one OSC 9 notification naming
/// its bot and question and no separate bell, a read with no new item posts nothing, and an item a
/// notice already named stays named after it drops out of a read.
#[test]
fn tx_01_a_new_item_posts_one_osc9_naming_it_and_a_read_with_none_new_posts_nothing() {
    let fx = common::fixture::fixture("tx-01-osc9", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let iterm = NotificationCapabilities::from_env(true, Some(OsStr::new("iTerm.app")), None);
    assert!(iterm.is_some(), "iTerm is on the allow-list");
    {
        let mut app = notifying_app(&mut terminal, &fx, iterm, &bytes);

        land_inbox(&mut app, vec![open_item("a")]);
        assert_eq!(notices(&bytes), 0, "the first read sets the count");

        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        assert_eq!(notices(&bytes), 1, "the rise posts once");
        assert!(
            written(&bytes).contains("\x1b]9;bots: hello asks: Ship it?\x07"),
            "{:?}",
            written(&bytes)
        );
        assert_eq!(bells(&bytes), 1, "the only bell byte ends the sequence");

        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        assert_eq!(notices(&bytes), 1, "a level count posts nothing");

        land_inbox(&mut app, vec![open_item("a")]);
        assert_eq!(notices(&bytes), 1, "a lower count posts nothing");
        assert_eq!(bells(&bytes), 1, "a lower count rings nothing either");

        land_inbox(
            &mut app,
            vec![
                open_item("a"),
                open_item("b"),
                open_item("c"),
                open_item("d"),
            ],
        );
        assert_eq!(notices(&bytes), 2, "the next new items post again");
        assert!(written(&bytes).contains("\x1b]9;bots: hello asks: Ship it? (+1 more)\x07"));
    }
}

/// Inside tmux the notification is wrapped for tmux to pass through to the terminal outside.
#[test]
fn tx_01_inside_tmux_the_notification_is_wrapped_for_tmux() {
    let fx = common::fixture::fixture("tx-01-tmux", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let tmux = NotificationCapabilities::from_env(
        true,
        Some(OsStr::new("tmux")),
        Some(OsStr::new("/tmp/tmux-501/default,1,0")),
    );
    {
        let mut app = notifying_app(&mut terminal, &fx, tmux, &bytes);
        land_inbox(&mut app, vec![open_item("a")]);
        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
    }
    assert_eq!(notices(&bytes), 1);
    assert!(
        written(&bytes).contains("\x1bPtmux;\x1b\x1b]9;bots: hello asks: Ship it?\x07\x1b\\"),
        "{:?}",
        written(&bytes)
    );
    // tmux drops a passthrough sequence unless the operator allowed it, so the plain bell follows
    // the wrapped one and the flag always alerts something.
    assert_eq!(
        bells(&bytes),
        2,
        "one bell byte ends the wrapped sequence and one plain bell follows it"
    );
    assert!(
        written(&bytes).contains("\x1bPtmux;\x1b\x1b]9;bots: hello asks: Ship it?\x07\x1b\\\x07"),
        "the plain bell comes after the wrap: {:?}",
        written(&bytes)
    );
}

/// A terminal off the allow-list, or a stdout that is not a terminal, gets the plain bell on a
/// rise and never an escape sequence.
#[test]
fn tx_01_off_the_list_or_off_a_terminal_the_rise_rings_the_plain_bell() {
    let fx = common::fixture::fixture("tx-01-fallback", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    for (case, capabilities) in [
        (
            "Apple_Terminal",
            NotificationCapabilities::from_env(true, Some(OsStr::new("Apple_Terminal")), None),
        ),
        (
            "iTerm.app on a pipe",
            NotificationCapabilities::from_env(false, Some(OsStr::new("iTerm.app")), None),
        ),
    ] {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        {
            let mut app = notifying_app(&mut terminal, &fx, capabilities, &bytes);
            land_inbox(&mut app, vec![open_item("a")]);
            land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
            land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        }
        assert_eq!(notices(&bytes), 0, "{case}: no sequence");
        assert_eq!(bells(&bytes), 1, "{case}: one plain bell for the rise");
    }
}

/// One item answered and another raised between two reads keep the count level, and the new item
/// still posts a notice naming its bot and its question.
#[test]
fn a_new_item_posts_even_when_the_count_stays_level() {
    let fx = common::fixture::fixture("notice-by-id", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let iterm = NotificationCapabilities::from_env(true, Some(OsStr::new("iTerm.app")), None);
    {
        let mut app = notifying_app(&mut terminal, &fx, iterm, &bytes);
        land_inbox(&mut app, vec![open_item("a")]);
        let mut other = open_item("b");
        other.bot_id = "digest".to_string();
        other.question = "Send the weekly digest to the whole team now?".to_string();
        land_inbox(&mut app, vec![other.clone()]);
        assert_eq!(notices(&bytes), 1, "the swap posts once");
        assert!(
            written(&bytes).contains(
                "\x1b]9;bots: digest asks: Send the weekly digest to the whole team now?\x07"
            ),
            "{:?}",
            written(&bytes)
        );
        land_inbox(&mut app, vec![other]);
        assert_eq!(notices(&bytes), 1, "an item already noticed posts nothing");
    }
}

/// A question and a failure notice that land in one read post two notices: the question names
/// its bot and words, and the failure notice rings as a failed run, never as a question. The
/// failed run's own status read, on the failed kind, adds no second notice for the same run.
#[test]
fn a_failure_notice_rings_as_a_failed_run_beside_the_question() {
    let fx = common::fixture::fixture("notice-failure-item", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let iterm = NotificationCapabilities::from_env(true, Some(OsStr::new("iTerm.app")), None);
    {
        let mut app = notifying_app(&mut terminal, &fx, iterm, &bytes);
        app.set_bell_failed(true);
        let status = |run: &str| bots_tui::model::StatusPayload {
            rows: vec![bots_tui::model::StatusRow {
                kind: "bot".to_string(),
                bot_id: "pb-fail".to_string(),
                last_run: Some(bots_tui::model::StatusLastRun {
                    run_id: Some(run.to_string()),
                    exit_reason: Some("crash".to_string()),
                    exit_class: Some("environment".to_string()),
                    ..bots_tui::model::StatusLastRun::default()
                }),
                ..bots_tui::model::StatusRow::default()
            }],
            ..bots_tui::model::StatusPayload::default()
        };
        let land_status = |app: &mut App<'_, TestBackend>, payload| {
            let generation = app.state.status.generation;
            app.handle(Msg::Fetched {
                surface: Surface::Status,
                generation,
                outcome: Ok(Read {
                    payload: Payload::Status(payload),
                    warning: None,
                }),
            });
        };
        land_status(&mut app, status("r0"));
        land_inbox(&mut app, Vec::new());
        let mut ask = open_item("a");
        ask.bot_id = "pb-ask".to_string();
        ask.question = "Ship the release notes now?".to_string();
        ask.at = "2026-12-05T17:32:40.000Z".to_string();
        let mut failure = open_item("b");
        failure.bot_id = "pb-fail".to_string();
        failure.kind = Some("failure-notice".to_string());
        failure.question = "Bot pb-fail failed with crash in run r1.".to_string();
        failure.at = "2026-12-05T17:32:43.000Z".to_string();
        land_inbox(&mut app, vec![failure, ask]);
        let text = written(&bytes);
        assert_eq!(notices(&bytes), 2, "{text:?}");
        assert!(
            text.contains("\x1b]9;bots: pb-ask asks: Ship the release notes now?\x07"),
            "{text:?}"
        );
        assert!(
            text.contains("\x1b]9;bots: pb-fail run failed\x07"),
            "{text:?}"
        );
        // The status read that names the same failed run, by the failure notice's id, posts
        // nothing more.
        land_status(&mut app, status("b"));
        assert_eq!(notices(&bytes), 2, "{:?}", written(&bytes));
    }
}

/// A failed run posts its own notice only when the failed kind is turned on, once per run.
#[test]
fn a_failed_run_posts_only_with_the_failed_kind_on() {
    use bots_tui::model::{StatusLastRun, StatusPayload, StatusRow};
    let status = |run: &str, class: &str| StatusPayload {
        rows: vec![StatusRow {
            kind: "bot".to_string(),
            bot_id: "nightly".to_string(),
            last_run: Some(StatusLastRun {
                run_id: Some(run.to_string()),
                exit_reason: Some("crash".to_string()),
                exit_class: Some(class.to_string()),
                ..StatusLastRun::default()
            }),
            ..StatusRow::default()
        }],
        ..StatusPayload::default()
    };
    let land_status = |app: &mut App<'_, TestBackend>, payload: StatusPayload| {
        let generation = app.state.status.generation;
        app.handle(Msg::Fetched {
            surface: Surface::Status,
            generation,
            outcome: Ok(Read {
                payload: Payload::Status(payload),
                warning: None,
            }),
        });
    };
    let fx = common::fixture::fixture("notice-failed", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    for on in [false, true] {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let iterm = NotificationCapabilities::from_env(true, Some(OsStr::new("iTerm.app")), None);
        {
            let mut app = notifying_app(&mut terminal, &fx, iterm, &bytes);
            app.set_bell_failed(on);
            land_status(&mut app, status("20261201T000000Z-a", "author"));
            land_status(&mut app, status("20261201T010000Z-b", "author"));
            land_status(&mut app, status("20261201T010000Z-b", "author"));
        }
        let expected = usize::from(on);
        assert_eq!(notices(&bytes), expected, "failed kind on: {on}");
        if on {
            assert!(written(&bytes).contains("\x1b]9;bots: nightly run failed\x07"));
        }
    }
}

/// Kitty takes its own notification sequence, found by its `TERM`, where it sets no
/// `TERM_PROGRAM`.
#[test]
fn kitty_gets_an_osc99_notice() {
    let fx = common::fixture::fixture("notice-kitty", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let kitty =
        NotificationCapabilities::from_kitty_env(true, Some(OsStr::new("xterm-kitty")), None);
    assert!(kitty.is_some(), "kitty is found by its TERM");
    assert!(NotificationCapabilities::from_kitty_env(
        true,
        Some(OsStr::new("xterm-256color")),
        None
    )
    .is_none());
    {
        let mut app = notifying_app(&mut terminal, &fx, kitty, &bytes);
        land_inbox(&mut app, vec![open_item("a")]);
        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
    }
    assert!(
        written(&bytes).contains("\x1b]99;;bots: hello asks: Ship it?\x1b\\"),
        "{:?}",
        written(&bytes)
    );
}

/// Without `--bell` a rise posts no notification, even on a listed terminal.
#[test]
fn tx_01_without_the_flag_a_rise_posts_nothing() {
    let fx = common::fixture::fixture("tx-01-quiet", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let bytes = Arc::new(Mutex::new(Vec::new()));
    {
        let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
        app.set_notifier(
            NotificationCapabilities::from_env(true, Some(OsStr::new("iTerm.app")), None)
                .map(OscBackend::new),
        );
        app.set_out(Box::new(Sink(Arc::clone(&bytes))));
        land_inbox(&mut app, vec![open_item("a")]);
        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
    }
    assert_eq!(notices(&bytes), 0);
    assert_eq!(bells(&bytes), 0);
}

/// Proves the title reads "bots" from the moment the screen starts, before any inbox read lands.
#[test]
fn ui_16_the_title_reads_bots_before_any_read() {
    let fx = common::fixture::fixture("ui-16-title-before-read", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let bytes = Arc::new(Mutex::new(Vec::new()));
    {
        let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
        app.set_out(Box::new(Sink(Arc::clone(&bytes))));

        app.write_title(0);
        assert_eq!(
            written(&bytes),
            "\x1b]2;bots\x1b\\",
            "the start write names the screen before any read"
        );

        land_inbox(&mut app, Vec::new());
        assert_eq!(
            written(&bytes),
            "\x1b]2;bots\x1b\\",
            "a first read that finds nothing open writes nothing new"
        );

        land_inbox(&mut app, vec![open_item("a"), open_item("b")]);
        assert_eq!(
            written(&bytes),
            "\x1b]2;bots\x1b\\\x1b]2;! 2 waiting - bots\x1b\\",
            "a rise in the open count rewrites the title"
        );
    }
}

/// Builds the loop on the fixture, settles its first reads and draws frame one.
fn draw_frame_one(terminal: &mut Terminal<TestBackend>, fx: &common::fixture::Fixture) {
    let mut app = App::new(terminal, fx.program.clone(), Options::default());
    assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
    assert_eq!(
        app.handle(Msg::Tick {
            now: support::now()
        }),
        None
    );
    assert!(app.settle(Duration::from_secs(10)), "the first reads land");
    app.draw();
}

/// Proves Ctrl+L repaints a cell the terminal lost and that a plain draw leaves the stray symbol in place.
#[test]
fn ui_27_ctrl_l_repaints_a_cell_the_terminal_lost() {
    let fx = common::fixture::fixture("ui-27-redraw", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");

    draw_frame_one(&mut terminal, &fx);
    let own = terminal.backend().buffer()[(1, 0)].symbol().to_string();
    assert_ne!(
        own, " ",
        "the top bar draws no symbol beside its left margin"
    );

    // The stray symbol lands in the terminal alone, so ratatui's last buffer still holds the frame.
    let mut stray = Cell::default();
    stray.set_symbol("X");
    terminal
        .backend_mut()
        .draw(std::iter::once((1u16, 0u16, &stray)))
        .expect("the stray cell lands");
    assert_eq!(terminal.backend().buffer()[(1, 0)].symbol(), "X");

    draw_frame_one(&mut terminal, &fx);
    assert_eq!(
        terminal.backend().buffer()[(1, 0)].symbol(),
        "X",
        "a plain draw left the lost cell as it was"
    );

    {
        let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
        assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
        assert_eq!(
            app.handle(Msg::Tick {
                now: support::now()
            }),
            None
        );
        assert!(app.settle(Duration::from_secs(10)), "the first reads land");
        assert_eq!(app.handle(Msg::Key(Key::Ctrl('l'))), None);
        app.draw();
    }
    assert_eq!(
        terminal.backend().buffer()[(1, 0)].symbol(),
        own,
        "Ctrl+L did not repaint the cell the terminal lost"
    );
}

/// Proves one refresh answers the surfaces it has due with one child, so the status read is not
/// asked for again beside the inbox call.
#[test]
fn pf_06_one_child_per_refresh() {
    let fx = common::fixture::fixture("pf-06-one-child-per-refresh", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    {
        let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
        // The design's frame is the Activity tab, so the case moves off the Chat start.
        app.state.active_tab = bots_tui::ids::Tab::Activity;
        app.state.start_on_chat = false;
        assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
        assert_eq!(
            app.handle(Msg::Tick {
                now: support::now()
            }),
            None
        );
        assert!(app.settle(Duration::from_secs(10)), "the first reads land");
        assert_eq!(
            app.handle(Msg::Tick {
                now: support::now() + 5_000
            }),
            None
        );
        assert!(app.settle(Duration::from_secs(10)), "the refresh lands");
    }

    let logged = fx.logged();
    assert!(
        logged
            .iter()
            .any(|line| line.starts_with("inbox --json --with activity,status")),
        "{logged:?}"
    );
    let first_status = logged
        .iter()
        .position(|line| line.starts_with("status --json"))
        .expect("the first refresh reads the status alone");
    assert!(
        !logged[first_status + 1..]
            .iter()
            .any(|line| line.starts_with("status --json")),
        "{logged:?}"
    );
}

/// Draws the loop's first frame into a sink, so a test can read every byte the frame wrote.
fn draw_first_frame_into(bytes: &Arc<Mutex<Vec<u8>>>, name: &str, opts: Options) {
    let fx = common::fixture::fixture(name, "ok");
    // A fixed viewport names the area, so the backend is never asked how big its terminal is.
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(Sink(Arc::clone(bytes))),
        TerminalOptions {
            viewport: Viewport::Fixed(Rect::new(0, 0, 80, 24)),
        },
    )
    .expect("the test terminal opens");

    let mut app = App::new(&mut terminal, fx.program.clone(), opts);
    app.state.local_offset = utc;
    assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
    assert_eq!(
        app.handle(Msg::Tick {
            now: support::now()
        }),
        None
    );
    assert!(app.settle(Duration::from_secs(10)), "the first reads land");
    app.draw();
}

/// Whether one SGR parameter names a colour rather than a weight or the terminal's own default.
fn is_colour(parameter: &str) -> bool {
    match parameter.parse::<u16>() {
        // 39 and 49 clear a foreground and a background back to the terminal's default, so a mono
        // frame sets them without asking for a colour. 38 and 48 open the extended forms, whose
        // own arguments follow, so the opening number is what marks those as colour.
        Ok(value) => matches!(value, 30..=38 | 40..=48 | 90..=97 | 100..=107),
        Err(_) => false,
    }
}

/// Every colour sequence a byte stream holds.
///
/// A sequence is a colour only when its final byte is `m`, so every other escape is stepped over
/// whole rather than read as parameters up to the next `m`.
fn colour_sgr(bytes: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut index = 0;
    while index + 2 < bytes.len() {
        if &bytes[index..index + 2] != b"\x1b[" {
            index += 1;
            continue;
        }
        let start = index + 2;
        let mut end = start;
        while end < bytes.len() && matches!(bytes[end], 0x30..=0x3f) {
            end += 1;
        }
        let mut last = end;
        while last < bytes.len() && matches!(bytes[last], 0x20..=0x2f) {
            last += 1;
        }
        let params = std::str::from_utf8(&bytes[start..end]).unwrap_or("");
        if last < bytes.len() && bytes[last] == b'm' && params.split(';').any(is_colour) {
            found.push(format!("{params}m"));
        }
        index = if last < bytes.len() { last + 1 } else { end }.max(index + 1);
    }
    found
}

/// Proves a screen whose stdout is not a terminal draws Mono, the frames NO_COLOR draws, and
/// writes no colour sequence.
#[test]
fn tx_23_a_piped_screen_writes_no_colour() {
    let piped = bots_tui::Args::default().with_tty_mono(false).options();
    let no_color = bots_tui::Args::default()
        .with_env_mono(Some(std::ffi::OsStr::new("1")), None)
        .options();
    assert_eq!(piped, no_color);
    assert!(piped.mono);

    let piped_bytes = Arc::new(Mutex::new(Vec::new()));
    let colour_bytes = Arc::new(Mutex::new(Vec::new()));
    draw_first_frame_into(&piped_bytes, "e2e-tx23-piped", piped);
    draw_first_frame_into(&colour_bytes, "e2e-tx23-colour", Options::default());

    let piped_written: Vec<u8> = piped_bytes
        .lock()
        .expect("the sink lock is not poisoned")
        .clone();
    let colour_written: Vec<u8> = colour_bytes
        .lock()
        .expect("the sink lock is not poisoned")
        .clone();
    assert!(
        colour_sgr(&piped_written).is_empty(),
        "{:?}",
        colour_sgr(&piped_written)
    );
    // The same scan has to see the colour the same frame draws without the piped flags, or an
    // empty result above would prove nothing.
    assert!(!colour_sgr(&colour_written).is_empty());
}

/// The app takes `--mouse` from its options, so help names the wheel and the click only when the
/// screen was started with the flag.
#[test]
fn tx_26_help_names_the_mouse_when_the_app_starts_with_the_flag() {
    // Tall enough for the groups help lists, the mouse group last but one, which the composer's
    // own theme, health and menu keys push past the first page.
    let (cols, rows) = (80u16, 90u16);
    for mouse in [true, false] {
        let fx = common::fixture::fixture(&format!("e2e-help-mouse-{mouse}"), "ok");
        let mut terminal =
            Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
        {
            let opts = Options {
                mouse,
                ..Options::default()
            };
            let mut app = App::new(&mut terminal, fx.program.clone(), opts);
            app.state.local_offset = utc;
            assert_eq!(app.handle(Msg::Resize { cols, rows }), None);
            assert_eq!(app.handle(Msg::Key(Key::Char('?'))), None);
            assert!(app.state.help.is_some(), "help did not open");
            assert_eq!(app.handle(Msg::Key(Key::PageDown)), None);
            app.draw();
        }
        let drawn = buffer_rows(&terminal, cols, rows).join("\n");
        assert_eq!(drawn.contains("wheel scroll"), mouse, "{drawn}");
        assert_eq!(drawn.contains("click select"), mouse, "{drawn}");
        // The in-app selection set, and the way back to the terminal's own copy-on-select.
        let link = if cfg!(target_os = "macos") {
            "Cmd-click open link"
        } else {
            "Ctrl-click open link"
        };
        for label in [
            "drag select + copy",
            "double-click word",
            "triple-click line",
            "Ctrl+Shift+C copy",
            link,
            "-drag native select",
            "--no-mouse",
        ] {
            assert_eq!(drawn.contains(label), mouse, "{label}:\n{drawn}");
        }
    }
}

/// The theme list opens with its cursor on the theme `--theme` drew, so the first arrow previews
/// the next theme and not the one after System.
#[test]
fn tx_17_the_theme_list_opens_on_the_launch_theme() {
    use bots_tui::style::look::ThemeName;
    let (cols, rows) = (80u16, 24u16);
    for (launch, label, next) in [
        (ThemeName::Light, "Light", ThemeName::Mono),
        (ThemeName::Dark, "Dark", ThemeName::Light),
        (ThemeName::Mono, "Mono", ThemeName::Mono),
    ] {
        let fx = common::fixture::fixture(&format!("e2e-theme-launch-{label}"), "ok");
        let mut terminal =
            Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
        let previewed = {
            let opts = Options {
                theme: launch,
                ..Options::default()
            };
            let mut app = App::new(&mut terminal, fx.program.clone(), opts);
            app.state.local_offset = utc;
            assert_eq!(app.handle(Msg::Resize { cols, rows }), None);
            assert_eq!(app.handle(Msg::Key(Key::Alt('t'))), None);
            let list = app.state.themes.expect("Alt+T opened the list");
            assert_eq!(ThemeName::ALL[list.selected], launch, "{label}");
            app.draw();
            assert_eq!(app.handle(Msg::Key(Key::Down)), None);
            app.state.theme
        };
        // The frame drawn before the arrow is still on the backend.
        let drawn = buffer_rows(&terminal, cols, rows);
        let mark = format!("\u{276f} {label}");
        assert!(
            drawn.iter().any(|row| row.trim() == mark),
            "{}",
            drawn.join("\n")
        );
        assert_eq!(previewed, Some(next), "Down from {label}");
    }
}

/// The app takes `--mono` from its options, so the theme list it opens offers Mono alone.
#[test]
fn tx_17_a_mono_start_limits_the_list_to_mono() {
    use bots_tui::style::look::ThemeName;
    let (cols, rows) = (80u16, 24u16);
    let fx = common::fixture::fixture("e2e-theme-mono-start", "ok");
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    let opts = Options {
        mono: true,
        ..Options::default()
    };
    let mut app = App::new(&mut terminal, fx.program.clone(), opts);
    assert_eq!(app.handle(Msg::Resize { cols, rows }), None);
    assert_eq!(app.handle(Msg::Key(Key::Alt('t'))), None);
    assert!(app.state.themes.is_some(), "Alt+T opened the list");
    assert_eq!(
        bots_tui::state::theme_choices(&app.state),
        &[ThemeName::Mono]
    );
}

/// Two quick presses on one cell select its word and a third its line, while presses on other
/// cells or after the multi-click window stay single clicks.
#[test]
fn tx_26_quick_presses_on_one_cell_count_as_a_double_and_a_triple_click() {
    let fx = common::fixture::fixture("tx-26-multi-click", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
    app.state.mouse = true;
    app.state.active_tab = bots_tui::ids::Tab::Activity;
    app.state.start_on_chat = false;
    assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
    // A body cell drawing the empty-state words, which every Activity frame holds.
    let region = bots_tui::layout::frame::body_rect(&app.state);
    let frame = bots_tui::selection::frame(&app.state);
    let (column, row) = (region.y..region.bottom())
        .flat_map(|y| (region.x..region.right()).map(move |x| (x, y)))
        .find(|(x, y)| {
            frame[(*x, *y)].symbol().chars().all(char::is_alphanumeric)
                && !frame[(*x, *y)].symbol().trim().is_empty()
        })
        .expect("a drawn word in the body");
    let start = std::time::Instant::now();
    let click = Msg::Click { column, row };
    app.feed(click.clone(), start);
    assert_eq!(app.state.selection, None, "one press selects nothing");
    app.feed(click.clone(), start + Duration::from_millis(120));
    let word = app
        .state
        .selection
        .expect("a double-click selects the word");
    app.feed(click.clone(), start + Duration::from_millis(240));
    let line = app
        .state
        .selection
        .expect("a triple-click selects the line");
    assert!(line.text(&frame).len() >= word.text(&frame).len());
    assert_eq!(line.anchor.1, row);
    // A press after the window is a single click again, and clears the selection.
    app.feed(click, start + Duration::from_millis(2_000));
    assert_eq!(app.state.selection, None);
}

/// The app with one transcript drawn on Chat at 80x24 under capture, its sink and the cell the
/// word `merges` starts on.
fn copying_app<'t>(
    terminal: &'t mut Terminal<TestBackend>,
    fx: &common::fixture::Fixture,
    bytes: &Arc<Mutex<Vec<u8>>>,
    clipboard: bots_tui::clipboard::Clipboard,
) -> App<'t, TestBackend> {
    let mut app = App::new(terminal, fx.program.clone(), Options::default());
    app.state.mouse = true;
    app.set_out(Box::new(Sink(Arc::clone(bytes))));
    app.set_clipboard(clipboard);
    assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
    app
}

/// A drag across a body row and its release, from the first drawn word of the body.
fn drag_a_word(app: &mut App<'_, TestBackend>) -> String {
    let region = bots_tui::layout::frame::body_rect(&app.state);
    let frame = bots_tui::selection::frame(&app.state);
    let (column, row) = (region.y..region.bottom())
        .flat_map(|y| (region.x..region.right()).map(move |x| (x, y)))
        .find(|(x, y)| {
            let s = frame[(*x, *y)].symbol();
            s.chars().all(char::is_alphanumeric) && !s.trim().is_empty()
        })
        .expect("a drawn word in the body");
    let start = std::time::Instant::now();
    app.feed(Msg::Click { column, row }, start);
    app.feed(
        Msg::Drag {
            column: column + 3,
            row,
        },
        start,
    );
    app.feed(Msg::Release, start);
    let selection = app.state.selection.expect("the drag selects");
    selection.text(&frame)
}

/// A release copies the selection through the local tool and leaves a toast naming it; the
/// tmux buffer takes it too inside tmux, and a failed tool says so in the toast.
#[test]
fn tx_26_a_release_copies_through_the_local_tool_and_the_toast_names_it() {
    let fx = common::fixture::fixture("tx-26-copy-tool", "ok");
    let out = fx.dir.join("copied.txt");
    let script = fx.dir.join("fake-copy");
    std::fs::write(&script, format!("#!/bin/sh\ncat > '{}'\n", out.display()))
        .expect("the fake tool writes");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
        .expect("the fake tool runs");
    let tool = |label: &str, program: &str| bots_tui::clipboard::Tool {
        label: label.to_string(),
        program: program.to_string(),
        args: Vec::new(),
    };
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let mut app = copying_app(
        &mut terminal,
        &fx,
        &bytes,
        bots_tui::clipboard::Clipboard {
            local: vec![tool("pbcopy", script.to_str().expect("a UTF-8 path"))],
            tmux: Some(tool("tmux", "true")),
            osc52: false,
        },
    );
    let text = drag_a_word(&mut app);
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while app.state.toast.is_none() && std::time::Instant::now() < deadline {
        app.pump(Duration::from_millis(100));
    }
    let toast = app.state.toast.clone().expect("the copy leaves a toast");
    assert_eq!(
        toast.text,
        format!(
            "Copied {} with pbcopy and tmux",
            bots_tui::text::count(text.chars().count(), "character", "characters")
        )
    );
    assert!(!toast.failed);
    assert_eq!(
        std::fs::read_to_string(&out).expect("the tool got the text"),
        text
    );
    assert!(!written(&bytes).contains("]52;"), "no OSC 52 off SSH");

    // A tool that is missing fails the copy, and the toast says why.
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let mut app = copying_app(
        &mut terminal,
        &fx,
        &bytes,
        bots_tui::clipboard::Clipboard {
            local: vec![tool("xclip", "/nonexistent/bots-tui-xclip")],
            tmux: None,
            osc52: false,
        },
    );
    drag_a_word(&mut app);
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while app.state.toast.is_none() && std::time::Instant::now() < deadline {
        app.pump(Duration::from_millis(100));
    }
    let toast = app.state.toast.clone().expect("the failure leaves a toast");
    assert!(toast.failed);
    assert_eq!(
        toast.text,
        "Copy failed: /nonexistent/bots-tui-xclip not found"
    );
    let row = bots_tui::components::status_line::bar_text(
        &app.state,
        80,
        &bots_tui::style::Theme::new(&Options::default()).look(),
        None,
    );
    assert!(row.contains("Copy failed"), "{row}");
}

/// Over SSH the copy goes out as OSC 52 through the sink, and the toast says it was sent.
#[test]
fn tx_26_over_ssh_the_copy_goes_out_as_osc52() {
    let fx = common::fixture::fixture("tx-26-copy-osc52", "ok");
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let mut app = copying_app(
        &mut terminal,
        &fx,
        &bytes,
        bots_tui::clipboard::Clipboard {
            local: Vec::new(),
            tmux: None,
            osc52: true,
        },
    );
    let text = drag_a_word(&mut app);
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while app.state.toast.is_none() && std::time::Instant::now() < deadline {
        app.pump(Duration::from_millis(100));
    }
    assert_eq!(
        app.state.toast.clone().map(|toast| toast.text),
        Some(format!(
            "Copied {}, sent with OSC 52",
            bots_tui::text::count(text.chars().count(), "character", "characters")
        ))
    );
    assert!(written(&bytes).contains(&bots_tui::clipboard::osc52(&text)));
}

/// A Ctrl-click on a link in a reply runs the opener with the link, and an opener that cannot
/// start leaves a toast saying the link did not open. No browser is launched: the opener is a
/// script in the fixture folder, then a missing path.
#[test]
fn tx_26_a_ctrl_click_runs_the_opener_with_the_link() {
    use std::os::unix::fs::PermissionsExt;
    let fx = common::fixture::fixture("tx-26-open-link", "ok");
    let out = fx.dir.join("opened.txt");
    let script = fx.dir.join("fake-open");
    std::fs::write(
        &script,
        format!("#!/bin/sh\nprintf '%s' \"$1\" > '{}'\n", out.display()),
    )
    .expect("the fake opener writes");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
        .expect("the fake opener runs");
    for opener in [
        script.to_string_lossy().into_owned(),
        "/nonexistent/bots-tui-open".to_string(),
    ] {
        let mut terminal =
            Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
        let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
        app.state.mouse = true;
        app.set_opener(vec![opener.clone()]);
        assert_eq!(app.handle(Msg::Resize { cols: 80, rows: 24 }), None);
        app.state.active_tab = bots_tui::ids::Tab::Chat;
        app.state.chat_view.bot = Some(bots_tui::ids::BotId("hello".to_string()));
        app.state.chat.rows = bots_tui::model::Transcript {
            version: 1,
            conversation_id: "hello".to_string(),
            messages: vec![bots_tui::model::Message {
                id: "m-1".to_string(),
                bot_id: "hello".to_string(),
                role: bots_tui::model::Role::Bot,
                text: "See https://example.com/x for it.".to_string(),
                at: "2026-12-04T10:00:00Z".to_string(),
                run_id: None,
                by: "bot".to_string(),
            }],
        };
        app.state.chat.last_ok_at = Some(app.state.now);
        let frame = bots_tui::selection::frame(&app.state);
        let (column, row) = (0..24u16)
            .find_map(|y| {
                let line: String = (0..80u16).map(|x| frame[(x, y)].symbol()).collect();
                line.find("https://").map(|at| (at as u16 + 3, y))
            })
            .expect("the link is drawn");
        app.feed(Msg::OpenAt { column, row }, std::time::Instant::now());
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        if opener.starts_with("/nonexistent") {
            while app.state.toast.is_none() && std::time::Instant::now() < deadline {
                app.pump(Duration::from_millis(100));
            }
            let toast = app
                .state
                .toast
                .clone()
                .expect("a failed open leaves a toast");
            assert_eq!(
                toast.text,
                "Open failed: /nonexistent/bots-tui-open not found"
            );
            assert!(toast.failed);
        } else {
            while !out.exists() && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            std::thread::sleep(Duration::from_millis(50));
            assert_eq!(
                std::fs::read_to_string(&out).expect("the opener ran"),
                "https://example.com/x"
            );
            assert!(
                app.state.toast.is_none(),
                "a link that opens leaves no toast"
            );
        }
    }
}
