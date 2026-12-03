// ───────────────────────────────────────────────────────────────────
// MODULE: Help Panel
// ───────────────────────────────────────────────────────────────────

//! The help panel: its rows, the tab its border names and the count of rows it hides.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use crate::components::panel;
use crate::layout::palette::palette_rect;
use crate::state::State;
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the help panel over the body, its border naming the tab and the rows it hides.
pub fn draw_help(frame: &mut Frame, body: Rect, state: &State, theme: &Theme) {
    let rect = palette_rect(body);
    // The body outside the panel draws blank, so no pane cell shows beside the panel.
    frame.render_widget(Clear, body);
    let lines = crate::state::help_lines(state);
    let visible = crate::state::help_visible(state);
    let scroll = state.help.as_ref().map_or(0, |help| help.scroll);
    let start = scroll.min(lines.len());
    let end = start.saturating_add(visible).min(lines.len());
    let above = start;
    let below = lines.len().saturating_sub(end);
    let block = panel::block(
        format!(" {} ", crate::state::help_title(state)),
        above,
        below,
        Style::default().fg(theme.colors().text),
    );
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let rows: Vec<Line> = lines[start..end]
        .iter()
        .map(|line| Line::from(crate::text::printable(line)))
        .collect();
    frame.render_widget(Paragraph::new(rows), inner);
}
