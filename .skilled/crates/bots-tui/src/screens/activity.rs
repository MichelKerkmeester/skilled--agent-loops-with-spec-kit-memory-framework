// ───────────────────────────────────────────────────────────────────
// MODULE: Activity Screen
// ───────────────────────────────────────────────────────────────────

//! Draws the activity pane: its title, its visible row lines and its detail column.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::components::activity_row::activity_row_line;
use crate::components::detail_block::activity_detail;
use crate::components::empty_state::{activity_empty_body, filter_miss_body};
use crate::components::error_body::error_body;
use crate::components::group_heading;
use crate::components::loading::loading_body;
use crate::components::pane_frame::{Body, Pane};
use crate::components::pane_title::{filtered_title, stale_title};
use crate::layout::palette::window_start;
use crate::layout::pane::geometry;
use crate::model::{ActivityGroup, ActivityRow};
use crate::state::{activity_key, ActivityKey, PaneState, State, Tab};
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::{clip, count};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The activity pane.
const ACTIVITY: Pane = Pane {
    name: "Activity",
    verb: "activity",
};

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The activity groups that hold at least one row, in payload order.
fn kept_groups(state: &State) -> Vec<&ActivityGroup> {
    state
        .activity
        .rows
        .iter()
        .filter(|group| !group.rows.is_empty())
        .collect()
}

/// Builds the activity pane's body for whichever state its remote derives.
pub fn activity_pane(state: &State, theme: &Theme, area: Rect) -> Body {
    let pane = ACTIVITY;
    let kept = kept_groups(state);
    let rows: usize = kept.iter().map(|group| group.rows.len()).sum();
    let filter = crate::state::tab_filter(state, Tab::Activity);
    let title = filtered_title(
        &format!(
            "{} \u{b7} {} \u{b7} {}",
            pane.name,
            count(kept.len(), "group", "groups"),
            count(rows, "row", "rows")
        ),
        filter,
        &theme.look(),
    );
    let stale = filtered_title(
        &stale_title(state, &pane, state.activity.last_ok_at, &theme.look()),
        filter,
        &theme.look(),
    );
    // A filter that keeps no row says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && rows == 0;
    match state.activity.pane_state() {
        PaneState::Loading => loading_body(&theme.look(), area, &pane),
        PaneState::Error => error_body(&theme.look(), area, &pane, state.activity.error.as_deref()),
        PaneState::Empty if miss => filter_miss_body(&theme.look(), area, &title, filter),
        PaneState::Empty => activity_empty_body(&theme.look(), area, pane.name),
        PaneState::Rows => activity_body(state, theme, area, &title, &kept),
        PaneState::Stale if miss => filter_miss_body(&theme.look(), area, &stale, filter),
        PaneState::Stale if rows == 0 => activity_empty_body(&theme.look(), area, &stale),
        PaneState::Stale => activity_body(state, theme, area, &stale, &kept),
    }
}

/// Builds the activity pane's visible row lines and its detail column under the given title.
fn activity_body(
    state: &State,
    theme: &Theme,
    area: Rect,
    title: &str,
    kept: &[&ActivityGroup],
) -> Body {
    let g = geometry(area);
    let ascii = theme.ascii;
    let selected = state.activity_view.selected.as_ref();
    let start = window_start(
        activity_selected_line(kept, selected),
        state.activity_view.scroll,
        g.visible,
    );

    // Only the lines inside the window are built, so a payload of thousands of rows costs the
    // same as one that fits.
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut line_no = 0usize;
    for group in kept {
        let group_len = 1 + group.rows.len();
        if line_no.saturating_add(group_len) <= start {
            line_no += group_len;
            continue;
        }
        if line_no >= start {
            if lines.len() >= g.visible {
                break;
            }
            lines.push(group_heading::line(&group.title, g.width, &theme.look()));
        }
        let first_row = line_no.saturating_add(1);
        let skip = start.saturating_sub(first_row);
        for row in group.rows.iter().skip(skip) {
            if lines.len() >= g.visible {
                break;
            }
            lines.push(activity_row_line(
                state,
                &theme.look(),
                group,
                row,
                selected,
                g.width,
            ));
        }
        line_no += group_len;
        if lines.len() >= g.visible {
            break;
        }
    }

    let detail = match selected.and_then(|key| find_row(kept, key)) {
        Some(row) => activity_detail(row, DETAIL_WIDTH, &theme.look()),
        None => Vec::new(),
    };
    Body {
        title: Line::from(clip(title, g.width, ascii)),
        lines,
        detail,
    }
}

/// The first display line of the selected activity row or zero when nothing is selected.
fn activity_selected_line(groups: &[&ActivityGroup], selected: Option<&ActivityKey>) -> usize {
    let Some(selected) = selected else {
        return 0;
    };
    let mut line = 0usize;
    for group in groups {
        line += 1;
        for row in &group.rows {
            if &activity_key(group, row) == selected {
                return line;
            }
            line += 1;
        }
    }
    0
}

/// The activity row the selection names, when the payload still holds it.
fn find_row<'a>(groups: &[&'a ActivityGroup], selected: &ActivityKey) -> Option<&'a ActivityRow> {
    for group in groups {
        for row in &group.rows {
            if &activity_key(group, row) == selected {
                return Some(row);
            }
        }
    }
    None
}
