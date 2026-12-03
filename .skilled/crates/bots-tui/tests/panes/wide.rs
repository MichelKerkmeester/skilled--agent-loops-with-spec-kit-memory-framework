// ───────────────────────────────────────────────────────────────────
// MODULE: Wide Layout Tests
// ───────────────────────────────────────────────────────────────────

//! The detail text beside the list at a hundred and twenty columns.

use super::support::*;
use bots_tui::model::{Grant, InboxItem, ItemState};
use bots_tui::state::{ItemId, Payload, State, Tab};
use bots_tui::Options;

/// The column the detail text starts in on a body of a hundred and twenty columns.
const DETAIL: usize = 63;

/// The first body row of a frame, the row the pane title draws on.
const FIRST: usize = 2;

/// The last body row of a 40-row frame.
const LAST_WIDE: usize = 36;

/// The last body row of a 24-row frame.
const LAST_NARROW: usize = 20;

/// The glyph a body that frames its two halves sets between them, which a list body never draws.
const BAR: char = '\u{2502}';

/// Draws the pane body at one size and returns every row's cells.
fn body(state: &State, cols: u16, rows: u16) -> Vec<String> {
    draw_body(state, cols, rows, Options::default()).0
}

/// The drawn body rows up to the last one, each with the frame row it draws on.
fn body_rows<'a>(drawn: &'a [String], last: usize) -> impl Iterator<Item = (usize, &'a str)> + 'a {
    drawn
        .iter()
        .enumerate()
        .take(last.saturating_add(1))
        .skip(FIRST)
        .map(|(y, row)| (y, row.as_str()))
}

/// The detail text of one drawn row, from the column the page starts in.
fn detail(row: &str) -> String {
    row.chars().skip(DETAIL).collect()
}

/// The row whose detail text holds a phrase.
fn page_row(drawn: &[String], phrase: &str) -> Option<usize> {
    body_rows(drawn, LAST_WIDE)
        .find(|(_, row)| detail(row).contains(phrase))
        .map(|(y, _)| y)
}

/// The page draws beside the list from a hundred columns and never below it. A list body sets no
/// rule between the two, and a body with no rows to put a page beside draws none.
#[test]
fn detail_draws_as_a_text_column_at_120() {
    let state = frame_state("Shell, Activity tab, rows", 120, 40);
    let drawn = body(&state, 120, 40);
    assert_eq!(
        detail(&drawn[FIRST]).trim_end(),
        "[H]  hello  \u{25cf} 1 needs you",
        "the page opens on the bot's tile, its id and what it does now"
    );
    for (y, row) in body_rows(&drawn, LAST_WIDE) {
        assert!(!row.contains(BAR), "row {y} holds a rule across the body");
    }

    // A body short of the split keeps the list whole and draws no page.
    let state = frame_state("Shell, Activity tab, rows", 80, 24);
    let drawn = body(&state, 80, 24);
    for (y, row) in body_rows(&drawn, LAST_NARROW) {
        assert!(!row.contains(BAR), "row {y} holds no rule at 80 columns");
        assert!(
            !detail(row).contains("[H]"),
            "row {y} holds a page at 80 columns"
        );
    }

    // A grant reads as the phrase its rung means, so the reader learns why the bot asks.
    let item = InboxItem {
        id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
        bot_id: "hello".to_string(),
        question: "Ship the release?".to_string(),
        state: ItemState::Open,
        at: NOW.to_string(),
        expires_at: NOW.to_string(),
        grants: Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        }),
        ..InboxItem::default()
    };
    let mut state = base(120, 40, Tab::Inbox);
    land(&mut state, Payload::Inbox(vec![item.clone()]));
    let drawn = body(&state, 120, 40);
    let granted =
        page_row(&drawn, "asks because of its kind").expect("the page names why the bot asks");
    assert_eq!(
        detail(&drawn[granted]).trim_end(),
        "send \u{b7} asks because of its kind"
    );

    // An item that carries no grant draws no grant line.
    let mut state = base(120, 40, Tab::Inbox);
    land(
        &mut state,
        Payload::Inbox(vec![InboxItem {
            grants: None,
            ..item
        }]),
    );
    let drawn = body(&state, 120, 40);
    for (y, row) in body_rows(&drawn, LAST_WIDE) {
        assert!(
            !detail(row).contains("asks because"),
            "row {y} names a grant the item does not carry"
        );
    }

    // A page body has no rows to put a page beside, so it draws neither the rule nor the page.
    let heading = "Activity, loading";
    let state = frame_state(heading, 120, 40);
    let drawn = body(&state, 120, 40);
    for (y, row) in body_rows(&drawn, LAST_WIDE) {
        assert!(!row.contains(BAR), "{heading} row {y} holds the rule");
        assert!(
            detail(row).trim().is_empty(),
            "{heading} row {y} holds a page: {:?}",
            detail(row)
        );
    }
}
