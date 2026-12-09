// ───────────────────────────────────────────────────────────────────
// MODULE: Palette
// ───────────────────────────────────────────────────────────────────

//! The command palette's data and its entries.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{BotId, ItemId, Tab};
use crate::keys::{self, Action, Context, KeyMatch};
use crate::text::printable;

use super::attention::waiting_items;
use super::chat::chat_bots;
use super::identity::bot_name;
use super::messages::Verb;
use super::{activity_key, cond_with, help_stack, stack_of, State, ThemeName};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The command menu's filter, selection and scroll.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Palette {
    /// The typed filter, matched against each entry's label.
    pub filter: String,
    /// The index into the filtered entries.
    pub selected: usize,
    /// The first visible entry.
    pub scroll: usize,
    /// The verb and bot the confirm line names, absent while the list holds the keys.
    pub confirm: Option<(Verb, BotId)>,
    /// An arrow armed the first row while no entry matched at a word start.
    pub armed_by_move: bool,
}

/// The theme list while it is open: the row the cursor is on and the theme to restore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeList {
    /// The row of the list the cursor is on, which is the theme the screen previews.
    pub selected: usize,
    /// The theme the screen drew when the list opened, which `Esc` puts back.
    pub opened_with: Option<ThemeName>,
}

/// One command the menu lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// An operator verb on the bot the opening tab names, sent after a confirm line.
    Verb(Verb),
    /// A key of the context the menu was opened from, named by its label, run as the key runs.
    Key(&'static str),
    /// Choose the named bot and show it on the Chat tab.
    Bot,
    /// Keep the opening list's rows whose bot id contains the argument.
    Filter,
    /// Write the shown conversation to the shell as plain text once the screen exits.
    Print,
    /// Open the prompt of the waiting item with this id on the Inbox tab, as the next-waiting key
    /// lands on an item, sending nothing.
    Answer(ItemId),
}

/// One entry the menu draws: its command and the line beside the command's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    /// The command Enter runs.
    pub command: Command,
    /// What the command does, written out.
    pub detail: String,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The themes the list offers: all four, or Mono alone while colour is off whatever the theme.
pub fn theme_choices(state: &State) -> &'static [ThemeName] {
    if state.colour_off {
        &ThemeName::ALL[3..]
    } else {
        &ThemeName::ALL
    }
}

impl Command {
    /// The name the menu draws and the filter matches.
    pub fn name(&self) -> &'static str {
        match self {
            Command::Verb(verb) => verb.word(),
            Command::Key(label) => label,
            Command::Bot => "bot",
            Command::Filter => "filter",
            Command::Print => "print",
            Command::Answer(_) => "answer",
        }
    }
}

/// The bot the opening tab names: its selected row on Activity, Inbox and Routines and the chosen bot on Chat.
pub fn menu_bot(state: &State) -> Option<BotId> {
    let bot = match state.active_tab {
        Tab::Activity => state.activity.rows.iter().find_map(|group| {
            group
                .rows
                .iter()
                .find(|row| {
                    state.activity_view.selected.as_ref() == Some(&activity_key(group, row))
                })
                .map(|row| BotId(row.bot_id.clone()))
        }),
        Tab::Inbox => state
            .inbox
            .rows
            .iter()
            .find(|item| state.inbox_view.selected.as_ref() == Some(&item.id))
            .map(|item| BotId(item.bot_id.clone())),
        Tab::Routines => state
            .routines
            .rows
            .iter()
            .find(|routine| state.routines_view.selected.as_ref() == Some(&routine.bot_id))
            .map(|routine| routine.bot_id.clone()),
        Tab::Chat => state.chat_view.bot.clone(),
    };
    // An empty id names no bot, so no command can act on it.
    bot.filter(|bot| !bot.0.is_empty())
}

