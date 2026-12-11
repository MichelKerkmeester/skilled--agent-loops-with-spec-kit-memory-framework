// ───────────────────────────────────────────────────────────────────
// MODULE: Reducer
// ───────────────────────────────────────────────────────────────────

//! How the state changes: the reducer's entry points and one file per area.

/// Answers and operator verbs.
pub mod answers;

/// The chat's actions and replies.
pub mod chat;

/// The list and drill actions, selection and scroll.
pub mod lists;

/// The answer panel's actions.
pub mod overlay;

/// Reads, replies, generations and identity.
pub mod reads;

/// Tabs, palette and help actions.
pub mod shell;

#[cfg(test)]
/// Fixtures the reducer tests share.
mod test_support;

#[cfg(test)]
/// The keys and clicks that take the operator to what needs them.
mod attention_tests;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{EpochMs, Surface, Tab};
use crate::keys::{self, Action, Context, Key};
use crate::layout::chat::{chat_max_scroll, viewer_max};
use crate::state::{
    activity_keys, cond, context_stack, detail_open, filtered_view, first_run, history_preview,
    inbox_keys, routine_keys, selected_row, theme_choices, ChatMode, Effect, ExitHint,
    HistorySearch, Msg, NoticeKey, PickerRow, Size, State, ThemeList, Toast, TranscriptSearch,
    EXIT_HINT_MS, TOAST_MS,
};
use crate::text::draft::{byte_at, draft_byte, line_end};

use self::answers::{on_answered, on_verb_sent};
use self::chat::{
    chat_first_choice, chat_on_paste, draft_failed_run, early_draft, file_list_key,
    history_search_key, list_owed_conversations, on_chat_action, on_chat_progress, on_chat_sent,
    on_conversations_listed, on_renamed, open_rename, rename_key, rename_paste,
    transcript_search_key, viewer_key,
};
use self::lists::{
    clamp_scroll, on_drill_action, on_list_action, open_next_waiting, show_bot, show_bot_step,
};
use self::overlay::{on_overlay_action, overlay_on_paste};
use self::reads::{issue_chat_fetch, issue_fetch, on_fetched, refresh};
use self::shell::{on_shell_action, scroll_help};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Reduces one message and returns the effects it asks for, then keeps the runs the operator has
/// now seen: a status read counts the runs of bots it names for the first time as seen, and the bot
/// the main pane shows never reads as unseen.
pub fn update(state: &mut State, msg: Msg) -> Vec<Effect> {
    let status_read = matches!(
        msg,
        Msg::Fetched {
            surface: Surface::Status,
            ..
        }
    );
    let effects = reduce(state, msg);
    close_stale_rename(state);
    drop_stale_failed_turn(state);
    if status_read {
        crate::state::baseline_seen(state);
    }
    crate::state::note_seen(state);
    effects
}

/// Drops the failed turn once the pane shows another conversation, whatever moved it, so a refused
/// line never stands in a transcript it was not written for.
fn drop_stale_failed_turn(state: &mut State) {
    let stale = state.chat_view.failed.as_ref().is_some_and(|failed| {
        state.chat_view.bot.as_ref() != Some(&failed.bot)
            || state.chat_view.conversation != failed.conversation
    });
    if stale {
        state.chat_view.failed = None;
    }
}

/// Closes the rename prompt once the Chat tab no longer shows the conversation it was opened for,
/// whatever moved it, so a rename never lands on a conversation the operator is not looking at.
fn close_stale_rename(state: &mut State) {
    let stale = state.rename.as_ref().is_some_and(|prompt| {
        state.active_tab != Tab::Chat
            || state.chat_view.mode != crate::state::ChatMode::Main
            || state.chat_view.bot.as_ref() != Some(&prompt.bot)
            || state.chat_view.conversation != prompt.conversation
    });
    if stale {
        state.rename = None;
    }
}

