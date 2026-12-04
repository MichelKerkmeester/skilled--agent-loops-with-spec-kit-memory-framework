// ───────────────────────────────────────────────────────────────────
// MODULE: Chat
// ───────────────────────────────────────────────────────────────────

//! The chat's data and the questions the screen asks about it: picker rows, searches, held asks and notices.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{BotId, EpochMs, Surface, Tab};
use crate::layout::chat::{chat_composer_framed, chat_lines, chat_width, ChatLine};
use crate::model::{ConversationSummary, InboxItem, ItemState, Role};
use crate::style::metrics::CHAT_ASK_ROWS;

use super::status::{is_notice, Source, StatusLine};
use super::State;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The send in flight: the bot it was addressed to, the text it carries, the hidden characters it
/// removed and when it started.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatSending {
    /// The bot the send went to, which is the conversation it belongs to.
    pub bot: BotId,
    /// The text the send carries.
    pub text: String,
    /// The hidden characters the send removed from the draft, 0 when it removed none.
    pub removed: usize,
    /// The tick time the send started at, which the elapsed label counts from.
    pub started_at: EpochMs,
}

/// A line typed while a send was out, held until that send returns and then sent as typed to the
/// bot and conversation it was written for.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatQueued {
    /// The bot the line goes to.
    pub bot: BotId,
    /// The named conversation the line goes to, absent for the bot's own conversation.
    pub conversation: Option<String>,
    /// The text the line carries, its chips already expanded and its hidden characters removed.
    pub text: String,
    /// The hidden characters the line removed from the draft, 0 when it removed none.
    pub removed: usize,
}

/// The at-sign file list: where its `@` stands in the draft, the files it was given and the
/// highlighted row among the ones that match.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileList {
    /// The open that asked for the files, matched against the listing that answers it.
    pub id: u64,
    /// The character index of the `@` in the draft; the text after it up to the caret narrows.
    pub at: usize,
    /// The files listed, relative to the start folder, absent until the listing lands.
    pub files: Option<Vec<String>>,
    /// The highlighted row among the matching files.
    pub selected: usize,
}

/// The chat pane's own state, kept across tab switches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatView {
    /// The chosen bot, which is also the conversation id.
    pub bot: Option<BotId>,
    /// The named conversation of the chosen bot, absent for the bot's own conversation.
    pub conversation: Option<String>,
    /// Where the pane is.
    pub mode: ChatMode,
    /// The line being written, kept across Esc and tab switches.
    pub draft: String,
    /// The caret, a character index into the draft from 0 to its length.
    pub caret: usize,
    /// The draft kept aside while a sent line is recalled, put back after the newest.
    pub saved_draft: String,
    /// The text the last word or line delete took from the draft, which the put back inserts.
    pub killed: String,
    /// A draft set aside with Ctrl+S, empty while nothing is set aside.
    pub stash: String,
    /// The long pastes the draft holds as chips, each as its chip text and the full text it sends.
    pub pastes: Vec<(String, String)>,
    /// The lines sent from this pane in this session, newest last.
    pub history: Vec<String>,
    /// The recalled line, absent while the draft is being edited.
    pub history_index: Option<usize>,
    /// The bot whose conversation last set the history.
    pub history_bot: Option<BotId>,
    /// How many display lines the transcript window sits above its bottom, 0 at the bottom.
    pub scroll_from_bottom: usize,
    /// The send in flight, absent when none is out.
    pub sending: Option<ChatSending>,
    /// The line queued behind the send in flight, absent when none is held.
    pub queued: Option<ChatQueued>,
    /// The highlighted bot, by id, absent when no bot is listed.
    pub picker_selected: Option<BotId>,
    /// The highlighted conversation row, absent while a bot row is highlighted.
    pub picker_conversation: Option<String>,
    /// The conversations of the bot named in `conversations_for`, newest first, from its last good list read.
    pub conversations: Vec<ConversationSummary>,
    /// The bot the conversation list belongs to, absent before the first good list read.
    pub conversations_for: Option<BotId>,
    /// A conversation list read is out.
    pub listing: bool,
    /// The operator turned code highlighting off, so a fenced block draws in one colour.
    pub highlight_off: bool,
}

/// Where the chat pane is: the main context, or one of the chat context's two modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatMode {
    /// The main context, with the transcript in view and no text entry.
    #[default]
    Main,
    /// Every printable key is text for the draft.
    Typing,
    /// The bot picker is open.
    Picking,
}

/// One row of the bot picker: a bot's own conversation, or one named conversation of the bot whose
/// row it follows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickerRow {
    /// A bot's own conversation, the row the picker chooses the bot on.
    Bot(BotId),
    /// One named conversation of the bot whose row sits above it.
    Conversation(BotId, String),
}

