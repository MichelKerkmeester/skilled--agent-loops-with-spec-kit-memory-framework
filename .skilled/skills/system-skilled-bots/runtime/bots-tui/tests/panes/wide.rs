// ───────────────────────────────────────────────────────────────────
// MODULE: Wide Layout Tests
// ───────────────────────────────────────────────────────────────────

//! The detail text beside the list at a hundred and twenty columns, and the column of bots beside
//! the pane from a hundred and thirty-two.

use ratatui::backend::TestBackend;
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::{BotId, ItemId, Tab};
use bots_tui::keys::Key;
use bots_tui::model::{
    ActivityGroup, ActivityRow, Grant, InboxItem, ItemState, RunState, StatusLastRun,
    StatusPayload, StatusRow,
};
use bots_tui::screens;
use bots_tui::state::{Payload, State};
use bots_tui::style::metrics::SIDEBAR_WIDTH;
use bots_tui::Options;

/// The column the detail text starts in on a body of a hundred and twenty columns.
const DETAIL: usize = 63;

/// The first body row of a frame, the row the pane title draws on.
const FIRST: usize = 2;

/// The last body row of a 40-row frame.
const LAST_WIDE: usize = 36;

/// The last body row of a 24-row frame.
const LAST_NARROW: usize = 20;

/// The glyph a body that frames its two halves sets between them, which no pane body draws and
/// which the column that separates the bots from the pane is drawn with.
const BAR: char = '\u{2502}';

/// Draws the pane body at one size and returns every row's cells.
fn body(state: &State, cols: u16, rows: u16) -> Vec<String> {
    draw_body(state, cols, rows, Options::default()).0
}

/// The drawn body rows up to the last one, each with the frame row it draws on.
fn body_rows<'a>(drawn: &'a [String], last: usize) -> impl Iterator<Item = (usize, &'a str)> + 'a {
    drawn
        .iter()
        .enumerate()
        .take(last.saturating_add(1))
        .skip(FIRST)
        .map(|(y, row)| (y, row.as_str()))
}

/// The detail text of one drawn row, from the column the page starts in.
fn detail(row: &str) -> String {
    row.chars().skip(DETAIL).collect()
}

/// The row whose detail text holds a phrase.
fn page_row(drawn: &[String], phrase: &str) -> Option<usize> {
    body_rows(drawn, LAST_WIDE)
        .find(|(_, row)| detail(row).contains(phrase))
        .map(|(y, _)| y)
}

/// The page draws beside the list from a hundred columns and never below it. A list body sets no
/// rule between the two, and a body with no rows to put a page beside draws none.
#[test]
fn detail_draws_as_a_text_column_at_120() {
    let state = frame_state("Shell, Activity tab, rows", 120, 40);
    let drawn = body(&state, 120, 40);
    assert_eq!(
        detail(&drawn[FIRST]).trim_end(),
        "[H]  hello  \u{25cf} 1 needs you",
        "the page opens on the bot's tile, its id and what it does now"
    );
    for (y, row) in body_rows(&drawn, LAST_WIDE) {
        assert!(!row.contains(BAR), "row {y} holds a rule across the body");
    }

    // A body short of the split keeps the list whole and draws no page.
    let state = frame_state("Shell, Activity tab, rows", 80, 24);
    let drawn = body(&state, 80, 24);
    for (y, row) in body_rows(&drawn, LAST_NARROW) {
        assert!(!row.contains(BAR), "row {y} holds no rule at 80 columns");
        assert!(
            !detail(row).contains("[H]"),
            "row {y} holds a page at 80 columns"
        );
    }

    // A grant reads as the phrase its rung means, so the reader learns why the bot asks.
    let item = InboxItem {
        id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
        bot_id: "hello".to_string(),
        question: "Ship the release?".to_string(),
        state: ItemState::Open,
        at: NOW.to_string(),
        expires_at: NOW.to_string(),
        grants: Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        }),
        ..InboxItem::default()
    };
    let mut state = base(120, 40, Tab::Inbox);
    land(&mut state, Payload::Inbox(vec![item.clone()]));
    let drawn = body(&state, 120, 40);
    let granted =
        page_row(&drawn, "asks because of its kind").expect("the page names why the bot asks");
    assert_eq!(
        detail(&drawn[granted]).trim_end(),
        "send \u{b7} asks because of its kind"
    );

    // An item that carries no grant draws no grant line.
    let mut state = base(120, 40, Tab::Inbox);
    land(
        &mut state,
        Payload::Inbox(vec![InboxItem {
            grants: None,
            ..item
        }]),
    );
    let drawn = body(&state, 120, 40);
    for (y, row) in body_rows(&drawn, LAST_WIDE) {
        assert!(
            !detail(row).contains("asks because"),
            "row {y} names a grant the item does not carry"
        );
    }

    // A page body has no rows to put a page beside, so it draws neither the rule nor the page.
    let heading = "Activity, loading";
    let state = frame_state(heading, 120, 40);
    let drawn = body(&state, 120, 40);
    for (y, row) in body_rows(&drawn, LAST_WIDE) {
        assert!(!row.contains(BAR), "{heading} row {y} holds the rule");
        assert!(
            detail(row).trim().is_empty(),
            "{heading} row {y} holds a page: {:?}",
            detail(row)
        );
    }
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Bots Sidebar
// ───────────────────────────────────────────────────────────────────

