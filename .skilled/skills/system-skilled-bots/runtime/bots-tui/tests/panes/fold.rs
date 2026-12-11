// ───────────────────────────────────────────────────────────────────
// MODULE: Activity Fold Tests
// ───────────────────────────────────────────────────────────────────

//! The quiet Activity groups, Scheduled, Done, Stopped and Recurring, draw folded to one heading
//! line, and a folded heading opens while the selection stands on it or inside its group.

use super::support::*;
use bots_tui::ids::{ItemId, Tab};
use bots_tui::keys::Key;
use bots_tui::model::{ActivityGroup, ActivityRow, InboxItem, ItemState, RunState};
use bots_tui::state::{Msg, Payload};
use bots_tui::update::update;
use bots_tui::Options;

/// The Activity pane at 80x24 with every fixture group landed and the first row selected.
fn landed(cols: u16, rows: u16) -> bots_tui::state::State {
    let mut state = base(cols, rows, Tab::Activity);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    land(&mut state, Payload::Activity(activity_fixture()));
    state
}

/// The text of one frame row, from the pane's first text column.
fn text(row: &str) -> String {
    let inside = in_pane(row);
    inside.strip_prefix(' ').unwrap_or(&inside).to_string()
}

/// The text lines of the pane, read from its first text column.
fn lines(state: &bots_tui::state::State, cols: u16, rows: u16, opts: Options) -> Vec<String> {
    let (drawn, _) = draw_body(state, cols, rows, opts);
    drawn.iter().map(|row| text(row)).collect()
}

/// Whether some line starts with the text once its trailing blanks are dropped.
fn has(lines: &[String], text: &str) -> bool {
    lines.iter().any(|line| line.trim_end() == text)
}

/// The quiet groups draw as one heading line each, with no row of theirs, while the groups that
/// ask something of the reader keep their rows.
#[test]
fn the_quiet_groups_draw_folded() {
    let state = landed(80, 24);
    let drawn = lines(&state, 80, 24, Options::default());
    for heading in [
        "\u{25b8} Scheduled 2",
        "\u{25b8} Done 1",
        "\u{25b8} Stopped 1",
        "\u{25b8} Recurring 2",
    ] {
        assert!(has(&drawn, heading), "{heading} in {drawn:#?}");
    }
    assert!(has(&drawn, "Needs you 2"), "{drawn:#?}");
    assert!(has(&drawn, "Failed 1"), "{drawn:#?}");
    let joined = drawn.join("\n");
    assert!(joined.contains("\u{25d1} nightly-report"), "{joined}");
    assert!(joined.contains("\u{2717} nightly-report"), "{joined}");
    for hidden in [
        "\u{25cc} digest",
        "\u{2713} hello",
        "\u{2298} archive",
        "\u{21bb} digest",
    ] {
        assert!(!joined.contains(hidden), "{hidden} drew in {joined}");
    }
}

/// Failed rows with reasons count their second line when the quiet groups decide whether to fold.
#[test]
fn failed_reason_lines_fold_the_quiet_groups_before_the_tail_is_clipped() {
    let mut state = base(60, 20, Tab::Activity);
    land(
        &mut state,
        Payload::Inbox(vec![InboxItem {
            id: ItemId("ask".to_string()),
            bot_id: "alpha".to_string(),
            question: "Ship it?".to_string(),
            state: ItemState::Open,
            ..InboxItem::default()
        }]),
    );
    let row = |bot_id: &str, run_state: RunState| ActivityRow {
        identity: bot_id.to_string(),
        bot_id: bot_id.to_string(),
        state: run_state,
        ..ActivityRow::default()
    };
    let group = |id: &str, title: &str, rows: Vec<ActivityRow>| ActivityGroup {
        id: id.to_string(),
        title: title.to_string(),
        rows,
    };
    let failed = |bot_id: &str, reason: &str, detail: &str| ActivityRow {
        reason: Some(reason.to_string()),
        detail: Some(detail.to_string()),
        ..row(bot_id, RunState::Failed)
    };
    land(
        &mut state,
        Payload::Activity(vec![
            group(
                "needs-you",
                "Needs you",
                vec![row("alpha", RunState::NeedsYou)],
            ),
            group(
                "scheduled",
                "Scheduled",
                vec![row("beta", RunState::Scheduled)],
            ),
            group(
                "done",
                "Done",
                ["gamma", "delta", "epsilon", "theta"]
                    .into_iter()
                    .map(|bot_id| row(bot_id, RunState::Done))
                    .collect(),
            ),
            group(
                "failed",
                "Failed",
                vec![
                    failed("helper", "timeout", "environment"),
                    failed("zeta", "stopped", "operator"),
                ],
            ),
        ]),
    );

    let drawn = lines(&state, 60, 20, Options::default());
    let joined = drawn.join("\n");
    assert!(has(&drawn, "▸ Scheduled 1"), "{drawn:#?}");
    assert!(has(&drawn, "▸ Done 4"), "{drawn:#?}");
    assert!(joined.contains("✗ helper"), "{joined}");
    assert!(joined.contains("timeout · environment"), "{joined}");
    assert!(joined.contains("✗ zeta"), "{joined}");
    assert!(joined.contains("stopped · operator"), "{joined}");
}