/// The reverse history search: the text typed, how many older matches it has stepped past, and
/// the draft and caret it set aside, which `Esc` puts back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistorySearch {
    /// The text typed into the search line.
    pub query: String,
    /// The matches stepped past, newest first.
    pub skip: usize,
    /// The draft as it stood when the search opened.
    pub draft: String,
    /// The caret as it stood when the search opened.
    pub caret: usize,
}

/// The search over the Chat transcript: the text typed, whether the line still takes typing, the
/// match it stands on in reading order, and the scroll it opened at, which `Esc` puts back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscriptSearch {
    /// The text typed into the search line.
    pub query: String,
    /// Whether the line still takes typing, before `Enter`.
    pub typing: bool,
    /// The match the search stands on, as an index into the matches in reading order.
    pub at: usize,
    /// The transcript scroll the search opened at.
    pub scroll: usize,
}

/// The refusals of a chat read that no typed line can fix, so the composer draws held.
pub(crate) const HELD_REASONS: &[&str] = &["bot-unknown", "identity-unknown"];

/// The key a chat notice names: a refused send's draft is back to send again, and a failed read
/// is read again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKey {
    /// `Enter` sends the draft the refused send put back.
    Resend,
    /// The refresh key reads the conversation again.
    Retry,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl ChatView {
    /// The send in flight to the chosen bot, absent when the send out belongs to another conversation.
    pub fn sending_to_chosen(&self) -> Option<&ChatSending> {
        self.sending
            .as_ref()
            .filter(|sending| self.bot.as_ref() == Some(&sending.bot))
    }
}

/// The shown conversation as plain text, once the menu's `print` ran: each operator turn after
/// `> `, each reply as it was written, one blank line between two turns. Every control character
/// is made printable, so the text can carry no escape sequence into the shell. An empty
/// conversation gives an empty text.
pub fn print_text(state: &State) -> Option<String> {
    if !state.print_on_exit {
        return None;
    }
    let mut text = String::new();
    for (index, message) in state.chat.rows.messages.iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        let human = matches!(message.role, Role::Human);
        for line in message.text.split('\n') {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if human {
                text.push_str("> ");
            }
            // A tab is kept, so indented code reads as it was sent; every other control
            // character is masked as the screen masks it.
            let masked: Vec<String> = line.split('\t').map(crate::text::printable).collect();
            text.push_str(&masked.join("\t"));
            text.push('\n');
        }
    }
    Some(text)
}

/// The bots the picker lists: the bots the checkout defines when the last status read names them,
/// else every bot row of that read, sorted and without repeats.
pub fn chat_bots(state: &State) -> Vec<BotId> {
    if let Some(scope) = &state.status.rows.checkout {
        let mut bots: Vec<BotId> = scope
            .bots
            .iter()
            .filter(|bot| !bot.is_empty())
            .map(|bot| BotId(bot.clone()))
            .collect();
        bots.sort();
        bots.dedup();
        return bots;
    }
    let mut bots: Vec<BotId> = state
        .status
        .rows
        .rows
        .iter()
        .filter(|row| row.kind == "bot" && !row.bot_id.is_empty())
        .map(|row| BotId(row.bot_id.clone()))
        .collect();
    bots.sort();
    bots.dedup();
    bots
}

/// The picker's rows: every listed bot in order, each followed by the named conversations of the
/// bot whose list the last good read carried.
///
/// The conversations sit under the bot they belong to, so Enter on a bot row still chooses that
/// bot while Enter on a conversation row chooses one of its named conversations.
pub fn picker_rows(state: &State) -> Vec<PickerRow> {
    let conversations_for = state.chat_view.conversations_for.as_ref();
    let mut rows: Vec<PickerRow> = Vec::new();
    for bot in chat_bots(state) {
        rows.push(PickerRow::Bot(bot.clone()));
        if conversations_for != Some(&bot) {
            continue;
        }
        for summary in &state.chat_view.conversations {
            // The bot's own conversation is the row above, so only the named ones are listed here.
            if summary.conversation_id == bot.0 {
                continue;
            }
            rows.push(PickerRow::Conversation(
                bot.clone(),
                summary.conversation_id.clone(),
            ));
        }
    }
    rows
}

/// The picker's highlighted row: the named conversation when one is highlighted over its bot,
/// else the bot's own row, absent when no bot is listed.
pub fn picker_highlighted_row(state: &State) -> Option<PickerRow> {
    let selected = state.chat_view.picker_selected.clone()?;
    match &state.chat_view.picker_conversation {
        Some(conversation) => Some(PickerRow::Conversation(selected, conversation.clone())),
        None => Some(PickerRow::Bot(selected)),
    }
}