// The column of bots beside the pane: the width it arrives at, the rule its lines follow and the
// age of the read a claim about work rests on.

/// The bot every case below lists, and the only bot its status read names.
const BOT: &str = "hello";

/// The first column of the divider that separates the column of bots from the pane, one blank
/// column past the sidebar's last one.
const DIVIDER: usize = 30;

/// The rule row, which is the row the tee joining the divider to the panel above it draws on.
const RULE: usize = 1;

/// The columns of a frame row the column of bots draws in.
const SIDEBAR: usize = SIDEBAR_WIDTH as usize;

/// The tee a light rule draws where the divider rises to it.
const TEE_LIGHT: char = '\u{252c}';

/// The tee the heavy underline of the active tab draws where the divider rises to it.
const TEE_HEAVY: char = '\u{2537}';

/// The glyph of a bot at work, which no read too old to describe the screen may draw.
const WORKING: char = '\u{25d1}';

/// The glyph of a run that failed.
const FAILED: char = '\u{2717}';

/// A last run dispatched seven days before the fixture instant, with the exit a case names.
fn run(class: Option<&str>, reason: Option<&str>) -> StatusLastRun {
    StatusLastRun {
        dispatched_at: Some("2026-11-18T21:14:04.000Z".to_string()),
        exit_reason: reason.map(str::to_string),
        exit_class: class.map(str::to_string),
        ..StatusLastRun::default()
    }
}

/// A state at 140x40 on one tab whose status read names one bot in the `ok` state, carrying the
/// last run a case gives it, with no Inbox item and no Activity read to outrank that run.
fn one_bot(tab: Tab, last_run: Option<StatusLastRun>) -> State {
    let mut state = base(140, 40, tab);
    land(
        &mut state,
        Payload::Status(StatusPayload {
            rows: vec![StatusRow {
                kind: "bot".to_string(),
                bot_id: BOT.to_string(),
                state: "ok".to_string(),
                last_run,
                ..StatusRow::default()
            }],
            ..StatusPayload::default()
        }),
    );
    state
}

/// Lands an Activity read that arrived this long ago and names the bot at work, so a case holds a
/// working row beside a read that may or may not still describe the screen.
fn land_working(state: &mut State, age_ms: i64) {
    let now = state.now;
    state.now = now - age_ms;
    land(
        state,
        Payload::Activity(vec![ActivityGroup {
            id: "working".to_string(),
            title: "Working".to_string(),
            rows: vec![ActivityRow {
                bot_id: BOT.to_string(),
                state: RunState::Working,
                ..ActivityRow::default()
            }],
        }]),
    );
    state.now = now;
}

/// The cells the column of bots draws in one frame row.
fn column(row: &str) -> String {
    row.chars().take(SIDEBAR).collect()
}

