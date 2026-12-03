// ───────────────────────────────────────────────────────────────────
// MODULE: Panel Frame
// ───────────────────────────────────────────────────────────────────

//! The bordered box every panel shares: its title, its padding and the counts of the rows it hides.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Padding};

use crate::style::metrics::PANEL_PADDING;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Builds the bordered box a panel draws its rows inside.
///
/// The title names the panel, and a nonzero `above` or `below` adds a right-aligned count of the
/// rows the panel hides, so a scrolled panel says what it does not draw. The count is added after
/// the title, because titles sharing a row are drawn in the order they were added.
pub fn block(
    title: impl Into<Line<'static>>,
    above: usize,
    below: usize,
    style: Style,
) -> Block<'static> {
    let mut block = Block::bordered()
        .title(title)
        .padding(Padding::horizontal(PANEL_PADDING))
        .style(style);
    if above > 0 {
        block = block.title_top(Line::from(format!(" \u{2191}{above} ")).right_aligned());
    }
    if below > 0 {
        block = block.title_bottom(Line::from(format!(" \u{2193}{below} ")).right_aligned());
    }
    block
}
