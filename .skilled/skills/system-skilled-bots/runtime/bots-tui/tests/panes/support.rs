// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Test Support
// ───────────────────────────────────────────────────────────────────

//! The shared helpers the pane tests build their states and compare their frames with.

// Not every test group calls every helper, so the unused ones are allowed.
#![allow(dead_code)]

use ratatui::backend::TestBackend;
use ratatui::Terminal;
use unicode_width::UnicodeWidthStr;

use super::common::frames;
use bots_tui::ids::{Surface, Tab};
use bots_tui::keys::Key;
use bots_tui::layout::frame::{bands, split_body};
use bots_tui::model::{
    parse_utc, ActivityGroup, ActivityPayload, InboxItem, InboxPayload, Routine, RoutinesPayload,
    RunState, StatusPayload, Transcript,
};
use bots_tui::screens;
use bots_tui::state::{AnswerOk, FailKind, Msg, Payload, Read, ReadError, Scope, Size, State};
use bots_tui::style::Theme;
use bots_tui::update::answers::on_answered;
use bots_tui::update::reads::on_fetched;
use bots_tui::update::update;
use bots_tui::Options;

/// The instant every fixture is written against.
pub const NOW: &str = "2026-11-25T21:14:04.000Z";

/// The instant every fixture is written against, parsed so a bad literal fails loudly.
pub fn now() -> i64 {
    parse_utc(NOW).expect("the fixture instant parses")
}

/// The activity fixture, parsed from the payload the runtime prints.
pub fn activity_fixture() -> Vec<ActivityGroup> {
    let payload: ActivityPayload =
        serde_json::from_str(include_str!("../fixtures/payloads/activity.json"))
            .expect("the activity fixture parses");
    payload.groups
}

/// The inbox fixture, parsed from the payload the runtime prints.
pub fn inbox_fixture() -> Vec<InboxItem> {
    let payload: InboxPayload =
        serde_json::from_str(include_str!("../fixtures/payloads/inbox.json"))
            .expect("the inbox fixture parses");
    payload.items
}

/// The routines fixture, parsed from the payload the runtime prints.
pub fn routines_fixture() -> Vec<Routine> {
    let payload: RoutinesPayload =
        serde_json::from_str(include_str!("../fixtures/payloads/routines.json"))
            .expect("the routines fixture parses");
    payload.routines
}

/// The status fixture, parsed from the payload the runtime prints.
pub fn status_fixture() -> StatusPayload {
    serde_json::from_str(include_str!("../fixtures/payloads/status.json"))
        .expect("the status fixture parses")
}

/// The chat transcript fixture, parsed from the payload the runtime prints.
pub fn chat_fixture() -> Transcript {
    serde_json::from_str(include_str!("../fixtures/payloads/chat-transcript.json"))
        .expect("the chat transcript fixture parses")
}

/// The activity fixture without the two rows the mockup leaves out of its stale frame.
pub fn eight() -> Vec<ActivityGroup> {
    let mut groups = activity_fixture();
    for group in &mut groups {
        group.rows.retain(|row| {
            !(row.bot_id == "nightly-report"
                && matches!(row.state, RunState::Scheduled | RunState::Recurring))
        });
    }
    groups
}

/// The surface a payload belongs to.
pub fn surface_of(payload: &Payload) -> Surface {
    match payload {
        Payload::Status(_) => Surface::Status,
        Payload::Activity(_) => Surface::Activity,
        Payload::Inbox(_) => Surface::Inbox,
        Payload::Routines(_) => Surface::Routines,
        Payload::Chat(_) => Surface::Chat,
        Payload::Conversations(_) => Surface::Chat,
    }
}

/// Adds one to a surface's generation and returns it, so the reply is the newest one.
pub fn bump(state: &mut State, surface: Surface) -> u64 {
    let generation = match surface {
        Surface::Status => &mut state.status.generation,
        Surface::Activity => &mut state.activity.generation,
        Surface::Inbox => &mut state.inbox.generation,
        Surface::Routines => &mut state.routines.generation,
        Surface::Chat => &mut state.chat.generation,
    };
    *generation += 1;
    *generation
}

