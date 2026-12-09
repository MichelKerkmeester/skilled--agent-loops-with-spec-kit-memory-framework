// ───────────────────────────────────────────────────────────────────
// MODULE: Routines Screen
// ───────────────────────────────────────────────────────────────────

//! Draws the routines pane: its caption, its visible routine lines and its detail column.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::components::detail_block::{routines_detail, routines_dock};
use crate::components::empty_state::{filter_miss_body, routines_empty_body, title_weight};
use crate::components::error_body::error_body;
use crate::components::loading::loading_body;
use crate::components::overlay_panel;
use crate::components::pane_frame::{row_at, Body, Pane};
use crate::components::pane_title::filtered_title;
use crate::components::routine_row::{routine_height, routine_line};
use crate::ids::{BotId, Tab};
use crate::layout::pane::{geometry, rhythm, PaneKind};
use crate::state::{PaneState, State};
use crate::style::look::Look;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::age::stale_label;
use crate::text::count;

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
    routines_listing(state, look, area).0
}

/// The first display line the routines list draws, so the state can keep the window it shows.
pub fn routines_window_start(state: &State, look: &Look, area: Rect) -> usize {
    routines_listing(state, look, area).2
}

/// The routine drawn at one screen cell of the body, so a click selects the routine under it.
///
/// Every line of a routine's block names it. The caption, the blank rows between routines and the
/// rows under the last one name none.
pub fn routine_row_at(
    state: &State,
    look: &Look,
    area: Rect,
    column: u16,
    row: u16,
) -> Option<BotId> {
    let (body, keys, _) = routines_listing(state, look, area);
    row_at(area, &body, &keys, column, row)
}

/// The routines pane's body and, beside each of its list lines, the routine that line draws.
fn routines_listing(state: &State, look: &Look, area: Rect) -> (Body, Vec<Option<BotId>>, usize) {
    let mut first = 0;
    let pane = ROUTINES;
    let routines = &state.routines.rows;
    let filter = crate::state::tab_filter(state, Tab::Routines);
    // A stale list keeps its routines, so its own first line dates them: the age of the last good
    // read in the count's place, then the tab's filter, so a short list still says why.
    let stale = filtered_title(
        &state
            .routines
            .last_ok_at
            .map_or_else(String::new, |at| stale_label(state.now, at)),
        filter,
        look,
    );
    // A filter that keeps no routine says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && routines.is_empty();
    let (body, keys) = match state.routines.pane_state() {
        PaneState::Loading => (loading_body(look, area, &pane), Vec::new()),
        PaneState::Error => (
            error_body(look, area, &pane, state.routines.error.as_deref()),
            Vec::new(),
        ),
        PaneState::Empty if miss => (filter_miss_body(look, area, pane.name, filter), Vec::new()),
        PaneState::Empty => (routines_empty_body(look, area, pane.name), Vec::new()),
        PaneState::Rows => {
            let (body, keys, start) = routines_body(state, look, area, None);
            first = start;
            (body, keys)
        }
        PaneState::Stale if miss => (filter_miss_body(look, area, pane.name, filter), Vec::new()),
        PaneState::Stale if routines.is_empty() => {
            (routines_empty_body(look, area, pane.name), Vec::new())
        }
        PaneState::Stale => {
            let (body, keys, start) = routines_body(state, look, area, Some(&stale));
            first = start;
            (body, keys)
        }
    };
    // A page beside the bots sidebar starts at the pane's own first column, because the divider in
    // front of it is the margin a page keeps at its sides.
    if state.sidebar() && body.kind == PaneKind::Page {
        return (
            Body {
                kind: PaneKind::SidebarPage,
                ..body
            },
            keys,
            first,
        );
    }
    (body, keys, first)
}

