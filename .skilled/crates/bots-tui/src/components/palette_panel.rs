// ───────────────────────────────────────────────────────────────────
// MODULE: Palette Panel
// ───────────────────────────────────────────────────────────────────

//! The command menu panel: its rows, the position its border names and the confirm text it adds.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use crate::components::panel;
use crate::layout::palette::{
    confirm_fit, confirm_text, palette_inner, palette_rect, palette_window, ConfirmFit,
};
use crate::state::State;
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the command menu panel over the body.
pub fn draw_palette(frame: &mut Frame, body: Rect, state: &State, look: &Look) {
    let Some(palette) = state.palette.as_ref() else {
        return;
    };
    let rect = palette_rect(body);
    // The body outside the panel draws blank, so no pane cell shows beside the panel.
    frame.render_widget(Clear, body);
    let text = look.role(|roles| roles.panel);
    let entries = crate::state::palette_listed(state);
    let armed = crate::state::palette_armed(state);
    // The border carries the position, so the panel says where the selection sits without a scrollbar.
    // A list where no row is armed names the match count instead, because the position would name a row Enter ignores.
    let position = match entries.len() {
        0 => " 0 matches ".to_string(),
        matches if !armed => format!(" {matches} matches "),
        matches => format!(" {} of {} ", palette.selected + 1, matches),
    };
    let block = panel::block(look, " Commands ", 0, 0, text)
        .title_top(Line::from(position).right_aligned());
    let inner = palette_inner(rect);
    let visible = (inner.height as usize).saturating_sub(2);
    let (start, end) = palette_window(palette.selected, palette.scroll, visible, entries.len());
    // A confirm line the panel cannot hold whole takes the whole view instead, so the command it
    // names is read in full before the next key sends it.
    if let Some(confirm) = &palette.confirm {
        if !matches!(confirm_fit(state, body), Some(ConfirmFit::Panel)) {
            crate::components::palette_confirm::draw_confirm_line(frame, body, confirm, text);
            return;
        }
    }
    frame.render_widget(block, rect);

    let mut lines = vec![
        Line::from(format!("/{}", crate::text::printable(&palette.filter))),
        Line::from(""),
    ];
    // A filter that matches nothing says so, so an empty panel never reads as a slow one.
    if entries.is_empty() && !palette.filter.is_empty() {
        lines.push(Line::styled(
            format!(
                "Nothing matches {}.",
                crate::text::printable(&palette.filter)
            ),
            text,
        ));
    }
    let name_width = look.spacing().palette_name;
    for (i, entry) in entries.iter().enumerate().take(end).skip(start) {
        if armed && i == palette.selected {
            // The mark sits beside the reverse video, so the selection still reads without it.
            lines.push(Line::styled(
                format!(
                    "{} {:<name_width$}{}",
                    look.glyph(|glyphs| glyphs.focus_mark),
                    entry.command.name(),
                    crate::text::printable(&entry.detail)
                ),
                text.patch(look.role(|roles| roles.row_selected)),
            ));
        } else {
            lines.push(Line::styled(
                format!(
                    "  {:<name_width$}{}",
                    entry.command.name(),
                    crate::text::printable(&entry.detail)
                ),
                text,
            ));
        }
    }
    // A command that acts on a bot says so before it runs, so the panel names what the next key sends.
    if let Some((verb, bot)) = &palette.confirm {
        lines.push(Line::from(""));
        for row in crate::state::wrap(&confirm_text(*verb, bot, true), usize::from(inner.width)) {
            lines.push(Line::styled(row, text));
        }
    }
    frame.render_widget(Paragraph::new(lines), inner);
}
