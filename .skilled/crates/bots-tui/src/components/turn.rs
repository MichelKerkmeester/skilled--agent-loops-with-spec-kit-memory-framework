// ───────────────────────────────────────────────────────────────────
// MODULE: Turn
// ───────────────────────────────────────────────────────────────────

//! One transcript turn: the label line naming its sender and its text line.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::components::status_mark::{marker, state_color};
use crate::model::{Role, RunState};
use crate::state::{chat_unanswered, State};
use crate::style::look::Look;
use crate::text::age::clock;
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The label line of one message: who wrote it, to which bot and when.
pub fn chat_label(state: &State, look: &Look, index: usize, width: usize) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let label = look.role(|roles| roles.turn_label);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let Some(message) = state.chat.rows.messages.get(index) else {
        return Line::from("");
    };
    let at = clock(&message.at);
    match &message.role {
        Role::Human => {
            let mut text = format!(
                "  {} {} {} {separator} {at}",
                printable(&message.by),
                look.glyph(|glyphs| glyphs.arrow_to),
                printable(&message.bot_id)
            );
            if chat_unanswered(state, index) {
                text.push_str(&format!(" {separator} no reply yet"));
            }
            Line::styled(clip(&text, width, ellipsis), label)
        }
        Role::Bot => {
            let state_word = if message.text.starts_with("needs you: ") {
                RunState::NeedsYou
            } else if message.text.starts_with("failed: ") {
                RunState::Failed
            } else {
                RunState::Done
            };
            clip_spans(
                vec![
                    Span::styled(marker(&state_word, look), state_color(look, &state_word)),
                    Span::styled(
                        format!(" {} {separator} {at}", printable(&message.bot_id)),
                        label,
                    ),
                ],
                width,
                ellipsis,
            )
        }
        Role::Unknown(raw) => Line::styled(
            clip(
                &format!(
                    "? {} {separator} {} {separator} {at}",
                    printable(raw),
                    printable(&message.bot_id)
                ),
                width,
                ellipsis,
            ),
            label,
        ),
    }
}

/// One line of message text, cut to the body width in the look's own measure.
pub fn text_line(text: &str, width: usize, look: &Look) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    Line::styled(
        clip(text, width, ellipsis),
        look.role(|roles| roles.turn_text),
    )
}
