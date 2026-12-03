// ───────────────────────────────────────────────────────────────────
// MODULE: Activity Screen
// ───────────────────────────────────────────────────────────────────

//! Draws the activity pane: the counts over its rows, its visible row lines and its detail column.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::components::activity_row::{activity_row_line, activity_row_lines};
use crate::components::clip_spans;
use crate::components::detail_block::activity_detail;
use crate::components::empty_state::{activity_empty_body, filter_miss_body};
use crate::components::error_body::error_body;
use crate::components::group_heading;
use crate::components::loading::loading_body;
use crate::components::pane_frame::{Body, Pane};
use crate::components::pane_title::{filtered_title, stale_title};
use crate::layout::pane::{geometry, rhythm, PaneKind};
use crate::model::{ActivityGroup, ActivityRow, RunState};
use crate::state::{activity_key, ActivityKey, PaneState, State, Tab};
use crate::style::look::Look;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::{clip, count};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The activity pane.
const ACTIVITY: Pane = Pane {
    name: "Activity",
    verb: "activity",
};

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// What the activity list draws above its own rows.
enum Header {
    /// The counts over the rows drawn, as the list's own first line.
    Caption(String),
    /// The pane title another part keeps, on the body's first row with its blank row under it.
    Title(String),
}

/// The display lines one activity list draws, so a line is placed by its number in the list.
struct Window {
    /// The first display line the window holds.
    start: usize,
    /// The display line past the window's last.
    end: usize,
    /// How many display lines the window holds at most.
    visible: usize,
    /// The lines built so far, in display order.
    lines: Vec<Line<'static>>,
}

impl Window {
    /// Adds one line when the window holds it, and takes no room from a line it skips.
    fn add(&mut self, at: usize, line: Line<'static>) {
        if at >= self.start && at < self.end && !self.full() {
            self.lines.push(line);
        }
    }