/// The commands the menu lists where it was opened: the word-start matches in table order, then the matches
/// inside a word, then the names whose word initials spell the needle, each in table order.
pub fn palette_listed(state: &State) -> Vec<MenuEntry> {
    let bot = menu_bot(state);
    let mut entries: Vec<MenuEntry> = Vec::new();
    if let Some(bot) = &bot {
        for verb in [
            Verb::Run,
            Verb::Stop,
            Verb::Pause,
            Verb::Resume,
            Verb::Enable,
            Verb::Disable,
        ] {
            entries.push(MenuEntry {
                command: Command::Verb(verb),
                detail: format!("bots {} -- {}", verb.word(), bot.0),
            });
        }
        // The Chat tab shows one conversation, so the command that prints it follows the verbs.
        if state.active_tab == Tab::Chat {
            entries.push(MenuEntry {
                command: Command::Print,
                detail: "write this conversation to the shell on exit".to_string(),
            });
        }
    }
    if let Some(bot) = &bot {
        if chat_bots(state).contains(bot) {
            entries.push(MenuEntry {
                command: Command::Bot,
                detail: format!("go to {} on the Chat tab", bot.0),
            });
        }
    }
    // A list tab narrows its own rows, so the command is offered wherever a list draws.
    if matches!(state.active_tab, Tab::Activity | Tab::Inbox | Tab::Routines) {
        entries.push(MenuEntry {
            command: Command::Filter,
            detail: "rows whose bot id contains <text>".to_string(),
        });
    }
    // A waiting question is a command on any tab, so its entries close the commands and the keys
    // follow them. The questions keep the order the next-waiting key walks, oldest first, and a
    // verb a needle also names still ranks first because it stands earlier in the table.
    for item in waiting_items(state) {
        entries.push(MenuEntry {
            command: Command::Answer(item.id.clone()),
            detail: printable(&format!(
                "{}: {}",
                bot_name(state, &item.bot_id),
                item.question
            )),
        });
    }
    // The keys of the opening context follow the commands, each described as the help panel
    // describes it.
    let (stack, facts) = (help_stack(state), cond_with(state, false));
    for (label, _) in palette_keys(state) {
        entries.push(MenuEntry {
            command: Command::Key(label),
            detail: keys::description_in(label, &stack, &facts).to_string(),
        });
    }
    let needle = palette_needle(state);
    // A word-start match names the command the operator is typing, so those rows rank above a near match.
    let (at_start, elsewhere): (Vec<MenuEntry>, Vec<MenuEntry>) = entries
        .into_iter()
        .partition(|entry| entry_at_word_start(entry, &needle));
    // An abbreviation is a looser guess than letters typed in a run, so its rows come last.
    let (inside, rest): (Vec<MenuEntry>, Vec<MenuEntry>) = elsewhere
        .into_iter()
        .partition(|entry| entry_inside_word(entry, &needle));
    at_start
        .into_iter()
        .chain(inside)
        .chain(
            rest.into_iter()
                .filter(|entry| initials_at(entry.command.name(), &needle).is_some()),
        )
        .collect()
}

