// ───────────────────────────────────────────────────────────────────
// MODULE: Detail Block
// ───────────────────────────────────────────────────────────────────

//! The detail column every pane draws for its selected row.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::Line;

use crate::components::activity_row::state_word;
use crate::components::banner;
use crate::components::inbox_row::{is_open, item_word};
use crate::components::routine_row::routine_start;
use crate::model::{ActivityRow, InboxItem, Role, Routine};
use crate::state::{chat_bots, chat_unanswered, BotId, ChatMode, PaneState, State};
use crate::style::look::Look;
use crate::text::age::{clock, instant};
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One detail line: a fixed key padded to the label column, then the sanitized value.
fn field(key: &str, value: &str, label: usize) -> String {
    format!("{key:<label$} {}", printable(value))
}

/// The detail column of the selected activity row.
pub fn activity_detail(row: &ActivityRow, width: usize, look: &Look) -> Vec<Line<'static>> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let label = look.spacing().detail_label;
    let word = state_word(row);
    let at = instant(&row.at);
    let actor = row.actor.as_deref().unwrap_or("-");
    let run_id = row.run_id.as_deref().unwrap_or("-");
    let fields = [
        ("bot", row.bot_id.as_str()),
        ("identity", row.identity.as_str()),
        ("state", word.as_str()),
        ("at", at.as_str()),
        ("actor", actor),
        ("runId", run_id),
    ];
    let mut lines = vec![Line::from(clip("Detail", width, ellipsis)), Line::from("")];
    for (key, value) in fields {
        lines.push(Line::from(clip(&field(key, value, label), width, ellipsis)));
    }
    lines
}

/// The detail column of the selected inbox item.
pub fn inbox_detail(
    state: &State,
    item: &InboxItem,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let label = look.spacing().detail_label;
    let separator = look.glyph(|glyphs| glyphs.separator);
    let word = item_word(state, item);
    let kind = item.kind.as_deref().unwrap_or("decision");
    let at = instant(&item.at);
    let expires_at = instant(&item.expires_at);
    let options = if item.options.is_empty() {
        "none".to_string()
    } else {
        item.options.join(", ")
    };
    let fields = [
        ("id", item.id.0.as_str()),
        ("botId", item.bot_id.as_str()),
        ("kind", kind),
        ("state", word.as_str()),
        ("at", at.as_str()),
        ("expiresAt", expires_at.as_str()),
        ("options", options.as_str()),
    ];
    let mut lines = vec![Line::from(clip("Detail", width, ellipsis)), Line::from("")];
    for (key, value) in fields {
        lines.push(Line::from(clip(&field(key, value, label), width, ellipsis)));
    }
    // A grant line sits under the options, so the reader sees what the answer would grant.
    if let Some(grant) = item.grants.as_ref() {
        let value = format!("kind {} {separator} rung {}", grant.kind, grant.rung);
        lines.push(Line::from(clip(
            &field("grant", &value, label),
            width,
            ellipsis,
        )));
    }
    lines.push(Line::from(""));
    // The hint says what Enter does, so a row that cannot be answered offers no answer key.
    let hint = if is_open(state, item) {
        "Enter opens the overlay."
    } else {
        "Enter shows it is no longer open."
    };
    lines.push(Line::from(clip(hint, width, ellipsis)));
    lines
}

/// The detail column of the selected routine.
pub fn routines_detail(routine: &Routine, width: usize, look: &Look) -> Vec<Line<'static>> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let label = look.spacing().detail_label;
    let start = routine_start(routine);
    let until = routine.until.as_deref().unwrap_or("-");
    let until_met_at = routine
        .until_met_at
        .as_deref()
        .map_or_else(|| "-".to_string(), instant);
    let streak = routine.failure_streak.to_string();
    let next_fire = routine
        .next_fire_at
        .as_deref()
        .map_or_else(|| "-".to_string(), instant);
    let last_run = routine.last_run.as_ref().map_or_else(
        || "-".to_string(),
        |run| format!("{} {}", printable(&run.run_id), printable(&run.outcome)),
    );
    let last_fire = routine.last_fire.as_ref().map_or_else(
        || "-".to_string(),
        |fire| {
            let scheduled = fire
                .scheduled_at
                .as_deref()
                .map_or_else(|| "-".to_string(), instant);
            let class = fire
                .lateness_class
                .as_deref()
                .map_or_else(|| "-".to_string(), printable);
            format!("{scheduled} {class}")
        },
    );
    let missed = routine
        .missed
        .as_ref()
        .map_or_else(|| "-".to_string(), |missed| missed.count.to_string());
    let fields = [
        ("botId", routine.bot_id.0.as_str()),
        ("what", routine.what.as_str()),
        ("starts", start.as_str()),
        ("does", routine.does.as_str()),
        ("until", until),
        ("untilMetAt", until_met_at.as_str()),
        ("streak", streak.as_str()),
        ("nextFire", next_fire.as_str()),
        ("lastRun", last_run.as_str()),
        ("lastFire", last_fire.as_str()),
        ("missed", missed.as_str()),
        ("switch", routine.switch.as_str()),
    ];
    let mut lines = vec![Line::from(clip("Detail", width, ellipsis)), Line::from("")];
    for (key, value) in fields {
        lines.push(Line::from(clip(&field(key, value, label), width, ellipsis)));
    }
    lines
}

