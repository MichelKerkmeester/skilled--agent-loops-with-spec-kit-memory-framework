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
#[path = "panes/column.rs"]
mod column;
mod common;
#[path = "panes/dl_04.rs"]
mod dl_04;
#[path = "panes/dl_05.rs"]
mod dl_05;
#[path = "panes/dl_06.rs"]
mod dl_06;
#[path = "panes/dl_07.rs"]
mod dl_07;
#[path = "panes/dl_08.rs"]
mod dl_08;
#[path = "panes/dl_09.rs"]
mod dl_09;
#[path = "panes/dl_10.rs"]
mod dl_10;
#[path = "panes/dl_11.rs"]
mod dl_11;
#[path = "panes/dl_12.rs"]
mod dl_12;
#[path = "panes/dl_15.rs"]
mod dl_15;
#[path = "panes/dl_16.rs"]
mod dl_16;
#[path = "panes/dl_17.rs"]
mod dl_17;
#[path = "panes/filter.rs"]
mod filter;
#[path = "panes/first_run.rs"]
mod first_run;
#[path = "panes/fold.rs"]
mod fold;
#[path = "panes/ground.rs"]
mod ground;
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
use bots_tui::event::tick_interval;
use bots_tui::ids::{BotId, ItemId, Surface, Tab};
use bots_tui::model::{
    ActivityGroup, ActivityRow, Grant, InboxItem, ItemState, LastRun, Message, Role, Routine,
    RunState, Start, Transcript,
};
use bots_tui::state::{
    spinner_moving, ChatMode, ChatSending, Msg, Overlay, Palette, Payload, Phase, Size, Source,
    State, StatusLine,
};
use bots_tui::Options;

use std::time::Duration;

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

/// The labels the top bar draws for the four tabs, each marked by the rule drawn under it.
const TAB_LABELS: [(Tab, &str); 4] = [
    (Tab::Activity, "1 Activity"),
    (Tab::Inbox, "2 Inbox"),
    (Tab::Routines, "3 Routines"),
    (Tab::Chat, "4 Chat"),
];

/// The frame row the status bar draws on, the last one.
fn status_row_at(rows: u16) -> usize {
    usize::from(rows).saturating_sub(1)
}

/// The top bar, the header flag and the chat composer all stay drawn at every size.
#[test]
fn io_32_f113_no_frame_part_hides_between_24_by_8_and_80_by_24() {
    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");
        for (tab, label) in TAB_LABELS {
            let state = base(cols, rows, tab);
            let drawn = draw_frame(&state, cols, rows, Options::default());
            assert!(
                drawn[0].contains(label),
                "the top bar hides {label} at {size} on the {tab:?} tab: {:?}",
                drawn[0]
            );
        }
    }

    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");
        let mut state = base(cols, rows, Tab::Activity);
        fail(&mut state, Surface::Status);
        // The bar's flag is read on its own, with no failure line in the row it can be handed to.
        state.last_error = None;
        let drawn = draw_frame(&state, cols, rows, Options::default());
        let bar = drawn[0].trim_end();
        let status = drawn[status_row_at(rows)].trim_end();
        assert_eq!(
            header::flag(&state).as_deref(),
            Some("status failed"),
            "a failed status read draws no flag at {size}"
        );
        // A bar too narrow to hold the flag hands it to the status row, so it is named either way.
        assert!(
            bar.ends_with("status failed") || status.ends_with("status failed"),
            "no row names the flag at {size}: {bar:?} / {status:?}"
        );
        if bar.ends_with("status failed") {
            assert!(
                bar.contains("Activity"),
                "the bar drops the tabs beside the flag at {size}: {bar:?}"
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
        let status = status_row_at(rows);
        assert!(
            (2..status).any(|y| drawn[y].contains("zq7")),
            "the composer row hides the draft at {size}: {:?}",
            &drawn[2..status]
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

/// In a body of nine rows or more the composer sits in a rounded frame whose top edge names the
/// bot after its corner. The frame stands in the pane's text columns, so the draft's prompt stands
/// two cells in from the frame's side.
#[test]
fn ui_25_the_composer_sits_in_a_rounded_frame_titled_with_the_bot() {
    let state = composer_state(80, 24);
    let drawn = draw_frame(&state, 80, 24, Options::default());
    let row = draft_row(&drawn);
    assert!(
        drawn[row].starts_with("   \u{2502} \u{276f} zq7"),
        "the composer row does not start with the frame's side and the prompt: {:?}",
        drawn[row]
    );
    let top = format!(
        "   \u{256d}\u{2500} hello {}\u{256e}",
        "\u{2500}".repeat(64)
    );
    assert_eq!(drawn[row - 1].trim_end(), top, "the top edge");
    let bottom = format!("   \u{2570}{}\u{256f}", "\u{2500}".repeat(72));
    assert_eq!(drawn[row + 1].trim_end(), bottom, "the bottom edge");

    // Under --ascii the same three rows draw with the fallback glyph and no byte at or above 0x80.
    let ascii = Options {
        ascii: true,
        ..Options::default()
    };
    let drawn = draw_frame(&state, 80, 24, ascii);
    let row = draft_row(&drawn);
    assert!(
        drawn[row - 1].trim().starts_with("+- hello -") && drawn[row - 1].trim().ends_with('+'),
        "the ascii top edge: {:?}",
        drawn[row - 1]
    );
    for line in &drawn[row - 1..=row + 1] {
        assert!(
            line.is_ascii(),
            "an ascii composer row draws a byte at or above 0x80: {line:?}"
        );
    }

    // A body of four rows keeps the bare row and draws no frame.
    let state = composer_state(24, 8);
    let drawn = draw_frame(&state, 24, 8, Options::default());
    let row = draft_row(&drawn);
    assert!(
        drawn[row].starts_with("   \u{276f} zq7"),
        "the short body does not keep the bare composer row: {:?}",
        drawn[row]
    );
}

/// The composer's frame starts at a body of nine rows, so a body of eight keeps the bare row.
#[test]
fn ui_25_the_frame_starts_at_a_body_of_nine_rows() {
    // The body is the terminal's rows less the two strips and the pane's top and bottom rows.
    let state = composer_state(80, 12);
    assert_eq!(state.body_rows(), 8, "80x12 leaves a body of eight rows");
    let drawn = draw_frame(&state, 80, 12, Options::default());
    let row = draft_row(&drawn);
    assert!(
        drawn[row].starts_with("   \u{276f} zq7"),
        "a body of eight rows does not keep the bare composer row: {:?}",
        drawn[row]
    );

    let state = composer_state(80, 13);
    assert_eq!(state.body_rows(), 9, "80x13 leaves a body of nine rows");
    let drawn = draw_frame(&state, 80, 13, Options::default());
    let row = draft_row(&drawn);
    assert!(
        drawn[row].starts_with("   \u{2502} \u{276f} zq7"),
        "a body of nine rows does not frame the composer: {:?}",
        drawn[row]
    );
    assert!(
        drawn[row - 1].trim().starts_with("\u{256d}\u{2500} hello "),
        "the row above the composer is not the titled top edge: {:?}",
        drawn[row - 1]
    );
}

/// The composer keeps the body's last row at the shortest frame, and no cell of the pane title
/// reaches it.
#[test]
fn io_32_f113_a_one_row_body_draws_no_pane_title() {
    let mut state = base(24, 8, Tab::Chat);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    land(&mut state, Payload::Chat(chat_fixture()));
    assert_eq!(state.body_rows(), 4, "24x8 leaves a body of four rows");
    assert_eq!(
        state.chat_view.mode,
        ChatMode::Main,
        "the pane draws its transcript, not the composer's typing state"
    );

    // The composer stands on the last text row of the pane.
    let drawn = draw_frame(&state, 24, 8, Options::default());
    let body = &drawn[5];
    assert!(
        !body.contains("Chat \u{b7}"),
        "the composer's row keeps a cell of the pane title: {body:?}"
    );
    assert!(
        body.contains("\u{276f} Enter to type"),
        "the shortest body does not draw the composer: {body:?}"
    );

    // A 24-wide composer row fills its row, so the title's tail is read where the title is longer
    // than the composer row: a stale pane names its age, and no cell of that name may show.
    land_stale(&mut state, Payload::Chat(chat_fixture()));
    state.size = Size { cols: 80, rows: 8 };
    let drawn = draw_frame(&state, 80, 8, Options::default());
    assert_eq!(
        drawn[5].trim_end(),
        "   \u{276f} Enter to type",
        "the composer's row keeps a cell of the pane title beside it"
    );
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Routines Tab
// ───────────────────────────────────────────────────────────────────

// The Routines tab draws each routine's next fire and its last run.

/// A routine draws its next fire and its last run, and the page beside it names what the row
/// cannot: the last run with its age and time, and the last fire with its lateness word.
#[test]
fn io_11_routines_tab_draws_next_fire_and_last_run() {
    let mut state = base(120, 40, Tab::Routines);
    land(&mut state, Payload::Routines(routines_fixture()));

    // The wide body cuts the routine's lines at the detail text, so their tails are read from the
    // narrow body, which draws the same lines whole.
    let (narrow, _) = draw_body(&state, 80, 24, Options::default());
    let narrow = narrow.join("\n");
    assert!(narrow.contains("next in 5d"), "{narrow}");
    assert!(narrow.contains("last run completed"), "{narrow}");
    assert!(narrow.contains("last run failed"), "{narrow}");

    let (drawn, _) = draw_body(&state, 120, 40, Options::default());
    let wide = drawn.join("\n");
    assert!(wide.contains("next in 5d"), "{wide}");
    assert!(
        wide.contains("last run completed in 4d \u{b7} 30 Nov 18:15"),
        "{wide}"
    );
    assert!(
        wide.contains("last fire 30 Nov 18:15 \u{b7} on time"),
        "{wide}"
    );
}

/// A routine whose only start is an event has no next fire, so its block draws no next line and
/// its page names what happened rather than naming the dash a missing field used to draw.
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
            reason: None,
        }),
        ..Routine::default()
    };

    let mut state = base(80, 24, Tab::Routines);
    land(&mut state, Payload::Routines(vec![routine.clone()]));
    let (drawn, count) = draw_body(&state, 80, 24, Options::default());
    let narrow = drawn.join("\n");
    assert!(!narrow.contains("next"), "{narrow}");
    assert!(
        narrow.contains("enabled \u{b7} last run completed"),
        "{narrow}"
    );
    // The counts stand on the pane's rule, so the list holds the routine's three lines alone.
    assert_eq!(count, 3, "the routine's three lines");

    let mut state = base(120, 40, Tab::Routines);
    land(&mut state, Payload::Routines(vec![routine]));
    let (drawn, _) = draw_body(&state, 120, 40, Options::default());
    let wide = drawn.join("\n");
    // The page beside the list names the bot and its start on its own rule.
    assert!(
        wide.contains(" ticket-triage \u{b7} on clickup taskCreated "),
        "{wide}"
    );
    assert!(wide.contains("last run completed"), "{wide}");
    assert!(!wide.contains("next"), "{wide}");
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Frame Bands
// ───────────────────────────────────────────────────────────────────

// The five bands a frame splits into, the top bar over them and the status row under them.

use bots_tui::layout::frame::bands;
use bots_tui::screens;
use bots_tui::style::look::{Look, Tier};
use bots_tui::style::sheet::SHEET;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::Terminal;

/// The label the top bar gives the tab a frame shows, which the rule is drawn under.
const ACTIVE_LABEL: &str = "1 Activity";

/// Draws one whole frame and returns its cells, so a case reads their glyphs and their styles.
fn drawn_cells(state: &State, cols: u16, rows: u16, opts: &Options) -> Buffer {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, opts))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// One row of a drawn frame as its cells read.
fn row_at(cells: &Buffer, y: u16, width: u16) -> String {
    (0..width).map(|x| cells[(x, y)].symbol()).collect()
}