/// Builds the routines pane's visible lines and its detail column.
///
/// The caption heads the list as its own first line, so it scrolls with the list it heads: the
/// count of the routines, or the age of the last good read while the pane is stale.
fn routines_body(
    state: &State,
    look: &Look,
    area: Rect,
    stale: Option<&str>,
) -> (Body, Vec<Option<BotId>>, usize) {
    let kind = if state.sidebar() {
        PaneKind::SidebarList
    } else {
        PaneKind::List
    };
    let g = geometry(area, kind);
    let routines = &state.routines.rows;
    let selected = state.routines_view.selected.as_ref();
    let filter = crate::state::tab_filter(state, Tab::Routines);
    // The caption heads the list as its own first line: the count of the routines, or the age of
    // the last good read while the pane is stale, which the page's own weight carries.
    let (caption, weight) = match stale {
        Some(age) => (age.to_string(), title_weight(look)),
        None => (
            filtered_title(&count(routines.len(), "routine", "routines"), filter, look),
            look.role(|roles| roles.row_meta),
        ),
    };
    let rows = g.visible;
    // Every routine is its own block, so a blank row stands between two routines and no heading
    // opens a group. The caption stands on the pane's rule, so its block takes no line.
    let mut heights = Vec::with_capacity(routines.len() + 1);
    heights.push(0);
    heights.extend(routines.iter().map(routine_height));
    let mut gaps = rhythm(&heights, rows);
    gaps[0] = 0;
    let (starts, total) = block_starts(&heights, &gaps);
    let selected_block = selected
        .and_then(|key| routines.iter().position(|routine| &routine.bot_id == key))
        .map(|index| index + 1);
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
    let mut keys: Vec<Option<BotId>> = Vec::with_capacity(end.saturating_sub(start));
    let mut at = 0usize;
    for (index, height) in heights.iter().enumerate() {
        let block_end = at.saturating_add(*height);
        let gap_end = block_end.saturating_add(gaps.get(index).copied().unwrap_or(0));
        let from = at.max(start);
        let to = block_end.min(end);
        if from < to && index > 0 {
            // The row names its bot as the screen does, its alias when it has one, so the copy it
            // draws from carries that name and the selection is matched against the real id.
            let real = &routines[index - 1];
            let mut shown = real.clone();
            shown.bot_id = BotId(crate::state::bot_name(state, &real.bot_id.0));
            let routine = &shown;
            let selected = selected
                .filter(|bot| **bot == real.bot_id)
                .map(|_| &shown.bot_id);
            let held = state.overlay.is_some()
                || state.palette.is_some()
                || state.help.is_some()
                || state.health.is_some();
            let row_look = if held { look.held() } else { *look };
            for line_no in from..to {
                let mut line = routine_line(
                    &row_look,
                    routine,
                    line_no - at,
                    selected,
                    g.width,
                    state.now,
                    state.local_offset,
                );
                // A panel that is open holds the keys, so only its own list says where they act.
                // The row is built with the held look, so its band goes with its mark.
                if held && line_no == at {
                    overlay_panel::unmark(&mut line, look);
                }
                lines.push(line);
                keys.push(Some(routine.bot_id.clone()));
            }
        }
        // The blank rows a block leaves behind belong to the window too, so a view that is
        // scrolled keeps the air between the blocks it shows.
        for _ in block_end.max(start)..gap_end.min(end) {
            lines.push(Line::default());
            keys.push(None);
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
    // The open detail takes the whole body, so a terminal without the column reads the page.
    if let Some(routine) = selected
        .and_then(|key| routines.iter().find(|routine| &routine.bot_id == key))
        .filter(|_| state.detail)
    {
        let page = Body::detail_page(area, state.sidebar(), |width| {
            routines_detail(state, routine, width, look)
        });
        return (page, Vec::new(), start);
    }
    let detail =
        match selected.and_then(|key| routines.iter().find(|routine| &routine.bot_id == key)) {
            // A body too narrow for the column and tall enough to spare the bottom rows draws four
            // lines of the same page in the dock there, so the selected routine stays in view.
            Some(routine) if g.dock.is_some() => routines_dock(state, routine, g.width, look),
            Some(routine) => routines_detail(state, routine, detail_width, look),
            None => Vec::new(),
        };
    let title = match stale {
        Some(_) => Line::from(vec![
            Span::raw(format!(
                "{} {} ",
                ROUTINES.name,
                look.glyph(|glyphs| glyphs.separator)
            )),
            Span::styled(caption, weight),
        ]),
        None => Line::from(vec![
            Span::raw(ROUTINES.name.to_string()),
            Span::styled(
                format!(" {} ", look.glyph(|glyphs| glyphs.separator)),
                look.role(|roles| roles.row_meta),
            ),
            Span::raw(caption),
        ]),
    };
    let body = Body {
        title,
        lines,
        detail,
        kind,
    };
    (body, keys, start)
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

    use crate::ids::BotId;
    use crate::model::{LastRun, Routine, Start};
    use crate::state::Remote;
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The words of one line, as the pane draws them.
    fn words(line: &Line<'static>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// A stale list keeps its routines and dates them on its own first line, in the weight the
    /// page's own name takes, in place of the count it drew while the read was good.
    #[test]
    fn a_stale_list_dates_itself_in_place_of_the_count() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let mut state = State {
            routines: Remote {
                rows: vec![Routine::default()],
                last_ok_at: Some(0),
                ..Remote::default()
            },
            ..State::default()
        };
        state.routines.error = Some("bots: routines --json exited 1: index locked".to_string());
        state.routines.last_ok_at = Some(state.now - 90_000);
        let body = routines_pane(&state, &look, Rect::new(0, 0, 100, 25));
        // The pane's rule carries the age in the counts' place, so the list starts on its rows.
        assert_eq!(words(&body.title), "Routines \u{b7} stale 1m");
        assert_eq!(body.title.spans[1].style, title_weight(&look));
    }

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

    /// A body too narrow for the detail column and tall enough to spare the bottom rows docks four
    /// lines of the selected routine there, so its next fire and its last run stay on screen while
    /// the list keeps the rows above the rule.
    #[test]
    fn a_narrow_tall_body_docks_the_selected_routine() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let separator = look.glyph(|glyphs| glyphs.separator);
        let routine = Routine {
            bot_id: BotId("digest".to_string()),
            what: "the morning digest".to_string(),
            starts: vec![Start {
                kind: "cron".to_string(),
                summary: Some("every 6h".to_string()),
                ..Start::default()
            }],
            next_fire_at: Some("2026-11-26T00:15:00.000Z".to_string()),
            last_run: Some(LastRun {
                run_id: "20261125T181500Z-digest".to_string(),
                at: "2026-11-25T18:15:00.000Z".to_string(),
                outcome: "completed".to_string(),
                reason: None,
            }),
            switch: "enabled".to_string(),
            ..Routine::default()
        };
        let mut state = State {
            routines: Remote {
                rows: vec![routine],
                last_ok_at: Some(0),
                ..Remote::default()
            },
            ..State::default()
        };
        // The fixture instant every payload is written at, so the dock reads the ages the frames do.
        state.now = 1_795_641_244_000;
        state.routines_view.selected = Some(BotId("digest".to_string()));
        let body = routines_pane(&state, &look, Rect::new(0, 0, 46, 31));
        assert_eq!(body.kind, PaneKind::List);
        assert_eq!(body.detail.len(), 4, "the dock holds four lines");
        assert_eq!(words(&body.detail[0]), "digest  every 6h");
        assert_eq!(words(&body.detail[1]), "the morning digest");
        let next = format!("next in 3h {separator} 26 Nov 00:15");
        assert_eq!(words(&body.detail[2]), next);
        assert_eq!(words(&body.detail[3]), "last run completed 2h ago");
        assert!(
            body.lines.len() <= 25,
            "the list built {} lines over a dock of six rows",
            body.lines.len()
        );

        // A body one row short of the dock height draws the list alone, so the rows a dock would
        // take go to the routines themselves.
        let short = routines_pane(&state, &look, Rect::new(0, 0, 46, 27));
        assert!(
            short.detail.len() > 4,
            "a body below the dock height docks {} lines",
            short.detail.len()
        );
    }
}
