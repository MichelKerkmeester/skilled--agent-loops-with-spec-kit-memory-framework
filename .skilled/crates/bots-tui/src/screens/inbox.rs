// ───────────────────────────────────────────────────────────────────
// MODULE: Inbox Screen
// ───────────────────────────────────────────────────────────────────

//! Draws the inbox pane: its title, its visible item lines and its detail column.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::components::detail_block::inbox_detail;
use crate::components::empty_state::{filter_miss_body, inbox_empty_body, note_line};
use crate::components::error_body::error_body;
use crate::components::inbox_row::{inbox_row_line, is_open};
use crate::components::loading::loading_body;
use crate::components::pane_frame::{Body, Pane};
use crate::components::pane_title::{filtered_title, stale_title};
use crate::layout::palette::window_start;
use crate::layout::pane::geometry;
use crate::model::{InboxItem, ItemState};
use crate::state::{PaneState, State, Tab};
use crate::style::look::Look;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::clip;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The line the inbox pane draws under its items once one of them has expired.
const EXPIRED_NOTE: &str = "Expired items stay listed and cannot be answered.";

/// The inbox pane.
const INBOX: Pane = Pane {
    name: "Inbox",
    verb: "inbox",
};

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The inbox item the selection names, when the payload still holds it.
fn selected_item(state: &State) -> Option<&InboxItem> {
    let selected = state.inbox_view.selected.as_ref()?;
    state.inbox.rows.iter().find(|item| &item.id == selected)
}

/// The first display line of the selected inbox item or zero when nothing is selected.
fn inbox_selected_line(state: &State) -> usize {
    let Some(selected) = state.inbox_view.selected.as_ref() else {
        return 0;
    };
    state
        .inbox
        .rows
        .iter()
        .position(|item| &item.id == selected)
        .unwrap_or(0)
}

/// Builds the inbox pane's body for whichever state its remote derives.
pub fn inbox_pane(state: &State, look: &Look, area: Rect) -> Body {
    let pane = INBOX;
    let items = &state.inbox.rows;
    let open = items.iter().filter(|item| is_open(state, item)).count();
    let expired = items
        .iter()
        .filter(|item| item.state == ItemState::Expired)
        .count();
    let filter = crate::state::tab_filter(state, Tab::Inbox);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let title = filtered_title(
        &format!(
            "{} {separator} {open} open {separator} {expired} expired",
            pane.name
        ),
        filter,
        look,
    );
    let stale = filtered_title(
        &stale_title(state, &pane, state.inbox.last_ok_at, look),
        filter,
        look,
    );
    // A filter that keeps no item says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && items.is_empty();
    match state.inbox.pane_state() {
        PaneState::Loading => loading_body(look, area, &pane),
        PaneState::Error => error_body(look, area, &pane, state.inbox.error.as_deref()),
        PaneState::Empty if miss => filter_miss_body(look, area, &title, filter),
        PaneState::Empty => inbox_empty_body(look, area, pane.name),
        PaneState::Rows => inbox_body(state, look, area, &title),
        PaneState::Stale if miss => filter_miss_body(look, area, &stale, filter),
        PaneState::Stale if items.is_empty() => inbox_empty_body(look, area, &stale),
        PaneState::Stale => inbox_body(state, look, area, &stale),
    }
}

/// Builds the inbox pane's visible item lines and its detail column under the given title.
fn inbox_body(state: &State, look: &Look, area: Rect, title: &str) -> Body {
    let g = geometry(area);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let items = &state.inbox.rows;
    let expired = items
        .iter()
        .filter(|item| item.state == ItemState::Expired)
        .count();
    let start = window_start(
        inbox_selected_line(state),
        state.inbox_view.scroll,
        g.visible,
    );
    // The note under the items takes two display lines of its own, so the window counts them.
    let total = items.len() + if expired > 0 { 2 } else { 0 };
    let end = start.saturating_add(g.visible).min(total);

    // Only the lines inside the window are built, so a long inbox costs the same as a short one.
    let mut lines: Vec<Line<'static>> = Vec::new();
    for line_no in start..end {
        if let Some(item) = items.get(line_no) {
            lines.push(inbox_row_line(state, look, item, g.width));
        } else if line_no == items.len() {
            lines.push(Line::from(""));
        } else {
            lines.push(note_line(look, EXPIRED_NOTE, g.width));
        }
    }

    let detail = match selected_item(state) {
        Some(item) => inbox_detail(state, item, DETAIL_WIDTH, look),
        None => Vec::new(),
    };
    Body {
        title: Line::from(clip(title, g.width, ellipsis)),
        lines,
        detail,
    }
}
