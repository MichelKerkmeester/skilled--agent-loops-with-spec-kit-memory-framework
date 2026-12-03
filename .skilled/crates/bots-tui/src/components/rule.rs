// ───────────────────────────────────────────────────────────────────
// MODULE: Rule Band
// ───────────────────────────────────────────────────────────────────

//! The rule under the tab bar, in the glyph the theme names.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the rule across its band in the dim colour, so it parts the tabs from the body without
/// competing with either.
pub fn draw(frame: &mut Frame, area: Rect, theme: &Theme) {
    let rule = theme.rule().repeat(usize::from(area.width));
    frame.render_widget(
        Paragraph::new(rule).style(Style::default().fg(theme.colors().dim)),
        area,
    );
}