    /// Whether the window holds every line it can.
    fn full(&self) -> bool {
        self.lines.len() >= self.visible
    }
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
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

/// The counts over the activity rows drawn, each named only when it is above zero.
fn caption(look: &Look, kept: &[&ActivityGroup], filter: &str) -> String {
    let mut rows = 0usize;
    let mut need_you = 0usize;
    let mut working = 0usize;
    let mut failed = 0usize;
    for group in kept {
        for row in &group.rows {
            rows += 1;
            match row.state {
                RunState::NeedsYou => need_you += 1,
                RunState::Working => working += 1,
                RunState::Failed => failed += 1,
                _ => {}
            }
        }
    }
    let separator = format!(" {} ", look.glyph(|glyphs| glyphs.separator));
    let mut parts: Vec<String> = Vec::new();
    match need_you {
        0 => {}
        1 => parts.push("1 needs you".to_string()),
        _ => parts.push(format!("{need_you} need you")),
    }
    if working > 0 {
        parts.push(format!("{working} working"));
    }
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    // A list whose counted states are all empty says how many rows it holds instead, so its first
    // line never reads as an empty list.
    let text = if parts.is_empty() {
        count(rows, "row", "rows")
    } else {
        parts.join(&separator)
    };
    filtered_title(&text, filter, look)
}

/// Builds the activity pane's body for whichever state its remote derives.
pub fn activity_pane(state: &State, look: &Look, area: Rect) -> Body {
    let pane = ACTIVITY;
    let kept = kept_groups(state);
    let rows: usize = kept.iter().map(|group| group.rows.len()).sum();
    let filter = crate::state::tab_filter(state, Tab::Activity);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let title = filtered_title(
        &format!(
            "{} {separator} {} {separator} {}",
            pane.name,
            count(kept.len(), "group", "groups"),
            count(rows, "row", "rows")
        ),
        filter,
        look,
    );
    let stale = filtered_title(
        &stale_title(state, &pane, state.activity.last_ok_at, look),
        filter,
        look,
    );
    // A filter that keeps no row says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && rows == 0;
    let body = match state.activity.pane_state() {
        PaneState::Loading => loading_body(look, area, &pane),
        PaneState::Error => error_body(look, area, &pane, state.activity.error.as_deref()),
        PaneState::Empty if miss => filter_miss_body(look, area, &title, filter),
        PaneState::Empty => activity_empty_body(look, area, pane.name),
        PaneState::Rows => activity_body(
            state,
            look,
            area,
            Header::Caption(caption(look, &kept, filter)),
            &kept,
        ),
        PaneState::Stale if miss => filter_miss_body(look, area, &stale, filter),
        PaneState::Stale if rows == 0 => activity_empty_body(look, area, &stale),
        PaneState::Stale => activity_body(state, look, area, Header::Title(stale), &kept),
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

/// Builds the activity pane's visible lines and its detail column.
fn activity_body(
    state: &State,
    look: &Look,
    area: Rect,
    header: Header,
    kept: &[&ActivityGroup],
) -> Body {
    let kind = if state.sidebar() {
        PaneKind::SidebarList
    } else {
        PaneKind::List
    };
    let g = geometry(area, kind);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let selected = state.activity_view.selected.as_ref();
    // A caption takes the body's first row, so the list draws every row the body holds. A title
    // another part keeps stays above the list and gives up the two rows it takes.
    let (title, caption, visible) = match header {
        Header::Caption(text) => (Line::default(), Some(text), usize::from(area.height)),
        Header::Title(text) => (Line::from(clip(&text, g.width, ellipsis)), None, g.visible),
    };
    // One block per part of the list: the caption, then each group's heading and its own rows.
    let mut heights: Vec<usize> = Vec::with_capacity(kept.len() + 1);
    if caption.is_some() {
        heights.push(1);
    }
    for group in kept {
        let rows: usize = group
            .rows
            .iter()
            .map(|row| activity_row_lines(state, row))
            .sum();
        heights.push(1 + rows);
    }
    let gaps = rhythm(&heights, visible);
    // The display line each block starts on, so the selection can name the lines it needs.
    let mut starts: Vec<usize> = Vec::with_capacity(heights.len());
    let mut total = 0usize;
    for (index, height) in heights.iter().enumerate() {
        starts.push(total);
        total += height + gaps[index];
    }
    let first_group = usize::from(caption.is_some());
    // The pane owns the scroll because only it knows how many lines a heading, a question and a
    // blank row take, and the selected row has to stay whole.
    let mut start = 0usize;
    if let Some(key) = selected {
        if let Some((first, lines)) = selected_lines(state, kept, &starts, first_group, key) {
            let last = first + lines - 1;
            // Scroll as little as keeps the selected row whole, and the top wins a tie.
            if last >= visible {
                start = last + 1 - visible;
            }
            // A scrolled view opens on a row rather than on a heading that would name a group the
            // window pushes off the bottom.
            if start > 0 && starts[first_group..].contains(&start) {
                start += 1;
            }
        }
    }
    let mut window = Window {
        start,
        end: start.saturating_add(visible).min(total),
        visible,
        lines: Vec::with_capacity(visible),
    };
    if let Some(text) = &caption {
        window.add(
            0,
            clip_spans(
                vec![Span::styled(
                    text.clone(),
                    look.role(|roles| roles.row_meta),
                )],
                g.width,
                ellipsis,
            ),
        );
        for gap in 0..gaps[0] {
            window.add(1 + gap, Line::default());
        }
    }
    for (index, group) in kept.iter().enumerate() {
        let block = first_group + index;
        let heading = starts[block];
        if heading >= window.end || window.full() {
            break;
        }
        if heading + heights[block] <= window.start {
            continue;
        }
        if heading >= window.start {
            // A heading under the window's last line would name a group whose rows the window
            // hides, so that line stays blank.
            let line = if heading + 1 == window.end {
                Line::default()
            } else {
                group_heading::line(&group.title, group.rows.len(), g.width, look)
            };
            window.add(heading, line);
        }
        let mut line = heading + 1;
        for row in &group.rows {
            if line >= window.end || window.full() {
                break;
            }
            let drawn = activity_row_line(state, look, group, row, selected, g.width);
            let taken = drawn.len();
            for (offset, one) in drawn.into_iter().enumerate() {
                window.add(line + offset, one);
            }
            line += taken;
        }
        for gap in 0..gaps[block] {
            window.add(heading + heights[block] + gap, Line::default());
        }
    }
    // The page is laid out in the column the pane paints it into, so a wide body keeps a fact on
    // one line and the split's own edge never cuts one.
    let detail_width = g
        .detail
        .map_or(DETAIL_WIDTH, |rect| usize::from(rect.width));
    let detail = match selected.and_then(|key| find_row(kept, key)) {
        Some(row) => activity_detail(state, row, detail_width, look),
        None => Vec::new(),
    };
    Body {
        title,
        lines: window.lines,
        detail,
        kind,
    }
}

/// The first display line of the selected activity row and how many lines it takes.
fn selected_lines(
    state: &State,
    kept: &[&ActivityGroup],
    starts: &[usize],
    first_group: usize,
    selected: &ActivityKey,
) -> Option<(usize, usize)> {
    for (index, group) in kept.iter().enumerate() {
        let mut line = starts[first_group + index] + 1;
        for row in &group.rows {
            let lines = activity_row_lines(state, row);
            if &activity_key(group, row) == selected {
                return Some((line, lines));
            }
            line += lines;
        }
    }
    None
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

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// One group holding a row in each of the states a case counts.
    fn group(states: &[RunState]) -> ActivityGroup {
        ActivityGroup {
            id: "group".to_string(),
            title: "Group".to_string(),
            rows: states
                .iter()
                .enumerate()
                .map(|(index, state)| ActivityRow {
                    bot_id: format!("b{index}"),
                    state: state.clone(),
                    ..ActivityRow::default()
                })
                .collect(),
        }
    }

    /// The caption names each counted state above zero in one line, and a list whose counted
    /// states are all empty says how many rows it holds instead.
    #[test]
    fn the_caption_names_only_the_counts_above_zero() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let separator = look.glyph(|glyphs| glyphs.separator);
        let counted = [
            group(&[RunState::NeedsYou]),
            group(&[RunState::Working, RunState::Failed]),
        ];
        let kept: Vec<&ActivityGroup> = counted.iter().collect();
        assert_eq!(
            caption(&look, &kept, ""),
            format!("1 needs you {separator} 1 working {separator} 1 failed")
        );
        let quiet = [group(&[RunState::Done, RunState::Done, RunState::Stopped])];
        let kept: Vec<&ActivityGroup> = quiet.iter().collect();
        assert_eq!(caption(&look, &kept, ""), "3 rows");
        let one = [group(&[RunState::Scheduled])];
        let kept: Vec<&ActivityGroup> = one.iter().collect();
        assert_eq!(caption(&look, &kept, ""), "1 row");
    }
}
