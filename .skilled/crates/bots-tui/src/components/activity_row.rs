// ───────────────────────────────────────────────────────────────────
// MODULE: Activity Row
// ───────────────────────────────────────────────────────────────────

//! One activity row: the focus mark, the state marker and the three columns.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::components::status_mark::state_color;
use crate::model::{ActivityGroup, ActivityRow, RunState};
use crate::state::{activity_key, ActivityKey, State};
use crate::text::age::age;
use crate::text::{pad, printable};
use crate::theme::Theme;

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
    theme: &Theme,
    group: &ActivityGroup,
    row: &ActivityRow,
    selected: Option<&ActivityKey>,
    width: usize,
) -> Line<'static> {
    let colors = theme.colors();
    let is_selected = selected == Some(&activity_key(group, row));
    let mut mark = Style::default().fg(state_color(&colors, &row.state));
    let mut text = Style::default();
    if is_selected {
        // The reverse video sits on top of the mark, so the row still reads without colour.
        mark = mark.add_modifier(Modifier::REVERSED);
        text = text.add_modifier(Modifier::REVERSED);
    }
    let prefix = if is_selected {
        format!("{} ", theme.focus_mark())
    } else {
        "  ".to_string()
    };
    let columns = format!(
        " {}{}{}",
        pad(&printable(&row.bot_id), 17),
        pad(&state_word(row), 12),
        activity_time(state, row)
    );
    clip_spans(
        vec![
            Span::styled(prefix, text),
            Span::styled(theme.marker(&row.state), mark),
            Span::styled(columns, text),
        ],
        width,
        theme.ascii,
    )
}
