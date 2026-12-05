// ───────────────────────────────────────────────────────────────────
// MODULE: Row Filter Command Tests
// ───────────────────────────────────────────────────────────────────

//! The filter command narrowing a list tab's rows and the frame that says so.

use super::support::*;
use bots_tui::ids::{BotId, Tab};
use bots_tui::keys::Key;
use bots_tui::model::{ActivityGroup, ActivityRow, Routine};
use bots_tui::state::{Msg, Payload, State};
use bots_tui::update::update;
use bots_tui::Options;

/// Presses one key through the reducer, as the event loop does.
fn press(state: &mut State, key: Key) {
    update(state, Msg::Key(key));
}

/// Opens the command menu, types the whole command line and runs it with Enter.
fn run_command(state: &mut State, line: &str) {
    press(state, Key::Ctrl('p'));
    for c in line.chars() {
        press(state, Key::Char(c));
    }
    press(state, Key::Enter);
}

/// One activity group whose two rows name the bot ids the filter has to tell apart.
fn activity_rows() -> Vec<ActivityGroup> {
    vec![ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![
            ActivityRow {
                bot_id: "pb-alpha".to_string(),
                identity: "skilled-scratch/pb-alpha".to_string(),
                at: NOW.to_string(),
                run_id: Some("20261125T211404Z-aaaa1111".to_string()),
                ..ActivityRow::default()
            },
            ActivityRow {
                bot_id: "digest".to_string(),
                identity: "skilled-scratch/digest".to_string(),
                at: NOW.to_string(),
                run_id: Some("20261125T211404Z-bbbb2222".to_string()),
                ..ActivityRow::default()
            },
        ],
    }]
}

/// One routine carrying the bot id the routines list keys on.
fn routine(bot_id: &str) -> Routine {
    Routine {
        bot_id: BotId(bot_id.to_string()),
        ..Routine::default()
    }
}

/// The whole frame of a state at the mockup size, joined so one assertion reads any row.
fn frame(state: &State) -> String {
    draw_frame(state, 80, 24, Options::default()).join("\n")
}

/// An activity filter keeps the matching bot id drawn and leaves the other row out of the frame.
#[test]
fn io_25_filter_on_activity_draws_only_matching_bot_ids() {
    let mut state = base(80, 24, Tab::Activity);
    land(&mut state, Payload::Activity(activity_rows()));
    run_command(&mut state, "filter pb-");

    assert!(
        state.palette.is_none(),
        "the filter command left the menu open"
    );
    assert_eq!(state.filters.activity, "pb-");
    let drawn = frame(&state);
    assert!(
        drawn.contains("pb-alpha"),
        "the frame hides the row the filter keeps:\n{drawn}"
    );
    assert!(
        !drawn.contains("digest"),
        "the frame draws the row the filter hides:\n{drawn}"
    );
}

/// A bare filter carries no text, so it clears the tab and every row draws again.
#[test]
fn io_25_filter_alone_clears_it() {
    let mut state = base(80, 24, Tab::Activity);
    land(&mut state, Payload::Activity(activity_rows()));
    run_command(&mut state, "filter pb-");
    run_command(&mut state, "filter");

    assert!(
        state.palette.is_none(),
        "the filter command left the menu open"
    );
    assert_eq!(state.filters.activity, "");
    let drawn = frame(&state);
    assert!(
        drawn.contains("pb-alpha") && drawn.contains("digest"),
        "the cleared filter hides a row:\n{drawn}"
    );
}

/// A filter that keeps no row says nothing matches on the row a page's own title takes and names
/// the filter the reader typed.
#[test]
fn io_25_filter_that_matches_nothing_says_so() {
    let mut state = base(80, 24, Tab::Activity);
    land(&mut state, Payload::Activity(activity_rows()));
    run_command(&mut state, "filter zzz");

    assert_eq!(state.filters.activity, "zzz");
    let drawn = frame(&state);
    let rows: Vec<&str> = drawn.lines().collect();
    assert_eq!(
        rows[2].trim_end(),
        " Nothing matches zzz.",
        "the body's first row does not name the filter the miss came from:\n{drawn}"
    );
}

/// Moving down the routines list walks the rows the filter keeps, so the hidden routine is skipped.
#[test]
fn io_25_filter_on_routines_moves_only_over_shown_rows() {
    let mut state = base(80, 24, Tab::Routines);
    land(
        &mut state,
        Payload::Routines(vec![routine("pb-a"), routine("digest"), routine("pb-b")]),
    );
    run_command(&mut state, "filter pb-");
    assert_eq!(state.filters.routines, "pb-");
    assert_eq!(
        state.routines_view.selected,
        Some(BotId("pb-a".to_string())),
        "the landing read does not select the first shown routine"
    );

    press(&mut state, Key::Down);
    assert_eq!(
        state.routines_view.selected,
        Some(BotId("pb-b".to_string())),
        "Down lands on the routine the filter hides"
    );
}