/// Reduces one message and returns the effects it asks for.
fn reduce(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        // The copy key copies the selection, and with nothing selected it does nothing, so it never
        // falls through to the exit key it shares a letter with.
        Msg::Key(Key::CopySelection) => {
            mark_touched(state);
            copy_selection(state)
        }
        Msg::Key(key) => {
            mark_touched(state);
            // Moving, confirming or typing leaves the selection behind, as a terminal's does.
            if matches!(
                key,
                Key::Up | Key::Down | Key::Left | Key::Right | Key::Enter | Key::Char(_)
            ) {
                state.selection = None;
            }
            // The rename prompt takes the keys it names while it is open, so a typed title never
            // reaches the draft and Enter never sends.
            if state.rename.is_some() {
                if let Some(effects) = rename_key(state, key) {
                    return effects;
                }
            }
            // The file list takes the keys it names while it is open, so Enter never sends.
            if state.file_list.is_some() {
                if let Some(effects) = file_list_key(state, key) {
                    return effects;
                }
            }
            // The transcript search line takes the keys it names while it is open.
            if state.transcript_search.is_some() {
                if let Some(effects) = transcript_search_key(state, key) {
                    return effects;
                }
            }
            // The history search line takes the keys it names while it is open.
            if state.history_search.is_some() {
                if let Some(effects) = history_search_key(state, key) {
                    return effects;
                }
            }
            // The viewer is read-only and full screen, so it takes every key but the exit keys.
            if state.viewer.is_some() {
                if let Some(effects) = viewer_key(state, key) {
                    return effects;
                }
            }
            // Before the first status read chooses a bot the composer does not exist yet, so a
            // typed character waits in the draft, which the composer shows once the read focuses it.
            if early_draft(state) {
                match key {
                    // On an empty draft `?` and `/` keep opening help and the menu, as `?` does
                    // in a focused composer, so the first key can still reach them.
                    Key::Char('?' | '/') if state.chat_view.draft.is_empty() => {}
                    Key::Char(c) => {
                        let at = byte_at(&state.chat_view.draft, state.chat_view.caret);
                        state.chat_view.draft.insert(at, c);
                        state.chat_view.caret += 1;
                        return Vec::new();
                    }
                    Key::Backspace if state.chat_view.caret > 0 => {
                        state.chat_view.caret -= 1;
                        let at = byte_at(&state.chat_view.draft, state.chat_view.caret);
                        state.chat_view.draft.remove(at);
                        return Vec::new();
                    }
                    _ => {}
                }
            }
            let tab = state.active_tab;
            let effects = on_key(state, key);
            if state.active_tab != tab {
                state.selection = None;
            }
            effects
        }
        Msg::Wheel { up } => {
            mark_touched(state);
            // The selection holds cells, so text scrolled under it is not what was selected.
            state.selection = None;
            if state.viewer.is_some() {
                let key = if up { Key::Up } else { Key::Down };
                return viewer_key(state, key).unwrap_or_default();
            }
            on_wheel(state, up)
        }
        Msg::Click { column, row } => {
            mark_touched(state);
            state.selection = None;
            state.press = press_cell(state, column, row);
            on_click(state, column, row)
        }
        Msg::Drag { column, row } => {
            on_drag(state, column, row);
            Vec::new()
        }
        // A release ends the drag and copies what it selected, as Claude Code copies on release.
        Msg::FilesListed { id, files } => {
            if let Some(list) = state.file_list.as_mut().filter(|list| list.id == id) {
                list.files = Some(files);
                list.selected = 0;
            }
            Vec::new()
        }
        Msg::Release => {
            let dragged = state.press.take().is_some();
            if dragged {
                copy_selection(state)
            } else {
                Vec::new()
            }
        }
        Msg::OpenAt { column, row } => {
            mark_touched(state);
            open_at(state, column, row)
        }
        Msg::Toast { text, failed } => {
            state.toast = Some(Toast {
                text,
                failed,
                until: state.now.saturating_add(TOAST_MS),
            });
            Vec::new()
        }
        Msg::Copied(copied) => {
            let (text, failed) = crate::clipboard::toast_text(&copied);
            state.toast = Some(Toast {
                text,
                failed,
                until: state.now.saturating_add(TOAST_MS),
            });
            Vec::new()
        }
        Msg::MultiClick { column, row, count } => {
            on_multi_click(state, column, row, count);
            Vec::new()
        }
        // A paste is one message and never a key, so it can only add text to a typed line.
        Msg::Paste(text) => {
            mark_touched(state);
            if let Some(search) = state.history_search.as_mut() {
                // A paste types its first line into the search text, never into the draft.
                search
                    .query
                    .push_str(text.lines().next().unwrap_or_default());
                search.skip = 0;
                history_preview(state);
                return Vec::new();
            }
            if let Some(search) = state
                .transcript_search
                .as_mut()
                .filter(|search| search.typing)
            {
                // The transcript search takes the paste's first line as it takes typed text.
                search
                    .query
                    .push_str(text.lines().next().unwrap_or_default());
                search.at = 0;
                return Vec::new();
            }
            if let Some(prompt) = state.rename.as_mut() {
                // A title is one line, so a pasted line break reads as a space.
                prompt.text.push_str(&rename_paste(&text));
                return Vec::new();
            }
            overlay_on_paste(state, &text);
            palette_on_paste(state, &text);
            chat_on_paste(state, &text);
            Vec::new()
        }
        Msg::Resize { cols, rows } => {
            state.selection = None;
            state.press = None;
            on_resize(state, cols, rows);
            Vec::new()
        }
        // A theme named at start is the operator's choice, so a reported scheme changes nothing
        // under it.
        Msg::ColorScheme { dark } => {
            if state.launch_theme == crate::style::look::ThemeName::System {
                state.live_dark = Some(dark);
            }
            Vec::new()
        }
        // A report changes only what the screen knows of the operator's attention, so it starts no
        // read and moves no selection. `update` marks the shown run seen after it, which is how a
        // return of focus catches up on what landed while the terminal was away.
        Msg::Focus { focused } => {
            state.focus = if focused {
                crate::state::Focus::Focused
            } else {
                crate::state::Focus::Unfocused
            };
            Vec::new()
        }
        Msg::Tick { now } => on_tick(state, now),
        Msg::Branch { name } => {
            state.branch = name;
            Vec::new()
        }
        Msg::InputClosed => vec![Effect::Quit { code: 0 }],
        Msg::Terminate { signal } => vec![Effect::Quit { code: 128 + signal }],
        Msg::Fetched {
            surface,
            generation,
            outcome,
        } => {
            let pending = state.identity_pending();
            on_fetched(state, surface, generation, outcome);
            let mut effects = Vec::new();
            // Until the status read names this checkout, no other pane can issue a filtered read.
            // Give those panes the same failure so their loading state does not hide the cause.
            if surface == Surface::Status && generation == state.status.generation {
                if let Some(error) = state.status.error.clone() {
                    state.inbox.error = Some(error.clone());
                    state.activity.error = Some(error.clone());
                    state.routines.error = Some(error);
                }
            }
            // The first status read names the bots, so the chat pane can choose one and read it.
            if surface == Surface::Status && chat_first_choice(state) {
                effects.extend(issue_chat_fetch(state));
            }
            // A status read that ends the pending state is the first one that can filter the other
            // reads, so the panes' own reads are issued now instead of at the next poll.
            if surface == Surface::Status && pending && !state.identity_pending() {
                effects.extend(issue_fetch(&mut state.inbox, Surface::Inbox, None));
                effects.extend(issue_fetch(&mut state.activity, Surface::Activity, None));
                match state.active_tab {
                    Tab::Activity => {}
                    Tab::Routines => {
                        effects.extend(issue_fetch(&mut state.routines, Surface::Routines, None));
                    }
                    Tab::Chat => {
                        effects.extend(issue_chat_fetch(state));
                    }
                    Tab::Inbox => {}
                }
            }
            if surface == Surface::Chat {
                effects.extend(list_owed_conversations(state));
            }
            effects
        }
        // A landed write is news, so the next poll waits five seconds.
        Msg::Answered {
            id,
            text,
            scope,
            outcome,
        } => {
            mark_touched(state);
            on_answered(state, id, text, scope, outcome);
            Vec::new()
        }
        Msg::VerbSent { verb, bot, outcome } => {
            mark_touched(state);
            on_verb_sent(state, verb, bot, outcome)
        }
        Msg::ChatProgress { bot, step } => {
            on_chat_progress(state, bot, step);
            Vec::new()
        }
        Msg::ChatSent {
            bot,
            conversation,
            text,
            outcome,
        } => {
            mark_touched(state);
            on_chat_sent(state, bot, conversation, text, outcome)
        }
        Msg::ConversationsListed { bot, outcome } => on_conversations_listed(state, bot, outcome),
        Msg::Renamed {
            bot,
            conversation,
            title,
            outcome,
        } => {
            mark_touched(state);
            on_renamed(state, bot, conversation, title, outcome)
        }
        Msg::ThreadLost { .. } => vec![Effect::Quit { code: 1 }],
    }
}

