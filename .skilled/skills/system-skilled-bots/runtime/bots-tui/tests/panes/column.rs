// ───────────────────────────────────────────────────────────────────
// MODULE: Bots Column Tests
// ───────────────────────────────────────────────────────────────────

//! The column of bots: the full pane from 132 columns, the one-line compact column from 107, no
//! column below that, and every bot the checkout defines listed, a bot that never ran last with
//! its idle mark.

use super::support::*;
use bots_tui::ids::Tab;
use bots_tui::model::CheckoutScope;
use bots_tui::state::{Payload, State};
use bots_tui::Options;

/// The Activity tab at a size, with the status, inbox and activity fixtures landed.
fn landed(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Activity);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    land(&mut state, Payload::Activity(activity_fixture()));
    state
}

/// The status fixture with the checkout it was read from, which defines one bot no status row
/// names because it never ran.
fn status_defining_a_new_bot() -> bots_tui::model::StatusPayload {
    let mut status = status_fixture();
    status.checkout = Some(CheckoutScope {
        identity: Some("skilled-scratch/hello".to_string()),
        bots: ["archive", "digest", "hello", "nightly-report", "zeta-new"]
            .iter()
            .map(|bot| bot.to_string())
            .collect(),
        last_bot: None,
        ..CheckoutScope::default()
    });
    status
}

/// From 107 columns to 131 the column draws in its one-line form: a pane six columns wide, its
/// rule included, holding each bot's tile and its state glyph, the bot that waits first.
#[test]
fn from_107_columns_the_compact_column_draws() {
    for cols in [107u16, 120, 131] {
        let state = landed(cols, 30);
        let drawn = draw_frame(&state, cols, 30, Options::default());
        // The column draws no box: its first row is blank up to the thin rule at its right edge.
        let top: String = drawn[1].chars().skip(1).take(6).collect();
        assert_eq!(top, "     \u{2502}", "{cols}: {drawn:#?}");
        let first: String = drawn[2].chars().skip(1).take(6).collect();
        // The bot the main pane shows takes the bracketed tile where the tier draws no band.
        assert_eq!(first, " [H]\u{25cf}\u{2502}", "{cols}: {drawn:#?}");
        let second: String = drawn[3].chars().skip(1).take(6).collect();
        assert_eq!(second, "  D \u{25cf}\u{2502}", "{cols}: {drawn:#?}");
        // The detail pane still stands beside the list, so the column costs no detail.
        assert!(
            drawn[1].contains(" hello \u{b7} 1 needs you "),
            "{cols}: the detail pane is gone: {drawn:#?}"
        );
    }
}

/// From 100 to 106 columns the frame keeps the list and its detail pane with no column.
#[test]
fn below_107_columns_no_column_draws() {
    let state = landed(106, 30);
    let drawn = draw_frame(&state, 106, 30, Options::default());
    assert!(
        drawn[1].starts_with(" \u{256d}\u{2500} Activity"),
        "{drawn:#?}"
    );
    assert!(
        drawn[1].contains(" hello \u{b7} 1 needs you "),
        "{drawn:#?}"
    );
}

/// The column lists every bot the checkout defines, and a bot that never ran stands last with its
/// idle mark and the words that say so.
#[test]
fn every_defined_bot_is_listed_and_a_new_one_stands_last() {
    let mut state = landed(140, 40);
    land(&mut state, Payload::Status(status_defining_a_new_bot()));
    let drawn = draw_frame(&state, 140, 40, Options::default());
    assert!(drawn[1].contains(" Bots 5 "), "{drawn:#?}");
    // The column's own cells, past the body's margin and the blank a box's side once took, up to
    // its thin rule.
    let column: Vec<String> = drawn
        .iter()
        .map(|row| row.chars().skip(2).take(28).collect())
        .collect();
    let row_of = |bot: &str| {
        column
            .iter()
            .position(|text| text.contains(&format!(" {bot}")))
            .unwrap_or_else(|| panic!("{bot} is not listed: {column:#?}"))
    };
    let new = row_of("zeta-new");
    for bot in ["hello", "digest", "nightly-report", "archive"] {
        assert!(
            row_of(bot) < new,
            "{bot} stands after the new bot: {column:#?}"
        );
    }
    assert!(
        column[new].contains("zeta-new \u{25cb}"),
        "the new bot has no idle mark: {column:#?}"
    );
    assert!(
        column.iter().any(|row| row.contains("No run yet")),
        "{drawn:#?}"
    );
}

/// A click on a bot's tile in the compact column shows that bot, as a click on its name does in
/// the full column.
#[test]
fn a_click_on_a_compact_tile_shows_its_bot() {
    let mut state = landed(120, 30);
    state.mouse = true;
    // The second line of the column is digest's, the bot that waits second.
    bots_tui::update::update(
        &mut state,
        bots_tui::state::Msg::Click { column: 3, row: 3 },
    );
    assert_eq!(bots_tui::state::shown_bot(&state), Some("digest"));
}

/// The status fixture with a checkout whose bots share leading letters: two bots whose first
/// letters match but whose second words differ, and two whose first two letters match too.
fn status_with_shared_letters() -> bots_tui::model::StatusPayload {
    let mut status = status_fixture();
    status.checkout = Some(CheckoutScope {
        identity: Some("skilled-scratch/hello".to_string()),
        bots: [
            "archive",
            "aria",
            "digest",
            "hello",
            "nightly-report",
            "pb-alpha",
            "pb-beta",
        ]
        .iter()
        .map(|bot| bot.to_string())
        .collect(),
        last_bot: None,
        ..CheckoutScope::default()
    });
    status
}

/// The four cells inside the compact column on each row, its rule dropped.
fn compact_cells(drawn: &[String], rows: usize) -> Vec<String> {
    drawn
        .iter()
        .skip(2)
        .take(rows)
        .map(|row| row.chars().skip(2).take(4).collect())
        .collect()
}

/// A tile names its bot by the shortest leading part no other listed bot shares: one letter where
/// the first letter is the bot's alone, the first letters of the first two words where those tell
/// two bots apart, and the first letter with a digit where no two cells can.
#[test]
fn a_compact_tile_reads_the_shortest_unique_leading_part() {
    let mut state = landed(120, 30);
    land(&mut state, Payload::Status(status_with_shared_letters()));
    let drawn = draw_frame(&state, 120, 30, Options::default());
    let cells = compact_cells(&drawn, 7);
    let tiles: Vec<String> = cells
        .iter()
        .map(|cell| {
            cell.trim_matches(|c: char| !c.is_alphanumeric())
                .chars()
                .filter(|c| c.is_alphanumeric())
                .collect()
        })
        .collect();
    for expected in ["PA", "PB", "A1", "A2", "D", "H", "N"] {
        assert!(
            tiles.iter().any(|tile| tile == expected),
            "no {expected} tile: {cells:#?}"
        );
    }
    // Every tile still leaves the state glyph its own last cell.
    for cell in &cells {
        assert_eq!(cell.chars().count(), 4, "{cells:#?}");
    }
}
