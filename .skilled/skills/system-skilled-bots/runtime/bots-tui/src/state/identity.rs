// ───────────────────────────────────────────────────────────────────
// MODULE: Identity
// ───────────────────────────────────────────────────────────────────

//! The names the screen draws for a bot and a conversation: a bot's alias in place of its id, and a
//! conversation's title from the last list read.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::BotId;

use super::State;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The rename prompt the Chat tab draws in place of its composer: the conversation it renames and
/// the title typed so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenamePrompt {
    /// The bot the conversation belongs to.
    pub bot: BotId,
    /// The named conversation, absent for the bot's own conversation.
    pub conversation: Option<String>,
    /// The title typed so far.
    pub text: String,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The longest alias the runtime accepts, so a longer one in a payload is not one it wrote.
const ALIAS_MAX: usize = 32;

/// Whether a payload's alias is one the runtime could have written: 1 to 32 characters of
/// lowercase ASCII letters, digits and dashes, starting with a letter or digit.
///
/// The alias is runtime text, so anything else, an escape or a capital included, is not drawn as
/// a name and the bot reads by its id.
fn alias_ok(alias: &str) -> bool {
    let mut chars = alias.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    alias.len() <= ALIAS_MAX
        && (first.is_ascii_lowercase() || first.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The alias a status read declares for a bot: its own row's alias, else the checkout's alias map.
fn declared_alias(state: &State, bot: &str) -> Option<String> {
    let rows = &state.status.rows;
    let from_row = rows
        .rows
        .iter()
        .find(|row| row.kind == "bot" && row.bot_id == bot)
        .and_then(|row| row.alias.clone());
    let from_scope = || {
        rows.checkout
            .as_ref()
            .and_then(|scope| scope.aliases.get(bot).cloned())
    };
    from_row.or_else(from_scope)
}

/// Every bot id the last status read names, from its bot rows and its checkout's alias map.
fn listed_ids(state: &State) -> Vec<String> {
    let rows = &state.status.rows;
    let mut ids: Vec<String> = rows
        .rows
        .iter()
        .filter(|row| row.kind == "bot")
        .map(|row| row.bot_id.clone())
        .collect();
    if let Some(scope) = rows.checkout.as_ref() {
        ids.extend(scope.aliases.keys().cloned());
    }
    ids.sort();
    ids.dedup();
    ids
}

/// The alias the last status read gives a bot, absent when it names none the runtime could have
/// written, or one that is a listed bot's id or that another listed bot carries too.
///
/// Only the checker refuses a clash, and it may not have run, so the screen applies the CLI's
/// own rule: an id always wins, and a shared alias names no one, so a drawn name always leads to
/// the bot it is drawn for.
pub fn bot_alias(state: &State, bot: &str) -> Option<String> {
    let alias = declared_alias(state, bot).filter(|alias| alias_ok(alias))?;
    let ids = listed_ids(state);
    if ids.contains(&alias) {
        return None;
    }
    let carriers = ids
        .iter()
        .filter(|id| declared_alias(state, id).as_deref() == Some(alias.as_str()))
        .count();
    (carriers <= 1).then_some(alias)
}

/// The name the screen draws for a bot: its alias when it has one, its id otherwise.
pub fn bot_name(state: &State, bot: &str) -> String {
    bot_alias(state, bot).unwrap_or_else(|| bot.to_string())
}

/// The name the screen draws for a bot where its id must stay in reach: the alias with the id in
/// brackets after it, or the id alone for a bot with no alias.
pub fn bot_name_with_id(state: &State, bot: &str) -> String {
    match bot_alias(state, bot) {
        Some(alias) => format!("{alias} ({bot})"),
        None => bot.to_string(),
    }
}

/// The title of one conversation of a bot, made safe to draw, from the last list read of that bot.
/// Absent when the list belongs to another bot, does not hold the conversation, or gives it none.
pub fn conversation_title(state: &State, bot: &BotId, conversation: &str) -> Option<String> {
    if state.chat_view.conversations_for.as_ref() != Some(bot) {
        return None;
    }
    state
        .chat_view
        .conversations
        .iter()
        .find(|summary| summary.conversation_id == conversation)
        .and_then(|summary| summary.title.as_deref())
        .and_then(crate::text::title_line)
}

/// The title of the conversation the Chat tab shows, absent when it has none.
pub fn shown_title(state: &State) -> Option<String> {
    let bot = state.chat_view.bot.as_ref()?;
    let conversation = state.chat_view.conversation.as_deref().unwrap_or(&bot.0);
    conversation_title(state, bot, conversation)
}
