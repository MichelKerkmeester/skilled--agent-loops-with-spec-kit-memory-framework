// ───────────────────────────────────────────────────────────────────
// MODULE: Panel Frame
// ───────────────────────────────────────────────────────────────────

//! The bordered box every panel shares: its title, its padding and the counts of the rows it hides.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Block;

use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Builds the bordered box a panel draws its rows inside.
///
/// The title names the panel, and a nonzero `above` or `below` adds a right-aligned count of the
/// rows the panel hides, so a scrolled panel says what it does not draw. The count is added after
/// the title, because titles sharing a row are drawn in the order they were added.
pub fn block(
    look: &Look,
    title: impl Into<Line<'static>>,
    above: usize,
    below: usize,
    style: Style,
) -> Block<'static> {
    let mut block = look.panel_box().title(title).style(style);
    if above > 0 {
        let arrow = look.glyph(|glyphs| glyphs.arrow_up);
        block = block.title_top(Line::from(format!(" {arrow}{above} ")).right_aligned());
    }
    if below > 0 {
        let arrow = look.glyph(|glyphs| glyphs.arrow_down);
        block = block.title_bottom(Line::from(format!(" {arrow}{below} ")).right_aligned());
    }
    block
}
