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
fn row(drawn: &[String], y: usize) -> &str {
    drawn[y].trim_end()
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

    // The caption, one blank row and the routine's four lines, and no line more.
    assert_eq!(count, 6);
    assert_eq!(row(&drawn, 2), " 1 routine");
    assert_eq!(row(&drawn, 3), "", "the caption is followed by a blank row");

    // The name line: the focus mark, the marker of the last run and the bot id, with the start
    // held at the list's right end.
    let name = row(&drawn, 4);
    assert!(name.starts_with(" \u{276f} \u{2713} digest"), "{name}");
    assert!(name.ends_with("every 6h"), "{name}");
    assert_eq!(name.chars().count(), 79, "{name}");
    assert_eq!(row(&drawn, 5), "     tell \u{b7} until the digest is sent");
    assert_eq!(row(&drawn, 6), "     next in 5d \u{b7} 1 Dec 00:15");
    assert_eq!(row(&drawn, 7), "     enabled \u{b7} last run completed");

    // A start with no summary draws its expression, a routine with no stop condition draws no
    // until clause, and a routine with no next fire draws no next line at all.
    let mut state = base(80, 24, Tab::Routines);
    land(&mut state, Payload::Routines(vec![expression_routine()]));
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let name = row(&drawn, 4);
    assert!(name.ends_with("0 2 * * *"), "{name}");
    assert_eq!(row(&drawn, 5), "     act");
    assert!(!row(&drawn, 5).contains("until"), "{}", row(&drawn, 5));
    assert_eq!(row(&drawn, 6), "     enabled");
    assert_eq!(row(&drawn, 7), "");

    // A routine that no start triggers still draws a start column.
    let mut state = base(80, 24, Tab::Routines);
    land(&mut state, Payload::Routines(vec![startless_routine()]));
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let name = row(&drawn, 4);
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

/// At 92x12 the seven body rows hold the caption, the selected routine's four lines and the first
/// two lines of the next routine, with no blank row between them because none fits.
#[test]
fn two_routines_at_92x12_draw_one_whole_routine_and_the_next_started() {
    let mut state = base(92, 12, Tab::Routines);
    land(&mut state, Payload::Routines(routines_fixture()));
    let (drawn, count) = draw_body(&state, 92, 12, Options::default());

    // The list costs the body's seven rows and not the nine lines the two routines would take.
    assert_eq!(count, 7);
    assert_eq!(row(&drawn, 2), " 2 routines");
    let name = row(&drawn, 3);
    assert!(name.starts_with(" \u{276f} \u{2713} digest"), "{name}");
    assert!(name.ends_with("every 6h"), "{name}");
    assert_eq!(name.chars().count(), 91, "{name}");
    assert_eq!(row(&drawn, 4), "     tell \u{b7} until the digest is sent");
    assert_eq!(row(&drawn, 5), "     next in 5d \u{b7} 1 Dec 00:15");
    assert_eq!(row(&drawn, 6), "     enabled \u{b7} last run completed");

    // The second routine follows at once, because a blank row would take one of its two lines.
    let second = row(&drawn, 7);
    assert!(second.starts_with("   \u{2717} nightly-report"), "{second}");
    assert!(second.ends_with("daily 02:00"), "{second}");
    assert_eq!(row(&drawn, 8), "     act \u{b7} until the report is filed");
}
