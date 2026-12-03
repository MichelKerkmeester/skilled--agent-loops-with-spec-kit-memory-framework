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

use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The one line the shell draws when the terminal is below the floor.
///
/// The separator stays inside the sentence because the frame's tests compare the drawn row against
/// this text, and the frame's ASCII pass draws the stand-in of a terminal that cannot take the
/// glyph.
pub const TOO_SMALL: &str = "Too small · Ctrl+D exit";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the one line on the first row of an area too small to hold the shell.
pub fn draw(frame: &mut Frame, area: Rect, look: &Look) {
    let line = Rect::new(area.x, area.y, area.width, area.height.min(1));
    frame.render_widget(
        Paragraph::new(TOO_SMALL).style(look.role(|roles| roles.note)),
        line,
    );
}
