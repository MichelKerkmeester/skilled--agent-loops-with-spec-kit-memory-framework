// ───────────────────────────────────────────────────────────────────
// MODULE: Inbox Pane Tests
// ───────────────────────────────────────────────────────────────────

//! The inbox rows, the caption above them, their groups and the expired note.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Modifier;
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::{ItemId, Tab};
use bots_tui::keys::Key;
use bots_tui::layout::frame::{bands, split_body};
use bots_tui::model::{InboxItem, ItemState};
use bots_tui::screens;
use bots_tui::state::{Msg, Payload, State};
use bots_tui::style::Theme;
use bots_tui::update::update;
use bots_tui::Options;

/// The column a selected row's focus mark draws in at 120 columns: the body's margin, the compact
/// bots column and the gap after it, then the pane's rule and its padding column come before it.
const FOCUS: u16 = 10;

/// The column a row's state mark draws in, the one cell that says a row can be answered.
const MARK: u16 = 12;

/// The column a row's question starts in, four columns in from the list's first column.
const QUESTION: u16 = 14;

/// The column the detail text starts in on a body of a hundred and twenty columns.
const DETAIL: u16 = 66;

/// The list's text width at 100 columns, the half the split leaves it less the pane's rule and
/// padding.
const LIST_WIDTH: usize = 44;

/// Draws the pane body at one size and returns the buffer it wrote.
fn draw_buffer(state: &State, cols: u16, rows: u16, opts: Options) -> Buffer {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| {
            let body = split_body(bands(frame.area()).body, state.column_width()).main;
            screens::body::draw(frame, body, state, &Theme::new(&opts));
        })
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// One drawn row as a string, every cell in order.
fn row_text(buffer: &Buffer, y: u16, cols: u16) -> String {
    (0..cols).map(|x| buffer[(x, y)].symbol()).collect()
}

/// The list side of one 100-column frame row, from the list's first column to its last and
/// without its trailing blanks.
fn list_row(buffer: &Buffer, y: u16, cols: u16) -> String {
    in_pane(&row_text(buffer, y, cols))
        .chars()
        .skip(1)
        .take(LIST_WIDTH)
        .collect::<String>()
        .trim_end()
        .to_string()
}

/// One row of an expectation: its text at the list's start and its age at the list's right end.
fn with_age(left: &str, age: &str) -> String {
    let gap = LIST_WIDTH.saturating_sub(left.chars().count() + age.chars().count());
    format!("{left}{}{age}", " ".repeat(gap))
}

