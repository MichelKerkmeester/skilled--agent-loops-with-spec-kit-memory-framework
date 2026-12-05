// ───────────────────────────────────────────────────────────────────
// MODULE: Selection Mark
// ───────────────────────────────────────────────────────────────────

//! The mark an in-app text selection leaves: the cells it covers, patched with the selection role
//! over whatever they already draw.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::Frame;

use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Patches each cell of the region the selection covers with the selection role, so the text
/// under it keeps its glyphs and its ink and only gains the mark.
pub fn draw(frame: &mut Frame, region: Rect, covers: impl Fn(u16, u16) -> bool, look: &Look) {
    let role = look.role(|roles| roles.selection);
    let region = region.intersection(frame.area());
    let buffer = frame.buffer_mut();
    for row in region.y..region.bottom() {
        for column in region.x..region.right() {
            if covers(column, row) {
                if let Some(cell) = buffer.cell_mut((column, row)) {
                    cell.set_style(role);
                }
            }
        }
    }
}