/// A state at one size on one tab, with the status fixture landed.
pub fn base(cols: u16, rows: u16, tab: Tab) -> State {
    let mut state = State {
        size: Size { cols, rows },
        now: now(),
        active_tab: tab,
        ..State::default()
    };
    land(&mut state, Payload::Status(status_fixture()));
    state
}

/// Lands one payload on the surface its variant names.
pub fn land(state: &mut State, payload: Payload) {
    let surface = surface_of(&payload);
    let generation = bump(state, surface);
    on_fetched(
        state,
        surface,
        generation,
        Ok(Read {
            payload,
            warning: None,
        }),
    );
}

/// Fails one surface with the line its verb prints when the index is locked.
pub fn fail(state: &mut State, surface: Surface) {
    let verb = match surface {
        Surface::Status => "status",
        Surface::Activity => "activity",
        Surface::Inbox => "inbox",
        Surface::Routines => "routines",
        Surface::Chat => "chat --transcript",
    };
    let generation = bump(state, surface);
    on_fetched(
        state,
        surface,
        generation,
        Err(ReadError {
            kind: FailKind::Exit(1),
            line: format!("bots: {verb} --json exited 1: index locked"),
        }),
    );
}

/// Lands a payload, then fails the same surface later, so the rows stay and the pane is stale.
pub fn land_stale(state: &mut State, payload: Payload) {
    let surface = surface_of(&payload);
    state.now = now() - 150_000;
    land(state, payload);
    state.now = now();
    fail(state, surface);
}

/// The sixteen mockup frames the pane tests compare against.
pub const PANE_FRAMES: [&str; 16] = [
    "Shell, Activity tab, rows",
    "Shell, Inbox tab, open and expired items",
    "Shell, Routines tab, rows",
    "Activity, loading",
    "Activity, empty",
    "Activity, stale with the rows kept",
    "Activity, error with no rows",
    "Inbox, loading",
    "Inbox, empty, banner hidden",
    "Inbox, stale with the rows kept",
    "Inbox, error with no rows",
    "Routines, loading",
    "Routines, empty",
    "Routines, stale with the rows kept",
    "Routines, error with no rows",
    "Inbox, answered row",
];

/// Presses one key through the reducer, as the event loop does.
pub fn press(state: &mut State, key: Key) {
    update(state, Msg::Key(key));
}

