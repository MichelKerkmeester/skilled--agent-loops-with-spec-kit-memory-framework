// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Tests
// ───────────────────────────────────────────────────────────────────

//! The pane bodies, their states and the frames they must match.
//! An integration test file is a crate root, so each group names its file under `tests/panes/`.

#[path = "panes/activity.rs"]
mod activity;
#[path = "panes/budget.rs"]
mod budget;
#[path = "panes/chat.rs"]
mod chat;
#[path = "panes/clip.rs"]
mod clip;
mod common;
#[path = "panes/filter.rs"]
mod filter;
#[path = "panes/first_run.rs"]
mod first_run;
#[path = "panes/inbox.rs"]
mod inbox;
#[path = "panes/markers.rs"]
mod markers;
#[path = "panes/reorder.rs"]
mod reorder;
#[path = "panes/routines.rs"]
mod routines;
#[path = "panes/sanitize.rs"]
mod sanitize;
#[path = "panes/snapshot.rs"]
mod snapshot;
#[path = "panes/states.rs"]
mod states;
#[path = "panes/support.rs"]
mod support;
#[path = "panes/wide.rs"]
mod wide;

// ───────────────────────────────────────────────────────────────────
// MODULE: ASCII Frame Sweep
// ───────────────────────────────────────────────────────────────────

// The whole frame under `--ascii`, swept for a byte at or above 0x80.

use bots_tui::components::header;
use bots_tui::model::{LastRun, Routine, Start};
use bots_tui::state::{
    BotId, ChatMode, Overlay, Palette, Payload, Phase, Size, State, Surface, Tab,
};
use bots_tui::Options;
use unicode_width::UnicodeWidthStr;

use support::*;