/// The column a text starts at in a drawn row.
fn column_of(row: &str, text: &str) -> u16 {
    let at = row
        .find(text)
        .unwrap_or_else(|| panic!("{text:?} is not drawn in {row:?}"));
    u16::try_from(row[..at].chars().count()).expect("a frame row holds fewer than 65536 columns")
}

/// The status row of a frame at one size, which is the third row up from the floor.
fn status_row(state: &State, cols: u16, rows: u16) -> String {
    let cells = drawn_cells(state, cols, rows, &Options::default());
    row_at(&cells, rows.saturating_sub(1), cols)
}

/// The tab strip, whose right end names how old the screen's read is.
fn strip_row(state: &State, cols: u16, rows: u16) -> String {
    let cells = drawn_cells(state, cols, rows, &Options::default());
    row_at(&cells, 0, cols)
}

/// A state on one tab with the status, inbox and activity reads all landed.
fn landed_state(cols: u16, rows: u16, tab: Tab) -> State {
    let mut state = base(cols, rows, tab);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    land(&mut state, Payload::Activity(activity_fixture()));
    state
}

/// The body takes every row the chrome leaves, so no pane draws over the status row or the keys.
#[test]
fn vr_02_bands_give_the_body_every_row_the_chrome_leaves() {
    // The tab strip and the status bar take a row each, and the pane's own rules take a row
    // above and below the text the state counts.
    let cases = [
        (80u16, 24u16, 22u16),
        (140, 40, 38),
        (46, 36, 34),
        (24, 8, 6),
    ];
    for (cols, rows, height) in cases {
        let b = bands(Rect::new(0, 0, cols, rows));
        assert_eq!(
            b.body,
            Rect::new(0, 1, cols, height),
            "the body at {cols}x{rows}"
        );
        let state = base(cols, rows, Tab::Activity);
        assert_eq!(
            state.body_rows(),
            usize::from(height - 2),
            "the state's body rows at {cols}x{rows}"
        );
    }
}

/// The tab a frame shows stands on a solid chip, and a screen with no colour still names it by
/// the weight of its label alone.
#[test]
fn vr_03_top_bar_marks_the_active_tab_with_glyphs_alone() {
    for (cols, rows) in [(140u16, 40u16), (100, 30), (46, 36), (24, 8)] {
        let state = frame_state("Shell, Activity tab, rows", cols, rows);
        let cells = drawn_cells(&state, cols, rows, &Options::default());
        let top = row_at(&cells, 0, cols);
        // The active tab stands on its chip, which the label's run fills from the blank before
        // the digit to the blank after the word, and no other run of the strip carries that fill.
        let start = column_of(&top, ACTIVE_LABEL);
        let label = u16::try_from(ACTIVE_LABEL.chars().count()).expect("the label fits a column");
        let colour = Options {
            tier: Tier::Rgb,
            ..Options::default()
        };
        let cells = drawn_cells(&state, cols, rows, &colour);
        let chip = cells[(start, 0)].bg;
        assert_ne!(
            chip,
            Color::Reset,
            "the active tab draws no chip at {cols}x{rows}"
        );
        for x in start.saturating_sub(1)..start + label + 1 {
            assert_eq!(
                cells[(x, 0)].bg,
                chip,
                "the chip at {cols}x{rows} column {x}"
            );
        }
        for x in (0..cols).filter(|x| *x + 1 < start || *x > start + label) {
            assert_ne!(
                cells[(x, 0)].bg,
                chip,
                "the chip's fill at {cols}x{rows} column {x}"
            );
        }

        // Mono drops every colour, so the label's weight and the rule's glyph are all that is left.
        // The richer tier is drawn too, because the 16-colour inks are the terminal's own colours
        // and would hide a colour a mono frame let through.
        for tier in [Tier::C16, Tier::Rgb] {
            let mono = Options {
                mono: true,
                tier,
                ..Options::default()
            };
            let cells = drawn_cells(&state, cols, rows, &mono);
            let top = row_at(&cells, 0, cols);
            for y in 0..=0u16 {
                for x in 0..cols {
                    assert_eq!(
                        cells[(x, y)].fg,
                        Color::Reset,
                        "a foreground survives mono at {cols}x{rows} ({x},{y})"
                    );
                    assert_eq!(
                        cells[(x, y)].bg,
                        Color::Reset,
                        "a background survives mono at {cols}x{rows} ({x},{y})"
                    );
                }
            }
            let word = column_of(&top, "Activity");
            for x in word..word + 8 {
                assert!(
                    cells[(x, 0)].modifier.contains(Modifier::BOLD),
                    "the active label loses its weight at {cols}x{rows} column {x}"
                );
            }
        }
    }
}

/// The Activity pane's title carries the counts of what runs and what waits on an answer, so the
/// status bar under it holds keys alone and repeats neither count on any tab.
#[test]
fn vr_04_the_activity_title_holds_the_counts_the_bar_drops() {
    let state = landed_state(100, 30, Tab::Activity);
    let cells = drawn_cells(&state, 100, 30, &Options::default());
    let title = row_at(&cells, 1, 100);
    assert!(
        title.contains(" Activity \u{b7} 2 need you \u{b7} 1 working "),
        "{title:?}"
    );
    let row = status_row(&state, 100, 30);
    assert!(!row.contains("need you"), "{row:?}");
    assert!(!row.contains("working"), "{row:?}");

    let row = status_row(&landed_state(100, 30, Tab::Inbox), 100, 30);
    assert!(!row.contains("need you"), "{row:?}");
    assert!(!row.contains("working"), "{row:?}");
}

/// The tab strip names the age of the screen's read at its right end, so a read past the
/// freshness window says how old it is rather than leaving the counts to stand for now.
#[test]
fn vr_04_the_strip_gives_the_age_of_an_old_activity_read() {
    let mut state = landed_state(100, 30, Tab::Activity);
    let at = state.activity.last_ok_at.expect("the activity read landed");

    state.now = at + 31_000;
    let row = strip_row(&state, 100, 30);
    assert!(row.trim_end().ends_with("read 31s ago"), "{row:?}");

    state.now = at + 29_000;
    let row = strip_row(&state, 100, 30);
    assert!(row.trim_end().ends_with("read 29s ago"), "{row:?}");

    // The status bar names no read age, so the age is said once, on the strip.
    let row = status_row(&state, 100, 30);
    assert!(!row.contains("read"), "{row:?}");
}

/// One cell draws in the style a role resolves to, so a case names a role and never a value.
fn assert_role(buffer: &Buffer, (x, y): (u16, u16), style: Style) {
    assert_eq!(
        buffer[(x, y)].fg,
        style.fg.unwrap_or_default(),
        "the ink at ({x},{y})"
    );
    assert_eq!(
        buffer[(x, y)].modifier,
        style.add_modifier,
        "the weights at ({x},{y})"
    );
}