/// The detail column of a wide body, every row joined by a newline.
fn detail_text(buffer: &Buffer, cols: u16, rows: u16) -> String {
    let mut text = String::new();
    for y in 0..rows {
        for x in DETAIL..cols {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    text
}

/// Whether every cell of one span carries the dim modifier.
fn dimmed(buffer: &Buffer, y: u16, from: u16, to: u16) -> bool {
    (from..to).all(|x| buffer[(x, y)].modifier.contains(Modifier::DIM))
}

/// The inbox rows match the mockup frame at both sizes.
#[test]
fn inbox_rows_match_the_frame() {
    assert_body("Shell, Inbox tab, open and expired items");
}

/// The caption of counts, the two open groups, the expired group and its note at 100 columns.
///
/// The groups draw in one order at every width: what needs a permission or a decision first, then
/// what waits beside it under the same blank row, then what expired with the note that says it
/// cannot be answered. Each row keeps its question at the fourth column and its age at the list's
/// right end.
#[test]
fn inbox_groups_draw_below_their_caption_in_order() {
    let mut state = base(100, 30, Tab::Inbox);
    land(
        &mut state,
        Payload::Inbox(vec![
            InboxItem {
                id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
                bot_id: "hello".to_string(),
                kind: Some("decision".to_string()),
                question: "Ship the release?".to_string(),
                state: ItemState::Open,
                at: "2026-11-25T21:12:04.000Z".to_string(),
                expires_at: "2026-11-26T21:12:04.000Z".to_string(),
                ..InboxItem::default()
            },
            InboxItem {
                id: ItemId("20261125T210504Z-3f9d2b11".to_string()),
                bot_id: "digest".to_string(),
                kind: None,
                question: "Which channel?".to_string(),
                state: ItemState::Open,
                at: "2026-11-25T21:05:04.000Z".to_string(),
                options: vec!["email".to_string(), "chat".to_string()],
                expires_at: "2026-11-26T21:05:04.000Z".to_string(),
                ..InboxItem::default()
            },
            InboxItem {
                id: ItemId("20261124T201404Z-c8f3a6e2".to_string()),
                bot_id: "archive".to_string(),
                question: "Delete the old runs?".to_string(),
                state: ItemState::Expired,
                at: "2026-11-25T20:14:04.000Z".to_string(),
                expires_at: "2026-11-25T20:14:04.000Z".to_string(),
                ..InboxItem::default()
            },
        ]),
    );
    let buffer = draw_buffer(&state, 100, 30, Options::default());
    let expected = [
        "Permission needed 1".to_string(),
        with_age("\u{276f} \u{25cf} Ship the release?", "2m ago"),
        "    hello".to_string(),
        "Waiting for you 1".to_string(),
        with_age("  \u{25cf} Which channel?", "9m ago"),
        "    digest".to_string(),
        String::new(),
        "Expired 1".to_string(),
        with_age("    Delete the old runs?", "1h ago"),
        "    archive".to_string(),
        String::new(),
        "    Expired items stay listed and cannot be".to_string(),
        "    answered.".to_string(),
    ];
    let drawn: Vec<String> = (0..expected.len())
        .map(|offset| {
            let row = u16::try_from(offset).expect("a list row fits a column count");
            list_row(&buffer, 2 + row, 100)
        })
        .collect();
    assert_eq!(
        drawn.join("\n"),
        expected.join("\n"),
        "the inbox list at 100x30"
    );
}

/// An expired row draws dimmed with no mark and its detail offers no answer key.
#[test]
fn expired_item_draws_dimmed_without_answer_key() {
    let mut state = frame_state("Shell, Inbox tab, open and expired items", 120, 40);
    update(&mut state, Msg::Key(Key::Down));
    update(&mut state, Msg::Key(Key::Down));
    let buffer = draw_buffer(&state, 120, 40, Options::default());

    // The expired item is the last one, so its question stands under the expired heading.
    assert_eq!(buffer[(MARK, 10)].symbol(), " ");
    let row = row_text(&buffer, 10, 120);
    assert!(row.contains("Delete the old runs?"), "{row}");
    assert!(
        dimmed(&buffer, 10, QUESTION, QUESTION + 19),
        "the closed question is dimmed"
    );

    let detail = detail_text(&buffer, 120, 40);
    assert!(detail.contains("expired 1h ago"), "{detail}");
    assert!(!detail.contains("Enter answers it."), "{detail}");

    assert_eq!(buffer[(MARK, 3)].symbol(), "\u{25cf}");
    assert!(
        !dimmed(&buffer, 3, QUESTION, QUESTION + 17),
        "the open question is not dimmed"
    );
}

/// An answered row leaves the open groups, draws no mark and keeps its outcome word in the detail.
#[test]
fn answered_row_draws_its_outcome_word() {
    assert_body("Inbox, answered row");
    let state = frame_state("Inbox, answered row", 120, 40);
    let buffer = draw_buffer(&state, 120, 40, Options::default());

    // A row that cannot be answered draws two blank columns in place of its mark, so the row's
    // weight and its place under the closed heading say what its state word used to.
    assert_eq!(buffer[(FOCUS, 11)].symbol(), "\u{276f}");
    assert_eq!(buffer[(MARK, 11)].symbol(), " ");
    let row = row_text(&buffer, 11, 120);
    assert!(row.contains("Ship the release?"), "{row}");
    assert!(
        dimmed(&buffer, 11, QUESTION, QUESTION + 17),
        "the closed question is dimmed"
    );

    // The counts stand on the pane's top rule.
    let caption = row_text(&buffer, 1, 120);
    assert!(
        caption.contains(" Inbox \u{b7} 1 needs you \u{b7} 1 expired \u{b7} 1 closed "),
        "{caption}"
    );

    let detail = detail_text(&buffer, 120, 40);
    assert!(detail.contains("approved"), "{detail}");
}

/// A state word this build does not know draws under the closed heading, dimmed, with no mark.
#[test]
fn unknown_state_draws_dimmed_without_answer_key() {
    let mut state = base(120, 40, Tab::Inbox);
    land(
        &mut state,
        Payload::Inbox(vec![InboxItem {
            id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
            bot_id: "hello".to_string(),
            question: "What now?".to_string(),
            state: ItemState::from_raw("some-new-state"),
            at: NOW.to_string(),
            expires_at: NOW.to_string(),
            ..InboxItem::default()
        }]),
    );
    let buffer = draw_buffer(&state, 120, 40, Options::default());

    assert_eq!(buffer[(MARK, 3)].symbol(), " ");
    let row = row_text(&buffer, 3, 120);
    assert!(row.contains("What now?"), "{row}");
    assert!(
        dimmed(&buffer, 3, QUESTION, QUESTION + 9),
        "the unknown row is dimmed"
    );

    let caption = row_text(&buffer, 1, 120);
    assert!(caption.contains(" Inbox \u{b7} 1 closed "), "{caption}");

    let detail = detail_text(&buffer, 120, 40);
    assert!(detail.contains("some-new-state"), "{detail}");
    assert!(!detail.contains("Enter answers it."), "{detail}");
}

/// On a phone held on its side an open approval leaves the list one row, and that row draws the
/// selected item's question rather than the bot line under it, which alone reads as an orphan word.
#[test]
fn a_one_row_list_above_a_panel_draws_the_question_line() {
    let mut state = frame_state("Shell, Inbox tab, open and expired items", 92, 12);
    update(&mut state, Msg::Key(Key::Enter));
    assert!(state.overlay.is_some(), "the panel opens");
    // A body this short draws no pane rule, so the list's one row is the row under the strip.
    let all = draw_frame(&state, 92, 12, Options::default());
    assert!(all[1].contains("Ship the release?"), "{all:#?}");
}
