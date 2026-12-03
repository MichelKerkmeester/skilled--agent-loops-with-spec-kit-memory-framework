// ───────────────────────────────────────────────────────────────────
// MODULE: Working Line
// ───────────────────────────────────────────────────────────────────

//! The line a chat turn draws while the bot behind it works, carrying the time since the send.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::components::status_mark::{marker, state_color};
use crate::model::{Role, RunState};
use crate::state::{elapsed_label, BotId, State};
use crate::text::printable;
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The working line: the working marker, the bot the turn went to and the time since the send.
pub fn line(state: &State, theme: &Theme, bot: &BotId, width: usize) -> Line<'static> {
    let ascii = theme.ascii;
    let ellipsis = if ascii { "..." } else { "\u{2026}" };
    let colors = theme.colors();
    let name = state
        .chat
        .rows
        .messages
        .iter()
        .rfind(|message| message.role == Role::Human)
        .map_or_else(|| bot.0.clone(), |message| message.bot_id.clone());
    let elapsed = state
        .chat_view
        .sending_to_chosen()
        .map_or(0, |sending| state.now - sending.started_at);
    clip_spans(
        vec![
            Span::styled(
                marker(&RunState::Working, ascii),
                Style::default().fg(state_color(&colors, &RunState::Working)),
            ),
            Span::styled(
                format!(
                    " {} \u{b7} working{ellipsis} {}",
                    printable(&name),
                    elapsed_label(elapsed)
                ),
                Style::default(),
            ),
        ],
        width,
        ascii,
    )
}