/// Ends the quiet wait on a key, a paste or a landed write, and pulls the next poll in to five seconds from now.
fn mark_touched(state: &mut State) {
    state.quiet = false;
    state.next_poll_at = state.next_poll_at.min(state.now + 5_000);
}

/// Sets the clock and refreshes when the poll is due.
pub fn on_tick(state: &mut State, now: EpochMs) -> Vec<Effect> {
    tick_exit_hint(state, now);
    state.now = now;
    if now >= state.next_poll_at {
        refresh(state)
    } else {
        Vec::new()
    }
}

/// Clears the exit hint once two seconds have passed since the tick before the press, so a press
/// the operator walked away from stops offering to quit, and the hint stands as long while a send
/// ticks fast as on the idle tick.
fn tick_exit_hint(state: &mut State, now: EpochMs) {
    let Some(hint) = state.exit_hint.as_ref() else {
        return;
    };
    if now.saturating_sub(hint.at) >= EXIT_HINT_MS {
        state.exit_hint = None;
    }
}

/// Stores the new terminal size and re-clamps the scroll.
pub fn on_resize(state: &mut State, cols: u16, rows: u16) {
    state.size = Size { cols, rows };
    clamp_scroll(state);
}

/// Turns one key press into the action it binds and applies it.
///
/// Any key but an exit key clears the hint first, because only a second exit press may quit.
pub fn on_key(state: &mut State, key: Key) -> Vec<Effect> {
    let stack = context_stack(state);
    let facts = cond(state);
    // A modified Enter binds only while typing a chat draft, so everywhere else it is the Enter a
    // terminal without the modifier would have sent.
    let action = keys::resolve(&stack, &key, &facts).or_else(|| match key {
        Key::ShiftEnter | Key::AltEnter => keys::resolve(&stack, &Key::Enter, &facts),
        _ => None,
    });
    if !matches!(action, Some(Action::Exit(_))) {
        state.exit_hint = None;
    }
    // Any key but a step through the column ends the walk, so the bots it showed take the place
    // their seen runs give them.
    if !matches!(action, Some(Action::NextBot | Action::PrevBot)) {
        state.held_rank.clear();
    }
    match action {
        Some(action) => apply(state, action),
        None => Vec::new(),
    }
}

/// One wheel step: it scrolls the open panel, or else the body's list or transcript, one step.
///
/// The help panel, the menu and the prompt each hold the keys while open, so the wheel moves what
/// the operator is reading there. The open detail has nothing to scroll. Without `--mouse` the
/// wheel is unbound, so a report from a terminal another program left in mouse mode moves nothing.
fn on_wheel(state: &mut State, up: bool) -> Vec<Effect> {
    // The theme list is exclusive, so the wheel moves nothing under it.
    if !state.mouse || state.too_small() || detail_open(state) || state.themes.is_some() {
        return Vec::new();
    }
    let step = if up { Action::MoveUp } else { Action::MoveDown };
    if state.help.is_some() || state.health.is_some() {
        scroll_help(state, up, 1);
        return Vec::new();
    }
    if let Some(palette) = state.palette.as_ref() {
        // The confirm line holds the menu still, so a wheel step never moves past the verb it names.
        if palette.confirm.is_some() {
            return Vec::new();
        }
        let move_row = if up {
            Action::PaletteUp
        } else {
            Action::PaletteDown
        };
        return on_shell_action(state, move_row);
    }
    if state.overlay.is_some() {
        return on_overlay_action(state, step);
    }
    match state.active_tab {
        // The picker is a list, so the wheel walks it. Otherwise the wheel scrolls the transcript,
        // also while a draft is typed, where the arrows walk the draft and the history instead.
        Tab::Chat if state.chat_view.mode == ChatMode::Picking => on_chat_action(state, step),
        Tab::Chat => {
            chat::scroll_lines(state, up);
            Vec::new()
        }
        Tab::Activity | Tab::Inbox | Tab::Routines => on_list_action(state, step),
    }
}

