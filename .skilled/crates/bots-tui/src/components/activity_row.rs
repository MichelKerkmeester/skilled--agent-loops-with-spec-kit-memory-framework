// ───────────────────────────────────────────────────────────────────
// MODULE: Activity Row
// ───────────────────────────────────────────────────────────────────

//! One activity row: the focus mark, the state marker and the three columns.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::components::status_mark::{marker, state_color};
use crate::model::{ActivityGroup, ActivityRow, RunState};
use crate::state::{activity_key, ActivityKey, State};
use crate::style::look::Look;
use crate::text::age::age;
use crate::text::{pad, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The word an activity row draws for its state, with an empty one reading as missing.
pub fn state_word(row: &ActivityRow) -> String {
    let raw = row.state.as_str();
    if raw.is_empty() {
        "missing".to_string()
    } else {
        printable(raw)
    }
}

/// The time column of an activity row.
pub fn activity_time(state: &State, row: &ActivityRow) -> String {
    match row.state {
        RunState::Working => "now".to_string(),
        RunState::Recurring => match row.schedule.as_deref() {
            Some(schedule) => printable(schedule),
            None => age(state.now, &row.at),
        },
        _ => age(state.now, &row.at),
    }
}

/// One activity row line: the focus mark, the state marker and the three columns.
pub fn activity_row_line(
    state: &State,
    look: &Look,
    group: &ActivityGroup,
    row: &ActivityRow,
    selected: Option<&ActivityKey>,
    width: usize,
) -> Line<'static> {
    let is_selected = selected == Some(&activity_key(group, row));
    let mut mark = state_color(look, &row.state);
    let mut text = look.role(|roles| roles.row);
    if is_selected {
        // The selected role carries no ink, so the reverse video sits over the row's own ink and
        // the row still reads without colour.
        let over = look.role(|roles| roles.row_selected);
        mark = mark.patch(over);
        text = text.patch(over);
    }
    let prefix = if is_selected {
        format!("{} ", look.glyph(|glyphs| glyphs.focus_mark))
    } else {
        "  ".to_string()
    };
    let spacing = look.spacing();
    let columns = format!(
        " {}{}{}",
        pad(&printable(&row.bot_id), spacing.bot_column),
        pad(&state_word(row), spacing.activity_state_column),
        activity_time(state, row)
    );
    clip_spans(
        vec![
            Span::styled(prefix, text),
            Span::styled(marker(&row.state, look), mark),
            Span::styled(columns, text),
        ],
        width,
        look.glyph(|glyphs| glyphs.ellipsis),
    )
}
