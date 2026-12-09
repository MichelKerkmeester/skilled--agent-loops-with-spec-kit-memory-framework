// ───────────────────────────────────────────────────────────────────
// MODULE: Shell Actions
// ───────────────────────────────────────────────────────────────────

//! The shell's actions in the reducer: tabs, the palette, help and quit.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::Tab;
use crate::keys::Action;
use crate::layout::palette::{help_visible, palette_visible};

use super::answers::send_verb;
use super::apply;
use super::chat::{chat_first_choice, choose_chat_bot, close_chat_lines};
use super::lists::{clamp_scroll, open_waiting, reconcile_selection};
use super::reads::refresh;
use crate::state::status::{Toast, TOAST_MS};
use crate::state::{
    menu_bot, palette_armed, palette_keys, palette_listed, Command, Effect, Health, Help, Palette,
    State,
};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Arms the first row of the open menu when an arrow is pressed with no row armed, so the move lands on a row
/// Enter runs.
pub(super) fn arm_first_row(state: &mut State) {
    if palette_listed(state).is_empty() {
        return;
    }
    if let Some(palette) = state.palette.as_mut() {
        palette.armed_by_move = true;
        palette.selected = 0;
    }
}

/// Moves the first row of the open help panel or health page by one row or one page, kept between
/// the first row and the last page.
pub(super) fn scroll_help(state: &mut State, up: bool, by: usize) {
    // The rows are the ones the panel draws, read before the panel is borrowed, so the last page
    // starts where a whole page of them still fits.
    let body = crate::layout::frame::body_rect(state);
    let main = crate::layout::palette::panels_main(state, body);
    if state.health.is_some() {
        let placed = crate::layout::palette::health(state, main);
        let last = placed.rows.len().saturating_sub(placed.room);
        if let Some(health) = state.health.as_mut() {
            health.scroll = if up {
                health.scroll.saturating_sub(by)
            } else {
                health.scroll.saturating_add(by).min(last)
            };
        }
        return;
    }
    let placed = crate::layout::palette::help(state, main);
    let last = placed.rows.len().saturating_sub(placed.room);
    if let Some(help) = state.help.as_mut() {
        help.scroll = if up {
            help.scroll.saturating_sub(by)
        } else {
            help.scroll.saturating_add(by).min(last)
        };
    }
}

