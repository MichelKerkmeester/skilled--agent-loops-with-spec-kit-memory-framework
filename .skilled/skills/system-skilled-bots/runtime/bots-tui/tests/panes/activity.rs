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
    in_pane(line)
}

/// One list row of the 80-wide body read inside its pane: its text, then its age at the right end
/// of the 74 columns the list draws in, after the one blank column the rule keeps.
fn row_with_age(text: &str, age: &str) -> String {
    let gap = 75 - text.chars().count() - age.chars().count();
    format!("{text}{}{age}", " ".repeat(gap))
}

/// The drawn body rows, each with the buffer's padding taken off.
fn body(drawn: &[String], rows: RangeInclusive<usize>) -> Vec<String> {
    drawn[rows].iter().map(|row| in_pane(row)).collect()
}

/// The frame rows a drawn body leaves blank inside its pane.
fn blank_rows(drawn: &[String], rows: RangeInclusive<usize>) -> Vec<usize> {
    rows.filter(|row| in_pane(&drawn[*row]).trim().is_empty())
        .collect()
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

    // The counts stand in the pane's title on its top rule.
    assert!(
        drawn[1].contains(" Activity \u{b7} 2 need you \u{b7} 1 working \u{b7} 1 failed "),
        "{}",
        drawn[1]
    );

    // The whole list fits the 36 rows, so no group folds.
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

/// The 80x24 body is each group's heading over its own rows, with the question under a needs-you
/// row, every age at the list's right end, the working run counting how long it has worked, and
/// the quiet groups folded to their headings.
#[test]
fn activity_body_reads_the_counts_over_its_rows() {
    let state = frame_state("Shell, Activity tab, rows", 80, 24);
    assert_eq!(state.body_rows(), 20, "80x24 leaves a body of 20 rows");
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let expected = vec![
        " Needs you 2".to_string(),
        row_with_age(" \u{276f} \u{25cf} hello", "2m ago"),
        "     Ship the release?".to_string(),
        row_with_age("   \u{25cf} digest", "9m ago"),
        "     Which channel?".to_string(),
        String::new(),
        " Working 1".to_string(),
        row_with_age("   \u{25d1} nightly-report", "24s"),
        String::new(),
        " \u{25b8} Scheduled 2".to_string(),
        " \u{25b8} Done 1".to_string(),
        " \u{25b8} Stopped 1".to_string(),
        String::new(),
        " Failed 1".to_string(),
        row_with_age("   \u{2717} nightly-report", "4m ago"),
        String::new(),
        " \u{25b8} Recurring 2".to_string(),
        String::new(),
        String::new(),
        String::new(),
    ];
    assert_eq!(body(&drawn, 2..=21), expected);
}

/// The blank rows between blocks stand after every group, so a 26-row body spaces every group and
/// so does a 32-row phone body, whose last six rows hold the docked detail of the selected row.
/// Folded headings that follow one another take no blank row between them. A window whose last
/// line lands on a heading draws that line blank rather than a heading with no row under it.
#[test]
fn activity_blank_rows_follow_the_blocks_that_fit() {
    let state = frame_state("Shell, Activity tab, rows", 100, 30);
    assert_eq!(state.body_rows(), 26, "100x30 leaves a body of 26 rows");
    let (drawn, _) = draw_body(&state, 100, 30, Options::default());
    assert_eq!(blank_rows(&drawn, 2..=27), vec![7, 10, 14, 17, 20, 23, 27]);

    let state = frame_state("Shell, Activity tab, rows", 46, 36);
    assert_eq!(state.body_rows(), 32, "46x36 leaves a body of 32 rows");
    let (drawn, _) = draw_body(&state, 46, 36, Options::default());
    assert_eq!(
        blank_rows(&drawn, 2..=33),
        vec![7, 10, 14, 17, 20, 23, 27, 33]
    );

    // At 20 body rows the list folds, and the three folded headings that follow Working stand
    // together with no blank row between them.
    let state = frame_state("Shell, Activity tab, rows", 80, 24);
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    assert_eq!(blank_rows(&drawn, 2..=21), vec![7, 10, 14, 17, 19, 20, 21]);

    // At 14 body rows the window's last line falls on the Failed heading, so the heading gives way
    // to a blank line rather than naming a group whose rows the window hides.
    let state = frame_state("Shell, Activity tab, rows", 80, 18);
    assert_eq!(state.body_rows(), 14, "80x18 leaves a body of 14 rows");
    let (drawn, _) = draw_body(&state, 80, 18, Options::default());
    assert_eq!(blank_rows(&drawn, 2..=15), vec![7, 10, 14, 15]);
    assert!(
        !drawn.iter().any(|row| row.contains("Failed")),
        "the heading under the window's last line is drawn"
    );
}

/// The smallest body, four rows, draws the selected row and its question whole and one focus mark,
/// because a window never ends on a group heading with no row under it.
#[test]
fn activity_scrolls_the_heading_off_the_top() {
    let state = frame_state("Shell, Activity tab, rows", 24, 8);
    assert_eq!(state.body_rows(), 4, "24x8 leaves a body of four rows");
    let (drawn, _) = draw_body(&state, 24, 8, Options::default());
    let rows: Vec<String> = drawn[2..=5].iter().map(|row| in_pane(row)).collect();
    assert!(rows[1].starts_with(" \u{276f} \u{25cf} hello"), "{rows:?}");
    assert!(rows[2].starts_with("     Ship the rele"), "{rows:?}");
    assert!(rows[3].starts_with("   \u{25cf} digest"), "{rows:?}");
    assert_eq!(
        rows.iter().filter(|row| row.contains('\u{276f}')).count(),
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
        in_pane(&drawn[5]).starts_with(" \u{276f} \u{25cf} digest"),
        "{}",
        drawn[5]
    );
    assert!(
        in_pane(&drawn[3]).starts_with("   \u{25cf} hello"),
        "{}",
        drawn[3]
    );
    // The detail pane names the bot on its own rule and opens on the ask.
    assert!(
        drawn[1].contains(" digest \u{b7} 1 needs you "),
        "{}",
        drawn[1]
    );
    assert_eq!(in_second_pane(&drawn[2]).trim(), "Which channel?");
}

/// The dock is measured in the text rows inside the pane's rules, as every other row threshold
/// is, so a 30-row terminal, 26 text rows, draws the list alone and a 32-row one, 28 text rows,
/// docks the selected row's detail.
#[test]
fn the_dock_counts_the_text_rows_inside_the_rules() {
    let docked = |rows: u16| {
        let state = frame_state("Shell, Activity tab, rows", 90, rows);
        let (drawn, _) = draw_body(&state, 90, rows, Options::default());
        drawn.iter().any(|row| {
            let inside = in_pane(row);
            let rule = inside.trim();
            !rule.is_empty() && rule.chars().all(|c| c == '\u{2500}')
        })
    };
    assert!(!docked(30), "90x30 docks the detail");
    assert!(!docked(31), "90x31 docks the detail");
    assert!(docked(32), "90x32 draws no dock");
}
