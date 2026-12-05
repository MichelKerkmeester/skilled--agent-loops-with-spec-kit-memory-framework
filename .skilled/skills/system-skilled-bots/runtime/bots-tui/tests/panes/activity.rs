// ───────────────────────────────────────────────────────────────────
// MODULE: Activity Pane Tests
// ───────────────────────────────────────────────────────────────────

//! The activity pane: its rows, their order, the blank rows between its blocks, the window its
//! scroll opens on and the words its lines carry.

use std::ops::RangeInclusive;

use super::support::*;
use bots_tui::ids::Tab;
use bots_tui::keys::Key;
use bots_tui::model::ActivityGroup;
use bots_tui::state::{Msg, Payload};
use bots_tui::update::update;
use bots_tui::Options;

/// The list side of one drawn row at a hundred and twenty columns, the columns left of the
/// three blank columns that stand before the detail text.
fn left(line: &str) -> String {
    line.chars().take(60).collect()
}

/// One list row of the 80-wide body: its text, then its age at the right end of the 78 columns the
/// list draws in, which start one column in from the frame's edge.
fn row_with_age(text: &str, age: &str) -> String {
    let gap = 79 - text.chars().count() - age.chars().count();
    format!("{text}{}{age}", " ".repeat(gap))
}

/// The drawn body rows, each with the buffer's padding taken off.
fn body(drawn: &[String], rows: RangeInclusive<usize>) -> Vec<String> {
    drawn[rows]
        .iter()
        .map(|row| row.trim_end().to_string())
        .collect()
}

/// The frame rows a drawn body leaves blank.
fn blank_rows(drawn: &[String], rows: RangeInclusive<usize>) -> Vec<usize> {
    rows.filter(|row| drawn[*row].trim().is_empty()).collect()
}

/// The activity pane draws its groups in payload order and leaves an empty group out.
#[test]
fn activity_groups_draw_in_payload_order() {
    let mut state = base(120, 40, Tab::Activity);
    let mut groups = activity_fixture();
    groups.insert(
        1,
        ActivityGroup {
            id: "empty".to_string(),
            title: "Empty".to_string(),
            rows: Vec::new(),
        },
    );
    land(&mut state, Payload::Activity(groups));
    let (drawn, _) = draw_body(&state, 120, 40, Options::default());

    assert_eq!(
        left(&drawn[2]).trim_end(),
        " 2 need you \u{b7} 1 working \u{b7} 1 failed"
    );

    let headings = [
        "Needs you 2",
        "Working 1",
        "Scheduled 2",
        "Done 1",
        "Stopped 1",
        "Failed 1",
        "Recurring 2",
    ];
    let mut positions: Vec<usize> = Vec::new();
    for heading in headings {
        let found = (2..40).find(|row| left(&drawn[*row]).trim() == heading);
        positions.push(found.unwrap_or_else(|| panic!("the heading {heading} is not drawn")));
    }
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "{positions:?}"
    );

    for row in &drawn {
        assert!(!row.contains("Empty"), "{row}");
    }

    // Every row is drawn inside its own group's block, in payload order.
    for (index, group) in activity_fixture().into_iter().enumerate() {
        let from = positions[index] + 1;
        let to = positions.get(index + 1).copied().unwrap_or(40);
        let mut at = from;
        for row in &group.rows {
            let found = (at..to).find(|line| left(&drawn[*line]).contains(&row.bot_id));
            at = found.unwrap_or_else(|| {
                panic!("the row {} {} is not drawn", row.bot_id, row.state.as_str())
            }) + 1;
        }
    }
}

