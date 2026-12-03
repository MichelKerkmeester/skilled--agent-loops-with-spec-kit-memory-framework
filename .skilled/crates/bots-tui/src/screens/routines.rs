// ───────────────────────────────────────────────────────────────────
// MODULE: Routines Screen
// ───────────────────────────────────────────────────────────────────

//! Draws the routines pane: its caption, its visible routine lines and its detail column.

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
use crate::components::routine_row::{routine_height, routine_line};
use crate::layout::pane::{geometry, rhythm, PaneKind};
use crate::state::{PaneState, State, Tab};
use crate::style::look::Look;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::{clip, count};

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
pub fn routines_pane(state: &State, look: &Look, area: Rect) -> Body {
    let pane = ROUTINES;
    let routines = &state.routines.rows;
    let filter = crate::state::tab_filter(state, Tab::Routines);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let title = filtered_title(
        &format!(
            "{} {separator} {}",
            pane.name,
            count(routines.len(), "routine", "routines")
        ),
        filter,
        look,
    );
    let stale = filtered_title(
        &stale_title(state, &pane, state.routines.last_ok_at, look),
        filter,
        look,
    );
    // A filter that keeps no routine says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && routines.is_empty();
    let body = match state.routines.pane_state() {
        PaneState::Loading => loading_body(look, area, &pane),
        PaneState::Error => error_body(look, area, &pane, state.routines.error.as_deref()),
        PaneState::Empty if miss => filter_miss_body(look, area, &title, filter),
        PaneState::Empty => routines_empty_body(look, area, pane.name),
        PaneState::Rows => routines_body(state, look, area, None),
        PaneState::Stale if miss => filter_miss_body(look, area, &stale, filter),
        PaneState::Stale if routines.is_empty() => routines_empty_body(look, area, &stale),
        PaneState::Stale => routines_body(state, look, area, Some(&stale)),
    };
    // A page beside the bots sidebar starts at the pane's own first column, because the divider in
    // front of it is the margin a page keeps at its sides.
    if state.sidebar() && body.kind == PaneKind::Page {
        return Body {
            kind: PaneKind::SidebarPage,
            ..body
        };
    }
    body
}

/// Builds the routines pane's visible lines and its detail column.
///
/// A body that names itself nowhere else carries the count as the list's first line, so the
/// caption scrolls with the list it heads.
fn routines_body(state: &State, look: &Look, area: Rect, title: Option<&str>) -> Body {
    let kind = if state.sidebar() {
        PaneKind::SidebarList
    } else {
        PaneKind::List
    };
    let g = geometry(area, kind);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let routines = &state.routines.rows;
    let selected = state.routines_view.selected.as_ref();
    let filter = crate::state::tab_filter(state, Tab::Routines);
    let caption = title
        .is_none()
        .then(|| filtered_title(&count(routines.len(), "routine", "routines"), filter, look));
    // A title drawn above the list takes its own row and a blank one, so the list keeps only the
    // rows under them.
    let rows = match title {
        Some(_) => g.visible,
        None => usize::from(area.height),
    };
    // Every routine is its own block, so the blank rows the pane can afford stand between the
    // routines and after the caption, and no heading opens a group.
    let mut heights = Vec::with_capacity(routines.len() + 1);
    if caption.is_some() {
        heights.push(1);
    }
    heights.extend(routines.iter().map(routine_height));
    let gaps = rhythm(&heights, rows);
    let (starts, total) = block_starts(&heights, &gaps);
    let offset = usize::from(caption.is_some());
    let selected_block = selected
        .and_then(|key| routines.iter().position(|routine| &routine.bot_id == key))
        .map(|index| index + offset);
    let start = window_first(
        &starts,
        &heights,
        selected_block,
        state.routines_view.scroll,
        rows,
        total,
    );

    // Only the lines inside the window are built, so a payload of thousands of routines costs the
    // same as one that fits.
    let end = start.saturating_add(rows).min(total);
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(end.saturating_sub(start));
    let mut at = 0usize;
    for (index, height) in heights.iter().enumerate() {
        let block_end = at.saturating_add(*height);
        let gap_end = block_end.saturating_add(gaps.get(index).copied().unwrap_or(0));
        let from = at.max(start);
        let to = block_end.min(end);
        if from < to {
            if index < offset {
                let heading = clip(caption.as_deref().unwrap_or_default(), g.width, ellipsis);
                lines.push(Line::styled(heading, look.role(|roles| roles.row_meta)));
            } else {
                let routine = &routines[index - offset];
                for line_no in from..to {
                    lines.push(routine_line(
                        look,
                        routine,
                        line_no - at,
                        selected,
                        g.width,
                        state.now,
                        state.local_offset,
                    ));
                }
            }
        }
        // The blank rows a block leaves behind belong to the window too, so a view that is
        // scrolled keeps the air between the blocks it shows.
        for _ in block_end.max(start)..gap_end.min(end) {
            lines.push(Line::default());
        }
        at = gap_end;
        if at >= end {
            break;
        }
    }

    // The page is laid out in the column the pane paints it into, so a wide body keeps a fact on
    // one line and the split's own edge never cuts one.
    let detail_width = g
        .detail
        .map_or(DETAIL_WIDTH, |rect| usize::from(rect.width));
    let detail =
        match selected.and_then(|key| routines.iter().find(|routine| &routine.bot_id == key)) {
            Some(routine) => routines_detail(state, routine, detail_width, look),
            None => Vec::new(),
        };
    Body {
        title: title.map_or_else(Line::default, |title| {
            Line::from(clip(title, g.width, ellipsis))
        }),
        lines,
        detail,
        kind,
    }
}