/// The cell the rule draws where the divider rises to it, if it draws a tee there at all.
fn tee(drawn: &[String]) -> Option<char> {
    drawn[RULE].chars().nth(DIVIDER)
}

/// The two lines the only bot draws, each read from the column's own cells and cut where its text
/// ends, so a case reads the words rather than the padding behind them.
fn bot_lines(drawn: &[String]) -> (String, String) {
    let first = (FIRST..=LAST_WIDE)
        .find(|y| column(&drawn[*y]).contains(BOT))
        .unwrap_or_else(|| panic!("the column draws {BOT}: {:?}", &drawn[FIRST..=LAST_WIDE]));
    (
        column(&drawn[first]).trim_end().to_string(),
        column(&drawn[first + 1]).trim_end().to_string(),
    )
}

/// The column of bots arrives at the width the key logic measures, so a frame one column narrower
/// keeps its pane whole while a wider one gives up its left columns to the bots. The column takes
/// no key of its own, and a status read that names no bot leaves the body whole, so a screen that
/// never heard of a bot draws exactly the frame it drew before the column existed.
#[test]
fn vr_14_sidebar_draws_from_132_columns_and_takes_no_key() {
    let bots = status_fixture()
        .rows
        .iter()
        .filter(|row| row.kind == "bot")
        .count();
    assert_eq!(bots, 4, "the status fixture lists four bots");

    // One column below the width the state measures at, the pane keeps every column of the body.
    let narrow = frame_state("Shell, Activity tab, rows", 131, 40);
    assert!(!narrow.sidebar(), "131 columns draws no column of bots");
    let drawn = draw_frame(&narrow, 131, 40, Options::default());
    assert!(
        !drawn[FIRST].starts_with(" Bots"),
        "131 columns draws the count: {:?}",
        drawn[FIRST]
    );
    for (y, row) in body_rows(&drawn, LAST_WIDE) {
        assert_ne!(
            row.chars().nth(DIVIDER),
            Some(BAR),
            "row {y} holds a divider one column below the width the column arrives at"
        );
    }

    // From that width the column draws the count, the divider on every body row and the tee that
    // joins the divider to the panel above it.
    for cols in [132u16, 140] {
        let state = frame_state("Shell, Activity tab, rows", cols, 40);
        assert!(state.sidebar(), "{cols} columns draws the column of bots");
        let drawn = draw_frame(&state, cols, 40, Options::default());
        assert!(
            drawn[FIRST].starts_with(&format!(" Bots {bots}")),
            "the first body row at {cols} columns names the count: {:?}",
            drawn[FIRST]
        );
        for (y, row) in body_rows(&drawn, LAST_WIDE) {
            assert_eq!(
                row.chars().nth(DIVIDER),
                Some(BAR),
                "the divider of row {y} at {cols} columns: {row:?}"
            );
        }
        assert!(
            matches!(tee(&drawn), Some(TEE_LIGHT | TEE_HEAVY)),
            "the rule at {cols} columns draws no tee where the divider rises to it: {:?}",
            drawn[RULE]
        );
    }

    // A Down press acts on the main pane alone, so it selects the row it selected while the pane
    // still held the whole body.
    let mut plain = frame_state("Shell, Activity tab, rows", 120, 40);
    press(&mut plain, Key::Down);
    let selected = plain.activity_view.selected.clone();
    assert!(
        selected.is_some(),
        "the fixture selects a row at 120 columns"
    );
    for cols in [131u16, 132, 140] {
        let mut state = frame_state("Shell, Activity tab, rows", cols, 40);
        press(&mut state, Key::Down);
        assert_eq!(
            state.activity_view.selected, selected,
            "the Down key lands on another row at {cols} columns"
        );
    }

    // A status read that names no bot draws no column, so the body stays whole at any width.
    let mut bare = base(140, 40, Tab::Activity);
    land(
        &mut bare,
        Payload::Status(StatusPayload {
            rows: vec![StatusRow {
                kind: "needs-you".to_string(),
                ..StatusRow::default()
            }],
            ..StatusPayload::default()
        }),
    );
    assert!(!bare.sidebar(), "a status read with no bot draws no column");
    let drawn = draw_frame(&bare, 140, 40, Options::default());
    assert!(
        !drawn[FIRST].starts_with(" Bots"),
        "a status read with no bot draws the count: {:?}",
        drawn[FIRST]
    );
    for (y, row) in body_rows(&drawn, LAST_WIDE) {
        assert_ne!(
            row.chars().nth(DIVIDER),
            Some(BAR),
            "row {y} holds a divider with no bot in the status read: {row:?}"
        );
    }
    assert!(
        !matches!(tee(&drawn), Some(TEE_LIGHT | TEE_HEAVY)),
        "the rule joins a divider the body never draws: {:?}",
        drawn[RULE]
    );
}