/// The states the sweep draws, each named so a failure says which one broke.
fn ascii_cases() -> Vec<(&'static str, State)> {
    let mut cases: Vec<(&'static str, State)> = Vec::new();

    let mut activity = base(80, 24, Tab::Activity);
    land(&mut activity, Payload::Inbox(inbox_fixture()));
    land(&mut activity, Payload::Activity(activity_fixture()));
    cases.push(("activity", activity));

    let mut inbox = base(80, 24, Tab::Inbox);
    land(&mut inbox, Payload::Inbox(inbox_fixture()));
    cases.push(("inbox", inbox));

    let mut routines = base(80, 24, Tab::Routines);
    land(&mut routines, Payload::Inbox(inbox_fixture()));
    land(&mut routines, Payload::Routines(routines_fixture()));
    cases.push(("routines", routines));

    let mut chat = base(80, 24, Tab::Chat);
    land(&mut chat, Payload::Inbox(inbox_fixture()));
    chat.chat_view.bot = Some(BotId("hello".to_string()));
    land(&mut chat, Payload::Chat(chat_fixture()));
    // A payload carries whatever the bot wrote, so the sweep needs one that is not ASCII.
    chat.chat.rows.messages[0].text = "caf\u{e9} \u{1f680}".to_string();
    cases.push(("chat", chat.clone()));

    let mut typing = chat;
    typing.chat_view.mode = ChatMode::Typing;
    typing.chat_view.draft = "caf\u{e9} \u{1f680}".to_string();
    cases.push(("chat typing", typing));

    let mut palette = base(80, 24, Tab::Activity);
    land(&mut palette, Payload::Inbox(inbox_fixture()));
    land(&mut palette, Payload::Activity(activity_fixture()));
    palette.palette = Some(Palette::default());
    cases.push(("palette", palette));

    let mut prompt = base(80, 24, Tab::Inbox);
    land(&mut prompt, Payload::Inbox(inbox_fixture()));
    let item = inbox_fixture()
        .into_iter()
        .next()
        .expect("the inbox fixture holds an item");
    prompt.overlay = Some(Overlay {
        item_id: item.id.clone(),
        options: item.options.clone(),
        item,
        phase: Phase::Idle,
        buffer: String::new(),
        caret: 0,
        rerun: None,
    });
    cases.push(("approval prompt", prompt));

    cases
}

/// Asserts every byte of every drawn row is below 0x80, naming the case and the row.
fn assert_ascii(name: &str, cols: u16, rows: u16, drawn: &[String]) {
    for (y, row) in drawn.iter().enumerate() {
        if let Some(bad) = row.chars().find(|c| !c.is_ascii()) {
            panic!("{name} at {cols}x{rows} row {y} draws {bad:?} in {row:?}");
        }
    }
}

/// Every drawn cell of an ASCII frame is a byte below 0x80, on every tab and every panel.
#[test]
fn io_32_f114_every_byte_under_ascii_is_below_0x80() {
    let ascii = Options {
        ascii: true,
        ..Options::default()
    };
    for (name, mut state) in ascii_cases() {
        for (cols, rows) in [(80u16, 24u16), (24u16, 8u16)] {
            state.size = Size { cols, rows };
            let drawn = draw_frame(&state, cols, rows, ascii);
            assert_ascii(name, cols, rows, &drawn);
        }
    }
    // The too-small line holds a separator, so the sweep covers that path too.
    let mut small = base(23, 8, Tab::Activity);
    small.size = Size { cols: 23, rows: 8 };
    let drawn = draw_frame(&small, 23, 8, ascii);
    assert_ascii("too small", 23, 8, &drawn);
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Small Frame Sweep
// ───────────────────────────────────────────────────────────────────

// Between the size floor and the mockup size no frame part hides.

/// The five sizes between the size floor and the mockup size.
const SIZES: [(u16, u16); 5] = [(24, 8), (30, 10), (40, 12), (60, 16), (80, 24)];

/// The four tabs and the bracketed label the tab row must hold for each.
const TAB_LABELS: [(Tab, &str); 4] = [
    (Tab::Activity, "[1 Activity]"),
    (Tab::Inbox, "[2 Inbox]"),
    (Tab::Routines, "[3 Routines]"),
    (Tab::Chat, "[4 Chat]"),
];

/// The frame row the banner draws on, four rows above the last one.
fn banner_row(rows: u16) -> usize {
    usize::from(rows).saturating_sub(4)
}

/// The tab row, the header flag and the chat composer all stay drawn at every size.
#[test]
fn io_32_f113_no_frame_part_hides_between_24_by_8_and_80_by_24() {
    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");
        for (tab, label) in TAB_LABELS {
            let state = base(cols, rows, tab);
            let drawn = draw_frame(&state, cols, rows, Options::default());
            assert!(
                drawn[1].contains(label),
                "the tab row hides {label} at {size} on the {tab:?} tab: {:?}",
                drawn[1]
            );
        }
    }

    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");
        let mut state = base(cols, rows, Tab::Activity);
        fail(&mut state, Surface::Status);
        let drawn = draw_frame(&state, cols, rows, Options::default());
        let header = drawn[0].trim_end();
        assert!(
            header.ends_with("status failed"),
            "the header row does not end with the flag at {size}: {header:?}"
        );
        let title = header::title(&state);
        let flag = header::flag(&state).expect("a failed status read draws a flag");
        let both =
            UnicodeWidthStr::width(title.as_str()) + 1 + UnicodeWidthStr::width(flag.as_str());
        if both > usize::from(cols) {
            assert_eq!(
                header.trim(),
                "status failed",
                "the header row keeps part of the title beside the flag at {size}: {header:?}"
            );
        }
    }

    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");
        let mut state = base(cols, rows, Tab::Chat);
        land(&mut state, Payload::Inbox(inbox_fixture()));
        state.chat_view.bot = Some(BotId("hello".to_string()));
        land(&mut state, Payload::Chat(chat_fixture()));
        state.chat_view.mode = ChatMode::Typing;
        state.chat_view.draft = "zq7".to_string();
        let drawn = draw_frame(&state, cols, rows, Options::default());
        let banner = banner_row(rows);
        assert!(
            (3..banner).any(|y| drawn[y].contains("zq7")),
            "the composer row hides the draft at {size}: {:?}",
            &drawn[3..banner]
        );
    }
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Composer Rules
// ───────────────────────────────────────────────────────────────────

