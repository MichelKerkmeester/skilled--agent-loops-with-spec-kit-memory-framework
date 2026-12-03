// ───────────────────────────────────────────────────────────────────
// MODULE: Palette Confirm
// ───────────────────────────────────────────────────────────────────

//! The confirm line a panel cannot hold whole, drawn alone over the view it covers.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use crate::layout::palette::{confirm_text, confirm_view};
use crate::state::{BotId, Verb};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the confirm line alone over the view a short panel covers, with no frame and no label.
///
/// The view is the body and the two rows under it, because a panel's own inner rows are gone at the
/// smallest sizes and the line must still be read whole before the next key sends it.
pub fn draw_confirm_line(frame: &mut Frame, body: Rect, confirm: &(Verb, BotId), style: Style) {
    let view = confirm_view(body);
    frame.render_widget(Clear, view);
    let (verb, bot) = confirm;
    let rows: Vec<Line> =
        crate::state::wrap(&confirm_text(*verb, bot, false), usize::from(view.width))
            .into_iter()
            .map(|row| Line::styled(row, style))
            .collect();
    frame.render_widget(Paragraph::new(rows), view);
}