/// A folded heading opens while it is selected, the walk goes on into its rows, and the group
/// folds again once the selection leaves it.
#[test]
fn a_selected_heading_opens_its_group() {
    let mut state = landed(80, 24);
    // The first row is selected; three steps pass the second ask and the working row.
    for _ in 0..3 {
        press(&mut state, Key::Down);
    }
    let drawn = lines(&state, 80, 24, Options::default());
    assert!(has(&drawn, "\u{276f} Scheduled 2"), "{drawn:#?}");
    let joined = drawn.join("\n");
    assert!(joined.contains("\u{25cc} digest"), "{joined}");
    assert!(joined.contains("\u{25cc} nightly-report"), "{joined}");

    press(&mut state, Key::Down);
    let drawn = lines(&state, 80, 24, Options::default());
    assert!(has(&drawn, "\u{25be} Scheduled 2"), "{drawn:#?}");
    assert!(
        drawn
            .iter()
            .any(|line| line.starts_with("\u{276f} \u{25cc} digest")),
        "{drawn:#?}"
    );

    // Two more steps leave the group for the Done heading, which opens while Scheduled folds.
    press(&mut state, Key::Down);
    press(&mut state, Key::Down);
    let drawn = lines(&state, 80, 24, Options::default());
    assert!(has(&drawn, "\u{25b8} Scheduled 2"), "{drawn:#?}");
    assert!(has(&drawn, "\u{276f} Done 1"), "{drawn:#?}");
    assert!(drawn.join("\n").contains("\u{2713} hello"), "{drawn:#?}");
}

/// A click on a folded heading selects it and opens its group.
#[test]
fn a_click_on_a_folded_heading_opens_it() {
    let mut state = landed(80, 24);
    state.mouse = true;
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let row = drawn
        .iter()
        .position(|line| text(line).trim_end() == "\u{25b8} Done 1")
        .expect("the Done heading draws");
    update(
        &mut state,
        Msg::Click {
            column: 6,
            row: u16::try_from(row).expect("the row fits"),
        },
    );
    let drawn = lines(&state, 80, 24, Options::default());
    assert!(has(&drawn, "\u{276f} Done 1"), "{drawn:#?}");
    assert!(drawn.join("\n").contains("\u{2713} hello"), "{drawn:#?}");
}

/// Under --ascii a folded heading draws `+` and an open one `-`.
#[test]
fn ascii_folds_draw_plus_and_minus() {
    let mut state = landed(80, 24);
    let ascii = Options {
        ascii: true,
        ..Options::default()
    };
    let drawn = lines(&state, 80, 24, ascii);
    assert!(has(&drawn, "+ Scheduled 2"), "{drawn:#?}");
    for _ in 0..4 {
        press(&mut state, Key::Down);
    }
    let drawn = lines(&state, 80, 24, ascii);
    assert!(has(&drawn, "- Scheduled 2"), "{drawn:#?}");
}

/// A list the pane holds whole draws every group open, because folding is for a list taller than
/// its pane.
#[test]
fn a_list_that_fits_draws_every_group_open() {
    let state = landed(120, 40);
    let drawn = lines(&state, 120, 40, Options::default());
    let joined = drawn.join("\n");
    assert!(!joined.contains('\u{25b8}'), "{joined}");
    assert!(joined.contains("Scheduled 2"), "{joined}");
    assert!(joined.contains("\u{25cc} digest"), "{joined}");
}