/// Where each block of the list starts and how many display lines the whole list takes.
fn block_starts(heights: &[usize], gaps: &[usize]) -> (Vec<usize>, usize) {
    let mut starts = Vec::with_capacity(heights.len());
    let mut at = 0usize;
    for (index, height) in heights.iter().enumerate() {
        starts.push(at);
        at = at.saturating_add(*height);
        at = at.saturating_add(gaps.get(index).copied().unwrap_or(0));
    }
    (starts, at)
}

/// The first display line a window shows, moved as little as keeps the selected block whole.
///
/// A block taller than the window keeps its own first line, because the top of a routine says
/// more about it than its tail does.
fn window_first(
    starts: &[usize],
    heights: &[usize],
    selected: Option<usize>,
    scroll: usize,
    rows: usize,
    total: usize,
) -> usize {
    let Some(index) = selected else {
        return scroll.min(total.saturating_sub(rows));
    };
    let first = starts.get(index).copied().unwrap_or(0);
    let last = first.saturating_add(heights.get(index).copied().unwrap_or(0));
    let mut start = scroll.min(total.saturating_sub(rows));
    if first < start {
        start = first;
    }
    if last > start.saturating_add(rows) {
        start = if last.saturating_sub(first) > rows {
            first
        } else {
            last.saturating_sub(rows)
        };
    }
    start
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// The blocks of a list start where the blocks before them and their blank rows end, and the
    /// list ends with its last block, so a window never counts a blank row past the content.
    #[test]
    fn block_starts_follow_the_heights_and_their_gaps() {
        let (starts, total) = block_starts(&[1, 4, 3], &[1, 1, 0]);
        assert_eq!(starts, vec![0, 2, 7]);
        assert_eq!(total, 10);
    }

    /// A window holds the whole selected block by moving as little as it can, and a block taller
    /// than the window keeps its own first line.
    #[test]
    fn window_first_holds_the_selected_block() {
        let heights = [1usize, 4, 4];
        let starts = [0usize, 2, 7];
        assert_eq!(window_first(&starts, &heights, Some(1), 0, 12, 11), 0);
        assert_eq!(window_first(&starts, &heights, Some(2), 0, 6, 11), 5);
        assert_eq!(window_first(&starts, &heights, Some(1), 5, 6, 11), 2);
        assert_eq!(window_first(&starts, &heights, Some(2), 0, 2, 11), 7);
        assert_eq!(window_first(&starts, &heights, None, 0, 6, 11), 0);
    }
}