/// The selected row is named by its focus mark and by the weight of its name alone, so a reader
/// finds the cursor with no colour and no reverse video, while the heading over the rows stays
/// muted and every age ends on the list's last column.
#[test]
fn vr_06_selected_row_reads_by_its_mark_not_reverse_video() {
    let (cols, rows) = (80u16, 24u16);
    let state = frame_state("Shell, Activity tab, rows", cols, rows);
    let cells = drawn_cells(&state, cols, rows, &Options::default());
    let body = bands(Rect::new(0, 0, cols, rows)).body;
    let look = Look::new(&SHEET, Tier::C16, false, false);
    let meta = look.role(|roles| roles.row_meta);

    // No cell of the body spends a background on the cursor, so the row reads on a terminal that
    // draws reverse video as nothing at all.
    for y in body.top()..body.bottom() {
        for x in 0..cols {
            assert!(
                !cells[(x, y)].modifier.contains(Modifier::REVERSED),
                "the body keeps reverse video at ({x},{y}): {:?}",
                row_at(&cells, y, cols)
            );
        }
    }

    let marked: Vec<u16> = (body.top()..body.bottom())
        .filter(|y| row_at(&cells, *y, cols).contains('\u{276f}'))
        .collect();
    assert_eq!(
        marked.len(),
        1,
        "one body row carries the focus mark: {marked:?}"
    );
    let selected = marked[0];
    let row = row_at(&cells, selected, cols);
    assert!(
        in_pane(&row).trim_start().starts_with('\u{276f}'),
        "the selected row starts with its mark: {row:?}"
    );
    let focus = column_of(&row, "\u{276f}");
    assert!(
        cells[(focus, selected)].modifier.contains(Modifier::BOLD),
        "the focus mark draws in no weight at column {focus}: {row:?}"
    );

    // The weight names the selected row alone, so every cell of a bot's name is bold on the
    // cursor's row and none of them is on any other one.
    let mut names: Vec<String> = activity_fixture()
        .into_iter()
        .flat_map(|group| group.rows.into_iter().map(|row| row.bot_id))
        .collect();
    names.sort();
    names.dedup();
    let mut named = 0usize;
    for y in body.top()..body.bottom() {
        let drawn = row_at(&cells, y, cols);
        for name in &names {
            let Some(at) = drawn.find(name.as_str()) else {
                continue;
            };
            let start = u16::try_from(drawn[..at].chars().count())
                .expect("a frame row holds fewer than 65536 columns");
            let width = u16::try_from(name.chars().count()).expect("a bot id fits a column count");
            for x in start..start + width {
                assert_eq!(
                    cells[(x, y)].modifier.contains(Modifier::BOLD),
                    y == selected,
                    "the name {name} at ({x},{y}) does not carry the weight of its row: {drawn:?}"
                );
            }
            named += 1;
        }
    }
    assert!(named > 1, "the body names its bots: {named}");

    // The heading over the rows names its group in its own muted role, so it never competes with
    // the rows under it. The pane's rule stands at the second column and the text two after it.
    let heading = (body.top()..body.bottom())
        .find(|y| {
            in_pane(&row_at(&cells, *y, cols))
                .trim_start()
                .starts_with("Needs you")
        })
        .expect("a group heading is drawn");
    assert_role(&cells, (3, heading), look.role(|roles| roles.group_heading));

    // The age ends on the list's last column with the pane's padding column after it, so every
    // age stops on the same column and no row reaches the pane's rule.
    let age = "2m ago";
    let width = u16::try_from(age.chars().count()).expect("the age fits a column");
    let first = column_of(&row, age);
    let last = first + width - 1;
    assert_eq!(last, 76, "the age ends on the list's last column: {row:?}");
    assert_eq!(
        cells[(last + 1, selected)].symbol(),
        " ",
        "the list keeps a column at its right edge"
    );
    for x in first..=last {
        assert_role(&cells, (x, selected), meta);
    }
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Detail Text
// ───────────────────────────────────────────────────────────────────

// The selected row's page beside the list: plain text, with no rule, no field column and no id.

/// The box-edge glyphs a framed part draws, none of which the detail text may hold.
const EDGES: [char; 9] = [
    '\u{2502}', '\u{250c}', '\u{2510}', '\u{2514}', '\u{2518}', '\u{256d}', '\u{256e}', '\u{2570}',
    '\u{256f}',
];

/// The zone a case reads unless it names another.
fn utc(_: i64) -> i64 {
    0
}

/// One hour ahead of UTC, the zone that moves a late evening into the next day.
fn plus_hour(_: i64) -> i64 {
    3_600
}

/// The page one frame draws beside its list: the title on the detail pane's top rule, then every
/// text row inside that pane's rule.
fn page(drawn: &[String], cols: u16, rows: u16) -> String {
    let body = bands(Rect::new(0, 0, cols, rows)).body;
    let top = &drawn[usize::from(body.top())];
    let mut text = top
        .rfind('\u{256d}')
        .map(|at| top[at..].to_string())
        .unwrap_or_default();
    text.push('\n');
    for row in &drawn[usize::from(body.top()) + 1..usize::from(body.bottom()) - 1] {
        text.push_str(in_last_pane(row).trim_start());
        text.push('\n');
    }
    text
}

/// One activity row whose ask was a day before the fixture instant.
fn asked_yesterday() -> ActivityRow {
    ActivityRow {
        bot_id: "hello".to_string(),
        state: RunState::NeedsYou,
        at: "2026-11-24T21:14:04.000Z".to_string(),
        ..ActivityRow::default()
    }
}

/// One group holding the rows a case names.
fn needs_you(rows: Vec<ActivityRow>) -> ActivityGroup {
    ActivityGroup {
        id: "needs_you".to_string(),
        title: "Needs you".to_string(),
        rows,
    }
}

/// One routine of one bot, with the switch and the start a case reads.
fn routine_of(bot: &str) -> Routine {
    Routine {
        bot_id: BotId(bot.to_string()),
        what: "the morning digest".to_string(),
        starts: vec![Start {
            kind: "cron".to_string(),
            summary: Some("every 6h".to_string()),
            ..Start::default()
        }],
        switch: "enabled".to_string(),
        ..Routine::default()
    }
}

/// The page is plain text inside its own rule: no text row frames an edge or names a field, an id
/// or a path, so what stands beside the rows reads as the bot's own page rather than as a table.
#[test]
fn vr_07_detail_is_text_with_no_border() {
    let (cols, rows) = (120u16, 40u16);
    let state = frame_state("Shell, Activity tab, rows", cols, rows);
    let drawn = draw_frame(&state, cols, rows, Options::default());
    let text = page(&drawn, cols, rows);
    for (at, line) in text.lines().enumerate().skip(1) {
        for edge in EDGES {
            assert!(
                !line.contains(edge),
                "the page frames an edge at line {at}: {line:?}"
            );
        }
        for word in ["Detail", "runId", "identity", "/"] {
            assert!(
                !line.contains(word),
                "the page names {word:?} at line {at}: {line:?}"
            );
        }
    }

    // The page names the bot and what it does now on its own rule, and opens on the ask.
    let mut lines = text.lines();
    let title = lines.next().unwrap_or_default();
    assert!(title.contains(" hello \u{b7} 1 needs you "), "{title:?}");
    assert_eq!(lines.next().unwrap_or_default(), "Ship the release?");
}

/// The page stands in a pane of its own one blank column past the list's from a hundred
/// columns, and a body one column short of that width draws the list alone.
#[test]
fn vr_07_detail_sits_beside_the_list_from_100_columns() {
    let (narrow, rows) = (99u16, 30u16);
    let state = frame_state("Shell, Activity tab, rows", narrow, rows);
    let drawn = draw_frame(&state, narrow, rows, Options::default());
    let body = bands(Rect::new(0, 0, narrow, rows)).body;
    assert_eq!(
        drawn[usize::from(body.top())].matches('\u{256d}').count(),
        1,
        "a body below the split draws a second pane: {:?}",
        drawn[usize::from(body.top())]
    );
    for y in body.top()..body.bottom() {
        assert!(
            !drawn[usize::from(y)].contains("asked "),
            "a body below the split draws a page at row {y}: {:?}",
            drawn[usize::from(y)]
        );
    }

    for cols in [100u16, 120] {
        let state = frame_state("Shell, Activity tab, rows", cols, rows);
        let drawn = draw_frame(&state, cols, rows, Options::default());
        let body = bands(Rect::new(0, 0, cols, rows)).body;
        let top: Vec<char> = drawn[usize::from(body.top())].chars().collect();
        let corner = top
            .iter()
            .rposition(|glyph| *glyph == '\u{256d}')
            .expect("the page draws its own rule");
        assert!(
            corner > 2,
            "the page's rule opens the body at {cols} columns"
        );
        assert_eq!(
            top[corner - 1],
            ' ',
            "the gap before the page at {cols} columns"
        );
        assert_eq!(
            top[corner - 2],
            '\u{256e}',
            "the list's corner at {cols} columns"
        );
        let title: String = top[corner..].iter().collect();
        assert!(
            title.contains(" hello \u{b7} 1 needs you "),
            "the page at {cols} columns: {title:?}"
        );
    }
}

/// Every time a page draws is an age and the local date, so a reader sees how long ago a thing
/// happened and when that was on the clock they keep.
#[test]
fn vr_07_times_read_as_an_age_and_a_local_date() {
    let (cols, rows) = (120u16, 40u16);

    let mut state = base(cols, rows, Tab::Activity);
    state.local_offset = utc;
    land(
        &mut state,
        Payload::Activity(vec![needs_you(vec![asked_yesterday()])]),
    );
    let drawn = draw_frame(&state, cols, rows, Options::default());
    let at_home = page(&drawn, cols, rows);
    assert!(
        at_home.contains("asked 1d ago \u{b7} 24 Nov 21:14"),
        "{at_home:?}"
    );

    // The same instant one hour ahead is the same age on another clock, so the date moves alone.
    state.local_offset = plus_hour;
    let drawn = draw_frame(&state, cols, rows, Options::default());
    let ahead = page(&drawn, cols, rows);
    assert!(
        ahead.contains("asked 1d ago \u{b7} 24 Nov 22:14"),
        "{ahead:?}"
    );

    // An ask past its expiry says how long ago it stopped taking an answer.
    let mut state = base(cols, rows, Tab::Inbox);
    land(
        &mut state,
        Payload::Inbox(vec![InboxItem {
            id: ItemId("i1".to_string()),
            bot_id: "archive".to_string(),
            question: "Delete the old runs?".to_string(),
            state: ItemState::Expired,
            at: NOW.to_string(),
            expires_at: "2026-11-19T21:14:04.000Z".to_string(),
            ..InboxItem::default()
        }]),
    );
    let drawn = draw_frame(&state, cols, rows, Options::default());
    let expired = page(&drawn, cols, rows);
    assert!(expired.contains("expired 6d ago"), "{expired:?}");

    // An ask that names no expiry has no wait to draw, so no line says when it ends.
    let mut state = base(cols, rows, Tab::Inbox);
    land(
        &mut state,
        Payload::Inbox(vec![InboxItem {
            id: ItemId("i2".to_string()),
            bot_id: "hello".to_string(),
            question: "Ship the release?".to_string(),
            state: ItemState::Open,
            at: NOW.to_string(),
            expires_at: String::new(),
            ..InboxItem::default()
        }]),
    );
    let drawn = draw_frame(&state, cols, rows, Options::default());
    let open = page(&drawn, cols, rows);
    assert!(!open.contains("expire"), "{open:?}");

    // A fire that went by reads as due, a streak is counted rather than named run by run, and a
    // last run in another year keeps its year so the date still places it.
    let mut state = base(cols, rows, Tab::Routines);
    land(
        &mut state,
        Payload::Routines(vec![Routine {
            next_fire_at: Some("2026-11-24T21:14:04.000Z".to_string()),
            failure_streak: 3,
            last_run: Some(LastRun {
                run_id: "20251125T211200Z-digest".to_string(),
                at: "2025-11-25T21:12:00.000Z".to_string(),
                outcome: "failed".to_string(),
                reason: None,
            }),
            ..routine_of("digest")
        }]),
    );
    let drawn = draw_frame(&state, cols, rows, Options::default());
    let frame = drawn.join("\n");
    assert!(frame.contains("due 1d ago"), "{frame}");
    assert!(frame.contains("last 3 runs failed"), "{frame}");
    let digest = page(&drawn, cols, rows);
    assert!(digest.contains("last run failed"), "{digest:?}");
    assert!(digest.contains("25 Nov 2025 21:12"), "{digest:?}");
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Page Bodies
// ───────────────────────────────────────────────────────────────────

// A page opens on its own title in the body's first row and holds no centred line.

use std::ops::Range;

use bots_tui::model::StatusPayload;

/// The frame row a body's first row draws on, under the tab strip and the pane's top rule.
const BODY_TOP: u16 = 2;

/// The frame column a pane's text starts in: the body's margin, the pane's rule and its padding.
const TEXT_LEFT: u16 = 3;

/// The body band's rows at one size, so a page is read inside its band rather than off the top bar.
fn body_band(cols: u16, rows: u16) -> Range<u16> {
    let body = bands(Rect::new(0, 0, cols, rows)).body;
    body.top() + 1..body.bottom() - 1
}

/// A state on one tab whose status read landed and names no bot, which draws the first-run page.
fn no_bot_state(cols: u16, rows: u16, tab: Tab) -> State {
    let mut state = State {
        size: Size { cols, rows },
        now: now(),
        active_tab: tab,
        ..State::default()
    };
    land(&mut state, Payload::Status(StatusPayload::default()));
    state
}

/// Asserts a page draws its title in the body's first row at the body's own first column, bold.
fn assert_page_title(cells: &Buffer, cols: u16, name: &str, title: &str) {
    let first = row_at(cells, BODY_TOP, cols);
    assert!(
        first.contains(title),
        "{name} does not open on {title:?} in the body's first row: {first:?}"
    );
    assert_eq!(
        column_of(&first, title),
        TEXT_LEFT,
        "{name} starts {title:?} away from the pane's first text column: {first:?}"
    );
    assert!(
        cells[(TEXT_LEFT, BODY_TOP)]
            .modifier
            .contains(Modifier::BOLD),
        "{name} draws {title:?} with no bold weight: {first:?}"
    );
}

/// Asserts no row of a page's prose opens with more than the one column the pane keeps as its
/// padding inside its rule, which is what a line centred in the body breaks.
///
/// `stop` names the line a column under the prose starts on, so a list drawn under a page's words
/// is left out of the check.
fn assert_no_centring(
    cells: &Buffer,
    cols: u16,
    band: &Range<u16>,
    name: &str,
    stop: Option<&str>,
) {
    for y in band.clone() {
        let row = in_pane(&row_at(cells, y, cols));
        if stop.is_some_and(|marker| row.contains(marker)) {
            return;
        }
        // A blank row carries no word to place, so only a row with a first character is read.
        if row.trim().is_empty() {
            continue;
        }
        let indent = row.chars().take_while(|cell| *cell == ' ').count();
        assert!(
            indent <= 1,
            "{name} centres a body line at row {y}: {row:?}"
        );
    }
}

/// The pages draw their title where the first row of the list they replace would stand rather than
/// under a title bar or in the middle of the body.
///
/// Catches a page that keeps a caption row above its words, a title drawn from a column the pane's
/// rows do not start at, a title left in the quiet weight and a body line indented to centre it.
/// It catches too a body too narrow for the bots sidebar that no longer names its bots.
#[test]
fn vr_08_empty_panes_start_where_the_first_row_would() {
    let (cols, rows) = (80u16, 24u16);
    let band = body_band(cols, rows);
    let pages = [
        ("Activity, empty", "No items yet"),
        ("Inbox, empty, banner hidden", "Nothing needs you"),
        ("Routines, empty", "No routine yet"),
        (
            "Activity, loading",
            "Loading activity\u{2026}  bots activity --json",
        ),
        ("Inbox, loading", "Loading inbox\u{2026}  bots inbox --json"),
        (
            "Routines, loading",
            "Loading routines\u{2026}  bots routines --json",
        ),
        (
            "Activity, error with no rows",
            "No rows yet. The last read failed.",
        ),
    ];
    for (heading, title) in pages {
        let cells = drawn_cells(
            &frame_state(heading, cols, rows),
            cols,
            rows,
            &Options::default(),
        );
        assert_page_title(&cells, cols, heading, title);
        // The empty activity page carries the bots under its sentence, so only the words above
        // that column are the page's own.
        let stop = (heading == "Activity, empty").then_some("Bots ");
        assert_no_centring(&cells, cols, &band, heading, stop);
    }

    // A filter that keeps no row says so on the same row, so a miss reads where every page reads.
    let mut state = base(cols, rows, Tab::Activity);
    land(&mut state, Payload::Activity(activity_fixture()));
    state.filters.activity = "zzz".to_string();
    let cells = drawn_cells(&state, cols, rows, &Options::default());
    assert_page_title(
        &cells,
        cols,
        "Activity, filter miss",
        "Nothing matches zzz.",
    );
    assert_no_centring(&cells, cols, &band, "Activity, filter miss", None);

    // A body too narrow for the bots sidebar names the bots under the page's sentence instead of
    // leaving them off the screen.
    let bots = status_fixture()
        .rows
        .iter()
        .filter(|row| row.kind == "bot")
        .count();
    let caption = format!(" Bots {bots}");
    let cells = drawn_cells(
        &frame_state("Activity, empty", cols, rows),
        cols,
        rows,
        &Options::default(),
    );
    // The page's rows are read from the body's first row, so the bots' row is counted from there.
    let drawn: Vec<String> = band
        .clone()
        .map(|y| in_pane(&row_at(&cells, y, cols)))
        .collect();
    let at = drawn
        .iter()
        .position(|row| *row == caption)
        .unwrap_or_else(|| panic!("the empty activity tab draws no {caption:?}: {drawn:?}"));
    assert!(at >= 2, "the bots leave no page above them: {drawn:?}");
    assert!(
        drawn[at - 2].starts_with(" with what it is doing"),
        "the bots do not follow the page's sentence: {drawn:?}"
    );
    assert_eq!(
        drawn[at - 1],
        "",
        "no blank row separates the sentence from the bots: {drawn:?}"
    );
}

/// The first-run page names the one gap the reader can close and hangs the command that closes it
/// under the check. It keeps that command when the body is too short to preview the tabs.
///
/// Catches a page that starts under a title bar, an index check that loses its setup command, a
/// setup command dropped at a short height and a tab preview drawn in a body too short to hold it.
#[test]
fn vr_08_first_run_names_the_next_command() {
    let setup = "bots setup sets up this repository and its first bot.";

    let (cols, rows) = (140u16, 40u16);
    let state = no_bot_state(cols, rows, Tab::Activity);
    let drawn = draw_frame(&state, cols, rows, Options::default());
    let page: Vec<String> = body_band(cols, rows)
        .map(|y| in_pane(&drawn[usize::from(y)]))
        .collect();
    assert_eq!(
        page.first().map(String::as_str),
        Some(" Your AI teammate"),
        "the page does not open on its own name in the body's first row: {page:?}"
    );
    assert!(
        page.iter().any(|line| line.trim() == setup),
        "the page does not name the setup command: {page:?}"
    );
    let nested = page
        .iter()
        .position(|line| line.contains("\u{23bf}  bots status --rebuild"))
        .unwrap_or_else(|| panic!("the page hangs no setup command under its check: {page:?}"));
    assert!(
        page[nested - 1].contains("status index") && page[nested - 1].contains("not built yet"),
        "the command does not hang under the check it closes: {page:?}"
    );
    for tab in ["1 Activity", "2 Inbox", "3 Routines", "4 Chat"] {
        assert!(
            page.iter().any(|line| line.trim_start().starts_with(tab)),
            "the page does not preview the {tab} tab: {page:?}"
        );
    }

    // Below the height the tab preview needs, the command the reader acts on still draws and the
    // preview is what gives way.
    let (cols, rows) = (80u16, 16u16);
    let state = no_bot_state(cols, rows, Tab::Activity);
    let drawn = draw_frame(&state, cols, rows, Options::default());
    let short: Vec<String> = body_band(cols, rows)
        .map(|y| in_pane(&drawn[usize::from(y)]))
        .collect();
    assert!(
        short.iter().any(|line| line.trim() == setup),
        "a short body drops the command the reader acts on: {short:?}"
    );
    for tab in ["1 Activity", "2 Inbox", "3 Routines", "4 Chat"] {
        assert!(
            !short.iter().any(|line| line.trim_start().starts_with(tab)),
            "a short body still previews the {tab} tab: {short:?}"
        );
    }
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Docked Panels
// ───────────────────────────────────────────────────────────────────

// The approval, question, command menu and help panels dock under one bold rule with no box.

/// The glyph that hangs a command under the check it closes.
const NESTED: char = '\u{23bf}';

/// The mark a selected row and an armed menu row open with, which the panel's cursor repeats.
const FOCUS: char = '\u{276f}';

/// The rounded corners and the side of the rule a pane stands in.
const PANE_CORNERS: [char; 4] = ['\u{256d}', '\u{256e}', '\u{2570}', '\u{256f}'];
const PANE_SIDE: char = '\u{2502}';

/// The glyphs the redesign draws, each with the stand-in an ASCII terminal draws instead. The
/// reply's dot is left out: it is the needs-you mark's glyph too, with another stand-in, so a cell's
/// symbol alone cannot name which of the two stand-ins it owes. The gallery proves each key's
/// stand-in reaches a cell.
const STAND_INS: [(char, char); 7] = [
    (FOCUS, '>'),
    (PANE_CORNERS[0], '+'),
    (PANE_CORNERS[1], '+'),
    (PANE_CORNERS[2], '+'),
    (PANE_CORNERS[3], '+'),
    (PANE_SIDE, '|'),
    (NESTED, '\\'),
];

/// The five glyphs a box draws and a docked panel never does.
const BOX_EDGES: [char; 5] = ['\u{250c}', '\u{2510}', '\u{2514}', '\u{2518}', '\u{2502}'];

/// The row that draws this line whole, its trailing cells aside.
fn line_row(drawn: &[String], line: &str) -> usize {
    drawn
        .iter()
        .position(|row| row.trim_end() == line)
        .unwrap_or_else(|| panic!("no row draws {line:?}: {drawn:#?}"))
}

/// The row a docked panel's rule draws on, and the columns it spans, read from the cells so its
/// weight can be checked.
///
/// A panel's rule runs to its pane's right edge with one blank column after it, which is what tells
/// it from the rule under the tab bar, whose run ends against the heavy underline of the active tab.
fn dock_rule(cells: &Buffer, cols: u16, rows: u16) -> (u16, u16, u16) {
    (0..rows)
        .find_map(|y| {
            let row = row_at(cells, y, cols);
            let trimmed = row.trim_end();
            let span = trimmed
                .chars()
                .rev()
                .take_while(|cell| *cell == '\u{2500}')
                .count();
            let before = trimmed.chars().nth_back(span);
            let rule = span >= 8 && before.is_none_or(|cell| cell == ' ');
            rule.then(|| {
                let start = trimmed.chars().count().saturating_sub(span);
                (
                    y,
                    u16::try_from(start).unwrap_or(u16::MAX),
                    u16::try_from(span).unwrap_or(u16::MAX),
                )
            })
        })
        .unwrap_or_else(|| panic!("no row draws a docked panel's rule at {cols}x{rows}"))
}

/// The last row of the body band at one size, which is the last row a panel can draw on.
fn body_floor(cols: u16, rows: u16) -> u16 {
    bands(Rect::new(0, 0, cols, rows))
        .body
        .bottom()
        .saturating_sub(1)
}

/// The state the Inbox tab draws with the first listed item open in its panel.
fn open_panel(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Inbox);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    let item = inbox_fixture()
        .into_iter()
        .next()
        .expect("the inbox fixture lists an item");
    state.overlay = Some(Overlay {
        item_id: item.id.clone(),
        options: item.options.clone(),
        item,
        phase: Phase::Idle,
        buffer: String::new(),
        caret: 0,
        rerun: None,
    });
    state
}

/// The same panel with a grant on its item, so a case reads the facts a rung writes.
fn grant_panel(cols: u16, rows: u16, kind: &str, rung: &str) -> State {
    let mut state = open_panel(cols, rows);
    if let Some(overlay) = state.overlay.as_mut() {
        overlay.item.grants = Some(Grant {
            kind: kind.to_string(),
            rung: rung.to_string(),
        });
    }
    state
}

/// A state on the Routines tab whose landed rows name one bot, with the command menu open.
fn menu_panel(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Routines);
    land(&mut state, Payload::Routines(routines_fixture()));
    state.routines_view.selected = routines_fixture()
        .first()
        .map(|routine| routine.bot_id.clone());
    state.palette = Some(Palette::default());
    state
}

/// A state on the Activity tab whose read landed, with the help panel open.
fn help_panel(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Activity);
    land(&mut state, Payload::Activity(activity_fixture()));
    state.help = Some(bots_tui::state::Help::default());
    state
}

