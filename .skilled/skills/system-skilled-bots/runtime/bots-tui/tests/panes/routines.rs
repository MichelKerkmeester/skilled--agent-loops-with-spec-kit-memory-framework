// ───────────────────────────────────────────────────────────────────
// MODULE: Routines Pane Tests
// ───────────────────────────────────────────────────────────────────

//! The routines pane: its caption, the lines a routine draws and the empty pane's words.

use super::support::*;
use bots_tui::ids::{BotId, Tab};
use bots_tui::model::{Routine, Start};
use bots_tui::state::Payload;
use bots_tui::Options;

/// One drawn row with the padding the buffer fills it with taken off.
fn row(drawn: &[String], y: usize) -> String {
    in_pane(&drawn[y])
}

/// The first fixture routine on its own, so a count of one is drawn.
fn first_routine() -> Vec<Routine> {
    let mut routines = routines_fixture();
    routines.truncate(1);
    routines
}

/// One routine whose only start carries an expression and no summary, which never ends and which
/// has not run yet.
fn expression_routine() -> Routine {
    Routine {
        bot_id: BotId("nightly-report".to_string()),
        what: "the nightly report".to_string(),
        starts: vec![Start {
            kind: "cron".to_string(),
            expression: Some("0 2 * * *".to_string()),
            ..Start::default()
        }],
        does: "act".to_string(),
        until: None,
        failure_streak: 1,
        switch: "enabled".to_string(),
        ..Routine::default()
    }
}

/// One routine that no start triggers.
fn startless_routine() -> Routine {
    Routine {
        bot_id: BotId("digest".to_string()),
        what: "the morning digest".to_string(),
        does: "tell".to_string(),
        switch: "enabled".to_string(),
        ..Routine::default()
    }
}

/// A routine draws its caption, its bot id beside the start it draws, what it does, its next fire
/// and its switch, and a routine with no next fire draws the shorter block.
#[test]
fn routine_row_draws_bot_id_sentence_and_state() {
    let mut state = base(80, 24, Tab::Routines);
    land(&mut state, Payload::Routines(first_routine()));
    let (drawn, count) = draw_body(&state, 80, 24, Options::default());

    // The routine's four lines and no line more, since the count stands on the pane's rule.
    assert_eq!(count, 4);
    assert!(
        drawn[1].contains(" Routines \u{b7} 1 routine "),
        "{}",
        drawn[1]
    );

    // The name line: the focus mark, the marker of the last run and the bot id, with the start
    // held at the list's right end.
    let name = row(&drawn, 2);
    assert!(name.starts_with(" \u{276f} \u{2713} digest"), "{name}");
    assert!(name.ends_with("every 6h"), "{name}");
    assert_eq!(name.chars().count(), 75, "{name}");
    assert_eq!(row(&drawn, 3), "     tell \u{b7} until the digest is sent");
    assert_eq!(row(&drawn, 4), "     next in 5d \u{b7} 1 Dec 00:15");
    assert_eq!(row(&drawn, 5), "     enabled \u{b7} last run completed");

    // A start with no summary draws its expression, a routine with no stop condition draws no
    // until clause, and a routine with no next fire draws no next line at all.
    let mut state = base(80, 24, Tab::Routines);
    land(&mut state, Payload::Routines(vec![expression_routine()]));
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let name = row(&drawn, 2);
    assert!(name.ends_with("0 2 * * *"), "{name}");
    assert_eq!(row(&drawn, 3), "     act");
    assert!(!row(&drawn, 3).contains("until"), "{}", row(&drawn, 3));
    assert_eq!(row(&drawn, 4), "     enabled");
    assert_eq!(row(&drawn, 5), "");

    // A routine that no start triggers still draws a start column.
    let mut state = base(80, 24, Tab::Routines);
    land(&mut state, Payload::Routines(vec![startless_routine()]));
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let name = row(&drawn, 2);
    assert!(name.starts_with(" \u{276f} \u{21bb} digest"), "{name}");
    assert!(name.ends_with('-'), "{name}");
}

/// The empty pane says what a routine is, so a reader with no routine knows what to write.
#[test]
fn routines_empty_line_says_what_a_routine_is() {
    let state = frame_state("Routines, empty", 80, 24);
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let body = drawn[3..].join("\n");
    assert!(
        body.contains("A routine is the four-part block in a BOT.md"),
        "{body}"
    );
}

/// At 92x12 the eight text rows hold the selected routine's four lines, the blank row between
/// routines and the first three lines of the next routine, with the count on the pane's rule.
#[test]
fn two_routines_at_92x12_draw_one_whole_routine_and_the_next_started() {
    let mut state = base(92, 12, Tab::Routines);
    land(&mut state, Payload::Routines(routines_fixture()));
    let (drawn, count) = draw_body(&state, 92, 12, Options::default());

    // The list costs the body's eight rows and not the nine lines the two routines would take.
    assert_eq!(count, 8);
    assert!(
        drawn[1].contains(" Routines \u{b7} 2 routines "),
        "{}",
        drawn[1]
    );
    let name = row(&drawn, 2);
    assert!(name.starts_with(" \u{276f} \u{2713} digest"), "{name}");
    assert!(name.ends_with("every 6h"), "{name}");
    assert_eq!(name.chars().count(), 87, "{name}");
    assert_eq!(row(&drawn, 3), "     tell \u{b7} until the digest is sent");
    assert_eq!(row(&drawn, 4), "     next in 5d \u{b7} 1 Dec 00:15");
    assert_eq!(row(&drawn, 5), "     enabled \u{b7} last run completed");
    assert_eq!(row(&drawn, 6), "", "a blank row parts the two routines");

    let second = row(&drawn, 7);
    assert!(second.starts_with("   \u{2717} nightly-report"), "{second}");
    assert!(second.ends_with("daily 02:00"), "{second}");
    assert_eq!(row(&drawn, 8), "     act \u{b7} until the report is filed");
}