/// The shell's own actions: the tabs, the palette, the help panel and the quit a palette entry can run.
pub fn on_shell_action(state: &mut State, action: Action) -> Vec<Effect> {
    match action {
        Action::SelectTab(tab) => {
            // A tab the operator picks ends the way back, so a later Esc never jumps elsewhere.
            state.drill_origin = None;
            close_chat_lines(state);
            state.active_tab = tab;
            chat_first_choice(state);
            refresh(state)
        }
        Action::PrevTab => {
            state.drill_origin = None;
            close_chat_lines(state);
            state.active_tab = state.active_tab.prev();
            chat_first_choice(state);
            refresh(state)
        }
        Action::NextTab => {
            state.drill_origin = None;
            close_chat_lines(state);
            state.active_tab = state.active_tab.next();
            chat_first_choice(state);
            refresh(state)
        }
        Action::OpenPalette => {
            state.palette = Some(Palette::default());
            Vec::new()
        }
        Action::OpenHelp => {
            state.help = Some(Help::default());
            Vec::new()
        }
        // The page reads the status the screen already holds, so opening it starts no read.
        Action::OpenHealth => {
            state.health = Some(Health::default());
            Vec::new()
        }
        Action::HelpUp => {
            scroll_help(state, true, 1);
            Vec::new()
        }
        Action::HelpDown => {
            scroll_help(state, false, 1);
            Vec::new()
        }
        Action::HelpPageUp => {
            scroll_help(state, true, help_visible(state));
            Vec::new()
        }
        Action::HelpPageDown => {
            scroll_help(state, false, help_visible(state));
            Vec::new()
        }
        Action::PaletteUp => {
            // A row no match armed is armed by the first move, so the arrow never walks a list Enter ignores.
            if !palette_armed(state) {
                arm_first_row(state);
                return Vec::new();
            }
            if let Some(palette) = state.palette.as_mut() {
                palette.selected = palette.selected.saturating_sub(1);
                if palette.selected < palette.scroll {
                    palette.scroll = palette.selected;
                }
            }
            Vec::new()
        }
        Action::PaletteDown => {
            // A row no match armed is armed by the first move, so the arrow never walks a list Enter ignores.
            if !palette_armed(state) {
                arm_first_row(state);
                return Vec::new();
            }
            let count = palette_listed(state).len();
            let visible = palette_visible(state);
            if let Some(palette) = state.palette.as_mut() {
                if palette.selected + 1 < count {
                    palette.selected += 1;
                }
                if palette.selected >= palette.scroll + visible {
                    palette.scroll = palette.selected + 1 - visible;
                }
            }
            Vec::new()
        }
        Action::PaletteType(c) => {
            if let Some(palette) = state.palette.as_mut() {
                palette.filter.push(c);
                palette.selected = 0;
                palette.scroll = 0;
                // The typed filter decides again which row Enter runs, so a move that armed the old list no longer holds.
                palette.armed_by_move = false;
            }
            Vec::new()
        }
        Action::PaletteDelete => {
            if let Some(palette) = state.palette.as_mut() {
                palette.filter.pop();
                palette.selected = 0;
                palette.scroll = 0;
                // The shortened filter decides again which row Enter runs, so a move that armed the old list no longer holds.
                palette.armed_by_move = false;
            }
            Vec::new()
        }
        Action::PaletteRun => {
            // A filtered list that armed no row runs nothing on Enter, so a near match never sends a command.
            if !palette_armed(state) {
                return Vec::new();
            }
            let entries = palette_listed(state);
            let Some(selected) = state.palette.as_ref().map(|palette| palette.selected) else {
                return Vec::new();
            };
            let Some(entry) = entries.get(selected) else {
                return Vec::new();
            };
            match entry.command.clone() {
                // A verb waits on the confirm line, so one stray Enter never acts on a bot.
                Command::Verb(verb) => {
                    let confirm = menu_bot(state).map(|bot| (verb, bot));
                    if let Some(palette) = state.palette.as_mut() {
                        palette.confirm = confirm;
                    }
                    Vec::new()
                }
                Command::Key(label) => {
                    let action = palette_keys(state)
                        .into_iter()
                        .find(|(listed, _)| *listed == label)
                        .map(|(_, action)| action);
                    state.palette = None;
                    match action {
                        Some(action) => apply(state, action),
                        None => Vec::new(),
                    }
                }
                Command::Bot => {
                    let Some(bot) = menu_bot(state) else {
                        return Vec::new();
                    };
                    state.palette = None;
                    state.drill_origin = None;
                    // The bot is chosen before the tab changes, so the tab opens on it and not on the picker.
                    let effects = choose_chat_bot(state, bot);
                    state.active_tab = Tab::Chat;
                    effects
                }
                Command::Filter => {
                    // The argument is everything after the command word, so a bare `filter` clears the tab.
                    let argument = state
                        .palette
                        .as_ref()
                        .and_then(|palette| palette.filter.split_once(' '))
                        .map_or("", |(_, rest)| rest.trim())
                        .to_string();
                    state.palette = None;
                    match state.active_tab {
                        Tab::Activity => state.filters.activity = argument,
                        Tab::Inbox => state.filters.inbox = argument,
                        Tab::Routines => state.filters.routines = argument,
                        Tab::Chat => {}
                    }
                    if let Some(surface) = state.active_tab.surface() {
                        reconcile_selection(state, surface);
                    }
                    clamp_scroll(state);
                    Vec::new()
                }
                Command::Print => {
                    // The text is taken at exit, so a reply that lands after the command is printed too.
                    state.palette = None;
                    state.print_on_exit = true;
                    state.toast = Some(Toast {
                        text: "The conversation prints on exit".to_string(),
                        failed: false,
                        until: state.now.saturating_add(TOAST_MS),
                    });
                    Vec::new()
                }
                Command::Answer(id) => {
                    // The prompt opens and waits for the operator, so choosing the entry sends nothing.
                    state.palette = None;
                    open_waiting(state, id)
                }
            }
        }
        Action::PaletteConfirm => {
            let Some((verb, bot)) = state
                .palette
                .as_ref()
                .and_then(|palette| palette.confirm.clone())
            else {
                return Vec::new();
            };
            // A line the operator cannot read whole must not send.
            if !crate::layout::palette::palette_confirm_shown(state) {
                return Vec::new();
            }
            state.palette = None;
            send_verb(state, verb, bot)
        }
        Action::PaletteBack => {
            if let Some(palette) = state.palette.as_mut() {
                palette.confirm = None;
            }
            Vec::new()
        }
        Action::Close => {
            state.palette = None;
            state.help = None;
            state.health = None;
            Vec::new()
        }
        Action::Quit => vec![Effect::Quit { code: 0 }],
        _ => Vec::new(),
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod on_shell_action {
    use super::*;
    use crate::ids::{BotId, ItemId, Surface};
    use crate::keys::Key;
    use crate::model::{InboxItem, Routine};
    use crate::state::{Msg, Size};
    use crate::update::update;

    /// A state at a size the shell draws, so keys resolve against the shell and not the too-small context.
    fn state_on(tab: Tab) -> State {
        State {
            size: Size { cols: 80, rows: 24 },
            active_tab: tab,
            ..State::default()
        }
    }

    /// Ctrl+P opens the palette, Esc and Ctrl+C close it, and Ctrl+C quits once it is closed.
    #[test]
    fn palette_opens_and_closes() {
        let mut state = state_on(Tab::Activity);
        update(&mut state, Msg::Key(Key::Ctrl('p')));
        assert!(state.palette.is_some());

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(state.palette.is_none());
        assert!(effects.is_empty());

        update(&mut state, Msg::Key(Key::Ctrl('p')));
        assert!(state.palette.is_some());

        let effects = update(&mut state, Msg::Key(Key::Ctrl('c')));
        assert!(state.palette.is_none());
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::Quit { .. })));

        let effects = update(&mut state, Msg::Key(Key::Ctrl('c')));
        assert!(effects.is_empty());
        let effects = update(&mut state, Msg::Key(Key::Ctrl('c')));
        assert_eq!(effects, vec![Effect::Quit { code: 0 }]);
    }

    /// Alt plus a digit and the brackets switch the tab and refresh the surfaces the new tab draws.
    #[test]
    fn select_tab_switches_and_refreshes() {
        let mut state = state_on(Tab::Activity);
        let effects = update(&mut state, Msg::Key(Key::Alt('2')));
        assert_eq!(state.active_tab, Tab::Inbox);
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 1),
                    (Surface::Activity, 1),
                    (Surface::Status, 1)
                ],
            }]
        );

        let mut state = state_on(Tab::Chat);
        update(&mut state, Msg::Key(Key::Char(']')));
        assert_eq!(state.active_tab, Tab::Activity);

        let mut state = state_on(Tab::Activity);
        update(&mut state, Msg::Key(Key::Char('[')));
        assert_eq!(state.active_tab, Tab::Chat);
    }

    /// Enter runs the command the menu holds where it was opened, and the same name elsewhere runs nothing.
    #[test]
    fn palette_run_takes_the_row_bound_where_it_opened() {
        // The inbox lists its open command once an item is selected there, and Enter raises that prompt.
        let mut state = state_on(Tab::Inbox);
        state.inbox.rows = vec![InboxItem {
            id: ItemId("i1".to_string()),
            ..InboxItem::default()
        }];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        update(&mut state, Msg::Key(Key::Ctrl('p')));
        for c in ['o', 'p', 'e', 'n'] {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        update(&mut state, Msg::Key(Key::Enter));
        assert!(state.palette.is_none());
        assert!(state.overlay.is_some());

        // On Activity the same entry runs the key's own action there, the drill, which raises no
        // prompt with no needs-you row selected.
        let mut state = state_on(Tab::Activity);
        update(&mut state, Msg::Key(Key::Ctrl('p')));
        for c in ['o', 'p', 'e', 'n'] {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty());
        assert!(state.palette.is_none());
        assert!(state.overlay.is_none());
    }

    /// The menu selection stops at the last command and the scroll keeps it inside the drawn window.
    #[test]
    fn palette_selection_stays_in_view() {
        let mut state = state_on(Tab::Routines);
        // A landed routine names the bot its six verbs act on, so the menu holds rows to walk.
        state.routines.rows = vec![Routine {
            bot_id: BotId("digest".to_string()),
            ..Routine::default()
        }];
        state.routines_view.selected = Some(BotId("digest".to_string()));
        update(&mut state, Msg::Key(Key::Ctrl('p')));
        for _ in 0..20 {
            update(&mut state, Msg::Key(Key::Down));
        }
        let palette = state.palette.as_ref().expect("the palette is open");
        assert_eq!(palette.selected, palette_listed(&state).len() - 1);
        assert!(palette.selected >= palette.scroll);
        assert!(palette.selected < palette.scroll + palette_visible(&state));

        for _ in 0..20 {
            update(&mut state, Msg::Key(Key::Up));
        }
        let palette = state.palette.as_ref().expect("the palette is open");
        assert_eq!(palette.selected, 0);
        assert_eq!(palette.scroll, 0);
    }
}
