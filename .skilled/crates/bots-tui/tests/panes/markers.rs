// ───────────────────────────────────────────────────────────────────
// MODULE: Marker Column Tests
// ───────────────────────────────────────────────────────────────────

//! The marker column, in both glyph sets.

use super::support::*;
use bots_tui::ids::Tab;
use bots_tui::model::{ActivityGroup, ActivityRow, RunState};
use bots_tui::state::Payload;
use bots_tui::Options;

/// The column the state marker draws in, the focus mark and its space taking the two cells before
/// it, so one marker column holds on every row.
const MARKER_COLUMN: usize = 3;

/// The column the detail text starts in on a body of a hundred and twenty columns.
const DETAIL_COLUMN: usize = 63;

/// One group per state word, each holding one row, so every marker lands on its own line.
fn groups_of(raws: &[&str]) -> Vec<ActivityGroup> {
    raws.iter()
        .enumerate()
        .map(|(i, raw)| ActivityGroup {
            id: format!("g{i}"),
            title: format!("Group {i}"),
            rows: vec![ActivityRow {
                bot_id: format!("b{i}"),
                identity: "x".to_string(),
                state: RunState::from_raw(raw),
                at: NOW.to_string(),
                ..ActivityRow::default()
            }],
        })
        .collect()
}

/// The symbol one column of a drawn row holds.
fn cell(line: &str, column: usize) -> String {
    line.chars().skip(column).take(1).collect()
}

/// Every run state draws its own ASCII marker in the marker column.
#[test]
fn panes_draw_the_ascii_markers() {
    let mut state = base(80, 24, Tab::Activity);
    let raws = [
        "working",
        "done",
        "failed",
        "needs_you",
        "stopped",
        "scheduled",
        "recurring",
        "some-new-state",
    ];
    land(&mut state, Payload::Activity(groups_of(&raws)));
    // Each group takes its heading, its row and the blank row after it, so the markers land three
    // lines apart in the body the taller frame gives them.
    let (drawn, _) = draw_body(
        &state,
        80,
        40,
        Options {
            mono: false,
            ascii: true,
            ..Options::default()
        },
    );
    let marks = ["*", "+", "x", "!", "-", "o", "r", "?"];
    for (i, mark) in marks.iter().enumerate() {
        let row = 5 + 3 * i;
        assert_eq!(cell(&drawn[row], MARKER_COLUMN), *mark, "row {row}");
    }
    assert!(drawn[5].starts_with(" > "), "{}", drawn[5]);
}

/// The scheduled, recurring and unknown states keep their own glyph, and an empty state reads
/// missing on the page beside the list, the row holding no column for the word.
#[test]
fn scheduled_recurring_and_unknown_carry_their_own_glyph() {
    let mut state = base(80, 24, Tab::Activity);
    let raws = ["scheduled", "recurring", "some-new-state", ""];
    land(&mut state, Payload::Activity(groups_of(&raws)));
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let marks = ["\u{25cc}", "\u{21bb}", "?", "?"];
    // The heading, the row and the blank row after it put one group every three lines.
    for (i, mark) in marks.iter().enumerate() {
        let row = 5 + 3 * i;
        assert_eq!(cell(&drawn[row], MARKER_COLUMN), *mark, "row {row}");
    }
    assert!(drawn[11].contains("b2"), "{}", drawn[11]);
    assert!(drawn[14].contains("b3"), "{}", drawn[14]);

    // The page of the empty state names the word the row can no longer carry.
    let mut state = base(120, 40, Tab::Activity);
    land(&mut state, Payload::Activity(groups_of(&[""])));
    let (drawn, _) = draw_body(&state, 120, 40, Options::default());
    let page: String = drawn[2..]
        .iter()
        .map(|row| row.chars().skip(DETAIL_COLUMN).collect::<String>())
        .collect();
    assert!(page.contains("missing"), "{page:?}");
}
