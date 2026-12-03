// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Titles
// ───────────────────────────────────────────────────────────────────

//! The pane titles: the stale title, the filtered title and the chat title.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::components::pane_frame::Pane;
use crate::state::{elapsed_label, BotId, ChatMode, EpochMs, PaneState, State};
use crate::style::look::Look;
use crate::text::{count, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The title a stale pane draws, its name and the age of its last good read.
pub fn stale_title(state: &State, pane: &Pane, last_ok_at: Option<EpochMs>, look: &Look) -> String {
    match last_ok_at {
        Some(at) => format!(
            "{} {} {}",
            pane.name,
            look.glyph(|glyphs| glyphs.separator),
            crate::text::age::stale_label(state.now, at)
        ),
        None => pane.name.to_string(),
    }
}

/// A pane title with the tab's filter appended, so a narrowed list says why it is short.
pub fn filtered_title(title: &str, filter: &str, look: &Look) -> String {
    if filter.is_empty() {
        title.to_string()
    } else {
        format!(
            "{title} {} filter {}",
            look.glyph(|glyphs| glyphs.separator),
            printable(filter)
        )
    }
}

/// The chat pane's title, which names the conversation, its message count and its read state.
pub fn chat_title(
    state: &State,
    bot: Option<&BotId>,
    pane: PaneState,
    ellipsis: &str,
    look: &Look,
) -> String {
    let separator = look.glyph(|glyphs| glyphs.separator);
    if state.chat_view.mode == ChatMode::Picking {
        return format!("Chat {separator} choose a bot");
    }
    let Some(bot) = bot else {
        return "Chat".to_string();
    };
    if matches!(pane, PaneState::Loading | PaneState::Error) {
        return format!("Chat {separator} {}", printable(&bot.0));
    }
    let mut title = format!(
        "Chat {separator} {} {separator} {}",
        printable(&bot.0),
        count(state.chat.rows.messages.len(), "message", "messages")
    );
    if let Some(sending) = state.chat_view.sending_to_chosen() {
        title.push_str(&format!(
            " {separator} sending{ellipsis} {}",
            elapsed_label(state.now - sending.started_at)
        ));
    }
    if pane == PaneState::Stale {
        if let Some(at) = state.chat.last_ok_at {
            title.push_str(&format!(
                " {separator} {}",
                crate::text::age::stale_label(state.now, at)
            ));
        }
    }
    title
}