/// A left click: on a footer key hint it runs that key, on the tab bar it selects the tab under the
/// pointer, as its Alt key does, and on a list row it selects that row, as the arrow keys would.
///
/// A click counts only where the tab keys bind, so an open panel, prompt or detail keeps the keys,
/// and only under `--mouse`, as the wheel.
fn on_click(state: &mut State, column: u16, row: u16) -> Vec<Effect> {
    if !state.mouse {
        return Vec::new();
    }
    // A click anywhere but on a bot's line ends a walk through the column, as a key does.
    if sidebar_bot_at(state, column, row).is_none() {
        state.held_rank.clear();
    }
    // A key hint on the footer runs its key in whatever context the footer draws, so a click on
    // `Esc close` closes the open panel as `Esc` would.
    if !state.too_small() {
        if let Some(key) = crate::components::footer_keys::key_at(state, column, row) {
            return update(state, Msg::Key(key));
        }
    }
    // The viewer covers the Chat pane, so a click on it never reaches the rows hidden under it.
    // A press there still starts a selection, and the tab bar still takes its click.
    if state.viewer.is_some() && row != 0 {
        return Vec::new();
    }
    if let Some(effects) = click_panel(state, column, row) {
        return effects;
    }
    // An ask's list row takes a click as the arrows and `Enter` would take it, so a choice that
    // opens a confirm line opens it and a click never answers past one.
    if state.overlay.is_some() && !state.overlay_view.confirm {
        if let Some(index) = crate::layout::overlay::list_row_at(state, column, row) {
            state.overlay_view.cursor = Some(index);
            return on_overlay_action(state, Action::PickRow);
        }
    }
    // The Chat pane's own rows take a click while no panel, prompt or fields panel is open, also
    // while the picker or a draft holds the keys.
    let bare = state.palette.is_none()
        && state.help.is_none()
        && state.health.is_none()
        && state.themes.is_none()
        && state.overlay.is_none()
        && state.rename.is_none()
        && !state.chat_detail;
    // A bot's line in the bots column shows that bot, on the Chat tab and on every list.
    if bare && row != 0 && !state.too_small() {
        if let Some(bot) = sidebar_bot_at(state, column, row) {
            return show_bot(state, &bot);
        }
    }
    if bare && row != 0 && !state.too_small() {
        if let Some(effects) = click_chat(state, column, row) {
            return effects;
        }
    }
    let stack = context_stack(state);
    // A focused composer keeps its draft across a tab change, as its `Alt` keys show, so the tab
    // bar takes a click there too.
    let typing = stack.first() == Some(&Context::Chat) && state.chat_view.mode == ChatMode::Typing;
    if typing && row == 0 {
        return match crate::components::tab_bar::tab_at(state, state.size.cols, column) {
            Some(tab) => on_shell_action(state, Action::SelectTab(tab)),
            None => Vec::new(),
        };
    }
    if !matches!(stack.first(), Some(Context::Main | Context::Inbox)) {
        return Vec::new();
    }
    if row != 0 {
        click_row(state, column, row);
        return Vec::new();
    }
    match crate::components::tab_bar::tab_at(state, state.size.cols, column) {
        Some(tab) => on_shell_action(state, Action::SelectTab(tab)),
        None => Vec::new(),
    }
}

/// The bot whose line in the bots column sits under a cell, absent off the column's text, on its
/// blanks and on its overflow line.
fn sidebar_bot_at(state: &State, column: u16, row: u16) -> Option<String> {
    let area = ratatui::layout::Rect::new(0, 0, state.size.cols, state.size.rows);
    let body = crate::layout::frame::bands(area).body;
    let pane = crate::layout::frame::split_body(body, state.column_width()).sidebar?;
    let compact = state.compact_column();
    let rect = if compact {
        crate::layout::pane::compact_inset(pane)
    } else {
        crate::layout::pane::inset(pane)
    };
    if !rect.contains(ratatui::layout::Position::new(column, row)) {
        return None;
    }
    let (rows, index) = (usize::from(rect.height), usize::from(row - rect.y));
    if compact {
        return crate::components::sidebar::compact_bot_at(state, rows, index);
    }
    crate::components::sidebar::bot_at(state, rows, index)
}

