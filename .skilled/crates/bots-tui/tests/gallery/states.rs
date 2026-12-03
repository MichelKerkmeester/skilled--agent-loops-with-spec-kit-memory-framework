// ───────────────────────────────────────────────────────────────────
// MODULE: State Gallery Entries
// ───────────────────────────────────────────────────────────────────

//! The bodies a pane draws in place of its list: `loading`, `error_body`, `empty_state` and
//! `first_run`.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use bots_tui::components::empty_state::{
    activity_empty_body, filter_miss_body, inbox_empty_body, routines_empty_body, CHAT_EMPTY_NOTE,
    CHAT_ERROR_NOTE, CHAT_NO_BOT, CHAT_NO_BOTS, NO_ROW_SELECTED,
};
use bots_tui::components::error_body::error_body;
use bots_tui::components::first_run::first_run_body;
use bots_tui::components::loading::loading_body;
use bots_tui::components::pane_frame::{paint, Body, Pane};
use bots_tui::model::StatusPayload;
use bots_tui::state::{Payload, Size, State, Tab};
use bots_tui::style::look::Look;
use bots_tui::style::metrics::DETAIL_WIDTH;
use bots_tui::text::clip;

use crate::pane_support;
use crate::Entry;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The pane the loading line and the error body title themselves with, so a reader sees which tab
/// the state belongs to.
const ACTIVITY: Pane = Pane {
    name: "Activity",
    verb: "activity",
};

/// The columns the detail column draws at, so the one line it writes alone is cut where the pane
/// cuts it.
const DETAIL_COLS: u16 = DETAIL_WIDTH as u16;

/// The instant the status index was built at, the same one the status fixture names.
const BUILT_AT: &str = "2026-11-25T21:13:52.000Z";

/// The first line the activity read prints when the index is locked, so the error body has a line
/// to show.
const ERROR_LINE: &str = "bots: activity --json exited 1: index locked";

/// The filter that keeps no row, so the pane says nothing matches it.
const MISS: &str = "zzz";

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// Builds one pane body from the look and the area it draws in, the way a screen builds it.
type Build = Box<dyn Fn(&Look, Rect) -> Body>;

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Every state of the bodies this file owns, one entry per state of each component.
pub fn entries() -> Vec<Entry> {
    vec![
        body_entry(
            "loading",
            "before first read",
            80,
            3,
            Box::new(|look, area| loading_body(look, area, &ACTIVITY)),
        ),
        body_entry(
            "error_body",
            "with a line",
            80,
            5,
            Box::new(|look, area| error_body(look, area, &ACTIVITY, Some(ERROR_LINE))),
        ),
        body_entry(
            "error_body",
            "without a line",
            80,
            5,
            Box::new(|look, area| error_body(look, area, &ACTIVITY, None)),
        ),
        body_entry(
            "empty_state",
            "activity",
            80,
            4,
            Box::new(|look, area| activity_empty_body(look, area, "Activity")),
        ),
        body_entry(
            "empty_state",
            "inbox",
            80,
            4,
            Box::new(|look, area| inbox_empty_body(look, area, "Inbox")),
        ),
        body_entry(
            "empty_state",
            "routines",
            80,
            5,
            Box::new(|look, area| routines_empty_body(look, area, "Routines")),
        ),
        note_entry("empty_state", "no bot", 80, 1, &[CHAT_NO_BOT]),
        note_entry("empty_state", "no bots", 80, 1, &[CHAT_NO_BOTS]),
        // The chat pane writes the one note or the other, so the pair says what it writes before a
        // read fails and after one did.
        note_entry(
            "empty_state",
            "no messages",
            80,
            2,
            &[CHAT_EMPTY_NOTE, CHAT_ERROR_NOTE],
        ),
        body_entry(
            "empty_state",
            "filter miss",
            120,
            3,
            Box::new(|look, area| {
                let separator = look.glyph(|glyphs| glyphs.separator);
                let title = format!(
                    "Activity {separator} 0 groups {separator} 0 rows {separator} filter {MISS}"
                );
                filter_miss_body(look, area, &title, MISS)
            }),
        ),
        note_entry(
            "empty_state",
            "nothing selected",
            DETAIL_COLS,
            1,
            &[NO_ROW_SELECTED],
        ),
        body_entry(
            "first_run",
            "index built",
            80,
            9,
            Box::new(|look, area| first_run_body(&first_run_state(Some(BUILT_AT)), look, area)),
        ),
        body_entry(
            "first_run",
            "index missing",
            80,
            9,
            Box::new(|look, area| first_run_body(&first_run_state(None), look, area)),
        ),
    ]
}

/// One entry whose state is a pane body, painted the way a screen paints it, with no composer and
/// no caret over it.
fn body_entry(
    component: &'static str,
    state: &'static str,
    cols: u16,
    rows: u16,
    build: Build,
) -> Entry {
    Entry {
        component,
        state,
        cols,
        rows,
        draw: Box::new(move |frame, area, look| {
            paint(frame, area, look, build(look, area), None, false);
        }),
    }
}

/// One entry whose state is the text an empty pane writes in place of a row, cut to its area the
/// way the pane cuts it.
fn note_entry(
    component: &'static str,
    state: &'static str,
    cols: u16,
    rows: u16,
    lines: &'static [&'static str],
) -> Entry {
    Entry {
        component,
        state,
        cols,
        rows,
        draw: Box::new(move |frame, area, look| {
            let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
            let width = usize::from(area.width);
            let text: Vec<Line> = lines
                .iter()
                .map(|line| Line::from(clip(line, width, ellipsis)))
                .collect();
            frame.render_widget(Paragraph::new(text), area);
        }),
    }
}

/// A state whose status read landed and names no bot, the one case the first-run page draws, with
/// or without the instant its index was built.
fn first_run_state(built_at: Option<&str>) -> State {
    let mut state = State {
        size: Size { cols: 80, rows: 9 },
        now: pane_support::now(),
        active_tab: Tab::Activity,
        ..State::default()
    };
    pane_support::land(
        &mut state,
        Payload::Status(StatusPayload {
            built_at: built_at.map(str::to_string),
            ..StatusPayload::default()
        }),
    );
    state
}