/// The state one mockup frame is drawn from.
pub fn frame_state(heading: &str, cols: u16, rows: u16) -> State {
    match heading {
        "Shell, Activity tab, rows" => {
            let mut state = base(cols, rows, Tab::Activity);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            land(&mut state, Payload::Activity(activity_fixture()));
            state
        }
        "Shell, Inbox tab, open and expired items" => {
            let mut state = base(cols, rows, Tab::Inbox);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            state
        }
        "Shell, Routines tab, rows" => {
            let mut state = base(cols, rows, Tab::Routines);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            land(&mut state, Payload::Routines(routines_fixture()));
            state
        }
        "Activity, loading" => {
            let mut state = base(cols, rows, Tab::Activity);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            state
        }
        "Activity, empty" => {
            let mut state = base(cols, rows, Tab::Activity);
            land(&mut state, Payload::Inbox(Vec::new()));
            land(&mut state, Payload::Activity(Vec::new()));
            state
        }
        "Activity, stale with the rows kept" => {
            let mut state = base(cols, rows, Tab::Activity);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            land_stale(&mut state, Payload::Activity(eight()));
            state
        }
        "Activity, error with no rows" => {
            let mut state = base(cols, rows, Tab::Activity);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            fail(&mut state, Surface::Activity);
            state
        }
        "Inbox, loading" => base(cols, rows, Tab::Inbox),
        "Inbox, empty, banner hidden" => {
            let mut state = base(cols, rows, Tab::Inbox);
            land(&mut state, Payload::Inbox(Vec::new()));
            state
        }
        "Inbox, stale with the rows kept" => {
            let mut state = base(cols, rows, Tab::Inbox);
            land_stale(&mut state, Payload::Inbox(inbox_fixture()));
            state
        }
        "Inbox, error with no rows" => {
            let mut state = base(cols, rows, Tab::Inbox);
            fail(&mut state, Surface::Inbox);
            state
        }
        "Routines, loading" => {
            let mut state = base(cols, rows, Tab::Routines);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            state
        }
        "Routines, empty" => {
            let mut state = base(cols, rows, Tab::Routines);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            land(&mut state, Payload::Routines(Vec::new()));
            state
        }
        "Routines, stale with the rows kept" => {
            let mut state = base(cols, rows, Tab::Routines);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            land_stale(&mut state, Payload::Routines(routines_fixture()));
            state
        }
        "Routines, error with no rows" => {
            let mut state = base(cols, rows, Tab::Routines);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            fail(&mut state, Surface::Routines);
            state
        }
        "Header, status failed, rows kept" => {
            // The rows stay when the status read fails, so the header says so over a whole list.
            let mut state = base(cols, rows, Tab::Activity);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            land(&mut state, Payload::Activity(activity_fixture()));
            fail(&mut state, Surface::Status);
            state
        }
        "Inbox, answered row" => {
            let mut state = base(cols, rows, Tab::Inbox);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            // The running screen reads Activity too, and the column of bots orders the bots by it.
            land(&mut state, Payload::Activity(activity_fixture()));
            let id = inbox_fixture()
                .into_iter()
                .next()
                .map(|item| item.id)
                .unwrap_or_default();
            on_answered(
                &mut state,
                id,
                "approve".to_string(),
                Scope::Once,
                Ok(AnswerOk { warning: None }),
            );
            state
        }
        "Palette and help, filtered" => {
            let mut state = base(cols, rows, Tab::Routines);
            land(&mut state, Payload::Inbox(inbox_fixture()));
            land(&mut state, Payload::Routines(routines_fixture()));
            press(&mut state, Key::Ctrl('p'));
            for c in "able".chars() {
                press(&mut state, Key::Char(c));
            }
            state
        }
        other => panic!("no frame state is built for {other}"),
    }
}

/// Draws the pane body at one size and returns every row's cells and the count draw returned.
pub fn draw_body(state: &State, cols: u16, rows: u16, opts: Options) -> (Vec<String>, usize) {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    let mut count = 0usize;
    terminal
        .draw(|frame| {
            // The pane draws into the rectangle the shell gives it: the body less its margins and,
            // from the sidebar's width, the column of bots.
            let body = split_body(bands(frame.area()).body, state.column_width()).main;
            count = screens::body::draw(frame, body, state, &Theme::new(&opts));
        })
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let drawn = (0..rows)
        .map(|y| (0..cols).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    (drawn, count)
}

/// Draws the whole shell at one size and returns every row's cells.
pub fn draw_frame(state: &State, cols: u16, rows: u16, opts: Options) -> Vec<String> {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, &opts))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    (0..rows)
        .map(|y| (0..cols).map(|x| buffer[(x, y)].symbol()).collect())
        .collect()
}

/// One mockup row the fixtures and the shared rules cannot draw as the mockup does.
pub struct Correction {
    /// The frame the row belongs to.
    pub heading: &'static str,
    /// The frame size the row belongs to.
    pub size: &'static str,
    /// The frame row the correction replaces.
    pub row: usize,
    /// The list side of the corrected row.
    pub left: &'static str,
    /// The detail side of the corrected row.
    pub right: &'static str,
    /// Why the mockup and the drawn row differ.
    pub reason: &'static str,
}

/// The mockup rows the drawn frame corrects.
///
/// The write pass fills every row from the frame the tests draw, so the document and the pane
/// agree everywhere and no row needs a correction. A frame that again draws a row the document
/// cannot carry puts its correction back here.
pub const CORRECTIONS: &[Correction] = &[];