// A tall body frames the composer with two rules, and a short one keeps the bare row.

/// The chat state the composer rule test draws: a chosen bot with its transcript landed.
fn composer_state(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Chat);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    land(&mut state, Payload::Chat(chat_fixture()));
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "zq7".to_string();
    state
}

/// The row holding the draft, so the rows around it can be read.
fn draft_row(drawn: &[String]) -> usize {
    drawn
        .iter()
        .position(|row| row.contains("zq7"))
        .expect("the composer draws the draft")
}

/// In a body of six rows or more the composer sits between two rules, the top one titled with the bot.
#[test]
fn ui_25_the_composer_sits_between_two_rules_titled_with_the_bot() {
    let state = composer_state(80, 24);
    let drawn = draw_frame(&state, 80, 24, Options::default());
    let row = draft_row(&drawn);
    assert!(
        drawn[row].starts_with("\u{276f} zq7"),
        "the composer row does not start with the prompt: {:?}",
        drawn[row]
    );
    let top = format!("\u{2500}\u{2500} hello {}", "\u{2500}".repeat(71));
    assert_eq!(drawn[row - 1], top, "the top rule");
    assert_eq!(drawn[row + 1], "\u{2500}".repeat(80), "the bottom rule");

    // Under --ascii the same three rows draw with the fallback glyph and no byte at or above 0x80.
    let ascii = Options {
        ascii: true,
        ..Options::default()
    };
    let drawn = draw_frame(&state, 80, 24, ascii);
    let row = draft_row(&drawn);
    assert!(
        drawn[row - 1].starts_with("-- hello -"),
        "the ascii top rule: {:?}",
        drawn[row - 1]
    );
    for line in &drawn[row - 1..=row + 1] {
        assert!(
            line.is_ascii(),
            "an ascii composer row draws a byte at or above 0x80: {line:?}"
        );
    }

    // A body of one row keeps today's bare row and draws no rule.
    let state = composer_state(24, 8);
    let drawn = draw_frame(&state, 24, 8, Options::default());
    let row = draft_row(&drawn);
    assert!(
        drawn[row].starts_with("[hello] \u{276f} "),
        "the short body does not keep the bare composer row: {:?}",
        drawn[row]
    );
}

/// The composer's rules start at a body of six rows, so a body of five keeps the bare row.
#[test]
fn ui_25_the_rules_start_at_a_body_of_six_rows() {
    // The body is the terminal's rows less the seven the bands take.
    let state = composer_state(80, 12);
    assert_eq!(state.body_rows(), 5, "80x12 leaves a body of five rows");
    let drawn = draw_frame(&state, 80, 12, Options::default());
    let row = draft_row(&drawn);
    assert!(
        drawn[row].starts_with("[hello] \u{276f} "),
        "a body of five rows does not keep the bare composer row: {:?}",
        drawn[row]
    );

    let state = composer_state(80, 13);
    assert_eq!(state.body_rows(), 6, "80x13 leaves a body of six rows");
    let drawn = draw_frame(&state, 80, 13, Options::default());
    let row = draft_row(&drawn);
    assert!(
        drawn[row].starts_with("\u{276f} zq7"),
        "a body of six rows does not frame the composer: {:?}",
        drawn[row]
    );
    assert!(
        drawn[row - 1].starts_with("\u{2500}\u{2500} hello "),
        "the row above the composer is not the titled top rule: {:?}",
        drawn[row - 1]
    );
}

