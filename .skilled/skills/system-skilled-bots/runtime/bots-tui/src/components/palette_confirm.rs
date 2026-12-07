// ───────────────────────────────────────────────────────────────────
// MODULE: Palette Confirm
// ───────────────────────────────────────────────────────────────────

//! The confirm line the command menu draws under its entries, and the lone line a frame shows
//! when there is no menu to hold it.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use crate::ids::BotId;
use crate::layout::palette::{confirm_text, confirm_view};
use crate::state::Verb;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The confirm line's rows at one width, the menu's label included, wrapped so the command it
/// names is read whole before the next key sends it.
pub fn lines(
    confirm: &(Verb, BotId),
    name: &str,
    width: usize,
    style: Style,
) -> Vec<Line<'static>> {
    rows(confirm, name, true, width, style)
}

/// Draws the confirm line alone over the view it covers, with no frame and no label.
///
/// The view is the body and the two rows under it, because the line must still be read whole
/// before the next key sends it.
pub fn draw_confirm_line(
    frame: &mut Frame,
    body: Rect,
    confirm: &(Verb, BotId),
    name: &str,
    style: Style,
) {
    let view = confirm_view(body);
    frame.render_widget(Clear, view);
    let rows = rows(confirm, name, false, usize::from(view.width), style);
    frame.render_widget(Paragraph::new(rows), view);
}

/// The wrapped confirm rows, with the menu's label in front of the sentence when it is asked for.
fn rows(
    confirm: &(Verb, BotId),
    name: &str,
    labelled: bool,
    width: usize,
    style: Style,
) -> Vec<Line<'static>> {
    let (verb, bot) = confirm;
    crate::text::wrap(&confirm_text(*verb, bot, name, labelled), width.max(1))
        .into_iter()
        .map(|row| Line::styled(row, style))
        .collect()
}