/// A bot's second line says the first thing that holds for it, so a failed run, a parked run, an
/// ended run and a bot that never ran each read as their own words, and an exit that failed is
/// never dressed as an ending.
#[test]
fn vr_14_sidebar_line_follows_the_first_rule_that_applies() {
    // Every exit that fails says so in the glyph and the words of a failed run.
    for (class, reason) in [
        (Some("author"), Some("denied")),
        (Some("environment"), Some("error")),
        (Some("hub"), None),
        (Some("budget"), None),
        (Some("operator"), Some("crashed")),
    ] {
        let state = one_bot(Tab::Activity, Some(run(class, reason)));
        let drawn = draw_frame(&state, 140, 40, Options::default());
        let (first, second) = bot_lines(&drawn);
        assert_eq!(
            first,
            format!(" [H] {BOT}"),
            "the first line for the exit {class:?} and {reason:?}"
        );
        assert_eq!(
            second,
            format!("     {FAILED} Run failed 7d ago"),
            "the second line for the exit {class:?} and {reason:?}"
        );
    }

    // A parked run and a run the payload gives no class have not failed, so they ended.
    for (class, reason) in [
        (Some("operator"), Some("awaiting-decision")),
        (None, Some("disabled")),
        (None, None),
    ] {
        let state = one_bot(Tab::Activity, Some(run(class, reason)));
        let drawn = draw_frame(&state, 140, 40, Options::default());
        let (first, second) = bot_lines(&drawn);
        assert_eq!(
            first,
            format!(" [H] {BOT}"),
            "the first line for the exit {class:?} and {reason:?}"
        );
        assert_eq!(
            second, "     Run ended 7d ago",
            "the second line for the exit {class:?} and {reason:?}"
        );
    }

    // A bot that has recorded no run says so, rather than leaving the line blank.
    let state = one_bot(Tab::Activity, None);
    let drawn = draw_frame(&state, 140, 40, Options::default());
    assert_eq!(
        bot_lines(&drawn).1,
        "     No run yet",
        "the second line of a bot with no run"
    );
}