/// The mockup frame with every correction of this heading and size put in place.
pub fn expected_frame(heading: &str, size: &str) -> Vec<String> {
    let mut lines = frames::load_frame(heading, size);
    let cols = size
        .split_once('x')
        .map_or(0usize, |(cols, _)| cols.parse().unwrap_or(0));
    for correction in CORRECTIONS
        .iter()
        .filter(|row| row.heading == heading && row.size == size)
    {
        let mut line = String::from(correction.left);
        if cols >= 120 {
            let width = UnicodeWidthStr::width(correction.left);
            line.push_str(&" ".repeat(72usize.saturating_sub(width)));
            line.push('\u{2502}');
            line.push_str(correction.right);
        }
        let width = UnicodeWidthStr::width(line.as_str());
        line.push_str(&" ".repeat(cols.saturating_sub(width)));
        assert_ne!(
            lines[correction.row], line,
            "the mockup now draws this row, so remove the correction: {heading} at {size} row {}",
            correction.row
        );
        lines[correction.row] = line;
    }
    lines
}

/// Puts the rows one pane comparison is about to read into the mockup, when a run asks for it.
///
/// A row a correction replaces is left out, because the mockup keeps the line the design
/// draws there and the comparison supplies the drawn line itself.
pub fn write_frame(
    heading: &str,
    size: &str,
    drawn: &[String],
    rows: std::ops::RangeInclusive<usize>,
) {
    let written: Vec<usize> = rows
        .filter(|row| {
            !CORRECTIONS.iter().any(|correction| {
                correction.heading == heading && correction.size == size && correction.row == *row
            })
        })
        .collect();
    frames::write_rows("mockups.md", heading, size, drawn, &written);
}

/// Compares the drawn rows against the frame's rows, every cell.
pub fn assert_rows(
    heading: &str,
    size: &str,
    drawn: &[String],
    rows: std::ops::RangeInclusive<usize>,
) {
    // The writer runs first, so a write pass compares against the rows it just wrote.
    write_frame(heading, size, drawn, rows.clone());
    let expected = expected_frame(heading, size);
    for row in rows {
        assert_eq!(drawn[row], expected[row], "{heading} at {size} row {row}");
    }
}

/// Compares the body rows of one frame at both sizes against the mockup.
pub fn assert_body(heading: &str) {
    for (cols, rows) in [(80u16, 24u16), (120u16, 40u16)] {
        let state = frame_state(heading, cols, rows);
        // The whole frame is drawn, so the body rows carry the column of bots beside the pane
        // wherever the size draws one, as the snapshot of the same frame does.
        let drawn = draw_frame(&state, cols, rows, Options::default());
        let size = format!("{cols}x{rows}");
        // The body starts under the tab strip and ends above the status bar.
        assert_rows(heading, &size, &drawn, 1..=usize::from(rows) - 2);
    }
}

/// The text one frame row draws inside the first pane it crosses: everything after that pane's
/// left rule and before its right rule, with the blank column the rule keeps before the text, so a
/// case reads the indent and the words where the pane draws them.
pub fn in_pane(row: &str) -> String {
    // An ASCII frame draws the rule's side as a bar.
    let side = if row.contains('\u{2502}') {
        '\u{2502}'
    } else {
        '|'
    };
    let Some(start) = row.find(side) else {
        return row.trim_end().to_string();
    };
    let rest = &row[start + side.len_utf8()..];
    let inside = match rest.find(side) {
        Some(end) => &rest[..end],
        None => rest,
    };
    inside.trim_end().to_string()
}

/// The text one frame row draws inside the last pane it crosses, the detail beside a list whether
/// or not a column of bots stands before it.
pub fn in_last_pane(row: &str) -> String {
    let trimmed = row.trim_end();
    let Some(close) = trimmed.rfind('\u{2502}') else {
        return String::new();
    };
    let before = &trimmed[..close];
    match before.rfind('\u{2502}') {
        Some(open) => before[open + '\u{2502}'.len_utf8()..]
            .trim_end()
            .to_string(),
        None => String::new(),
    }
}

/// The text one frame row draws inside the second pane it crosses, the detail beside a list.
pub fn in_second_pane(row: &str) -> String {
    let mut seen = 0;
    for (at, c) in row.char_indices() {
        if c == '\u{2502}' {
            seen += 1;
            if seen == 2 {
                return in_pane(&row[at + c.len_utf8()..]);
            }
        }
    }
    String::new()
}
