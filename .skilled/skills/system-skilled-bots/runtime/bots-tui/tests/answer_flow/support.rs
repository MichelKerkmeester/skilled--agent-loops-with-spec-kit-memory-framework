// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Flow Test Support
// ───────────────────────────────────────────────────────────────────

//! The shared flow every answer-flow test runs, and the helpers that read its argv log and draw its frame.

// Not every test group calls every helper, so the unused ones are allowed.
#![allow(dead_code)]

use std::time::Duration;

use ratatui::backend::TestBackend;
use ratatui::Terminal;

use super::common::fixture::{fixture, Fixture};
use super::common::frames;
use bots_tui::app::App;
use bots_tui::ids::{ItemId, Surface};
use bots_tui::keys::Key;
use bots_tui::model::{InboxItem, ItemState};
use bots_tui::screens;
use bots_tui::state::{Msg, Payload, Phase, Read};
use bots_tui::Options;

/// The instant every fixture payload is written against, 2026-11-25T21:14:04Z.
pub const NOW_MS: i64 = 1_795_641_244_000;

/// The open item with no options.
pub const HELLO: &str = "20261125T211204Z-7c1e9a40";

/// The open item with the options email and chat.
pub const DIGEST: &str = "20261125T210504Z-3f9d2b11";

/// The expired item.
pub const ARCHIVE: &str = "20261124T201404Z-c8f3a6e2";

/// A review item no fixture payload carries.
pub const REVIEW: &str = "20261125T211304Z-5eed0001";

/// How long one settle may wait for the reads and the write to land.
pub const SETTLE: Duration = Duration::from_secs(10);

