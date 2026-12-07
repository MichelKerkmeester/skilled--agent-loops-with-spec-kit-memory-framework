// ───────────────────────────────────────────────────────────────────
// MODULE: Context
// ───────────────────────────────────────────────────────────────────

//! The key contexts the screen is in, the conditions a key row reads and the exit hint.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use unicode_width::UnicodeWidthStr;

use crate::ids::{EpochMs, Tab};
use crate::keys::{Cond, Context, ExitKey};
use crate::model::RunState;

use super::{chat_held, ChatMode, Phase, State};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The exit hint: the key that drew it and the tick time it was drawn at.
#[derive(Clone, Debug, PartialEq)]
pub struct ExitHint {
    /// The key that drew the hint.
    pub key: ExitKey,
    /// The tick time the press landed at, the clock the hint ages by.
    pub at: EpochMs,
}

/// How long the exit hint stands, counted from the tick before the press, so the hint stands one to
/// two seconds whatever the tick interval.
pub const EXIT_HINT_MS: EpochMs = 2_000;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The exit hint at a row width, naming an unsent chat draft.
///
/// A draft set aside with Ctrl+S is lost on exit as the composer's is, so it counts as unsent too.
pub fn exit_hint_text(state: &State, width: usize) -> Option<String> {
    let hint = state.exit_hint.as_ref()?;
    let key = hint.key.name();
    // A queued line waits on a send the quit abandons, so the hint says it goes nowhere.
    if state.chat_view.queued.is_some() {
        let long = format!("Second {key} quits · the queued line is not sent");
        if UnicodeWidthStr::width(long.as_str()) <= width {
            return Some(long);
        }
        return Some(format!("{key} again drops queued"));
    }
    let unsent =
        !state.chat_view.draft.trim().is_empty() || !state.chat_view.stash.trim().is_empty();
    match &state.chat_view.bot {
        Some(bot) if unsent => {
            let long = format!("Second {key} quits and drops the unsent draft to {}", bot.0);
            if UnicodeWidthStr::width(long.as_str()) <= width {
                Some(long)
            } else {
                Some(format!("{key} again drops draft"))
            }
        }
        _ => Some(format!("Second {key} quits")),
    }
}

/// The context stack the key map resolves against.
pub fn context_stack(state: &State) -> Vec<Context> {
    stack_with(state, state.palette.is_some())
}

/// The context stack, counting the palette and the help panel as open or closed.
pub(super) fn stack_of(state: &State, palette_open: bool, help_open: bool) -> Vec<Context> {
    if state.too_small() {
        return vec![Context::TooSmall];
    }
    if state.overlay.is_some() {
        return vec![Context::Overlay];
    }
    if palette_open {
        return vec![Context::Palette];
    }
    if help_open {
        return vec![Context::Help];
    }
    if state.themes.is_some() {
        return vec![Context::Themes];
    }
    if detail_open(state) {
        return vec![Context::Detail];
    }
    match state.active_tab {
        Tab::Inbox => vec![Context::Inbox, Context::List],
        Tab::Activity | Tab::Routines => vec![Context::Main, Context::List],
        Tab::Chat => match state.chat_view.mode {
            ChatMode::Main => vec![Context::Main],
            ChatMode::Typing | ChatMode::Picking => vec![Context::Chat],
        },
    }
}

/// The context stack, counting the palette as open or closed.
pub(super) fn stack_with(state: &State, palette_open: bool) -> Vec<Context> {
    stack_of(state, palette_open, state.help.is_some())
}

/// The context stack the help panel lists, the one it was opened from, with its own context left out.
pub(super) fn help_stack(state: &State) -> Vec<Context> {
    stack_of(state, false, false)
}

/// The facts a row's conditions read.
pub fn cond(state: &State) -> Cond {
    cond_with(state, state.palette.is_some())
}

/// The facts a row's conditions read, counting the palette as open or closed.
pub(super) fn cond_with(state: &State, palette_open: bool) -> Cond {
    let overlay = state.overlay.as_ref();
    // The chat pane's own modes count only while no overlay and no palette hold the keys.
    let chat = state.overlay.is_none() && !palette_open && state.active_tab == Tab::Chat;
    Cond {
        inbox_tab: state.active_tab == Tab::Inbox,
        has_options: overlay.is_some_and(|open| !open.options.is_empty()),
        typing: overlay.is_some_and(|open| open.phase == Phase::Typing)
            || (chat && state.chat_view.mode == ChatMode::Typing),
        gone: overlay.is_some_and(|open| open.phase == Phase::Gone),
        sending: overlay.is_some_and(|open| open.phase == Phase::Sending)
            || (chat && state.chat_view.sending.is_some()),
        chat_tab: state.active_tab == Tab::Chat,
        picking: chat && state.chat_view.mode == ChatMode::Picking,
        detail_column: state.detail_column(),
        drill_pending: state.drill_origin.is_some(),
        empty_draft: state.chat_view.draft.is_empty(),
        held: state.active_tab == Tab::Chat && chat_held(state).is_some(),
        queued: state.chat_view.queued.is_some(),
        needs_you_row: needs_you_row(state),
        word_start: chat
            && state.chat_view.mode == ChatMode::Typing
            && (state.chat_view.caret == 0
                || state
                    .chat_view
                    .draft
                    .chars()
                    .nth(state.chat_view.caret - 1)
                    .is_some_and(char::is_whitespace)),
        after_backslash: chat
            && state.chat_view.mode == ChatMode::Typing
            && state.chat_view.caret > 0
            && state.chat_view.draft.chars().nth(state.chat_view.caret - 1) == Some('\\'),
        // The menu and the prompt never hold the keys at once, so one fact serves both confirm lines.
        confirming: (palette_open
            && state
                .palette
                .as_ref()
                .is_some_and(|palette| palette.confirm.is_some()))
            || (state.overlay_view.confirm
                && overlay
                    .is_some_and(|open| matches!(open.phase, Phase::Idle | Phase::Refused(_)))),
    }
}

/// Whether the Activity tab is shown and its selected row waits on an answer.
fn needs_you_row(state: &State) -> bool {
    if state.active_tab != Tab::Activity {
        return false;
    }
    let Some(selected) = state.activity_view.selected.as_ref() else {
        return false;
    };
    state
        .activity
        .rows
        .iter()
        .flat_map(|group| group.rows.iter().map(move |row| (group, row)))
        .any(|(group, row)| {
            row.state == RunState::NeedsYou && &super::activity_key(group, row) == selected
        })
}

/// Whether the detail page is what draws: it was opened and its row is still selected. A read
/// that leaves no row brings the list or its empty state back, so the keys follow that. On the
/// Chat tab the docked fields count as the open detail, so the same keys close them.
pub(crate) fn detail_open(state: &State) -> bool {
    (state.detail && selected_row(state)) || chat_fields_open(state)
}

/// Whether the Chat tab's fields are open in their docked panel.
pub fn chat_fields_open(state: &State) -> bool {
    state.active_tab == Tab::Chat && state.chat_detail
}

/// Whether the active list tab has a selected row.
pub(crate) fn selected_row(state: &State) -> bool {
    match state.active_tab {
        Tab::Activity => state.activity_view.selected.is_some(),
        Tab::Inbox => state.inbox_view.selected.is_some(),
        Tab::Routines => state.routines_view.selected.is_some(),
        Tab::Chat => false,
    }
}