/// The region a selection made from one cell is held in: the viewer's whole body while it is open,
/// which runs under the bots sidebar's column too, and otherwise the text inside the rule of the
/// pane the cell stands in, so a copy never carries a pane's rule or the gap beside it.
fn select_region_at(state: &State, column: u16, row: u16) -> ratatui::layout::Rect {
    use crate::layout::pane::{geometry, inset, PaneKind};
    if state.viewer.is_some() {
        let area = ratatui::layout::Rect::new(0, 0, state.size.cols, state.size.rows);
        return crate::layout::frame::bands(area).body;
    }
    let body = crate::layout::frame::body_rect(state);
    let kind = match (state.active_tab == Tab::Chat, state.sidebar()) {
        (true, true) => PaneKind::SidebarPage,
        (true, false) => PaneKind::Chat,
        (false, true) => PaneKind::SidebarList,
        (false, false) => PaneKind::List,
    };
    let placed = geometry(body, kind);
    let at = ratatui::layout::Position::new(column, row);
    match (placed.detail_frame, placed.detail) {
        (Some(frame), Some(detail)) if frame.contains(at) => detail,
        _ => inset(placed.frame),
    }
}

/// The body cell a press lands on, where a drag may start a selection, absent off the body, too
/// small a screen, or without capture.
fn press_cell(state: &State, column: u16, row: u16) -> Option<(u16, u16)> {
    let region = select_region_at(state, column, row);
    let inside = region.contains(ratatui::layout::Position::new(column, row));
    (state.mouse && !state.too_small() && inside).then_some((column, row))
}

/// The effect that opens the web link under a Cmd-click or Ctrl-click in the body. Only `http`
/// and `https` links open, and a modified click on anything else does nothing.
fn open_at(state: &State, column: u16, row: u16) -> Vec<Effect> {
    if press_cell(state, column, row).is_none() {
        return Vec::new();
    }
    let region = select_region_at(state, column, row);
    let frame = crate::selection::frame(state);
    let rows = select_rows(state);
    let row_of = |y: u16| {
        rows.iter()
            .find(|(at, _)| *at == y)
            .map_or(crate::selection::Row::Drawn, |(_, kind)| *kind)
    };
    match crate::selection::url_at(&frame, region, column, row, &row_of) {
        Some(url) => vec![Effect::OpenUrl { url }],
        None => Vec::new(),
    }
}

/// What each drawn row of the body holds for a copy or a link: the transcript's rows on the Chat
/// tab, and nothing elsewhere, where every row copies as it is drawn.
fn select_rows(state: &State) -> Vec<(u16, crate::selection::Row)> {
    if state.active_tab != Tab::Chat || state.viewer.is_some() {
        return Vec::new();
    }
    let area = crate::layout::frame::body_rect(state);
    crate::screens::chat::transcript_rows(state, &plain_look(), area)
        .into_iter()
        .map(|(y, kind)| {
            let kind = match kind {
                Some((from, join)) => crate::selection::Row::Text { from, join },
                None => crate::selection::Row::Skip,
            };
            (y, kind)
        })
        .collect()
}

/// The effect that copies the selection's text, none while nothing or only blanks are selected.
fn copy_selection(state: &State) -> Vec<Effect> {
    let Some(selection) = state.selection else {
        return Vec::new();
    };
    let rows = select_rows(state);
    let row_of = |y: u16| {
        rows.iter()
            .find(|(at, _)| *at == y)
            .map_or(crate::selection::Row::Drawn, |(_, kind)| *kind)
    };
    let text = selection.text_in(&crate::selection::frame(state), &row_of);
    if text.trim().is_empty() {
        return Vec::new();
    }
    vec![Effect::Copy { text }]
}

/// A drag from a body press selects every cell from the press to the pointer in reading order,
/// held inside the body.
fn on_drag(state: &mut State, column: u16, row: u16) {
    let Some(anchor) = state.press else {
        return;
    };
    let region = select_region_at(state, anchor.0, anchor.1);
    let head = (
        column.clamp(region.x, region.right().saturating_sub(1)),
        row.clamp(region.y, region.bottom().saturating_sub(1)),
    );
    state.selection = (head != anchor).then_some(crate::state::Selection {
        anchor,
        head,
        region,
    });
}

/// A double-click selects the word, file path or URL under the pointer, a triple-click its row.
fn on_multi_click(state: &mut State, column: u16, row: u16, count: u8) {
    if press_cell(state, column, row).is_none() {
        return;
    }
    let region = select_region_at(state, column, row);
    let frame = crate::selection::frame(state);
    state.selection = if count >= 3 {
        crate::selection::line_at(&frame, region, row)
    } else {
        crate::selection::word_at(&frame, region, column, row)
    };
    // The press stays, so the release that follows copies the word or the line.
}

/// A click on an open panel's own row: a command menu entry runs as `Enter` on it would, through
/// its confirm line where the entry has one, and a theme list row is kept as `Enter` keeps it.
///
/// Absent when no such row is under the pointer, so the caller's guards decide the rest. The
/// menu waits on its confirm line, so while that line is drawn an entry click does nothing.
fn click_panel(state: &mut State, column: u16, row: u16) -> Option<Vec<Effect>> {
    if state.help.is_some() || state.health.is_some() {
        return None;
    }
    if state.themes.is_some() {
        let at = crate::layout::palette::theme_row_at(state, column, row)?;
        let steps = at as isize - state.themes.as_ref().map_or(0, |list| list.selected) as isize;
        // The arrows preview each theme they pass, so the click walks there the same way.
        let key = if steps < 0 { Key::Up } else { Key::Down };
        for _ in 0..steps.unsigned_abs() {
            update(state, Msg::Key(key));
        }
        return Some(update(state, Msg::Key(Key::Enter)));
    }
    if state
        .palette
        .as_ref()
        .is_some_and(|palette| palette.confirm.is_none())
    {
        let at = crate::layout::palette::menu_entry_at(state, column, row)?;
        if let Some(palette) = state.palette.as_mut() {
            palette.selected = at;
            palette.armed_by_move = true;
        }
        return Some(update(state, Msg::Key(Key::Enter)));
    }
    None
}