/// A chat state on the hello conversation, whose transcript holds a human turn and a reply.
fn chat_panel(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Chat);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    land(&mut state, Payload::Chat(chat_fixture()));
    state
}

/// Asserts a panel's rule is one bold run across the pane, that no row it draws frames an edge and
/// that the pane above it keeps the rows the panel did not take.
///
/// Catches a panel that grows a box back, a rule drawn in the quiet weight and a panel that takes
/// the body above it or leaves the pane above blank where the list should read.
fn assert_docked(name: &str, cells: &Buffer, cols: u16, rows: u16) -> u16 {
    let (rule, start, span) = dock_rule(cells, cols, rows);
    let line = row_at(cells, rule, cols);
    assert!(
        cells[(start, rule)].modifier.contains(Modifier::BOLD),
        "{name} draws its rule with no weight at row {rule}: {line:?}"
    );
    // The rule stops one column short of the pane at each side, so the panel reads as a band of
    // the pane and never as a box drawn over it.
    assert!(
        cells[(start.saturating_sub(1), rule)].symbol() == " "
            && (start + span < cols).then(|| cells[(start + span, rule)].symbol()) == Some(" "),
        "{name} reaches its pane's own edge with its rule: {line:?}"
    );
    // A panel that grew a box back edge would draw it inside its own columns, so the pane beside
    // it may keep its divider without the sweep reading that as a frame.
    let from = start.saturating_sub(1);
    let to = (start + span).min(cols);
    for y in rule..=body_floor(cols, rows) {
        let row = row_at(cells, y, cols);
        for x in from..to {
            let cell = cells[(x, y)].symbol();
            assert!(
                !BOX_EDGES.iter().any(|edge| cell.starts_with(*edge)),
                "{name} frames the box cell {cell:?} at ({x},{y}): {row:?}"
            );
        }
    }
    // Only the panel yields its own mark, so the row the keys would act on reads bare above it.
    let above: Vec<String> = (0..rule).map(|y| row_at(cells, y, cols)).collect();
    assert!(
        !above.iter().any(|row| row.contains(FOCUS)),
        "{name} would hide the mark only inside itself, and the pane above keeps it: {above:#?}"
    );
    rule
}

