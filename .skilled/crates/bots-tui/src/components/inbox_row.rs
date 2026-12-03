// ───────────────────────────────────────────────────────────────────
// MODULE: Inbox Row
// ───────────────────────────────────────────────────────────────────

//! One inbox row: the focus mark, the needs-you gutter and the four columns.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::model::{InboxItem, ItemState};
use crate::state::{Outcome, State};
use crate::text::age::age;
use crate::text::{pad, printable};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The outcome word an answered item draws, when a mark still names it.
fn answered_word(state: &State, item: &InboxItem) -> Option<&'static str> {
    state
        .answered
        .iter()
        .find(|mark| mark.id == item.id)
        .map(|mark| match mark.outcome {
            Outcome::Approved => "approved",
            Outcome::Denied => "denied",
            Outcome::Answered => "answered",
        })
}

/// Whether an item still waits for an answer, so its row draws the gutter mark.
pub fn is_open(state: &State, item: &InboxItem) -> bool {
    item.state == ItemState::Open && answered_word(state, item).is_none()
}

/// The word an inbox row draws for its state, the answered word when one is marked.
pub fn item_word(state: &State, item: &InboxItem) -> String {
    match answered_word(state, item) {
        Some(word) => word.to_string(),
        None => printable(item.state.as_str()),
    }
}

/// The time column of an inbox row, the expiry on an item that can no longer be answered.
fn item_time(state: &State, item: &InboxItem) -> String {
    if item.state == ItemState::Expired {
        age(state.now, &item.expires_at)
    } else {
        age(state.now, &item.at)
    }
}

/// One inbox row line: the focus mark, the needs-you gutter and the four columns.
pub fn inbox_row_line(
    state: &State,
    theme: &Theme,
    item: &InboxItem,
    width: usize,
) -> Line<'static> {
    let colors = theme.colors();
    let open = is_open(state, item);
    let is_selected = state.inbox_view.selected.as_ref() == Some(&item.id);
    let mut text = Style::default();
    if !open {
        // A row that cannot be answered is dimmed, so the gutter alone says which rows can.
        text = text.fg(colors.dim).add_modifier(Modifier::DIM);
    }
    if is_selected {
        text = text.add_modifier(Modifier::REVERSED);
    }
    let mut gutter = if open {
        Style::default().fg(colors.needs_you)
    } else {
        text
    };
    if is_selected {
        gutter = gutter.add_modifier(Modifier::REVERSED);
    }
    let focus = if is_selected { theme.focus_mark() } else { " " };
    let mark = if open { "!" } else { " " };
    let columns = format!(
        " {}{}{}{}",
        pad(&printable(&item.bot_id), 17),
        pad(&item_word(state, item), 9),
        pad(&item_time(state, item), 9),
        printable(&item.question)
    );
    clip_spans(
        vec![
            Span::styled(format!("  {focus} "), text),
            Span::styled(mark, gutter),
            Span::styled(columns, text),
        ],
        width,
        theme.ascii,
    )
}
