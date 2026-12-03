// ───────────────────────────────────────────────────────────────────
// MODULE: End-to-End Tests
// ───────────────────────────────────────────────────────────────────

//! The scripted loop, from the fake CLI to a drawn frame, compared cell for cell with the design.
mod common;
#[path = "panes/support.rs"]
mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ratatui::backend::{Backend, TestBackend};
use ratatui::buffer::Cell;
use ratatui::Terminal;

use bots_tui::app::App;
use bots_tui::keys::Key;
use bots_tui::model::{InboxItem, ItemState};
use bots_tui::state::{ItemId, Msg, Payload, Read, Surface};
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

/// One inbox item in the open state, so the banner counts it.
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