/// The 80x24 body is the counts over the rows, then each group's heading over its own rows, with
/// the question under a needs-you row and every age at the list's right end.
#[test]
fn activity_body_reads_the_counts_over_its_rows() {
    let state = frame_state("Shell, Activity tab, rows", 80, 24);
    assert_eq!(state.body_rows(), 19, "80x24 leaves a body of 19 rows");
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let expected = vec![
        " 2 need you \u{b7} 1 working \u{b7} 1 failed".to_string(),
        " Needs you 2".to_string(),
        row_with_age(" \u{276f} \u{25cf} hello", "2m ago"),
        "     Ship the release?".to_string(),
        row_with_age("   \u{25cf} digest", "9m ago"),
        "     Which channel?".to_string(),
        " Working 1".to_string(),
        row_with_age("   \u{25d1} nightly-report", "now"),
        " Scheduled 2".to_string(),
        row_with_age("   \u{25cc} digest", "in 3h"),
        row_with_age("   \u{25cc} nightly-report", "in 4h"),
        " Done 1".to_string(),
        row_with_age("   \u{2713} hello", "12m ago"),
        " Stopped 1".to_string(),
        row_with_age("   \u{2298} archive", "1h ago"),
        " Failed 1".to_string(),
        row_with_age("   \u{2717} nightly-report", "4m ago"),
        " Recurring 2".to_string(),
        row_with_age("   \u{21bb} digest", "every 6h"),
    ];
    assert_eq!(body(&drawn, 2..=20), expected);
}

/// The blank rows between blocks are as many as fit from the top, so a 25-row body spaces the
/// caption and three groups, and so does a 31-row phone body, whose last six rows hold the docked
/// detail of the selected row. A window whose last
/// line lands on a heading draws that line blank rather than a heading with no row under it.
#[test]
fn activity_blank_rows_follow_the_blocks_that_fit() {
    let state = frame_state("Shell, Activity tab, rows", 100, 30);
    assert_eq!(state.body_rows(), 25, "100x30 leaves a body of 25 rows");
    let (drawn, _) = draw_body(&state, 100, 30, Options::default());
    assert_eq!(blank_rows(&drawn, 2..=26), vec![3, 9, 12, 16, 26]);

    let state = frame_state("Shell, Activity tab, rows", 46, 36);
    assert_eq!(state.body_rows(), 31, "46x36 leaves a body of 31 rows");
    let (drawn, _) = draw_body(&state, 46, 36, Options::default());
    assert_eq!(blank_rows(&drawn, 2..=32), vec![3, 9, 12, 16, 26, 32]);

    // At 18 body rows the window's last line falls on the Recurring heading, so the heading gives
    // way to a blank line rather than naming a group whose rows the window hides.
    let state = frame_state("Shell, Activity tab, rows", 80, 23);
    assert_eq!(state.body_rows(), 18, "80x23 leaves a body of 18 rows");
    let (drawn, _) = draw_body(&state, 80, 23, Options::default());
    assert_eq!(blank_rows(&drawn, 2..=19), vec![19]);
    assert!(
        !drawn.iter().any(|row| row.contains("Recurring")),
        "the heading under the window's last line is drawn"
    );
}

/// A body of three rows opens on the selected row and its question, because a scrolled list never
/// opens on a group heading.
#[test]
fn activity_scrolls_the_heading_off_the_top() {
    let state = frame_state("Shell, Activity tab, rows", 24, 8);
    assert_eq!(state.body_rows(), 3, "24x8 leaves a body of three rows");
    let (drawn, _) = draw_body(&state, 24, 8, Options::default());
    assert!(
        drawn[2].starts_with(" \u{276f} \u{25cf} hello"),
        "{}",
        drawn[2]
    );
    assert_eq!(drawn[3].trim_end(), "     Ship the release?");
    assert!(drawn[4].starts_with("   \u{25cf} digest"), "{}", drawn[4]);
    // The caption and the group heading are above the window, so no body row repeats either.
    for row in &drawn[2..=4] {
        assert!(!row.contains("need you"), "{row}");
        assert!(!row.contains("Needs you"), "{row}");
    }
    assert_eq!(
        drawn[2..=4]
            .iter()
            .filter(|row| row.contains('\u{276f}'))
            .count(),
        1,
        "one row carries the focus mark"
    );
}

/// Down moves the mark to the next row and the page beside the list follows it.
#[test]
fn down_moves_the_mark_and_the_detail() {
    let mut state = frame_state("Shell, Activity tab, rows", 120, 40);
    update(&mut state, Msg::Key(Key::Down));
    let (drawn, _) = draw_body(&state, 120, 40, Options::default());
    assert!(
        drawn[7].starts_with(" \u{276f} \u{25cf} digest"),
        "{}",
        drawn[7]
    );
    assert!(drawn[5].starts_with("   \u{25cf} hello"), "{}", drawn[5]);
    let detail: String = drawn[2].chars().skip(63).collect();
    assert!(detail.starts_with("[D]  digest"), "{detail}");
}
