// ───────────────────────────────────────────────────────────────────
// MODULE: Identity
// ───────────────────────────────────────────────────────────────────

//! The names the screen draws for a bot and a conversation: a bot's alias in place of its id, and a
//! conversation's title from the last list read.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::collections::BTreeMap;

use crate::ids::BotId;
use crate::model::StatusPayload;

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

/// The aliases the status payload declares, by bot id: each bot's first row's alias, else the
/// checkout's alias map. Every bot id the payload names, from its bot rows and its alias map, is a
/// key, with no alias for a bot that declares none.
fn declared_aliases(status: &StatusPayload) -> BTreeMap<String, Option<String>> {
    let mut declared: BTreeMap<String, Option<String>> = BTreeMap::new();
    for row in status.rows.iter().filter(|row| row.kind == "bot") {
        declared
            .entry(row.bot_id.clone())
            .or_insert_with(|| row.alias.clone());
    }
    if let Some(scope) = status.checkout.as_ref() {
        for (bot, alias) in &scope.aliases {
            let entry = declared.entry(bot.clone()).or_insert(None);
            if entry.is_none() {
                *entry = Some(alias.clone());
            }
        }
    }
    declared
}

/// The aliases the screen may draw, by bot id, worked out from one status payload: an alias the
/// runtime could have written, that is no listed bot's id and that no other listed bot declares.
///
/// Only the checker refuses a clash, and it may not have run, so the screen applies the CLI's
/// own rule: an id always wins, and a shared alias names no one, so a drawn name always leads to
/// the bot it is drawn for.
pub fn trusted_aliases(status: &StatusPayload) -> BTreeMap<String, String> {
    let declared = declared_aliases(status);
    let mut carriers: BTreeMap<&str, usize> = BTreeMap::new();
    for alias in declared.values().flatten() {
        *carriers.entry(alias.as_str()).or_default() += 1;
    }
    declared
        .iter()
        .filter_map(|(bot, alias)| {
            let alias = alias.as_ref().filter(|alias| alias_ok(alias))?;
            let trusted = !declared.contains_key(alias) && carriers.get(alias.as_str()) == Some(&1);
            trusted.then(|| (bot.clone(), alias.clone()))
        })
        .collect()
}

/// Works the trusted aliases out again from the status rows as they stand. Every read that can
/// change the listed bots calls it once its rows are final, so a drawn name never reads a stale map.
pub fn rebuild_aliases(state: &mut State) {
    state.aliases = trusted_aliases(&state.status.rows);
}

/// The alias the last status read gives a bot, absent when it names none the screen may draw.
/// It reads the map `rebuild_aliases` keeps, so a drawn name costs one lookup.
pub fn bot_alias(state: &State, bot: &str) -> Option<String> {
    state.aliases.get(bot).cloned()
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