/// A click on the Chat tab's own rows: a picker row picks that bot or conversation as `Enter`
/// does, a welcome key line runs its key's action, and a transcript marker jumps to the end it
/// names.
fn click_chat(state: &mut State, column: u16, row: u16) -> Option<Vec<Effect>> {
    if state.active_tab != Tab::Chat {
        return None;
    }
    let area = crate::layout::frame::body_rect(state);
    let look = plain_look();
    if let Some(picked) = crate::screens::chat::picker_row_at(state, &look, area, column, row) {
        let (bot, conversation) = match picked {
            PickerRow::Bot(bot) => (bot, None),
            PickerRow::Conversation(bot, conversation) => (bot, Some(conversation)),
        };
        state.chat_view.picker_selected = Some(bot);
        state.chat_view.picker_conversation = conversation;
        return Some(update(state, Msg::Key(Key::Enter)));
    }
    if let Some(target) = crate::screens::chat::welcome_at(state, &look, area, column, row) {
        use crate::components::welcome::Target;
        return Some(match target {
            // The composer takes the keys as `Enter` at rest gives them, and a focused one stays.
            Target::Focus if state.chat_view.mode != ChatMode::Typing => {
                update(state, Msg::Key(Key::Enter))
            }
            Target::Focus => Vec::new(),
            Target::Tab(tab) => on_shell_action(state, Action::SelectTab(tab)),
            Target::Help => on_shell_action(state, Action::OpenHelp),
            Target::Menu => on_shell_action(state, Action::OpenPalette),
        });
    }
    // A queued line is sent as typed and no key edits it, so a click on it focuses the composer
    // under it, as `Enter` at rest does, and leaves the line as it is.
    if crate::screens::chat::queued_at(state, &look, area, column, row) {
        if state.chat_view.mode != ChatMode::Typing {
            return Some(update(state, Msg::Key(Key::Enter)));
        }
        return Some(Vec::new());
    }
    // A click in the composer focuses it, as `Enter` at rest does, and in a focused composer puts
    // the caret on the clicked cell, so a wide character or a wrapped row is reached the way the
    // arrows reach it.
    if let Some(index) = crate::screens::chat::composer_index_at(state, &look, area, column, row) {
        // At rest the composer shows no draft, so the click focuses it and keeps the caret; a
        // focused composer draws the draft, so the click puts the caret on the clicked cell.
        if state.chat_view.mode != ChatMode::Typing {
            return Some(update(state, Msg::Key(Key::Enter)));
        }
        // The file list narrows on the text between its `@` and the caret, so a caret moved by a
        // click would splice its path into the wrong place: the list closes instead.
        state.file_list = None;
        state.chat_view.caret = index.min(state.chat_view.draft.chars().count());
        return Some(Vec::new());
    }
    if let Some(key) = crate::screens::chat::notice_at(state, &look, area, column, row) {
        return Some(match key {
            NoticeKey::Resend => update(state, Msg::Key(Key::Enter)),
            NoticeKey::Retry => apply(state, Action::Refresh),
        });
    }
    let earlier = crate::screens::chat::marker_at(state, &look, area, column, row)?;
    state.chat_view.scroll_from_bottom = if earlier { chat_max_scroll(state) } else { 0 };
    Some(Vec::new())
}

/// Selects the list row drawn under a click, and nothing when the cell draws no row.
///
/// The row comes from the keys each list screen builds beside the lines it draws, so the caption,
/// a heading that never folds, the blank rows between groups and the rows under the last one
/// select nothing, while a folding group's heading selects itself and opens the group. Where a row stands depends on the state and the body's size alone, never on colour or
/// glyphs, so any look reads it.
fn click_row(state: &mut State, column: u16, row: u16) {
    if first_run(state) {
        return;
    }
    let shown = filtered_view(state);
    let area = crate::layout::frame::body_rect(state);
    let look = plain_look();
    match state.active_tab {
        Tab::Activity => {
            let Some(key) =
                crate::screens::activity::activity_row_at(&shown, &look, area, column, row)
            else {
                return;
            };
            let Some(index) = activity_keys(state).iter().position(|one| one == &key) else {
                return;
            };
            state.activity_view.selected = Some(key);
            state.activity_view.anchor = index;
        }
        Tab::Inbox => {
            let Some(id) = crate::screens::inbox::inbox_row_at(&shown, &look, area, column, row)
            else {
                return;
            };
            let Some(index) = inbox_keys(state).iter().position(|one| one == &id) else {
                return;
            };
            state.inbox_view.selected = Some(id);
            state.inbox_view.anchor = index;
        }
        Tab::Routines => {
            let Some(bot) =
                crate::screens::routines::routine_row_at(&shown, &look, area, column, row)
            else {
                return;
            };
            let Some(index) = routine_keys(state).iter().position(|one| one == &bot) else {
                return;
            };
            state.routines_view.selected = Some(bot);
            state.routines_view.anchor = index;
        }
        Tab::Chat => return,
    }
    clamp_scroll(state);
}