/// The panels dock to the bottom of the main pane under one bold rule with no box, as tall as
/// their content, and the pane above them keeps the list it was drawing.
///
/// Catches a panel that grows a box or a border back, a rule that stops short of the pane, a panel
/// that takes more rows than its content needs, a panel that paints over the list behind it, a
/// `Re-run:` line the panel clips, a facts line that breaks inside a word instead of at its ` · `,
/// a grant phrase that no longer names its rung and a menu or help panel that still draws a box.
#[test]
fn vr_10_panels_dock_to_the_bottom_and_fit_their_content() {
    // The panel is as tall as its content: the last reply stands directly above the status row,
    // or above the blank row a body of twenty rows or more keeps under it.
    for (cols, rows) in [(80u16, 24u16), (120u16, 40u16)] {
        let size = format!("{cols}x{rows}");
        let state = open_panel(cols, rows);
        let cells = drawn_cells(&state, cols, rows, &Options::default());
        let rule = assert_docked("the approval panel", &cells, cols, rows);
        let status = rows.saturating_sub(1);
        let gap = u16::from(state.body_rows() >= 20);
        // From 107 columns the compact column of bots stands at the left of every body row, so the
        // panel's lines are read past it, from the page column before the main region.
        let skip = if state.compact_column() { 7 } else { 0 };
        let drawn: Vec<String> = (0..rows)
            .map(|y| row_at(&cells, y, cols).chars().skip(skip).collect())
            .collect();
        let last = u16::try_from(line_row(&drawn, "    3. Type an answer\u{2026}"))
            .expect("a frame row fits a line number");
        assert_eq!(
            last,
            status - 1 - gap,
            "the panel does not end where its content does at {size}: {drawn:#?}"
        );
        if gap > 0 {
            assert_eq!(
                drawn[usize::from(status - 1)].trim_end(),
                "",
                "the tall panel keeps no blank row under its content at {size}"
            );
        }
        // The pane above the rule is the inbox list, drawn as it was before the panel opened.
        let list = drawn[..usize::from(rule)].join("\n");
        assert!(
            list.contains("Ship the release?"),
            "the panel paints over the list behind it at {size}: {list:?}"
        );
    }

    // A refused answer keeps the command that re-runs it in the panel and on the status row,
    // which names the failure first, so a retry needs neither the command nor the reason retyped.
    let mut refused = open_panel(80, 24);
    if let Some(overlay) = refused.overlay.as_mut() {
        overlay.phase = Phase::Refused("bots: answer-not-approver".to_string());
        overlay.rerun = Some("bots answer 7c1e9a40 -- text approve".to_string());
    }
    refused.last_error = Some(StatusLine {
        source: Source::Answer,
        text: "bots: answer-not-approver".to_string(),
    });
    let drawn = draw_frame(&refused, 80, 24, Options::default());
    line_row(&drawn, "  Re-run: bots answer 7c1e9a40 -- text approve");
    let status = drawn[23].trim_end();
    assert!(
        status.contains("\u{2717} bots: answer-not-approver"),
        "the status row drops the failure: {status:?}"
    );
    assert!(
        status.contains("Re-run: bots answer 7c1e9a40 -- text approve"),
        "the status row drops the command: {status:?}"
    );

    // A facts line wider than the panel breaks at its last ` · `, so the reason reads whole under
    // the kind instead of losing a word to the panel's edge.
    let wide = grant_panel(40, 24, "workspace-write-and-run-anything", "kind");
    let drawn = draw_frame(&wide, 40, 24, Options::default());
    let kind = line_row(&drawn, "  workspace-write-and-run-anything \u{b7}");
    assert_eq!(
        drawn[kind + 1].trim_end(),
        "  asks because of its kind",
        "the facts do not break at their separator: {drawn:#?}"
    );

    // Every rung names why its bot asked, one phrase a rung.
    for (rung, phrase) in [
        ("kind", "asks because of its kind"),
        ("rule", "asks because of a rule"),
        ("auto-review", "asks after an auto-review"),
        ("extra-vigilant", "asks because it is extra vigilant"),
        ("bot", "asks because its bot always asks"),
    ] {
        let state = grant_panel(80, 24, "send", rung);
        let drawn = draw_frame(&state, 80, 24, Options::default());
        let facts = format!("  send \u{b7} {phrase}");
        assert!(
            drawn.iter().any(|row| row.trim_end() == facts),
            "the {rung} grant draws no {phrase:?}: {drawn:#?}"
        );
    }

    // The command menu and the help panel dock under the same rule, and the list they cover keeps
    // its weight while its mark goes, so the only mark on the screen is the panel's own.
    for (name, state) in [
        ("the command menu", menu_panel(80, 24)),
        ("the help panel", help_panel(140, 40)),
    ] {
        let cols = state.size.cols;
        let rows = state.size.rows;
        let cells = drawn_cells(&state, cols, rows, &Options::default());
        assert_docked(name, &cells, cols, rows);
    }
}