/// The column says a bot works only from an Activity read fresh enough to describe the screen, so
/// a read past that window and a screen that never read leave the bot's last run in the past, on
/// every tab drawn beside it.
#[test]
fn vr_14_sidebar_never_claims_work_from_an_old_read() {
    for tab in [Tab::Inbox, Tab::Routines, Tab::Chat] {
        for (age, read) in [(Some(31_000i64), "31s old"), (None, "missing")] {
            let mut state = one_bot(tab, Some(run(None, None)));
            if let Some(age) = age {
                land_working(&mut state, age);
            }
            let drawn = draw_frame(&state, 140, 40, Options::default());
            for (y, row) in body_rows(&drawn, LAST_WIDE) {
                let line = column(row);
                assert!(
                    !line.contains(WORKING),
                    "the {read} Activity read draws a working mark on {tab:?} row {y}: {line:?}"
                );
                assert!(
                    !line.contains("Working"),
                    "the {read} Activity read says Working on {tab:?} row {y}: {line:?}"
                );
            }
            assert_eq!(
                bot_lines(&drawn).1,
                "     Run ended 7d ago",
                "the {read} Activity read leaves the last run on {tab:?}"
            );
        }

        // A read inside the window is the one the column trusts, so the bot draws at work.
        let mut fresh = one_bot(tab, Some(run(None, None)));
        land_working(&mut fresh, 29_000);
        let drawn = draw_frame(&fresh, 140, 40, Options::default());
        assert_eq!(
            bot_lines(&drawn).1,
            format!("     {WORKING} Working"),
            "a fresh Activity read says the bot works on {tab:?}"
        );
    }
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Phone Grids
// ───────────────────────────────────────────────────────────────────

// The portrait and landscape phone frames: the four detail lines a narrow tall list body docks
// under a rule, the screens a short frame must draw without cutting a key, and the frame a redraw
// leaves behind after the terminal changes size.

/// The columns of the portrait phone frame the docked detail is measured in.
const PORTRAIT_COLS: u16 = 46;

/// The rows of the portrait phone frame.
const PORTRAIT_ROWS: u16 = 36;

/// The rows a phone keyboard leaves visible at the bottom of the portrait frame.
const KEYBOARD_ROWS: usize = 16;

/// The columns of the landscape phone frame.
const LANDSCAPE_COLS: u16 = 92;

/// The rows of the landscape phone frame, which is too short to spare the rows a dock takes.
const LANDSCAPE_ROWS: u16 = 12;

/// The columns a docked line and the rule above it draw in: the pane's width less one column at
/// each side.
const DOCKED_COLUMNS: usize = PORTRAIT_COLS as usize - 2;

/// The glyph of the rule the dock draws above its four lines.
const DOCK_RULE: char = '\u{2500}';

/// The dot between two facts of one line, which the frame's own fixtures read.
const SEPARATOR: char = '\u{b7}';

/// The glyph a line cut at its width ends on.
const ELLIPSIS: char = '\u{2026}';

/// The row of a drawn frame whose whole text is a phrase, with the padding trimmed off both ends.
fn row_of(drawn: &[String], phrase: &str) -> Option<usize> {
    drawn.iter().position(|row| row.trim() == phrase)
}

/// Both key lines of a drawn frame hold whole labels and end no label on an ellipsis, so a phone
/// reader never loses a key to a line that was cut to fit.
fn assert_whole_footer(drawn: &[String], rows: u16, first_label: &str, second_label: &str) {
    let first = usize::from(rows) - 2;
    for (y, row) in drawn.iter().enumerate().skip(first) {
        assert!(
            !row.contains(ELLIPSIS),
            "the key line on row {y} cuts a label: {row:?}"
        );
    }
    assert!(
        drawn[first].contains(first_label),
        "the first key line lost its label {first_label:?}: {:?}",
        drawn[first]
    );
    assert!(
        drawn[first + 1].contains(second_label),
        "the second key line lost its label {second_label:?}: {:?}",
        drawn[first + 1]
    );
}

/// The bottom sixteen rows of the portrait frame, which is what a phone shows with its keyboard
/// open, hold the selected row with its docked detail on the three list tabs, the composer and the
/// newest reply's facts on Chat, the first reply of an open approval and the title of an empty
/// Activity page.
#[test]
fn vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows() {
    let opts = Options::default();
    let (cols, rows) = (PORTRAIT_COLS, PORTRAIT_ROWS);
    let first_kept = usize::from(rows) - KEYBOARD_ROWS;
    let dock_rule = DOCK_RULE.to_string().repeat(DOCKED_COLUMNS);

    // Each list tab docks the selected row's first line under one rule, and both stand inside the
    // rows a keyboard leaves alone.
    for (heading, head) in [
        (
            "Shell, Activity tab, rows",
            format!("hello  needs you {SEPARATOR} 2m ago"),
        ),
        (
            "Shell, Inbox tab, open and expired items",
            "hello  Wants your approval".to_string(),
        ),
        ("Shell, Routines tab, rows", "digest  every 6h".to_string()),
    ] {
        let state = frame_state(heading, cols, rows);
        let drawn = draw_frame(&state, cols, rows, opts);
        let line = row_of(&drawn, &head)
            .unwrap_or_else(|| panic!("{heading} docks no \"{head}\": {drawn:?}"));
        assert!(
            line >= first_kept,
            "{heading} docks \"{head}\" on row {line}, above the rows a keyboard leaves"
        );
        assert_eq!(
            drawn[line - 1].trim(),
            dock_rule,
            "{heading} draws no rule over its docked line: {:?}",
            drawn[line - 1]
        );
    }

    // Chat keeps its composer and the newest reply's facts line in the same rows, because a reply
    // the reader cannot reach is worse than a transcript that scrolls.
    let mut chat = base(cols, rows, Tab::Chat);
    chat.chat_view.bot = Some(BotId("hello".to_string()));
    land(&mut chat, Payload::Inbox(inbox_fixture()));
    land(&mut chat, Payload::Chat(chat_fixture()));
    let drawn = draw_frame(&chat, cols, rows, opts);
    let composer = drawn
        .iter()
        .position(|row| row.contains("Enter to type"))
        .expect("the chat draws no composer");
    assert!(
        composer >= first_kept,
        "the composer stands on row {composer}, above the rows a keyboard leaves"
    );
    let newest = drawn
        .iter()
        .position(|row| row.contains("Two threads wait on you"))
        .expect("the chat draws no newest reply");
    assert!(
        newest + 1 >= first_kept,
        "the newest reply's facts stand on row {}, above the rows a keyboard leaves",
        newest + 1
    );

    // An open approval draws its first reply in the same rows, so the key that sends it is never
    // hidden behind the keyboard.
    let mut approval = base(cols, rows, Tab::Inbox);
    land(&mut approval, Payload::Inbox(inbox_fixture()));
    press(&mut approval, Key::Enter);
    assert!(
        approval.overlay.is_some(),
        "the Enter key opens no approval"
    );
    let drawn = draw_frame(&approval, cols, rows, opts);
    let reply = drawn
        .iter()
        .position(|row| row.contains("1. Approve once"))
        .expect("the approval draws no first reply");
    assert!(
        reply >= first_kept,
        "the approval's first reply stands on row {reply}, above the rows a keyboard leaves"
    );

    // An empty Activity page names itself, so a phone with no rows to show says why.
    let empty = frame_state("Activity, empty", cols, rows);
    let drawn = draw_frame(&empty, cols, rows, opts);
    assert!(
        row_of(&drawn, "No items yet").is_some(),
        "the empty Activity page names nothing: {drawn:?}"
    );
}

/// At 92x12 every screen draws without cutting a key: no list tab docks its detail, the chat
/// composer is one bare row, the approval drops the title its question already says and both key
/// lines keep whole labels.
#[test]
fn vr_15_landscape_draws_every_screen_without_a_cut_key() {
    let opts = Options::default();
    let (cols, rows) = (LANDSCAPE_COLS, LANDSCAPE_ROWS);
    let last_body = usize::from(rows) - 4;

    // A body of seven rows is too short to spare the six a dock takes, so no row is a rule and no
    // row holds a docked first line.
    for (heading, head) in [
        (
            "Shell, Activity tab, rows",
            format!("hello  needs you {SEPARATOR} 2m ago"),
        ),
        (
            "Shell, Inbox tab, open and expired items",
            "hello  Wants your approval".to_string(),
        ),
        ("Shell, Routines tab, rows", "digest  every 6h".to_string()),
    ] {
        let state = frame_state(heading, cols, rows);
        let drawn = draw_frame(&state, cols, rows, opts);
        for (y, row) in drawn.iter().enumerate().take(last_body + 1).skip(2) {
            assert!(
                !row.contains(DOCK_RULE),
                "{heading} draws a dock rule on body row {y}: {row:?}"
            );
        }
        assert!(
            row_of(&drawn, &head).is_none(),
            "{heading} docks \"{head}\" in a frame too short for a dock"
        );
        assert_whole_footer(&drawn, rows, "Alt+1..4 tabs", "? help");
    }

    // The chat composer takes the body's last row alone, with no rule above it and no caption.
    let mut chat = base(cols, rows, Tab::Chat);
    chat.chat_view.bot = Some(BotId("hello".to_string()));
    land(&mut chat, Payload::Inbox(inbox_fixture()));
    land(&mut chat, Payload::Chat(chat_fixture()));
    let drawn = draw_frame(&chat, cols, rows, opts);
    let composer = drawn
        .iter()
        .position(|row| row.contains("Enter to type"))
        .expect("the chat draws no composer");
    assert_eq!(
        composer, last_body,
        "the composer is not the body's one bare row: {composer} of {last_body}"
    );
    for (y, row) in drawn.iter().enumerate().take(last_body + 1).skip(2) {
        assert!(
            !row.contains(DOCK_RULE),
            "the chat draws a rule over its bare composer on row {y}: {row:?}"
        );
    }
    assert_whole_footer(&drawn, rows, "Alt+1..4 tabs", "? help");

    // A panel this short drops its title, because the question and its facts already say the shape
    // of the ask, and the replies it keeps still reach the reader.
    let mut approval = base(cols, rows, Tab::Inbox);
    land(&mut approval, Payload::Inbox(inbox_fixture()));
    press(&mut approval, Key::Enter);
    assert!(
        approval.overlay.is_some(),
        "the Enter key opens no approval"
    );
    let drawn = draw_frame(&approval, cols, rows, opts);
    assert!(
        !drawn.iter().any(|row| row.contains("Permission needed")),
        "the approval keeps a title line a 12-row frame cannot hold: {drawn:?}"
    );
    assert!(
        drawn.iter().any(|row| row.contains("Ship the release?")),
        "the approval draws no question: {drawn:?}"
    );
    assert!(
        drawn.iter().any(|row| row.contains("1. Approve once")),
        "the approval draws no first reply: {drawn:?}"
    );
    assert_whole_footer(&drawn, rows, "\u{2191}\u{2193} move", "Enter pick");

    // An empty page still names itself in the landscape frame.
    let empty = frame_state("Activity, empty", cols, rows);
    let drawn = draw_frame(&empty, cols, rows, opts);
    assert!(
        row_of(&drawn, "No items yet").is_some(),
        "the empty Activity page names nothing: {drawn:?}"
    );
    assert_whole_footer(&drawn, rows, "Alt+1..4 tabs", "? help");
}

/// Draws one state into a terminal the case owns and returns every row's cells, so a case can
/// redraw the same backend at another size.
fn draw_into(terminal: &mut Terminal<TestBackend>, state: &State, opts: &Options) -> Vec<String> {
    terminal
        .backend_mut()
        .resize(state.size.cols, state.size.rows);
    terminal
        .draw(|frame| screens::draw(frame, state, opts))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let area = buffer.area;
    (area.y..area.bottom())
        .map(|y| {
            (area.x..area.right())
                .map(|x| buffer[(x, y)].symbol())
                .collect()
        })
        .collect()
}

/// A redraw after the frame changes size paints every cell again, so the screen that returns to
/// the portrait size draws exactly what a fresh draw of that size draws and no cell of the wider
/// frame survives the turn.
#[test]
fn vr_15_a_turn_redraws_the_whole_frame() {
    let opts = Options::default();
    let at = |cols: u16, rows: u16| {
        let mut state = base(cols, rows, Tab::Activity);
        land(&mut state, Payload::Inbox(inbox_fixture()));
        land(&mut state, Payload::Activity(activity_fixture()));
        state
    };
    let mut turn = Terminal::new(TestBackend::new(PORTRAIT_COLS, PORTRAIT_ROWS))
        .expect("the test terminal opens");
    let first = draw_into(&mut turn, &at(PORTRAIT_COLS, PORTRAIT_ROWS), &opts);
    let landscape = draw_into(&mut turn, &at(LANDSCAPE_COLS, LANDSCAPE_ROWS), &opts);
    assert_ne!(
        first, landscape,
        "the landscape frame draws the portrait frame"
    );
    let again = draw_into(&mut turn, &at(PORTRAIT_COLS, PORTRAIT_ROWS), &opts);
    let fresh = draw_frame(
        &at(PORTRAIT_COLS, PORTRAIT_ROWS),
        PORTRAIT_COLS,
        PORTRAIT_ROWS,
        opts,
    );
    assert_eq!(
        again, fresh,
        "the frame a turn redraws differs from a fresh one"
    );
}