/// Routes one action to the arm that owns it.
pub fn apply(state: &mut State, action: Action) -> Vec<Effect> {
    let chat = state.active_tab == Tab::Chat && state.overlay.is_none() && state.palette.is_none();
    match action {
        Action::Quit => vec![Effect::Quit { code: 0 }],
        Action::TranscriptSearch => {
            if chat && state.chat_view.bot.is_some() {
                state.transcript_search = Some(TranscriptSearch {
                    query: String::new(),
                    typing: true,
                    at: 0,
                    scroll: state.chat_view.scroll_from_bottom,
                });
            }
            Vec::new()
        }
        Action::HistorySearch => {
            if state.chat_view.mode == ChatMode::Typing {
                state.history_search = Some(HistorySearch {
                    query: String::new(),
                    skip: 0,
                    draft: state.chat_view.draft.clone(),
                    caret: state.chat_view.caret,
                });
            }
            Vec::new()
        }
        Action::OpenViewer => {
            if chat && state.chat_view.bot.is_some() {
                state.selection = None;
                state.viewer = Some(viewer_max(state));
            }
            Vec::new()
        }
        // The loop clears the terminal on this effect, so no field of the state moves.
        Action::Redraw => vec![Effect::Redraw],
        Action::ToggleHighlight => {
            state.chat_view.highlight_off = !state.chat_view.highlight_off;
            Vec::new()
        }
        Action::OpenThemes => {
            // The cursor opens on the theme the screen draws, so the first frame previews nothing new.
            let choices = theme_choices(state);
            let shown = state.theme.unwrap_or(state.launch_theme);
            let selected = choices.iter().position(|name| *name == shown).unwrap_or(0);
            state.themes = Some(ThemeList {
                selected,
                opened_with: state.theme,
            });
            Vec::new()
        }
        Action::ThemeUp | Action::ThemeDown => {
            let choices = theme_choices(state);
            if let Some(list) = state.themes.as_mut() {
                list.selected = if action == Action::ThemeUp {
                    list.selected.saturating_sub(1)
                } else {
                    (list.selected + 1).min(choices.len() - 1)
                };
                // Each move previews the theme under the cursor on the whole screen.
                state.theme = choices.get(list.selected).copied();
            }
            Vec::new()
        }
        Action::ThemeKeep => {
            state.themes = None;
            Vec::new()
        }
        Action::ThemeRestore => {
            if let Some(list) = state.themes.take() {
                state.theme = list.opened_with;
            }
            Vec::new()
        }
        // The loop stops the process and reads again on return, so no field of the state moves.
        Action::Suspend => vec![Effect::Suspend],
        Action::Exit(key) => match state.exit_hint {
            // A second exit press while the hint is drawn is the one that leaves the screen.
            Some(_) => vec![Effect::Quit { code: 0 }],
            None => {
                state.exit_hint = Some(ExitHint { key, at: state.now });
                Vec::new()
            }
        },
        Action::SelectTab(_)
        | Action::PrevTab
        | Action::NextTab
        | Action::OpenPalette
        | Action::OpenHelp
        | Action::OpenHealth
        | Action::HelpUp
        | Action::HelpDown
        | Action::HelpPageUp
        | Action::HelpPageDown
        | Action::PaletteUp
        | Action::PaletteDown
        | Action::PaletteType(_)
        | Action::PaletteDelete
        | Action::PaletteRun
        | Action::PaletteConfirm
        | Action::PaletteBack => on_shell_action(state, action),
        Action::Close => {
            // The panel draws over the palette, so the panel is the one a key closes first.
            if state.help.is_some() || state.health.is_some() || state.palette.is_some() {
                on_shell_action(state, action)
            } else if state.overlay.is_some() {
                on_overlay_action(state, action)
            } else if chat {
                on_chat_action(state, action)
            } else {
                Vec::new()
            }
        }
        Action::MoveUp | Action::MoveDown | Action::PageUp | Action::PageDown => {
            if state.overlay.is_some() {
                on_overlay_action(state, action)
            } else if chat {
                on_chat_action(state, action)
            } else {
                on_list_action(state, action)
            }
        }
        Action::EnterText
        | Action::TypeChar(_)
        | Action::DeleteChar
        | Action::SendText
        | Action::QueueText
        | Action::StopSend
        | Action::BackslashNewLine => {
            if chat {
                on_chat_action(state, action)
            } else {
                on_overlay_action(state, action)
            }
        }
        // The prompt's typed line and the chat draft each hold a caret, so the open panel takes
        // the key first and the chat pane takes it on every tab without one.
        Action::CaretLeft
        | Action::CaretRight
        | Action::CaretHome
        | Action::CaretEnd
        | Action::JumpToBottom
        | Action::JumpToTop
        | Action::WordLeft
        | Action::WordRight
        | Action::DeleteWordBefore
        | Action::DeleteWordAfter
        | Action::DeleteToEnd
        | Action::PutBack => {
            if state.overlay.is_some() {
                on_overlay_action(state, action)
            } else if chat {
                on_chat_action(state, action)
            } else {
                Vec::new()
            }
        }
        Action::NextNeedsYou => open_next_waiting(state),
        Action::AskFailed => draft_failed_run(state),
        Action::NextBot => show_bot_step(state, true),
        Action::PrevBot => show_bot_step(state, false),
        Action::OpenItem
        | Action::Deny
        | Action::ApproveOnce
        | Action::Pick(_)
        | Action::PickRow
        | Action::GrantConfirm
        | Action::GrantBack => on_overlay_action(state, action),
        Action::Refresh | Action::Drill | Action::DrillBack => on_drill_action(state, action),
        Action::OpenDetail => {
            // The Chat tab's fields describe the chosen bot's conversation, so with no bot chosen
            // they open nothing, as a list with no selected row has no detail to show.
            if state.active_tab == Tab::Chat {
                state.chat_detail = state.chat_view.bot.is_some();
            } else if selected_row(state) {
                state.detail = true;
            }
            Vec::new()
        }
        Action::CloseDetail => {
            state.detail = false;
            state.chat_detail = false;
            Vec::new()
        }
        Action::ChatPick
        | Action::ChatChoose
        | Action::ChatHistoryUp
        | Action::ChatHistoryDown
        | Action::ChatClear
        | Action::ChatStash
        | Action::OpenEditor
        | Action::OpenFileList => on_chat_action(state, action),
        Action::RenameConversation => open_rename(state),
    }
}

