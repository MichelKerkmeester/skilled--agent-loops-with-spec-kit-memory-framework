// ───────────────────────────────────────────────────────────────────
// MODULE: Turn
// ───────────────────────────────────────────────────────────────────

//! One transcript turn: the label line naming its sender and its text line.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::components::status_mark::{marker, state_color};
use crate::model::{Role, RunState};
use crate::state::{chat_unanswered, State};
use crate::text::age::clock;
use crate::text::{clip, printable};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The label line of one message: who wrote it, to which bot and when.
pub fn chat_label(state: &State, theme: &Theme, index: usize, width: usize) -> Line<'static> {
    let ascii = theme.ascii;
    let Some(message) = state.chat.rows.messages.get(index) else {
        return Line::from("");
    };
    let at = clock(&message.at);
    match &message.role {
        Role::Human => {
            let mut text = format!(
                "  {} \u{2192} {} \u{b7} {at}",
                printable(&message.by),
                printable(&message.bot_id)
            );
            if chat_unanswered(state, index) {
                text.push_str(" \u{b7} no reply yet");
            }
            Line::from(clip(&text, width, ascii))
        }
        Role::Bot => {
            let state_word = if message.text.starts_with("needs you: ") {
                RunState::NeedsYou
            } else if message.text.starts_with("failed: ") {
                RunState::Failed
            } else {
                RunState::Done
            };
            let colors = theme.colors();
            clip_spans(
                vec![
                    Span::styled(
                        marker(&state_word, ascii),
                        Style::default().fg(state_color(&colors, &state_word)),
                    ),
                    Span::styled(
                        format!(" {} \u{b7} {at}", printable(&message.bot_id)),
                        Style::default(),
                    ),
                ],
                width,
                ascii,
            )
        }
        Role::Unknown(raw) => Line::from(clip(
            &format!(
                "? {} \u{b7} {} \u{b7} {at}",
                printable(raw),
                printable(&message.bot_id)
            ),
            width,
            ascii,
        )),
    }
}

/// One line of message text, cut to the body width in the theme's own measure.
pub fn text_line(text: &str, width: usize, ascii: bool) -> Line<'static> {
    Line::from(clip(text, width, ascii))
}
