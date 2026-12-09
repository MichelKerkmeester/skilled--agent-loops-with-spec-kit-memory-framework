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
use crate::components::detail_block::{activity_detail, activity_dock};
use crate::components::empty_state::{activity_empty_body, filter_miss_body, title_weight};
use crate::components::error_body::error_body;
use crate::components::group_heading;
use crate::components::loading::loading_body;
use crate::components::overlay_panel;
use crate::components::pane_frame::{row_at, Body, Pane};
use crate::components::pane_title::filtered_title;
use crate::components::pane_title::rule_title;
use crate::components::sidebar;
use crate::ids::Tab;
use crate::layout::pane::{geometry, rhythm, PaneKind};
use crate::model::{ActivityGroup, ActivityRow, RunState};
use crate::state::{
    activity_folding, activity_key, folds, group_open, ActivityKey, PaneState, State,
};
use crate::style::look::Look;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::age::stale_label;
use crate::text::count;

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

/// The caption a list draws above its own rows.
enum Header {
    /// The counts over the rows drawn, in the quiet ink the list's own line carries.
    Counts(String),
    /// The age of the last good read, which a stale pane keeps in the counts' place and in the
    /// weight the page's own name takes.
    Stale(String),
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
    /// The row each built line belongs to, `None` for the caption, a heading or a blank row.
    keys: Vec<Option<ActivityKey>>,
}