/// The keys the menu lists where it was opened, each label with the action its key runs there.
///
/// Only the main, inbox and list rows count, so a prompt row such as approve or deny is never one.
/// A label that names several keys with different actions is left out, because one Enter cannot
/// press them all, and so are the keys that open the menu itself.
pub(crate) fn palette_keys(state: &State) -> Vec<(&'static str, Action)> {
    let stack: Vec<Context> = stack_of(state, false, false)
        .into_iter()
        .filter(|context| matches!(context, Context::Main | Context::Inbox | Context::List))
        .collect();
    let facts = cond_with(state, false);
    let mut found: Vec<(&'static str, Option<Action>)> = Vec::new();
    for row in keys::rows() {
        if !stack.contains(&row.context) || !keys::row_holds(row, &facts) {
            continue;
        }
        let KeyMatch::Exact(key) = row.key else {
            continue;
        };
        // The action is the one the key resolves to, so an entry runs what pressing it would.
        let Some(action) = keys::resolve(&stack, &key, &facts) else {
            continue;
        };
        // The menu's own key is no entry. Nor is an exit: it quits on a second press of the same
        // key, and a run from the menu closes the menu, so the entry would arm the hint and stop.
        if matches!(action, Action::OpenPalette | Action::Exit(_)) {
            continue;
        }
        match found.iter_mut().find(|(label, _)| *label == row.label) {
            Some(entry) if entry.1 != Some(action) => entry.1 = None,
            Some(_) => {}
            None => found.push((row.label, Some(action))),
        }
    }
    found
        .into_iter()
        .filter_map(|(label, action)| action.map(|action| (label, action)))
        .collect()
}

/// Whether a row of the open menu is armed, so Enter runs it.
///
/// A filtered list arms no row while every match lands inside a word, so Enter sends nothing until an arrow
/// arms one.
pub fn palette_armed(state: &State) -> bool {
    let Some(palette) = state.palette.as_ref() else {
        return false;
    };
    if palette.armed_by_move {
        return true;
    }
    let needle = palette_needle(state);
    // An empty filter names nothing to narrow, so the top row is the one Enter runs.
    if needle.is_empty() {
        return true;
    }
    palette_listed(state)
        .iter()
        .any(|entry| entry_at_word_start(entry, &needle))
}

/// The palette's filter up to its first space, lowercased, which is the command name the operator is typing.
pub(super) fn palette_needle(state: &State) -> String {
    state
        .palette
        .as_ref()
        .map_or("", |palette| palette.filter.as_str())
        .split(' ')
        .next()
        .unwrap_or("")
        .to_lowercase()
}

/// Whether one word of the entry's name, or one word of its detail, opens with the needle.
///
/// A key's detail is its help description, prose that would match almost any needle, so a key
/// entry matches on its label alone. An answer's detail is the bot's shown name, then `: ` and
/// the question, and only the name counts here: a question is free text whose words can open
/// with any command's letters, so a word in it would rank the answer first and arm Enter on it
/// where the operator typed a key. The question still matches inside a word, which lists the
/// answer as a near match that only an arrow arms. The split is at the first `: `, so a shown name
/// that holds one is cut short, which arms less and never more.
pub(super) fn entry_at_word_start(entry: &MenuEntry, needle: &str) -> bool {
    let named = entry
        .command
        .name()
        .split_whitespace()
        .any(|word| word.to_lowercase().starts_with(needle));
    let detail = match entry.command {
        Command::Key(_) => "",
        Command::Answer(_) => entry
            .detail
            .split_once(": ")
            .map_or(entry.detail.as_str(), |(name, _)| name),
        _ => entry.detail.as_str(),
    };
    named
        || detail
            .split_whitespace()
            .any(|word| word.to_lowercase().starts_with(needle))
}

/// Whether the entry holds the needle inside its name or its detail, the near match that ranks after every
/// word-start match. A key entry matches on its label alone.
pub(super) fn entry_inside_word(entry: &MenuEntry, needle: &str) -> bool {
    entry.command.name().to_lowercase().contains(needle)
        || (!matches!(entry.command, Command::Key(_))
            && entry.detail.to_lowercase().contains(needle))
}

/// The character positions in a name whose letters the needle spells as the first letters of the
/// name's words, in order, case-blind, absent when it spells no such run.
///
/// A word may be passed over, so `nw` finds `Alt+N next waiting`. The leftmost word that fits each
/// letter is taken, which finds a match whenever one exists. Only the name is read, because the
/// menu draws its bold on the name and a match it could not show would read as no reason at all.
pub fn initials_at(name: &str, needle: &str) -> Option<Vec<usize>> {
    let mut wanted = needle.chars().flat_map(char::to_lowercase).peekable();
    wanted.peek()?;
    let mut found = Vec::new();
    let mut previous = ' ';
    for (at, c) in name.chars().enumerate() {
        let starts = previous.is_whitespace() && !c.is_whitespace();
        previous = c;
        let Some(&next) = wanted.peek() else {
            break;
        };
        if starts && c.to_lowercase().eq(std::iter::once(next)) {
            found.push(at);
            wanted.next();
        }
    }
    wanted.peek().is_none().then_some(found)
}
