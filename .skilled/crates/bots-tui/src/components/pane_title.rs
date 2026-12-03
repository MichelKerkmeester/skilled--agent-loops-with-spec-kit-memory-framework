// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Titles
// ───────────────────────────────────────────────────────────────────

//! The pane titles: the stale title, the filtered title and the chat title.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::components::pane_frame::Pane;
use crate::state::{elapsed_label, BotId, ChatMode, EpochMs, PaneState, State};
use crate::text::{count, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The title a stale pane draws, its name and the age of its last good read.
pub fn stale_title(state: &State, pane: &Pane, last_ok_at: Option<EpochMs>) -> String {
    match last_ok_at {
        Some(at) => format!(
            "{} \u{b7} {}",
            pane.name,
            crate::text::age::stale_label(state.now, at)
        ),
        None => pane.name.to_string(),
    }
}

/// A pane title with the tab's filter appended, so a narrowed list says why it is short.
pub fn filtered_title(title: &str, filter: &str) -> String {
    if filter.is_empty() {
        title.to_string()
    } else {
        format!("{title} \u{b7} filter {}", printable(filter))
    }
}

/// The chat pane's title, which names the conversation, its message count and its read state.
pub fn chat_title(state: &State, bot: Option<&BotId>, pane: PaneState, ellipsis: &str) -> String {
    if state.chat_view.mode == ChatMode::Picking {
        return "Chat \u{b7} choose a bot".to_string();
    }
    let Some(bot) = bot else {
        return "Chat".to_string();
    };
    if matches!(pane, PaneState::Loading | PaneState::Error) {
        return format!("Chat \u{b7} {}", printable(&bot.0));
    }
    let mut title = format!(
        "Chat \u{b7} {} \u{b7} {}",
        printable(&bot.0),
        count(state.chat.rows.messages.len(), "message", "messages")
    );
    if let Some(sending) = state.chat_view.sending_to_chosen() {
        title.push_str(&format!(
            " \u{b7} sending{ellipsis} {}",
            elapsed_label(state.now - sending.started_at)
        ));
    }
    if pane == PaneState::Stale {
        if let Some(at) = state.chat.last_ok_at {
            title.push_str(&format!(
                " \u{b7} {}",
                crate::text::age::stale_label(state.now, at)
            ));
        }
    }
    title
}