/// Runs the shared flow on one fixture and hands the loop to the test body.
///
/// The flow lands the first reads, switches to the inbox and lands its read, so every
/// test starts from three rows with the open item selected.
pub fn flow(name: &str, scenario: &str, body: impl FnOnce(&mut App<'_, TestBackend>, &Fixture)) {
    let fx = fixture(name, scenario);
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let mut app = App::new(&mut terminal, fx.program.clone(), Options::default());
    // The screen opens on Chat; these flows read the lists, so they start from Activity.
    app.state.active_tab = bots_tui::ids::Tab::Activity;
    app.state.start_on_chat = false;

    app.handle(Msg::Resize { cols: 80, rows: 24 });
    app.handle(Msg::Tick { now: NOW_MS });
    assert!(app.settle(SETTLE), "the first reads land");

    app.handle(Msg::Key(Key::Alt('2')));
    assert!(app.settle(SETTLE), "the inbox read lands");

    assert_eq!(app.state.inbox.rows.len(), 3);
    assert_eq!(
        app.state.inbox_view.selected,
        Some(ItemId(HELLO.to_string()))
    );

    body(&mut app, &fx);
}

/// Presses one key and reports the exit code the loop returned, if any.
pub fn press(app: &mut App<'_, TestBackend>, key: Key) -> Option<i32> {
    app.handle(Msg::Key(key))
}

/// Types one line a character at a time, none of which may send anything.
pub fn type_text(app: &mut App<'_, TestBackend>, text: &str) {
    for c in text.chars() {
        assert_eq!(press(app, Key::Char(c)), None, "typing {c} sends nothing");
    }
}

/// Moves the inbox selection onto one item, from the top of the list.
pub fn select(app: &mut App<'_, TestBackend>, id: &str) {
    let rows = app.state.inbox.rows.len();
    for _ in 0..rows {
        press(app, Key::Up);
    }
    for _ in 0..=rows {
        if app.state.inbox_view.selected == Some(ItemId(id.to_string())) {
            return;
        }
        press(app, Key::Down);
    }
    panic!("the inbox never selects {id}");
}

/// Selects one item and opens its overlay.
pub fn open(app: &mut App<'_, TestBackend>, id: &str) {
    select(app, id);
    press(app, Key::Enter);
    let overlay = app.state.overlay.as_ref().expect("the overlay opens");
    assert_eq!(overlay.item_id, ItemId(id.to_string()));
}

/// The open overlay's `Phase`, absent while no overlay is open.
pub fn phase(app: &App<'_, TestBackend>) -> Option<Phase> {
    app.state.overlay.as_ref().map(|open| open.phase.clone())
}

/// The lines the fake CLI logged for a write, empty when it wrote nothing.
pub fn answers(fx: &Fixture) -> Vec<String> {
    fx.logged()
        .into_iter()
        .filter(|line| line.starts_with("answer"))
        .collect()
}

/// Asserts the fixture logged both reads, so an empty log cannot pass for a quiet one.
pub fn assert_reads_logged(fx: &Fixture) {
    let logged = fx.logged();
    assert!(
        logged.iter().any(|line| line.starts_with("inbox --json")),
        "{logged:?}"
    );
    assert!(
        logged.iter().any(|line| line.starts_with("status --json")),
        "{logged:?}"
    );
}

/// The exact line the fake CLI logs for one answer.
pub fn answer_line(fx: &Fixture, scope: &str, id: &str, text: &str) -> String {
    format!(
        "answer --scope {scope} --repo {} -- {id} {text}",
        fx.dir.display()
    )
}

/// Lands a fresh inbox payload at the current generation, as a refresh would.
pub fn inject_inbox(app: &mut App<'_, TestBackend>, items: Vec<InboxItem>) {
    let generation = app.state.inbox.generation;
    app.handle(Msg::Fetched {
        surface: Surface::Inbox,
        generation,
        outcome: Ok(Read {
            payload: Payload::Inbox(items),
            warning: None,
        }),
    });
}

/// The current inbox rows without the one that carries this id.
pub fn rows_without(app: &App<'_, TestBackend>, id: &str) -> Vec<InboxItem> {
    app.state
        .inbox
        .rows
        .iter()
        .filter(|item| item.id != ItemId(id.to_string()))
        .cloned()
        .collect()
}

/// A review item no fixture payload carries, so a test can land one of its own.
pub fn review_item() -> InboxItem {
    InboxItem {
        id: ItemId(REVIEW.to_string()),
        bot_id: "memory".to_string(),
        kind: Some("memory-proposal".to_string()),
        question: "Remember this fact?".to_string(),
        state: ItemState::Open,
        at: "2026-11-25T21:13:04.000Z".to_string(),
        options: vec!["confirm".to_string(), "reject".to_string()],
        expires_at: "2026-11-26T21:13:04.000Z".to_string(),
        ..InboxItem::default()
    }
}

/// Draws the whole shell at one size and returns each row's cells, so a case reads the frame the
/// state's own size draws.
pub fn draw_at(app: &App<'_, TestBackend>, cols: u16, rows: u16) -> Vec<String> {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, &app.state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    (0..rows)
        .map(|y| (0..cols).map(|x| buffer[(x, y)].symbol()).collect())
        .collect()
}

/// Draws the whole shell at 80x24 and returns each row's cells.
pub fn draw(app: &App<'_, TestBackend>) -> Vec<String> {
    draw_at(app, 80, 24)
}

/// Draws the whole shell at 120x40 and puts the app back to 80x24, so a case reads the wide frame
/// and goes on drawing the narrow one.
///
/// The shell lays itself out from the size the app was told about, so the resize comes before the
/// draw and the restore after it. The detail column a wide frame draws names clock times, so the
/// zone is set to UTC first: a row read off the host's own zone would only compare on the machine
/// that wrote it.
pub fn draw_wide(app: &mut App<'_, TestBackend>) -> Vec<String> {
    app.state.local_offset = super::utc;
    app.handle(Msg::Resize {
        cols: 120,
        rows: 40,
    });
    let drawn = draw_at(app, 120, 40);
    app.handle(Msg::Resize { cols: 80, rows: 24 });
    drawn
}

/// The row that draws this line whole, its trailing cells aside.
pub fn line_row(drawn: &[String], line: &str) -> usize {
    drawn
        .iter()
        .position(|row| row.trim_end() == line)
        .unwrap_or_else(|| panic!("no row draws {line:?}: {drawn:#?}"))
}

/// The glyph and count a paging marker row names: `↓N` for the rows below the view, `↑N` above it.
pub fn marker_count(drawn: &[String], glyph: char) -> Option<usize> {
    drawn.iter().find_map(|row| {
        let text = row.trim();
        let mut chars = text.chars();
        (chars.next() == Some(glyph)).then(|| chars.as_str().parse().ok())?
    })
}

/// The rows above a docked panel's rule at 80x24, which the panel's own frame does not settle.
///
/// A panel keeps whatever rows the pane was drawing under it, and two cases that open the same
/// panel from different lists draw a different list above it. Reading only the rows the panel owns
/// keeps each case's frame about the panel rather than about the list behind it.
pub fn above_panel(drawn: &[String]) -> Vec<usize> {
    let rule = format!("  {}", "\u{2500}".repeat(76));
    let at = drawn
        .iter()
        .position(|row| row.trim_end() == rule)
        .unwrap_or_else(|| panic!("the frame draws no docked panel rule: {drawn:#?}"));
    (0..at).collect()
}

/// Compares the drawn rows against one 80x24 frame, leaving the skipped rows alone.
pub fn assert_frame(heading: &str, drawn: &[String], skip: &[usize]) {
    assert_frame_at(heading, 80, 24, drawn, skip);
}

/// Compares the drawn rows against one frame at one size, leaving the skipped rows alone.
///
/// The size label is read off the two numbers, so a case cannot hand the writer one size and read
/// the frame of another. Every row the case does not skip goes to the writer, so a write pass
/// regenerates the frame from what the screen drew there.
pub fn assert_frame_at(heading: &str, cols: u16, rows: u16, drawn: &[String], skip: &[usize]) {
    let size = format!("{cols}x{rows}");
    assert_eq!(
        drawn.len(),
        usize::from(rows),
        "{heading} at {size}: the case drew {} rows",
        drawn.len()
    );
    // The writer runs first, so a write pass compares against the rows it just wrote.
    frames::write_rows(
        "mockups.md",
        heading,
        &size,
        drawn,
        &(0..usize::from(rows))
            .filter(|row| !skip.contains(row))
            .collect::<Vec<usize>>(),
    );
    let expected = frames::load_frame(heading, &size);
    for row in 0..usize::from(rows) {
        if skip.contains(&row) {
            continue;
        }
        assert_eq!(drawn[row], expected[row], "{heading} at {size} row {row}");
    }
}

#[test]
fn flow_lands_the_reads() {
    flow("flow-lands-the-reads", "ok", |app, fx| {
        assert_reads_logged(fx);
        let written = answers(fx);
        assert!(written.is_empty(), "{written:?}");
        assert_eq!(phase(app), None);
    });
}