/// Every frame under `--ascii` draws an ASCII stand-in for each glyph the redesign adds, and no
/// cell of any of them holds a byte at or above 0x80.
///
/// Catches a glyph whose stand-in was never named, a stand-in written as a multi-byte character and
/// a per-site choice that draws the Unicode glyph under `--ascii` and leaves the last pass to it.
#[test]
fn vr_10_ascii_draws_a_stand_in_for_every_new_glyph() {
    let cases = [
        (
            "activity rows",
            frame_state("Shell, Activity tab, rows", 80, 24),
        ),
        ("an approval panel", open_panel(80, 24)),
        ("first run", no_bot_state(80, 24, Tab::Activity)),
        ("the chat with a reply", chat_panel(80, 24)),
        (
            "the 140x40 frame with the sidebar",
            frame_state("Shell, Activity tab, rows", 140, 40),
        ),
    ];
    let mut seen = [0usize; STAND_INS.len()];
    for (name, state) in cases {
        let (cols, rows) = (state.size.cols, state.size.rows);
        let ascii = Options {
            ascii: true,
            ..Options::default()
        };
        // The cells are read one by one, because a cell's symbol may be more than one character
        // and a row of symbols is not a row of cells.
        let colour = drawn_cells(&state, cols, rows, &Options::default());
        let plain = drawn_cells(&state, cols, rows, &ascii);
        let drawn: Vec<String> = (0..rows).map(|y| row_at(&plain, y, cols)).collect();
        assert_ascii(name, cols, rows, &drawn);
        for y in 0..rows {
            for x in 0..cols {
                let symbol = colour[(x, y)].symbol();
                let Some(at) = STAND_INS
                    .iter()
                    .position(|(glyph, _)| symbol == glyph.to_string())
                else {
                    continue;
                };
                seen[at] += 1;
                let got = plain[(x, y)].symbol();
                assert_eq!(
                    got,
                    STAND_INS[at].1.to_string(),
                    "{name} draws {got:?} where {symbol:?} stands at ({x},{y}), not {:?}",
                    STAND_INS[at].1
                );
            }
        }
    }
    for (at, (glyph, stand_in)) in STAND_INS.iter().enumerate() {
        assert!(
            seen[at] > 0,
            "no frame draws {glyph:?}, so its {stand_in:?} is unproven"
        );
    }
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Working Mark
// ───────────────────────────────────────────────────────────────────

// The chat's working line steps its mark with the screen's clock while a send is out.

/// The first drawn character inside the pane's rule of the row holding the chat's working line.
fn working_mark(drawn: &[String]) -> char {
    let row = drawn
        .iter()
        .find(|row| row.contains("hello \u{b7} working"))
        .unwrap_or_else(|| panic!("no row draws the working line: {drawn:#?}"));
    in_pane(row)
        .chars()
        .find(|cell| !cell.is_whitespace())
        .expect("the working row holds a mark")
}

/// Proves two frames drawn a quarter second apart with a send out show different working
/// marks, and with nothing working the clock keeps its one-second tick.
#[test]
fn tx_07_two_frames_a_quarter_second_apart_show_different_marks() {
    let mut state = base(80, 24, Tab::Chat);
    state.chat_view.bot = Some(BotId("hello".into()));
    state.chat_view.sending = Some(ChatSending {
        bot: BotId("hello".into()),
        text: "is the release ready?".into(),
        removed: 0,
        started_at: state.now - 3_000,
    });
    land(
        &mut state,
        Payload::Chat(Transcript {
            messages: vec![Message {
                role: Role::Human,
                bot_id: "hello".to_string(),
                text: "is the release ready?".to_string(),
                at: NOW.to_string(),
                by: "ada".to_string(),
                ..Message::default()
            }],
            ..Transcript::default()
        }),
    );

    let first = working_mark(&draw_frame(&state, 80, 24, Options::default()));
    state.now += 250;
    let second = working_mark(&draw_frame(&state, 80, 24, Options::default()));
    assert_ne!(first, second, "a quarter second on draws the same mark");

    assert!(spinner_moving(&state), "the send out counts as working");
    state.chat_view.sending = None;
    assert!(!spinner_moving(&state), "nothing works once the send lands");
    assert_eq!(tick_interval(false), Duration::from_secs(1));
    assert_eq!(tick_interval(true), Duration::from_millis(250));

    land(
        &mut state,
        Payload::Activity(vec![ActivityGroup {
            id: "today".to_string(),
            title: "Today".to_string(),
            rows: vec![ActivityRow {
                bot_id: "nightly-report".to_string(),
                state: RunState::Working,
                run_id: Some("r1".to_string()),
                ..ActivityRow::default()
            }],
        }]),
    );
    assert!(
        !spinner_moving(&state),
        "a working Activity run alone leaves the clock at one second"
    );
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Finished Run
// ───────────────────────────────────────────────────────────────────

// The status row names a run the newest Activity read saw finish, for five seconds.

/// Proves a run that goes from working to done between two Activity reads is named on the
/// status row, and the count comes back five seconds later.
#[test]
fn tx_08_a_finished_run_is_named_for_five_seconds() {
    let row = |bot: &str, state: RunState, run_id: &str| ActivityRow {
        bot_id: bot.to_string(),
        identity: "skilled-scratch/hello".to_string(),
        state,
        at: NOW.to_string(),
        actor: Some("ada".to_string()),
        run_id: Some(run_id.to_string()),
        schedule: None,
        ..ActivityRow::default()
    };
    let today = |rows: Vec<ActivityRow>| {
        vec![ActivityGroup {
            id: "today".to_string(),
            title: "Today".to_string(),
            rows,
        }]
    };

    let mut state = base(80, 24, Tab::Activity);
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Working, "r1"),
            row("digest", RunState::Working, "r2"),
        ])),
    );
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Done, "r1"),
            row("digest", RunState::Working, "r2"),
        ])),
    );
    let drawn = draw_frame(&state, 80, 24, Options::default());
    assert!(
        drawn.iter().any(|row| row.contains("\u{2713} hello done")),
        "the row names the run that finished: {drawn:#?}"
    );

    let read_at = state.now;

    // A line that left early would read Met on a frame nobody sees, so the last millisecond is checked too.
    bots_tui::update::update(
        &mut state,
        Msg::Tick {
            now: read_at + 4_999,
        },
    );
    let drawn = draw_frame(&state, 80, 24, Options::default());
    assert!(
        drawn.iter().any(|row| row.contains("\u{2713} hello done")),
        "the name still stands a millisecond before five seconds: {drawn:#?}"
    );

    let later = read_at + 5_000;
    bots_tui::update::update(&mut state, Msg::Tick { now: later });
    let drawn = draw_frame(&state, 80, 24, Options::default());
    assert!(
        !drawn.iter().any(|row| row.contains("hello done")),
        "the name is gone five seconds on: {drawn:#?}"
    );
    assert!(
        drawn.iter().any(|row| row.contains("1 working")),
        "the count is back: {drawn:#?}"
    );

    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Done, "r1"),
            row("digest", RunState::Failed, "r2"),
        ])),
    );
    let drawn = draw_frame(&state, 80, 24, Options::default());
    assert!(
        drawn
            .iter()
            .any(|row| row.contains("\u{2717} digest failed")),
        "the row names the run that failed: {drawn:#?}"
    );

    state.last_error = Some(StatusLine {
        source: Source::Shell,
        text: "boom".to_string(),
    });
    let drawn = draw_frame(&state, 80, 24, Options::default());
    assert!(
        !drawn.iter().any(|row| row.contains("digest failed")),
        "the failure line outranks the name: {drawn:#?}"
    );
    assert!(
        drawn.iter().any(|row| row.contains("boom")),
        "the failure line draws: {drawn:#?}"
    );
}

/// Runs that finish in one read are named once, the first by name and the rest as a count, so none
/// is dropped silently.
#[test]
fn tx_08_runs_that_finish_together_name_the_first_and_count_the_rest() {
    let row = |bot: &str, state: RunState, run_id: &str| ActivityRow {
        bot_id: bot.to_string(),
        identity: "skilled-scratch/hello".to_string(),
        state,
        at: NOW.to_string(),
        actor: Some("ada".to_string()),
        run_id: Some(run_id.to_string()),
        schedule: None,
        ..ActivityRow::default()
    };
    let today = |rows: Vec<ActivityRow>| {
        vec![ActivityGroup {
            id: "today".to_string(),
            title: "Today".to_string(),
            rows,
        }]
    };

    let mut state = base(80, 24, Tab::Activity);
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Working, "r1"),
            row("digest", RunState::Working, "r2"),
            row("nightly", RunState::Working, "r3"),
        ])),
    );
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Done, "r1"),
            row("digest", RunState::Done, "r2"),
            row("nightly", RunState::Working, "r3"),
        ])),
    );
    let drawn = draw_frame(&state, 80, 24, Options::default());
    assert!(
        drawn
            .iter()
            .any(|row| row.contains("\u{2713} hello done +1")),
        "the row names the first run and counts the rest: {drawn:#?}"
    );
}

/// A failed run reads louder than a done one: its mark draws in the failed mark role and its words
/// in the failed status role, through the sheet.
#[test]
fn tx_08_a_failed_run_draws_its_mark_in_the_failed_role() {
    let row = |bot: &str, state: RunState, run_id: &str| ActivityRow {
        bot_id: bot.to_string(),
        identity: "skilled-scratch/hello".to_string(),
        state,
        at: NOW.to_string(),
        actor: Some("ada".to_string()),
        run_id: Some(run_id.to_string()),
        schedule: None,
        ..ActivityRow::default()
    };
    let today = |rows: Vec<ActivityRow>| {
        vec![ActivityGroup {
            id: "today".to_string(),
            title: "Today".to_string(),
            rows,
        }]
    };

    let mut state = base(80, 24, Tab::Activity);
    land(
        &mut state,
        Payload::Activity(today(vec![row("hello", RunState::Working, "r1")])),
    );
    land(
        &mut state,
        Payload::Activity(today(vec![row("hello", RunState::Failed, "r1")])),
    );
    let cells = drawn_cells(&state, 80, 24, &Options::default());
    let y = (0..24)
        .find(|y| row_at(&cells, *y, 80).contains("hello failed"))
        .expect("the failed run is named");
    let drawn_row = row_at(&cells, y, 80);
    let mark_x = column_of(&drawn_row, "\u{2717}");
    let look = Look::new(&SHEET, Tier::C16, false, false);
    assert_role(&cells, (mark_x, y), look.role(|roles| roles.mark_failed));
    assert_role(
        &cells,
        (mark_x + 2, y),
        look.role(|roles| roles.status_failed),
    );
}

