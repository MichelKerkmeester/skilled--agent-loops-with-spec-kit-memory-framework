// ───────────────────────────────────────────────────────────────────
// MODULE: Rule Band
// ───────────────────────────────────────────────────────────────────

//! The rule under the tab bar, in the glyph the style sheet names.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the rule across its band in the dim role, so it parts the tabs from the body without
/// competing with either.
pub fn draw(frame: &mut Frame, area: Rect, look: &Look) {
    let rule = look
        .glyph(|glyphs| glyphs.rule)
        .repeat(usize::from(area.width));
    frame.render_widget(
        Paragraph::new(rule).style(look.role(|roles| roles.rule)),
        area,
    );
}