/// The history lines holding the search text, newest first, each once. An empty search text holds
/// no match, so the draft stays as it was until something is typed.
pub fn history_matches(state: &State) -> Vec<String> {
    let Some(search) = &state.history_search else {
        return Vec::new();
    };
    if search.query.is_empty() {
        return Vec::new();
    }
    let needle = search.query.to_lowercase();
    let mut found: Vec<String> = Vec::new();
    for line in state.chat_view.history.iter().rev() {
        if line.to_lowercase().contains(&needle) && !found.contains(line) {
            found.push(line.clone());
        }
    }
    found
}

/// Shows the search's current match in the draft, or the draft it set aside when nothing matches.
pub(crate) fn history_preview(state: &mut State) {
    let Some(search) = &state.history_search else {
        return;
    };
    let shown = history_matches(state)
        .get(search.skip)
        .cloned()
        .unwrap_or_else(|| search.draft.clone());
    state.chat_view.caret = shown.chars().count();
    state.chat_view.draft = shown;
}

/// The transcript's display lines holding the search text, as indexes into `chat_lines`, oldest
/// first, so a reply that lands at the end keeps every earlier match at its index. An empty search
/// text holds no match.
pub fn transcript_matches(state: &State) -> Vec<usize> {
    let Some(search) = &state.transcript_search else {
        return Vec::new();
    };
    if search.query.is_empty() {
        return Vec::new();
    }
    let needle = search.query.to_lowercase();
    chat_lines(state, chat_width(state))
        .iter()
        .enumerate()
        .filter(|(_, line)| {
            matches!(line, ChatLine::Text(text) if text.line.to_lowercase().contains(&needle))
        })
        .map(|(at, _)| at)
        .collect()
}

/// The search line drawn above the composer while a search is open: the transcript search's text,
/// its place among the matches and its keys, or the history search's text and keys.
pub fn chat_search_line(state: &State) -> Option<String> {
    if let Some(search) = &state.transcript_search {
        let found = transcript_matches(state).len();
        let query = crate::text::printable(&search.query);
        let place = match (search.query.is_empty(), found) {
            (true, _) => String::new(),
            (false, 0) => " (no match)".to_string(),
            (false, n) if search.typing => {
                format!(" · {}", crate::text::count(n, "match", "matches"))
            }
            // The place is counted from the newest match, the one the search starts on.
            (false, n) => format!(" · {} of {n}", n.saturating_sub(search.at)),
        };
        let keys = if search.typing {
            "Enter jump · Esc close"
        } else {
            "n N match · Esc end search"
        };
        return Some(format!("search: {query}{place} · {keys}"));
    }
    let search = state.history_search.as_ref()?;
    let found = if search.query.is_empty() || !history_matches(state).is_empty() {
        ""
    } else {
        " (no match)"
    };
    Some(format!(
        "history: {}{found} · Ctrl+R older · Enter use · Esc cancel",
        crate::text::printable(&search.query)
    ))
}

/// The queued line the Chat pane draws above its composer: the one written for the conversation
/// on screen.
pub fn chat_queued_line(state: &State) -> Option<&ChatQueued> {
    state.chat_view.queued.as_ref().filter(|queued| {
        state.chat_view.bot.as_ref() == Some(&queued.bot)
            && state.chat_view.conversation == queued.conversation
    })
}

/// The text typed after the file list's `@`, up to the caret.
pub fn file_list_filter(state: &State) -> String {
    let Some(list) = &state.file_list else {
        return String::new();
    };
    state
        .chat_view
        .draft
        .chars()
        .skip(list.at + 1)
        .take(state.chat_view.caret.saturating_sub(list.at + 1))
        .collect()
}

/// The listed files that hold the text typed after the `@`, case aside, in list order; empty
/// while the listing has not landed.
pub fn file_list_matches(state: &State) -> Vec<String> {
    let Some(files) = state
        .file_list
        .as_ref()
        .and_then(|list| list.files.as_ref())
    else {
        return Vec::new();
    };
    let needle = file_list_filter(state).to_lowercase();
    files
        .iter()
        .filter(|path| path.to_lowercase().contains(&needle))
        // The listing holds every path, so the cap falls on what the list shows.
        .take(crate::data::FILE_LIST_MAX)
        .cloned()
        .collect()
}

/// The reason and the detail of a refusal the runtime printed as one JSON object under `--json`,
/// read from the line the read failed with.
pub fn refusal_of(line: &str) -> Option<(String, String)> {
    let at = line.find('{')?;
    let value: serde_json::Value = serde_json::from_str(line[at..].trim()).ok()?;
    let reason = value.get("reason")?.as_str()?.to_string();
    let detail = value
        .get("detail")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    Some((reason, detail))
}