/// When a done run and a failed run finish in one read, the failure leads the line whatever the
/// read order: the done row is read first here, and the line names the failed run, in the failed
/// roles, with the done run counted after it.
#[test]
fn tx_08_a_failure_leads_the_line_when_a_done_run_reads_first() {
    let row = |bot: &str, state: RunState, run_id: &str| ActivityRow {
        bot_id: bot.to_string(),
        identity: "skilled-scratch/hello".to_string(),
        state,
        at: NOW.to_string(),
        actor: Some("ada".to_string()),
        run_id: Some(run_id.to_string()),
        schedule: None,
        ..ActivityRow::default()
    };
    let today = |rows: Vec<ActivityRow>| {
        vec![ActivityGroup {
            id: "today".to_string(),
            title: "Today".to_string(),
            rows,
        }]
    };

    let mut state = base(80, 24, Tab::Activity);
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Working, "r1"),
            row("digest", RunState::Working, "r2"),
            row("nightly", RunState::Working, "r3"),
        ])),
    );
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Done, "r1"),
            row("digest", RunState::Failed, "r2"),
            row("nightly", RunState::Done, "r3"),
        ])),
    );
    let cells = drawn_cells(&state, 80, 24, &Options::default());
    let y = (0..24)
        .find(|y| row_at(&cells, *y, 80).contains("\u{2717} digest failed +2"))
        .unwrap_or_else(|| {
            let rows: Vec<String> = (0..24).map(|y| row_at(&cells, y, 80)).collect();
            panic!("the failure does not lead the line: {rows:#?}")
        });
    let drawn_row = row_at(&cells, y, 80);
    assert!(!drawn_row.contains("hello done"), "{drawn_row}");
    let mark_x = column_of(&drawn_row, "\u{2717}");
    let look = Look::new(&SHEET, Tier::C16, false, false);
    assert_role(&cells, (mark_x, y), look.role(|roles| roles.mark_failed));
    assert_role(
        &cells,
        (mark_x + 2, y),
        look.role(|roles| roles.status_failed),
    );

    // Two failures in one read: the first failed run read leads, and the second is counted.
    let mut state = base(80, 24, Tab::Activity);
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Working, "r1"),
            row("digest", RunState::Working, "r2"),
            row("nightly", RunState::Working, "r3"),
            row("audit", RunState::Working, "r4"),
        ])),
    );
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Done, "r1"),
            row("digest", RunState::Failed, "r2"),
            row("nightly", RunState::Done, "r3"),
            row("audit", RunState::Failed, "r4"),
        ])),
    );
    let cells = drawn_cells(&state, 80, 24, &Options::default());
    let rows: Vec<String> = (0..24).map(|y| row_at(&cells, y, 80)).collect();
    assert!(
        rows.iter()
            .any(|line| line.contains("\u{2717} digest failed +3")),
        "the first failed run does not lead the line: {rows:#?}"
    );
}

/// A failure holds the finished-run line for its five seconds: a later read in which a run only
/// finished well adds to its count and does not replace it. Once the five seconds pass, a run
/// that finished well leads a later read again.
#[test]
fn tx_08_a_failure_holds_the_line_for_its_five_seconds() {
    let row = |bot: &str, state: RunState, run_id: &str| ActivityRow {
        bot_id: bot.to_string(),
        identity: "skilled-scratch/hello".to_string(),
        state,
        at: NOW.to_string(),
        actor: Some("ada".to_string()),
        run_id: Some(run_id.to_string()),
        schedule: None,
        ..ActivityRow::default()
    };
    let today = |rows: Vec<ActivityRow>| {
        vec![ActivityGroup {
            id: "today".to_string(),
            title: "Today".to_string(),
            rows,
        }]
    };
    let rows_of = |state: &State| -> (Buffer, Vec<String>) {
        let cells = drawn_cells(state, 80, 24, &Options::default());
        let rows = (0..24).map(|y| row_at(&cells, y, 80)).collect();
        (cells, rows)
    };

    let mut state = base(80, 24, Tab::Activity);
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Working, "r1"),
            row("digest", RunState::Working, "r2"),
            row("nightly", RunState::Working, "r3"),
        ])),
    );
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Working, "r1"),
            row("digest", RunState::Failed, "r2"),
            row("nightly", RunState::Working, "r3"),
        ])),
    );
    let failed_at = state.now;
    bots_tui::update::update(
        &mut state,
        Msg::Tick {
            now: failed_at + 2_000,
        },
    );
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Done, "r1"),
            row("digest", RunState::Failed, "r2"),
            row("nightly", RunState::Working, "r3"),
        ])),
    );
    let (cells, rows) = rows_of(&state);
    let y = rows
        .iter()
        .position(|row| row.contains("\u{2717} digest failed +1"))
        .unwrap_or_else(|| panic!("the failure did not hold the line: {rows:#?}"));
    assert!(!rows[y].contains("hello done"), "{}", rows[y]);
    let mark_x = column_of(&rows[y], "\u{2717}");
    let y = u16::try_from(y).expect("a row of the frame");
    let look = Look::new(&SHEET, Tier::C16, false, false);
    assert_role(&cells, (mark_x, y), look.role(|roles| roles.mark_failed));
    assert_role(
        &cells,
        (mark_x + 2, y),
        look.role(|roles| roles.status_failed),
    );

    bots_tui::update::update(
        &mut state,
        Msg::Tick {
            now: failed_at + 6_000,
        },
    );
    land(
        &mut state,
        Payload::Activity(today(vec![
            row("hello", RunState::Done, "r1"),
            row("digest", RunState::Failed, "r2"),
            row("nightly", RunState::Done, "r3"),
        ])),
    );
    let (_, rows) = rows_of(&state);
    assert!(
        rows.iter().any(|row| row.contains("\u{2713} nightly done")),
        "a done run leads once the window passed: {rows:#?}"
    );
    assert!(!rows.iter().any(|row| row.contains("digest failed")));

    // A newer failure inside a held one's window replaces it rather than join its count.
    let settled = vec![
        row("hello", RunState::Done, "r1"),
        row("digest", RunState::Failed, "r2"),
        row("nightly", RunState::Done, "r3"),
    ];
    let with = |audit: RunState, weekly: RunState| {
        let mut rows = settled.clone();
        rows.push(row("audit", audit, "r4"));
        rows.push(row("weekly", weekly, "r5"));
        Payload::Activity(today(rows))
    };
    land(&mut state, with(RunState::Working, RunState::Working));
    land(&mut state, with(RunState::Failed, RunState::Working));
    let held_at = state.now;
    bots_tui::update::update(
        &mut state,
        Msg::Tick {
            now: held_at + 1_000,
        },
    );
    land(&mut state, with(RunState::Failed, RunState::Failed));
    let (_, rows) = rows_of(&state);
    assert!(
        rows.iter()
            .any(|row| row.contains("\u{2717} weekly failed")),
        "the newer failure does not lead: {rows:#?}"
    );
    assert!(
        !rows.iter().any(|row| row.contains("audit failed")),
        "the older failure kept the line: {rows:#?}"
    );
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Themes
// ───────────────────────────────────────────────────────────────────

use bots_tui::keys::Key as ThemeKey;
use bots_tui::style::look::ThemeName;

/// The Activity tab with every list landed and a chat with the operator's banded turn.
fn themed_state(tab: Tab) -> State {
    let mut state = base(80, 24, tab);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    land(&mut state, Payload::Activity(activity_fixture()));
    land(&mut state, Payload::Chat(chat_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    state
}

/// Draws the whole shell at 80x24 with the given options and returns its buffer.
fn themed_buffer(state: &State, options: &Options) -> Buffer {
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24))
        .expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, state, options))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// Every foreground and background the buffer's cells carry.
fn colours(buffer: &Buffer) -> Vec<Color> {
    buffer
        .content()
        .iter()
        .flat_map(|cell| [cell.fg, cell.bg])
        .collect()
}

/// The arguments a start with `--theme light` parses to.
fn light_args() -> bots_tui::Args {
    let argv: Vec<String> = ["--repo", "r", "--skilled-tree", "s", "--theme", "light"]
        .iter()
        .map(|word| (*word).to_string())
        .collect();
    bots_tui::parse_args(&argv).expect("the light start parses")
}

/// `--theme` takes the four themes, opens on `system` without it, and refuses any other value or
/// a missing one.
#[test]
fn tx_17_the_theme_flag_takes_four_values_and_defaults_to_system() {
    let args = |extra: &[&str]| {
        let argv: Vec<String> = ["--repo", "r", "--skilled-tree", "s"]
            .iter()
            .chain(extra)
            .map(|word| (*word).to_string())
            .collect();
        bots_tui::parse_args(&argv)
    };
    assert_eq!(args(&[]).map(|a| a.theme), Ok(ThemeName::System));
    for (word, name) in [
        ("system", ThemeName::System),
        ("dark", ThemeName::Dark),
        ("light", ThemeName::Light),
        ("mono", ThemeName::Mono),
    ] {
        assert_eq!(
            args(&["--theme", word]).map(|a| a.options().theme),
            Ok(name)
        );
    }
    assert!(args(&["--theme", "pink"])
        .expect_err("pink is refused")
        .contains("unknown theme: pink"));
    assert!(args(&["--theme"]).is_err(), "a missing value is refused");
}

/// The light theme draws no cell in DarkGray at any tier, draws its quiet text in black at the
/// 16-colour tier and gives the picked row's band its light pair at the 256-colour tier.
#[test]
fn tx_17_light_draws_no_dark_gray_and_takes_its_own_quiet_ink() {
    for tab in [Tab::Activity, Tab::Chat] {
        let state = themed_state(tab);
        for tier in [Tier::C16, Tier::C256, Tier::Rgb] {
            let options = Options {
                tier,
                theme: ThemeName::Light,
                ..Options::default()
            };
            let drawn = colours(&themed_buffer(&state, &options));
            assert!(
                !drawn.contains(&Color::DarkGray),
                "{tab:?} at {tier:?} drew DarkGray"
            );
        }
    }
    let activity = themed_state(Tab::Activity);
    let light16 = Options {
        theme: ThemeName::Light,
        ..Options::default()
    };
    assert!(colours(&themed_buffer(&activity, &light16)).contains(&Color::Black));
    let light256 = Options {
        tier: Tier::C256,
        theme: ThemeName::Light,
        ..Options::default()
    };
    let drawn = colours(&themed_buffer(&activity, &light256));
    // The picked row's quiet ink is the light selection pair's own, which no dark sheet draws.
    assert!(drawn.contains(&Color::Indexed(238)), "the light band");
    assert!(!drawn.contains(&Color::Indexed(250)), "the dark band");
}

