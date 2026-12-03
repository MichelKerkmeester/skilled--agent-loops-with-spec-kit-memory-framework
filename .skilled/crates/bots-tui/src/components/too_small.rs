// ───────────────────────────────────────────────────────────────────
// MODULE: Too Small Line
// ───────────────────────────────────────────────────────────────────

//! The one line the shell draws when the terminal is below the floor.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The one line the shell draws when the terminal is below the floor.
pub const TOO_SMALL: &str = "Too small · Ctrl+D exit";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the one line on the first row of an area too small to hold the shell.
pub fn draw(frame: &mut Frame, area: Rect) {
    let line = Rect::new(area.x, area.y, area.width, area.height.min(1));
    frame.render_widget(Paragraph::new(TOO_SMALL), line);
}