/// A body of one row holds the composer alone, so the pane title gives way to it.
#[test]
fn io_32_f113_a_one_row_body_draws_no_pane_title() {
    let mut state = base(24, 8, Tab::Chat);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    land(&mut state, Payload::Chat(chat_fixture()));
    assert_eq!(state.body_rows(), 1, "24x8 leaves a body of one row");
    assert_eq!(
        state.chat_view.mode,
        ChatMode::Main,
        "the pane draws its transcript, not the composer's typing state"
    );

    let drawn = draw_frame(&state, 24, 8, Options::default());
    let body = &drawn[3];
    assert!(
        !body.contains("Chat"),
        "a body of one row draws the pane title: {body:?}"
    );
    assert!(
        body.contains("[hello] \u{276f}"),
        "a body of one row does not draw the composer: {body:?}"
    );

    // A 24-wide composer row fills its row, so the title's tail is read where the title is longer
    // than the composer row: a stale pane names its age, and no cell of that name may show.
    land_stale(&mut state, Payload::Chat(chat_fixture()));
    state.size = Size { cols: 80, rows: 8 };
    let drawn = draw_frame(&state, 80, 8, Options::default());
    assert_eq!(
        drawn[3].trim_end(),
        "[hello] \u{276f} (Enter to type)",
        "a body of one row keeps a cell of the pane title beside the composer"
    );
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Routines Tab
// ───────────────────────────────────────────────────────────────────

// The Routines tab draws each routine's next fire and its last run.

/// The state line names the next fire and the last run, and the detail column repeats both.
#[test]
fn io_11_routines_tab_draws_next_fire_and_last_run() {
    let mut state = base(120, 40, Tab::Routines);
    land(&mut state, Payload::Routines(routines_fixture()));

    // The wide body cuts the first routine's state line at the detail rule, so its tail is read
    // from the narrow body, which draws the same line whole.
    let (narrow, _) = draw_body(&state, 80, 24, Options::default());
    let narrow = narrow.join("\n");
    assert!(narrow.contains("next 2026-12-01T00:15:00Z"), "{narrow}");
    assert!(narrow.contains("last completed"), "{narrow}");
    assert!(narrow.contains("last failed"), "{narrow}");

    let (drawn, _) = draw_body(&state, 120, 40, Options::default());
    let wide = drawn.join("\n");
    assert!(wide.contains("next 2026-12-01T00:15:00Z"), "{wide}");
    assert!(wide.contains("nextFire  2026-12-01T00:15:00Z"), "{wide}");
    assert!(
        wide.contains("lastRun   20261130T181500Z-digest completed"),
        "{wide}"
    );
}

/// A routine whose only start is an event has no next fire, so the state line and the detail both draw a dash.
#[test]
fn io_11_event_start_draws_no_next_fire() {
    let routine = Routine {
        bot_id: BotId("ticket-triage".to_string()),
        what: "the ticket triage".to_string(),
        starts: vec![Start {
            kind: "event".to_string(),
            summary: Some("on clickup taskCreated".to_string()),
            ..Start::default()
        }],
        does: "tell".to_string(),
        switch: "enabled".to_string(),
        next_fire_at: None,
        last_run: Some(LastRun {
            run_id: "20261130T120000Z-triage".into(),
            at: "2026-11-30T12:00:00.000Z".into(),
            outcome: "completed".into(),
        }),
        ..Routine::default()
    };

    let mut state = base(80, 24, Tab::Routines);
    land(&mut state, Payload::Routines(vec![routine.clone()]));
    let (drawn, _) = draw_body(&state, 80, 24, Options::default());
    let narrow = drawn.join("\n");
    assert!(narrow.contains("next - \u{b7} last completed"), "{narrow}");

    let mut state = base(120, 40, Tab::Routines);
    land(&mut state, Payload::Routines(vec![routine]));
    let (drawn, _) = draw_body(&state, 120, 40, Options::default());
    let wide = drawn.join("\n");
    assert!(wide.contains("nextFire  -"), "{wide}");
}