/// `NO_COLOR=1` with `--theme light` draws no cell with a colour, at the richest tier too.
#[test]
fn tx_17_no_color_beats_theme() {
    let options = light_args()
        .with_env_mono(Some(std::ffi::OsStr::new("1")), None)
        .with_tty_mono(true)
        .with_env_tier(Some(std::ffi::OsStr::new("truecolor")), None)
        .options();
    assert_eq!(options.theme, ThemeName::Light);
    for tab in [Tab::Activity, Tab::Chat] {
        let drawn = colours(&themed_buffer(&themed_state(tab), &options));
        assert!(
            drawn.iter().all(|colour| *colour == Color::Reset),
            "{tab:?} drew a colour under NO_COLOR"
        );
    }
}

/// `TERM=dumb` and a stdout that is not a terminal each beat `--theme light` the same way, and a
/// theme picked from the list never puts colour back.
#[test]
fn tx_17_term_dumb_and_a_pipe_beat_the_theme_and_the_list() {
    let dumb = light_args()
        .with_env_mono(None, Some(std::ffi::OsStr::new("dumb")))
        .with_tty_mono(true)
        .options();
    let piped = light_args().with_tty_mono(false).options();
    for options in [dumb, piped] {
        let mut state = themed_state(Tab::Activity);
        state.colour_off = options.mono;
        assert!(colours(&themed_buffer(&state, &options))
            .iter()
            .all(|colour| *colour == Color::Reset));
        press(&mut state, ThemeKey::Alt('t'));
        assert_eq!(
            bots_tui::state::theme_choices(&state),
            &[ThemeName::Mono],
            "the list offers Mono alone"
        );
        state.theme = Some(ThemeName::Light);
        assert!(colours(&themed_buffer(&state, &options))
            .iter()
            .all(|colour| *colour == Color::Reset));
    }
}

/// `Alt+T` opens the theme list on the theme the screen draws, each arrow previews the theme
/// under the cursor on the whole frame, `Esc` puts back the theme it opened on and `Enter` keeps
/// the preview. The footer names the three keys.
#[test]
fn tx_17_alt_t_previews_each_theme_and_esc_restores() {
    let mut state = themed_state(Tab::Activity);
    let options = Options::default();
    let system = colours(&themed_buffer(&state, &options));
    press(&mut state, ThemeKey::Alt('t'));
    let list = state.themes.expect("Alt+T opened the list");
    assert_eq!(list.selected, 0);
    let drawn: Vec<String> = draw_frame(&state, 80, 24, options);
    // The status bar names the list's keys, each with its label.
    let bar = drawn.last().expect("the frame draws a status bar");
    assert!(
        bar.contains("↑↓ preview") && bar.contains("Enter keep") && bar.contains("Esc restore"),
        "{}",
        drawn.join("\n")
    );
    assert!(drawn.iter().any(|row| row.trim() == "\u{276f} System"));

    press(&mut state, ThemeKey::Down);
    press(&mut state, ThemeKey::Down);
    assert_eq!(state.theme, Some(ThemeName::Light));
    let light = colours(&themed_buffer(&state, &options));
    assert_ne!(light, system, "the preview changed no colour");
    assert!(light.contains(&Color::Black));

    press(&mut state, ThemeKey::Esc);
    assert_eq!(state.themes, None);
    assert_eq!(state.theme, None, "Esc put back the theme it opened on");
    assert_eq!(colours(&themed_buffer(&state, &options)), system);

    press(&mut state, ThemeKey::Alt('t'));
    press(&mut state, ThemeKey::Down);
    press(&mut state, ThemeKey::Enter);
    assert_eq!(state.themes, None);
    assert_eq!(state.theme, Some(ThemeName::Dark), "Enter kept the preview");
    press(&mut state, ThemeKey::Alt('t'));
    press(&mut state, ThemeKey::Up);
    press(&mut state, ThemeKey::Esc);
    assert_eq!(
        state.theme,
        Some(ThemeName::Dark),
        "Esc restores the kept one"
    );
}

/// `Alt+T` opens the theme list on the Inbox tab as it does on the other tabs, and the Inbox
/// command menu lists the key so the list is reachable from the menu too.
#[test]
fn alt_t_opens_the_theme_list_on_inbox() {
    let mut state = themed_state(Tab::Inbox);
    let listed: Vec<&str> = bots_tui::state::palette_listed(&state)
        .iter()
        .map(|entry| entry.command.name())
        .collect();
    assert!(
        listed.contains(&"Alt+T theme"),
        "the Inbox menu does not list the theme key: {listed:?}"
    );
    assert_eq!(state.themes, None);
    press(&mut state, ThemeKey::Alt('t'));
    assert!(
        state.themes.is_some(),
        "Alt+T opened no theme list on Inbox"
    );
}

/// A theme picked while a reply is on its way keeps the working line and the composer, and the
/// list under `--ascii` marks its cursor with the ASCII stand-in.
#[test]
fn tx_17_a_switch_while_a_reply_is_sending_keeps_the_working_line() {
    let mut state = themed_state(Tab::Chat);
    state.chat_view.mode = ChatMode::Main;
    state.chat_view.sending = Some(ChatSending {
        bot: BotId("hello".to_string()),
        text: "is the release ready?".to_string(),
        removed: 0,
        started_at: now() - 3_000,
    });
    let before = draw_frame(&state, 80, 24, Options::default());
    press(&mut state, ThemeKey::Alt('t'));
    press(&mut state, ThemeKey::Down);
    press(&mut state, ThemeKey::Enter);
    assert_eq!(state.theme, Some(ThemeName::Dark));
    let after = draw_frame(&state, 80, 24, Options::default());
    assert_eq!(before, after, "the switch moved a glyph or a word");

    press(&mut state, ThemeKey::Alt('t'));
    let ascii = Options {
        ascii: true,
        ..Options::default()
    };
    let drawn = draw_frame(&state, 80, 24, ascii);
    assert!(
        drawn.iter().any(|row| row.trim() == "> Dark"),
        "{}",
        drawn.join("\n")
    );
    assert!(drawn.join("").is_ascii());
}

/// The dark theme draws its quiet inks in the inactive grey at 256 colours and in the terminal's own
/// foreground at 16, where no grey of the sixteen words reads as the same quiet step.
#[test]
fn tx_17_dark_draws_its_quiet_inks_in_soft_grey() {
    for (tier, want) in [(Tier::C16, Color::Reset), (Tier::C256, Color::Indexed(246))] {
        let options = Options {
            tier,
            theme: ThemeName::Dark,
            ..Options::default()
        };
        let look = bots_tui::style::Theme::new(&options).look();
        assert_eq!(
            look.role(|roles| roles.row_closed).fg,
            Some(want),
            "{tier:?}"
        );
        assert_eq!(
            look.role(|roles| roles.mark_stopped).fg,
            Some(want),
            "{tier:?}"
        );
    }
}

/// The light theme draws its accent and its working mark in blue and a stale reading in magenta.
#[test]
fn tx_17_light_takes_blue_for_accent_and_working_and_magenta_for_stale() {
    let options = Options {
        theme: ThemeName::Light,
        ..Options::default()
    };
    let look = bots_tui::style::Theme::new(&options).look();
    assert_eq!(
        look.role(|roles| roles.pane_rule_focus).fg,
        Some(Color::Blue)
    );
    assert_eq!(look.role(|roles| roles.mark_working).fg, Some(Color::Blue));
    assert_eq!(look.role(|roles| roles.flag_stale).fg, Some(Color::Magenta));
}

/// `--theme mono` and a Mono picked from the list each draw every cell without a colour.
#[test]
fn tx_17_the_mono_theme_draws_no_colour() {
    let mono = Options {
        tier: Tier::Rgb,
        theme: ThemeName::Mono,
        ..Options::default()
    };
    let rich = Options {
        tier: Tier::Rgb,
        ..Options::default()
    };
    for tab in [Tab::Activity, Tab::Chat] {
        let state = themed_state(tab);
        assert!(colours(&themed_buffer(&state, &mono))
            .iter()
            .all(|colour| *colour == Color::Reset));
        let mut picked = themed_state(tab);
        picked.theme = Some(ThemeName::Mono);
        assert!(colours(&themed_buffer(&picked, &rich))
            .iter()
            .all(|colour| *colour == Color::Reset));
        assert!(colours(&themed_buffer(&state, &rich))
            .iter()
            .any(|colour| *colour != Color::Reset));
    }
}

/// The open theme list takes its rows from the pane above it, so the pane ends where the list
/// starts.
#[test]
fn tx_17_the_open_list_takes_its_rows_from_the_pane() {
    let mut state = themed_state(Tab::Activity);
    let main = ratatui::layout::Rect::new(0, 1, 80, 20);
    assert_eq!(bots_tui::layout::palette::pane(&state, main).height, 20);
    press(&mut state, ThemeKey::Alt('t'));
    let list = bots_tui::layout::palette::themes(&state, main);
    let pane = bots_tui::layout::palette::pane(&state, main);
    assert!(pane.height < 20, "the pane kept every row");
    assert_eq!(pane.y + pane.height, list.y);
}

/// `Ctrl+D` in the theme list is the exit key, so a second press quits.
#[test]
fn tx_17_ctrl_d_twice_in_the_list_quits() {
    let mut state = themed_state(Tab::Activity);
    press(&mut state, ThemeKey::Alt('t'));
    assert!(state.themes.is_some());
    let first = bots_tui::update::update(&mut state, Msg::Key(ThemeKey::Ctrl('d')));
    assert!(!first
        .iter()
        .any(|effect| matches!(effect, bots_tui::state::Effect::Quit { .. })));
    let second = bots_tui::update::update(&mut state, Msg::Key(ThemeKey::Ctrl('d')));
    assert!(second
        .iter()
        .any(|effect| matches!(effect, bots_tui::state::Effect::Quit { .. })));
}