/// The look a list is laid out in to find where its rows stand. Where a row stands depends on the
/// state and the body's size alone, never on colour or glyphs, so any look reads it.
fn plain_look() -> crate::style::look::Look {
    crate::style::look::Look::new(
        &crate::style::sheet::SHEET,
        crate::style::look::Tier::C16,
        false,
        false,
    )
}

/// Applies one readline edit to a typed line and its caret, and reports whether the text changed.
///
/// A word is a run of letters and digits for the word moves and the next-word delete, and a run of
/// anything but white space for the word delete before the caret, as a shell reads them. The word
/// delete before the caret and the delete to the line end keep what they removed in `killed`, so
/// the put back can insert it again. A delete that removed nothing leaves the kept text alone.
fn readline_edit(
    text: &mut String,
    caret: &mut usize,
    killed: &mut String,
    action: &Action,
) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let at = (*caret).min(chars.len());
    let word = |c: char| c.is_alphanumeric();
    let mut back = at;
    let mut ahead = at;
    match action {
        Action::WordLeft | Action::DeleteWordBefore => {
            let inside: &dyn Fn(char) -> bool = if matches!(action, Action::WordLeft) {
                &word
            } else {
                &|c: char| !c.is_whitespace()
            };
            while back > 0 && !inside(chars[back - 1]) {
                back -= 1;
            }
            while back > 0 && inside(chars[back - 1]) {
                back -= 1;
            }
        }
        Action::WordRight | Action::DeleteWordAfter => {
            while ahead < chars.len() && !word(chars[ahead]) {
                ahead += 1;
            }
            while ahead < chars.len() && word(chars[ahead]) {
                ahead += 1;
            }
        }
        Action::DeleteToEnd => ahead = line_end(text, at),
        Action::PutBack => {
            if killed.is_empty() {
                return false;
            }
            text.insert_str(draft_byte(text, at), killed);
            *caret = at + killed.chars().count();
            return true;
        }
        _ => return false,
    }
    match action {
        Action::WordLeft => *caret = back,
        Action::WordRight => *caret = ahead,
        _ => {
            if back == ahead {
                return false;
            }
            let (from, to) = (draft_byte(text, back), draft_byte(text, ahead));
            let removed: String = text[from..to].to_string();
            text.replace_range(from..to, "");
            if !matches!(action, Action::DeleteWordAfter) {
                *killed = removed;
            }
            *caret = back;
            return true;
        }
    }
    false
}

/// Types the first line of a paste into the menu's filter, each character as a typed key would,
/// so keys that reach the loop together land there in order. The confirm line takes no paste,
/// so a run never confirms a verb.
fn palette_on_paste(state: &mut State, text: &str) {
    if state.overlay.is_some() {
        return;
    }
    let Some(palette) = state.palette.as_ref() else {
        return;
    };
    if palette.confirm.is_some() {
        return;
    }
    let first_line = text.split(['\r', '\n']).next().unwrap_or_default();
    for c in first_line.chars().filter(|c| !c.is_control()) {
        on_shell_action(state, Action::PaletteType(c));
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use crate::state::{Effect, Msg, State};
    use crate::update::update;

    #[test]
    fn quit_arms_return_their_codes() {
        let mut state = State::default();
        assert_eq!(
            update(&mut state, Msg::InputClosed),
            vec![Effect::Quit { code: 0 }]
        );
        assert_eq!(
            update(&mut state, Msg::Terminate { signal: 15 }),
            vec![Effect::Quit { code: 143 }]
        );
        assert_eq!(
            update(&mut state, Msg::ThreadLost { thread: "input" }),
            vec![Effect::Quit { code: 1 }]
        );
    }

    /// The branch the read worker found replaces the one the state held, and a read that found
    /// none clears it, so the status line drops a branch that is gone.
    #[test]
    fn a_branch_read_replaces_the_branch() {
        let mut state = State::default();
        let effects = update(
            &mut state,
            Msg::Branch {
                name: Some("main".to_string()),
            },
        );
        assert!(effects.is_empty());
        assert_eq!(state.branch.as_deref(), Some("main"));
        update(&mut state, Msg::Branch { name: None });
        assert_eq!(state.branch, None);
    }

    #[test]
    fn paste_does_nothing() {
        let mut state = State::default();
        let before = state.clone();
        let effects = update(&mut state, Msg::Paste("y".to_string()));
        assert!(effects.is_empty());
        assert_eq!(state, before);
    }
}