impl Window {
    /// Adds one line when the window holds it, and takes no room from a line it skips.
    fn add(&mut self, at: usize, line: Line<'static>, key: Option<&ActivityKey>) {
        if at >= self.start && at < self.end && !self.full() {
            self.lines.push(line);
            self.keys.push(key.cloned());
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
    activity_listing(state, look, area).0
}

/// The first display line the activity list draws, so the state can keep the window it shows.
pub fn activity_window_start(state: &State, look: &Look, area: Rect) -> usize {
    activity_listing(state, look, area).2
}

/// The activity row drawn at one screen cell of the body, so a click selects the row under it.
///
/// It reads the keys the same build draws its lines from, so a heading that never folds, the blank
/// rows between groups and the rows under the last one name no row, and a folding heading names
/// itself.
pub fn activity_row_at(
    state: &State,
    look: &Look,
    area: Rect,
    column: u16,
    row: u16,
) -> Option<ActivityKey> {
    let (body, keys, _) = activity_listing(state, look, area);
    row_at(area, &body, &keys, column, row)
}

/// The activity pane's body, beside each of its list lines the row that line draws, and the first
/// display line its window holds.
fn activity_listing(
    state: &State,
    look: &Look,
    area: Rect,
) -> (Body, Vec<Option<ActivityKey>>, usize) {
    let pane = ACTIVITY;
    let kept = kept_groups(state);
    let rows: usize = kept.iter().map(|group| group.rows.len()).sum();
    let filter = crate::state::tab_filter(state, Tab::Activity);
    // A stale list keeps its rows, so its own first line dates them: the age of the last good read
    // in the counts' place, then the tab's filter, so a short list still says why it is short.
    let stale = filtered_title(
        &state
            .activity
            .last_ok_at
            .map_or_else(String::new, |at| stale_label(state.now, at)),
        filter,
        look,
    );
    // A filter that keeps no row says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && rows == 0;
    let (body, keys, first) = match state.activity.pane_state() {
        PaneState::Loading => (loading_body(look, area, &pane), Vec::new(), 0),
        PaneState::Error => (
            error_body(look, area, &pane, state.activity.error.as_deref()),
            Vec::new(),
            0,
        ),
        PaneState::Empty if miss => (
            filter_miss_body(look, area, pane.name, filter),
            Vec::new(),
            0,
        ),
        PaneState::Empty => {
            // Below the width the sidebar draws at the pane has no column of its own, so the page
            // carries the bots list under it rather than leaving the reader without the bots.
            let body = activity_empty_body(look, area, pane.name);
            (bots_under(state, look, area, body), Vec::new(), 0)
        }
        PaneState::Rows => activity_body(
            state,
            look,
            area,
            Header::Counts(caption(look, &kept, filter)),
            &kept,
        ),
        PaneState::Stale if miss => (
            filter_miss_body(look, area, pane.name, filter),
            Vec::new(),
            0,
        ),
        PaneState::Stale if rows == 0 => {
            (activity_empty_body(look, area, pane.name), Vec::new(), 0)
        }
        PaneState::Stale => activity_body(state, look, area, Header::Stale(stale), &kept),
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

/// Adds the column of bots under an empty activity page, in the two-line form the sidebar draws
/// them in while every bot fits, so a pane too narrow for the sidebar still names its bots.
///
/// The column is a list, so it reads from the pane's first text column, the column the page's
/// words above it start in too.
fn bots_under(state: &State, look: &Look, area: Rect, body: Body) -> Body {
    if state.sidebar() {
        return body;
    }
    let mut body = body;
    body.kind = PaneKind::SidebarPage;
    // One blank row stands between the sentence and the column's own count, which the side bar
    // draws on its rule, then a blank, and the column takes whatever rows the page has left.
    let rows = usize::from(area.height).saturating_sub(body.lines.len() + 3);
    if rows > 0 {
        body.lines.push(Line::default());
        body.lines.push(sidebar::title(state, look));
        body.lines.push(Line::default());
        body.lines.extend(sidebar::sidebar_lines_with_tiles(
            state,
            look,
            None,
            usize::from(area.width.saturating_sub(1)),
            rows,
            false,
        ));
    }
    body
}

/// Builds the activity pane's visible lines and its detail column, with the row each line draws.
fn activity_body(
    state: &State,
    look: &Look,
    area: Rect,
    header: Header,
    kept: &[&ActivityGroup],
) -> (Body, Vec<Option<ActivityKey>>, usize) {
    let kind = if state.sidebar() {
        PaneKind::SidebarList
    } else {
        PaneKind::List
    };
    let g = geometry(area, kind);
    let selected = state.activity_view.selected.as_ref();
    // The caption heads the list as its own first line, so it scrolls with the rows it counts and
    // the list draws every row the body holds.
    let (text, weight) = match header {
        Header::Counts(text) => (text, None),
        Header::Stale(text) => (text, Some(title_weight(look))),
    };
    let visible = g.visible;
    // One block per part of the list: the caption, which the pane's rule carries and so takes no
    // line, then each group's heading and its own rows.
    // A folded group takes its heading's line alone.
    let folding = activity_folding(state);
    let open: Vec<bool> = kept
        .iter()
        .map(|group| group_open(group, selected, folding))
        .collect();
    let mut heights: Vec<usize> = Vec::with_capacity(kept.len() + 1);
    heights.push(0);
    for (group, open) in kept.iter().zip(&open) {
        let rows: usize = match open {
            true => group
                .rows
                .iter()
                .map(|row| activity_row_lines(state, row))
                .sum(),
            false => 0,
        };
        heights.push(1 + rows);
    }
    let mut gaps = rhythm(&heights, visible);
    gaps[0] = 0;
    // Folded headings that follow one another stand as one block, with no blank row between them.
    for index in 0..kept.len().saturating_sub(1) {
        if !open[index] && !open[index + 1] {
            gaps[1 + index] = 0;
        }
    }
    // The display line each block starts on, so the selection can name the lines it needs.
    let mut starts: Vec<usize> = Vec::with_capacity(heights.len());
    let mut total = 0usize;
    for (index, height) in heights.iter().enumerate() {
        starts.push(total);
        total += height + gaps[index];
    }
    let first_group = 1;
    // The pane owns the scroll because only it knows how many lines a heading, a question and a
    // blank row take, and the selected row has to stay whole. The window the state kept stands
    // while the selected row is whole inside it, so a click never moves the row under the pointer.
    let mut start = state
        .activity_view
        .scroll
        .min(total.saturating_sub(visible));
    if let Some(key) = selected {
        if let Some((first, lines)) = selected_lines(state, kept, &open, &starts, first_group, key)
        {
            let last = first + lines - 1;
            // Scroll as little as keeps the selected row whole, and the top wins a tie.
            if first < start {
                start = first;
            } else if last >= start + visible {
                start = last + 1 - visible;
            }
            // A scrolled view opens on a row rather than on a heading that would name a group the
            // window pushes off the bottom, unless the heading is what the selection stands on.
            let on_heading = matches!(key, ActivityKey::Heading { .. });
            if start > 0 && !on_heading && starts[first_group..].contains(&start) {
                start += 1;
            }
        }
    }
    let mut window = Window {
        start,
        end: start.saturating_add(visible).min(total),
        visible,
        lines: Vec::with_capacity(visible),
        keys: Vec::with_capacity(visible),
    };
    for (index, group) in kept.iter().enumerate() {
        let block = first_group + index;
        let heading = starts[block];
        if heading >= window.end || window.full() {
            break;
        }
        if heading + heights[block] <= window.start {
            continue;
        }
        let is_open = open[index];
        let heading_key = (folding && folds(group)).then(|| ActivityKey::Heading {
            group: group.id.clone(),
        });
        if heading >= window.start {
            // A heading under the window's last line would name a group whose rows the window
            // hides, so that line stays blank; a folded heading hides no row and still draws.
            let line = if heading + 1 == window.end && is_open && heading_key.is_none() {
                Line::default()
            } else if let Some(key) = &heading_key {
                let fold = if selected == Some(key) {
                    group_heading::Fold::Selected
                } else if is_open {
                    group_heading::Fold::Open
                } else {
                    group_heading::Fold::Closed
                };
                group_heading::fold_line(&group.title, group.rows.len(), fold, g.width, look)
            } else {
                group_heading::line(&group.title, group.rows.len(), g.width, look)
            };
            window.add(heading, line, heading_key.as_ref());
        }
        let mut line = heading + 1;
        let rows: &[ActivityRow] = if is_open { &group.rows } else { &[] };
        for row in rows {
            if line >= window.end || window.full() {
                break;
            }
            let held = state.overlay.is_some()
                || state.palette.is_some()
                || state.help.is_some()
                || state.health.is_some();
            let row_look = if held { look.held() } else { *look };
            let mut drawn = activity_row_line(state, &row_look, group, row, selected, g.width);
            // A panel that is open holds the keys, so only its own list says where they act.
            // The row is built with the held look, so its band goes with its mark.
            if held {
                if let Some(first) = drawn.first_mut() {
                    overlay_panel::unmark(first, look);
                }
            }
            let taken = drawn.len();
            let key = activity_key(group, row);
            for (offset, one) in drawn.into_iter().enumerate() {
                window.add(line + offset, one, Some(&key));
            }
            line += taken;
        }
        for gap in 0..gaps[block] {
            window.add(heading + heights[block] + gap, Line::default(), None);
        }
    }
    // The page is laid out in the column the pane paints it into, so a wide body keeps a fact on
    // one line and the split's own edge never cuts one.
    let detail_width = g
        .detail
        .map_or(DETAIL_WIDTH, |rect| usize::from(rect.width));
    // The open detail takes the whole body, so a terminal without the column reads the page.
    if let Some(row) = selected
        .and_then(|key| find_row(kept, key))
        .filter(|_| state.detail)
    {
        let page = Body::detail_page(area, state.sidebar(), |width| {
            activity_detail(state, row, width, look)
        });
        return (page, Vec::new(), start);
    }
    let detail = match selected.and_then(|key| find_row(kept, key)) {
        // A body too narrow for the column and tall enough to spare the bottom rows draws four
        // lines of the same page in the dock there, so the selected row's facts stay on screen.
        Some(row) if g.dock.is_some() => activity_dock(state, row, g.width, look),
        Some(row) => activity_detail(state, row, detail_width, look),
        None => Vec::new(),
    };
    let title = match weight {
        Some(weight) => Line::from(vec![
            Span::raw(format!(
                "{} {} ",
                ACTIVITY.name,
                look.glyph(|glyphs| glyphs.separator)
            )),
            Span::styled(text, weight),
        ]),
        None => rule_title(ACTIVITY.name, &text, look),
    };
    let body = Body {
        title,
        lines: window.lines,
        detail,
        kind,
    };
    (body, window.keys, start)
}

/// The first display line of the selected activity row or folding heading and how many lines it
/// takes.
fn selected_lines(
    state: &State,
    kept: &[&ActivityGroup],
    open: &[bool],
    starts: &[usize],
    first_group: usize,
    selected: &ActivityKey,
) -> Option<(usize, usize)> {
    for (index, group) in kept.iter().enumerate() {
        if let ActivityKey::Heading { group: id } = selected {
            if id == &group.id {
                return Some((starts[first_group + index], 1));
            }
            continue;
        }
        if !open[index] {
            continue;
        }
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

    use crate::model::{InboxItem, ItemState, StatusPayload, StatusRow};
    use crate::state::{Remote, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// A look over the sheet at the colour tier a terminal with colour draws at.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C256, false, false)
    }

    /// The words of one line, as the pane draws them.
    fn words(line: &Line<'static>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// A state at one size whose status read names one bot and whose activity read landed now.
    fn state_at(cols: u16, rows: u16, activity: Vec<ActivityGroup>) -> State {
        let status = StatusPayload {
            rows: vec![StatusRow {
                kind: "bot".to_string(),
                bot_id: "hello".to_string(),
                ..StatusRow::default()
            }],
            ..StatusPayload::default()
        };
        State {
            size: Size { cols, rows },
            status: Remote {
                rows: status,
                last_ok_at: Some(0),
                ..Remote::default()
            },
            activity: Remote {
                rows: activity,
                last_ok_at: Some(0),
                ..Remote::default()
            },
            ..State::default()
        }
    }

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
        let look = look();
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

    /// An empty activity page carries the bots list under it below the width the sidebar draws
    /// at, so a reader of a narrow frame still sees which bots are installed.
    #[test]
    fn the_empty_activity_page_lists_the_bots_below_the_sidebar_width() {
        let look = look();
        let narrow = state_at(100, 30, Vec::new());
        let body = activity_pane(&narrow, &look, Rect::new(0, 0, 100, 25));
        let drawn: Vec<String> = body.lines.iter().map(words).collect();
        // The words above the column of bots start in the pane's first text column, as the rows
        // of a list do, and the column's own count heads it there too.
        assert_eq!(drawn[0], "No items yet");
        assert_eq!(
            drawn[1],
            "When a bot takes on something for you, it shows up here"
        );
        assert_eq!(
            drawn[2],
            "with what it is doing and what it needs from you."
        );
        assert_eq!(drawn[3], "", "a blank row stands above the bots list");
        assert_eq!(drawn[4], "Bots 1");
        assert_eq!(drawn[5], "");
        // The bot has never run, so its line carries the idle mark.
        assert_eq!(drawn[6], " H  hello \u{25cb}");
        assert_eq!(body.kind, PaneKind::SidebarPage);

        // At the width the sidebar draws at the column stands beside the pane, so the page ends
        // with its sentence and the pane marks the bot the sidebar shows.
        let wide = state_at(140, 40, Vec::new());
        let body = activity_pane(&wide, &look, Rect::new(32, 2, 106, 35));
        assert_eq!(body.lines.len(), 3);
        assert_eq!(body.kind, PaneKind::SidebarPage);
    }

    /// A stale list keeps its rows and dates them on its own first line, in the weight the page's
    /// own name takes, in place of the counts.
    #[test]
    fn a_stale_list_dates_itself_in_place_of_the_counts() {
        let look = look();
        let mut state = state_at(140, 40, vec![group(&[RunState::NeedsYou])]);
        state.activity.error = Some("bots: activity --json exited 1: index locked".to_string());
        state.activity.last_ok_at = Some(state.now - 90_000);
        let body = activity_pane(&state, &look, Rect::new(32, 2, 106, 35));
        // The pane's rule carries the age in the counts' place, so the list starts on its rows.
        assert_eq!(words(&body.title), "Activity \u{b7} stale 1m");
        assert_eq!(body.title.spans[1].style, title_weight(&look));
        assert_eq!(words(&body.lines[0]), "Group 1");
    }

    /// A body too narrow for the detail column and tall enough to spare the bottom rows docks four
    /// lines of the selected row's page there, so the facts of the row a reader stands on stay on
    /// screen while the list keeps the rows above them.
    #[test]
    fn a_narrow_tall_body_docks_the_selected_rows_page() {
        let look = look();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let arrow = look.glyph(|glyphs| glyphs.arrow_to);
        let mark = look.glyph(|glyphs| glyphs.needs_you);
        let at = "2026-11-25T21:12:04.000Z";
        let counted = ActivityGroup {
            id: "needs_you".to_string(),
            title: "Needs you".to_string(),
            rows: vec![ActivityRow {
                bot_id: "hello".to_string(),
                state: RunState::NeedsYou,
                at: at.to_string(),
                actor: Some("ada".to_string()),
                ..ActivityRow::default()
            }],
        };
        let mut state = state_at(46, 36, vec![counted]);
        // The fixture instant every payload is written at, so the dock reads the ages the frames do.
        state.now = 1_795_641_244_000;
        let key = activity_key(&state.activity.rows[0], &state.activity.rows[0].rows[0]);
        state.activity_view.selected = Some(key);
        state.inbox.rows = vec![InboxItem {
            id: crate::ids::ItemId("item".to_string()),
            bot_id: "hello".to_string(),
            question: "Ship the release?".to_string(),
            state: ItemState::Open,
            at: at.to_string(),
            expires_at: "2026-11-26T17:44:04.000Z".to_string(),
            ..InboxItem::default()
        }];

        let body = activity_pane(&state, &look, Rect::new(0, 0, 46, 31));
        assert_eq!(body.kind, PaneKind::List);
        assert_eq!(body.detail.len(), 4, "the dock holds four lines");
        let head = format!("hello  needs you {separator} 2m ago");
        assert_eq!(words(&body.detail[0]), head);
        let ask = format!("{mark} Ship the release?");
        assert_eq!(words(&body.detail[1]), ask);
        let words_line = format!(
            "Wants your approval {separator} {} {arrow} inbox",
            crate::keys::inbox_key()
        );
        assert_eq!(words(&body.detail[2]), words_line);
        let actor = format!("by ada {separator} 21:12");
        assert_eq!(words(&body.detail[3]), actor);
        assert!(
            body.lines.len() <= 25,
            "the list built {} lines over a dock of six rows",
            body.lines.len()
        );

        // A body one row short of the dock height draws the list alone, so no row is given to a
        // dock the pane cannot hold.
        let short = activity_pane(&state, &look, Rect::new(0, 0, 46, 27));
        assert!(
            short.detail.len() > 4,
            "a body below the dock height docks {} lines",
            short.detail.len()
        );
        assert!(
            short.lines.len() <= 27,
            "the list built {} lines over a body of 27 rows",
            short.lines.len()
        );
    }
}