/// One chat detail line, cut to the detail column's width.
fn chat_detail_line(key: &str, value: &str, width: usize, look: &Look) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let text = field(key, value, look.spacing().chat_detail_label);
    Line::from(clip(&text, width, ellipsis))
}

/// The conversation file a bot's messages are stored in.
fn chat_file(bot: &BotId) -> String {
    format!("conversations/{}.jsonl", bot.0)
}

/// The item id inside the first `(item ...)` of a parked message's text.
fn item_id(text: &str) -> Option<String> {
    let rest = text.split_once("(item ")?.1;
    Some(rest.split_once(')')?.0.to_string())
}

/// The secret's name inside the first `[redacted: ...]` of a message's text.
fn redacted_name(text: &str) -> Option<String> {
    let rest = text.split_once("[redacted: ")?.1;
    Some(rest.split_once(']')?.0.to_string())
}

/// The chat pane's detail column: the conversation, its newest reply and what it holds.
pub fn chat_detail(
    state: &State,
    bot: Option<&BotId>,
    pane: PaneState,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let messages = &state.chat.rows.messages;
    let mut lines = vec![Line::from(clip("Detail", width, ellipsis)), Line::from("")];
    if state.chat_view.mode == ChatMode::Picking {
        let bots = chat_bots(state);
        let selected = state
            .chat_view
            .picker_selected
            .as_ref()
            .filter(|selected| bots.contains(*selected));
        if let Some(selected) = selected {
            lines.push(chat_detail_line("bot", &selected.0, width, look));
            lines.push(chat_detail_line("conversation", &selected.0, width, look));
            // The count belongs to the chosen conversation, so it is drawn only for that row.
            if Some(selected) == bot && state.chat.last_ok_at.is_some() {
                lines.push(chat_detail_line(
                    "messages",
                    &messages.len().to_string(),
                    width,
                    look,
                ));
            }
        }
        return lines;
    }
    let Some(bot) = bot else {
        return lines;
    };
    lines.push(chat_detail_line("conversation", &bot.0, width, look));
    lines.push(chat_detail_line("default bot", &bot.0, width, look));
    if matches!(pane, PaneState::Loading | PaneState::Error) {
        return lines;
    }
    lines.push(chat_detail_line(
        "messages",
        &messages.len().to_string(),
        width,
        look,
    ));
    let file = chat_file(bot);
    if state.chat_view.sending_to_chosen().is_some() {
        let since = messages.iter().rfind(|message| message.role == Role::Human);
        let value = match since {
            Some(message) => format!("to {}, since {}", bot.0, clock(&message.at)),
            None => format!("to {}", bot.0),
        };
        lines.push(chat_detail_line("sending", &value, width, look));
        lines.push(chat_detail_line("file", &file, width, look));
        return lines;
    }
    if messages
        .last()
        .is_some_and(|message| message.role == Role::Human)
    {
        let unanswered: Vec<usize> = (0..messages.len())
            .filter(|index| chat_unanswered(state, *index))
            .collect();
        let newest = unanswered.last().and_then(|index| messages.get(*index));
        let value = match newest {
            Some(message) => format!(
                "{}, {} {separator} {}",
                unanswered.len(),
                message.by,
                clock(&message.at)
            ),
            None => unanswered.len().to_string(),
        };
        lines.push(chat_detail_line("unanswered", &value, width, look));
        lines.push(chat_detail_line("file", &file, width, look));
        return lines;
    }
    if let Some(reply) = messages
        .iter()
        .rev()
        .find(|message| message.role == Role::Bot)
    {
        let mut value = format!("{} {separator} {}", reply.bot_id, clock(&reply.at));
        if reply.text.starts_with("needs you: ") {
            value.push_str(&format!(" {separator} needs you"));
        } else if reply.text.starts_with("failed: ") {
            value.push_str(&format!(" {separator} failed"));
        }
        lines.push(chat_detail_line("last reply", &value, width, look));
        if let Some(run_id) = reply.run_id.as_deref() {
            lines.push(chat_detail_line("run", run_id, width, look));
        }
        if reply.text.starts_with("needs you: ") {
            if let Some(item) = item_id(&reply.text) {
                lines.push(chat_detail_line("item", &item, width, look));
            }
            let answer = format!("Inbox, {}", banner::inbox_key());
            lines.push(chat_detail_line("answer in", &answer, width, look));
        } else if let Some(reason) = reply.text.strip_prefix("failed: ") {
            let first = reason.lines().next().unwrap_or_default();
            lines.push(chat_detail_line("reason", first, width, look));
        } else if let Some(name) = redacted_name(&reply.text) {
            lines.push(chat_detail_line("redacted", &name, width, look));
        } else {
            lines.push(chat_detail_line("file", &file, width, look));
        }
        return lines;
    }
    lines.push(chat_detail_line("file", &file, width, look));
    lines
}