/// What a refusal says to the operator: one sentence, and the next step when the reason has one.
///
/// A reason with no sentence of its own reads as the reason and its detail, never as the object
/// the runtime printed.
pub fn refusal_words(reason: &str, detail: &str) -> (String, Option<&'static str>) {
    match reason {
        "bot-unknown" if !detail.is_empty() => (
            format!("{detail} is not a bot in this repository."),
            Some("Press b to choose another bot, or run /bots:create."),
        ),
        _ if detail.is_empty() => (reason.to_string(), None),
        _ => (format!("{reason}: {detail}"), None),
    }
}

/// The words a held composer shows in place of a draft, while the chosen bot's last read was a
/// refusal no typed line can fix.
pub fn chat_held(state: &State) -> Option<String> {
    let line = state.chat.error.as_deref()?.lines().next()?;
    let (reason, detail) = refusal_of(line)?;
    if !HELD_REASONS.contains(&reason.as_str()) {
        return None;
    }
    Some(if detail.is_empty() {
        reason
    } else {
        format!("{reason}: {detail}")
    })
}

/// The open Inbox item the chat's bot waits on, which the chat pane folds above its composer.
///
/// The row costs no read, because it comes from the inbox read the app already makes on every tab.
/// It stays away where the status row already carries the notice, which is under the width the bots
/// sidebar draws at. It stays away too where the body cannot hold the whole sentence, so one ask is
/// never said twice and never arrives cut in half.
pub fn chat_ask_item(state: &State) -> Option<&InboxItem> {
    if !chat_composer_framed(state) || !state.sidebar() || state.body_rows() < CHAT_ASK_ROWS {
        return None;
    }
    let bot = state.chat_view.bot.as_ref()?;
    state
        .inbox
        .rows
        .iter()
        .find(|item| item.state == ItemState::Open && item.bot_id == bot.0)
}

/// The next step a held composer's refusal gives, while the composer is held.
pub fn chat_held_step_words(state: &State) -> Option<&'static str> {
    chat_held(state)?;
    let line = state.chat.error.as_deref()?.lines().next()?;
    let (reason, detail) = refusal_of(line)?;
    refusal_words(&reason, &detail).1
}

/// The row under the notice that gives a held composer's next step once the transcript holds
/// turns, where no welcome block is left to give it.
pub fn chat_held_step(state: &State) -> Option<&'static str> {
    chat_notice(state)?;
    if state.chat.rows.messages.is_empty() {
        return None;
    }
    chat_held_step_words(state)
}

/// The chat failure the Chat pane draws on its notice row, directly above the composer's top rule,
/// with the key that acts on it. The status row keeps every screen-wide notice. Absent where the
/// composer draws no rules, as on a short body, where the status row carries the failure instead.
pub fn chat_notice(state: &State) -> Option<(&StatusLine, Option<NoticeKey>)> {
    if state.active_tab != Tab::Chat || !chat_composer_framed(state) {
        return None;
    }
    let line = state.last_error.as_ref()?;
    match line.source {
        Source::ChatSend if is_notice(line) => Some((line, None)),
        // A focused composer offers the resend key only while its draft holds a line for `Enter`
        // to send. At rest the key focuses the composer, which is still a step the reader can take.
        Source::ChatSend
            if state.chat_view.mode == ChatMode::Typing
                && state.chat_view.draft.trim().is_empty() =>
        {
            Some((line, None))
        }
        Source::ChatSend => Some((line, Some(NoticeKey::Resend))),
        Source::Read(Surface::Chat) => Some((line, Some(NoticeKey::Retry))),
        _ => None,
    }
}

/// The label of a notice's key in the mode the chat is in: a typed line sends with `Enter` and
/// reaches the refresh key only after `Esc`.
pub fn notice_key_label(state: &State, key: NoticeKey) -> &'static str {
    let typing = state.chat_view.mode == ChatMode::Typing;
    match (key, typing) {
        (NoticeKey::Resend, true) => "Enter send again",
        (NoticeKey::Resend, false) => "Enter type",
        (NoticeKey::Retry, true) => "Esc r retry",
        (NoticeKey::Retry, false) => "r retry",
    }
}

/// Whether the message at this index is a human message with no bot message after it.
///
/// The newest human message is not unanswered while a send is in flight, because it draws the
/// working line instead.
pub fn chat_unanswered(state: &State, index: usize) -> bool {
    let messages = &state.chat.rows.messages;
    let Some(message) = messages.get(index) else {
        return false;
    };
    if message.role != Role::Human {
        return false;
    }
    if messages[index + 1..]
        .iter()
        .any(|later| later.role == Role::Bot)
    {
        return false;
    }
    if state.chat_view.sending_to_chosen().is_some() {
        let newest = messages.iter().rposition(|later| later.role == Role::Human);
        if newest == Some(index) {
            return false;
        }
    }
    true
}
