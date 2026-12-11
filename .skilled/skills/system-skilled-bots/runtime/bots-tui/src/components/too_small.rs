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
use unicode_width::UnicodeWidthStr;

use crate::style::look::Look;
use crate::style::metrics::{MIN_COLS, MIN_ROWS};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The one line the shell draws below the floor: the size the terminal has, the size the screen
/// needs and the key that leaves it.
pub fn line(cols: u16, rows: u16, look: &Look) -> String {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let full = format!(
        "Too small {cols}x{rows} {separator} needs {MIN_COLS}x{MIN_ROWS} {separator} Ctrl+D exit"
    );
    if UnicodeWidthStr::width(full.as_str()) <= usize::from(cols) {
        return full;
    }
    let short = format!("Too small {separator} Ctrl+D exit");
    if UnicodeWidthStr::width(short.as_str()) <= usize::from(cols) {
        return short;
    }
    "Ctrl+D exit".to_string()
}

/// Draws the one line on the first row of an area too small to hold the shell.
pub fn draw(frame: &mut Frame, area: Rect, look: &Look) {
    let row = Rect::new(area.x, area.y, area.width, area.height.min(1));
    frame.render_widget(
        Paragraph::new(line(area.width, area.height, look)).style(look.role(|roles| roles.note)),
        row,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The row the one line draws on a terminal of one size.
    fn drawn(width: u16, height: u16) -> String {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let mut terminal =
            Terminal::new(TestBackend::new(width, height)).expect("the test terminal opens");
        terminal
            .draw(|frame| draw(frame, Rect::new(0, 0, width, height), &look))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        (0..width).map(|x| buffer[(x, 0)].symbol()).collect()
    }

    /// Below the floor the line names the size the terminal has and the size the screen needs, so
    /// the reader knows how far to resize rather than only that the window is short.
    #[test]
    fn the_line_names_the_size_and_the_floor() {
        let row = drawn(48, 6);
        assert!(row.contains("48x6"), "the size is not named: {row:?}");
        assert!(row.contains("24x8"), "the floor is not named: {row:?}");
        assert_eq!(drawn(23, 8).trim_end(), "Too small · Ctrl+D exit");
        assert_eq!(drawn(22, 8).trim_end(), "Ctrl+D exit");
    }
}
