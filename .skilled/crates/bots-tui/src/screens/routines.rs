// ───────────────────────────────────────────────────────────────────
// MODULE: Routines Screen
// ───────────────────────────────────────────────────────────────────

//! Draws the routines pane: its title, its visible routine lines and its detail column.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::components::detail_block::routines_detail;
use crate::components::empty_state::{filter_miss_body, routines_empty_body};
use crate::components::error_body::error_body;
use crate::components::loading::loading_body;
use crate::components::pane_frame::{Body, Pane};
use crate::components::pane_title::{filtered_title, stale_title};
use crate::components::routine_row::routine_line;
use crate::layout::palette::window_start;
use crate::layout::pane::geometry;
use crate::state::{PaneState, State, Tab};
use crate::style::metrics::{DETAIL_WIDTH, ROUTINE_LINES};
use crate::text::{clip, count};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The routines pane.
const ROUTINES: Pane = Pane {
    name: "Routines",
    verb: "routines",
};

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Builds the routines pane's body for whichever state its remote derives.
pub fn routines_pane(state: &State, theme: &Theme, area: Rect) -> Body {
    let pane = ROUTINES;
    let routines = &state.routines.rows;
    let filter = crate::state::tab_filter(state, Tab::Routines);
    let title = filtered_title(
        &format!(
            "{} \u{b7} {}",
            pane.name,
            count(routines.len(), "routine", "routines")
        ),
        filter,
        &theme.look(),
    );
    let stale = filtered_title(
        &stale_title(state, &pane, state.routines.last_ok_at, &theme.look()),
        filter,
        &theme.look(),
    );
    // A filter that keeps no routine says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && routines.is_empty();
    match state.routines.pane_state() {
        PaneState::Loading => loading_body(&theme.look(), area, &pane),
        PaneState::Error => error_body(&theme.look(), area, &pane, state.routines.error.as_deref()),
        PaneState::Empty if miss => filter_miss_body(&theme.look(), area, &title, filter),
        PaneState::Empty => routines_empty_body(&theme.look(), area, pane.name),
        PaneState::Rows => routines_body(state, theme, area, &title),
        PaneState::Stale if miss => filter_miss_body(&theme.look(), area, &stale, filter),
        PaneState::Stale if routines.is_empty() => routines_empty_body(&theme.look(), area, &stale),
        PaneState::Stale => routines_body(state, theme, area, &stale),
    }
}

/// Builds the routines pane's visible routine lines and its detail column under the given title.
fn routines_body(state: &State, theme: &Theme, area: Rect, title: &str) -> Body {
    let g = geometry(area);
    let ascii = theme.ascii;
    let routines = &state.routines.rows;
    let selected = state.routines_view.selected.as_ref();
    let selected_line = selected
        .and_then(|key| routines.iter().position(|routine| &routine.bot_id == key))
        .map_or(0, |index| index * ROUTINE_LINES);
    let start = window_start(selected_line, state.routines_view.scroll, g.visible);
    let total = routines.len() * ROUTINE_LINES;
    let end = start.saturating_add(g.visible).min(total);

    // Only the lines inside the window are built, so a long list costs the same as a short one.
    let mut lines: Vec<Line<'static>> = Vec::new();
    for line_no in start..end {
        let Some(routine) = routines.get(line_no / ROUTINE_LINES) else {
            continue;
        };
        lines.push(routine_line(
            &theme.look(),
            routine,
            line_no % ROUTINE_LINES,
            selected,
            g.width,
        ));
    }

    let detail =
        match selected.and_then(|key| routines.iter().find(|routine| &routine.bot_id == key)) {
            Some(routine) => routines_detail(routine, DETAIL_WIDTH, &theme.look()),
            None => Vec::new(),
        };
    Body {
        title: Line::from(clip(title, g.width, ascii)),
        lines,
        detail,
    }
}
