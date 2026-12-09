// ───────────────────────────────────────────────────────────────────
// MODULE: Payload Model
// ───────────────────────────────────────────────────────────────────

//! The four payload shapes and the chat transcript.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};

use crate::ids::{BotId, EpochMs, ItemId};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The `status --json` payload.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusPayload {
    /// The payload contract major.
    #[serde(default = "contract_one")]
    pub version: u32,
    /// When the index was built.
    #[serde(default)]
    pub built_at: Option<String>,
    /// When the index was last updated, the field the header ages.
    #[serde(default)]
    pub updated_at: Option<String>,
    /// Whether the index is stale.
    #[serde(default)]
    pub stale: bool,
    /// One row per bot.
    pub rows: Vec<StatusRow>,
    /// Each configured channel's listener, up since its lease start or down. Absent in an older payload.
    #[serde(default)]
    pub listeners: Vec<ListenerRow>,
    /// The checkout the read was made from, its identity and the bots it defines. Absent in an
    /// older payload, which leaves the screen to learn its identity from a bot row's path.
    #[serde(default)]
    pub checkout: Option<CheckoutScope>,
}

/// The checkout a status read was made from.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct CheckoutScope {
    /// The checkout's identity, absent while it has none.
    pub identity: Option<String>,
    /// The ids of the bots the checkout defines.
    pub bots: Vec<String>,
    /// The defined bot the checkout's identity last chatted with, absent when none is recorded.
    #[serde(rename = "lastBot")]
    pub last_bot: Option<String>,
    /// How many open items wait in each other identity the state root serves, a count and no
    /// question text. Empty in an older payload.
    #[serde(rename = "waitingElsewhere")]
    pub waiting_elsewhere: Vec<WaitingElsewhere>,
    /// The alias of each defined bot that carries one, by bot id. Empty in an older payload.
    pub aliases: BTreeMap<String, String>,
}

/// The count of open items one other identity holds.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct WaitingElsewhere {
    /// The other identity.
    pub identity: String,
    /// How many of its items are open.
    pub waiting: u64,
}

/// One bot's row in the status payload.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StatusRow {
    /// The row's kind.
    pub kind: String,
    /// The bot's identity.
    pub identity: String,
    /// The bot's id.
    pub bot_id: String,
    /// The bot's state word.
    pub state: String,
    /// The checkout the bot's job runs against, on a bot row.
    pub path: Option<String>,
    /// The item's id, on a needs-you row.
    pub item_id: Option<String>,
    /// The bot's last run, absent until the bot has dispatched one.
    pub last_run: Option<StatusLastRun>,
    /// The alias the bot's `BOT.md` gives it, absent when it has none or in an older payload.
    pub alias: Option<String>,
    /// Every state word that applies to the bot, the shown `state` first. Empty in an older payload.
    pub flags: Vec<String>,
    /// How the checkout path reads: `present`, `missing` or `unreadable`. Absent with no path and
    /// in an older payload.
    pub path_state: Option<String>,
    /// The path a relinked row moved from, absent when it did not move and in an older payload.
    pub previous_path: Option<String>,
    /// Whether the bot has a schedule installed, absent in an older payload.
    pub installed: Option<bool>,
    /// The launchd jobs installed for the bot, each as launchd reported it. Empty in an older
    /// payload.
    pub launchd: Vec<LaunchdJob>,
    /// Why the installed schedule needs a reinstall, from the installer's check. Empty when it
    /// needs none and in an older payload.
    pub reinstall: Vec<String>,
    /// The command that repairs a stale schedule, for the operator to run. The screen only shows
    /// it. Absent when nothing needs repair and in an older payload.
    pub fix: Option<String>,
    /// The open item that holds the bot, absent when nothing does and in an older payload.
    pub held_by: Option<String>,
}

/// One launchd job of a bot, as the status read reports it.
///
/// The job's run count and last exit code can be a number or the word `unknown`, and no screen
/// reads them, so they are left unparsed rather than given a type that one of the two would break.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct LaunchdJob {
    /// The job's launchd label.
    pub label: String,
    /// `loaded`, `not-loaded`, or `unknown` when launchd could not be read.
    pub presence: String,
    /// The job's own state line, such as `running` or `not running`.
    pub state: String,
}

/// The last run a bot recorded, as the sidebar line reads it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StatusLastRun {
    /// The run's id, which sorts by the time the run started. Absent in an older payload.
    pub run_id: Option<String>,
    /// When the run was dispatched.
    pub dispatched_at: Option<String>,
    /// Why the run ended.
    pub exit_reason: Option<String>,
    /// The class of that reason, absent on a run that ended without one.
    pub exit_class: Option<String>,
}

/// One configured channel's listener in the status payload.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ListenerRow {
    /// The identity the listener serves.
    pub identity: String,
    /// The channel it listens on.
    pub channel: String,
    /// `up` or `down`.
    pub state: String,
    /// When the live listener took its lease, absent while down.
    pub since: Option<String>,
}

/// The `activity --json` payload.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityPayload {
    /// The payload contract major.
    #[serde(default = "contract_one")]
    pub version: u32,
    /// The groups the pane draws in order.
    pub groups: Vec<ActivityGroup>,
}

/// One group of activity rows.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ActivityGroup {
    /// The group's id.
    pub id: String,
    /// The group's heading.
    pub title: String,
    /// The rows the group holds.
    pub rows: Vec<ActivityRow>,
}

/// One activity row.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ActivityRow {
    /// The bot's id.
    pub bot_id: String,
    /// The bot's identity.
    pub identity: String,
    /// The row's state.
    pub state: RunState,
    /// The row's timestamp.
    pub at: String,
    /// Who or what started the run.
    pub actor: Option<String>,
    /// The run's id, absent on a scheduled or recurring row.
    pub run_id: Option<String>,
    /// The start's summary phrase on a recurring row.
    pub schedule: Option<String>,
    /// Why a failed or stopped row ended where it did, in a few words. Absent in an older payload,
    /// which leaves the row on its one line.
    pub reason: Option<String>,
    /// What the reason rests on, such as the exit class or the refusal's cause. Absent in an older
    /// payload.
    pub detail: Option<String>,
    /// What a live run is doing, read from its output log. Absent on every row but a working one,
    /// and in an older payload.
    pub progress: Option<RunProgress>,
}

/// How far a live run has got: what it has written and when, never its text.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RunProgress {
    /// Bytes the run has written to its output log so far.
    pub output_bytes: u64,
    /// When the log last grew, absent before the run wrote anything.
    pub last_output_at: Option<String>,
    /// The type word of the last event the run printed, absent for plain text.
    pub last_event: Option<String>,
}

/// The `inbox --json` payload.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxPayload {
    /// The payload contract major.
    #[serde(default = "contract_one")]
    pub version: u32,
    /// The items the pane draws in order.
    pub items: Vec<InboxItem>,
}

/// One inbox item.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct InboxItem {
    /// The item's id, the selection key and the answer target.
    pub id: ItemId,
    /// The bot's id.
    pub bot_id: String,
    /// The item's kind, absent when the payload names none, which the pane draws as a decision.
    pub kind: Option<String>,
    /// The question the item asks.
    pub question: String,
    /// The item's state.
    pub state: ItemState,
    /// The item's timestamp.
    pub at: String,
    /// The choices the item offers, empty for a decision.
    #[serde(deserialize_with = "null_as_empty")]
    pub options: Vec<String>,
    /// When the item stops being answerable.
    pub expires_at: String,
    /// The grant the item carries, when it carries one.
    pub grants: Option<Grant>,
}

/// A grant an inbox item carries.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Grant {
    /// The grant's kind.
    pub kind: String,
    /// The grant's rung.
    pub rung: String,
}

/// The `routines --json` payload.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutinesPayload {
    /// The payload contract major.
    #[serde(default = "contract_one")]
    pub version: u32,
    /// The routines the pane draws in order.
    pub routines: Vec<Routine>,
}

/// One routine, drawn as a sentence.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Routine {
    /// The routine's bot id, the selection key.
    pub bot_id: BotId,
    /// What the routine does, in one phrase.
    pub what: String,
    /// The starts that trigger it.
    pub starts: Vec<Start>,
    /// What it does once started.
    pub does: String,
    /// The condition that stops it.
    pub until: Option<String>,
    /// When the stop condition was met.
    pub until_met_at: Option<String>,
    /// How many runs in a row have failed.
    pub failure_streak: u32,
    /// When the routine next fires.
    pub next_fire_at: Option<String>,
    /// The routine's last run.
    pub last_run: Option<LastRun>,
    /// The routine's last fire, with how late it was.
    pub last_fire: Option<LastFire>,
    /// The slots the routine missed.
    pub missed: Option<Missed>,
    /// The switch's state word.
    pub switch: String,
}

/// The last run a routine recorded.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LastRun {
    /// The run's id.
    pub run_id: String,
    /// When the run happened.
    pub at: String,
    /// The run's outcome word.
    pub outcome: String,
    /// Why a failed or stopped run ended, in a few words. Absent in an older payload.
    pub reason: Option<String>,
}

/// The last fire a routine recorded.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LastFire {
    /// The instant the slot was scheduled for, absent when the routine has no schedule.
    pub scheduled_at: Option<String>,
    /// The instant the routine fired.
    pub fired_at: String,
    /// How many seconds late the fire was.
    pub lateness_seconds: Option<u64>,
    /// The lateness class word, such as on-time or catch-up.
    pub lateness_class: Option<String>,
}

/// The slots a routine missed.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Missed {
    /// How many slots were missed.
    pub count: u32,
    /// The first missed slot.
    pub first: Option<String>,
    /// The last missed slot.
    pub last: Option<String>,
}

/// One start that triggers a routine.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Start {
    /// The start's kind.
    pub kind: String,
    /// The start's expression, when it has one.
    pub expression: Option<String>,
    /// The start's name, when it has one.
    pub name: Option<String>,
    /// The start's summary phrase.
    pub summary: Option<String>,
}

/// The `chat --transcript --json` payload, one conversation's messages in file order.
///
/// The messages key is required, so a payload that omits it is an error rather than an empty
/// conversation the pane would draw as a real one.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcript {
    /// The payload contract major.
    #[serde(default = "contract_one")]
    pub version: u32,
    /// The conversation the messages belong to, which is the chosen bot's id.
    #[serde(default)]
    pub conversation_id: String,
    /// The messages, oldest first.
    pub messages: Vec<Message>,
}

/// One bot's conversations, as `chat --list --json` prints them.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ConversationList {
    /// The payload contract major.
    #[serde(default = "contract_one")]
    pub version: u32,
    /// The bot the conversations belong to.
    pub bot_id: String,
    /// The bot's alias, absent when it has none or in an older payload.
    pub alias: Option<String>,
    /// The conversations, newest first.
    pub conversations: Vec<ConversationSummary>,
}

/// One conversation of a bot: its name, the time of its newest message and its title.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ConversationSummary {
    /// The conversation's name, which is the id `chat` reads it by.
    pub conversation_id: String,
    /// When the conversation's newest message was appended, ISO 8601 UTC.
    pub last_message_at: String,
    /// The conversation's title as the runtime sent it, untrusted text, absent when it has none.
    pub title: Option<String>,
    /// Where the title came from, `operator` or `auto`, absent when there is no title.
    pub title_source: Option<String>,
}

/// One message of a conversation.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Message {
    /// The message's id.
    pub id: String,
    /// The addressed bot on a human message, the replying bot on a bot message.
    pub bot_id: String,
    /// Who wrote the message.
    pub role: Role,
    /// The message text, which may hold line feeds.
    pub text: String,
    /// When the message was appended, ISO 8601 UTC.
    pub at: String,
    /// The run that wrote a bot message, absent on a human message.
    pub run_id: Option<String>,
    /// The human's actor name, or the literal `bot` on a bot message.
    pub by: String,
}

/// Who wrote a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    /// A person typed it.
    Human,
    /// A bot run replied with it.
    Bot,
    /// A role word this build does not know, kept as it arrived.
    Unknown(String),
}

/// A run's state word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunState {
    /// The run is waiting for an answer.
    NeedsYou,
    /// The run is in progress.
    Working,
    /// The run is scheduled and has not started.
    Scheduled,
    /// The run finished.
    Done,
    /// The run was stopped.
    Stopped,
    /// The run failed.
    Failed,
    /// The run repeats on a schedule.
    Recurring,
    /// A state word this build does not know, kept as it arrived.
    Unknown(String),
}

/// An inbox item's state word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemState {
    /// The item is waiting for an answer.
    Open,
    /// The item has been answered.
    Answered,
    /// The item stopped being answerable.
    Expired,
    /// A state word this build does not know, kept as it arrived.
    Unknown(String),
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Whether a bot's state word is calm: empty, or one of the words that say nothing beyond the last
/// run. The bots column and the health page both read this one set, so a word that leaves one quiet
/// leaves the other quiet too.
pub fn calm_state_word(word: &str) -> bool {
    word.is_empty() || matches!(word, "ok" | "held" | "never-run" | "completed")
}

/// The contract major an absent `version` key reads as.
fn contract_one() -> u32 {
    1
}

/// Reads a JSON null as an empty list, so a null `options` key parses.
fn null_as_empty<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Vec<String>>::deserialize(deserializer)?;
    Ok(value.unwrap_or_default())
}

impl Role {
    /// Reads a wire role word, keeping an unknown one as it arrived.
    pub fn from_raw(raw: &str) -> Self {
        match raw {
            "human" => Role::Human,
            "bot" => Role::Bot,
            other => Role::Unknown(other.to_string()),
        }
    }

    /// The wire role word, or the raw text of an unknown one.
    pub fn as_str(&self) -> &str {
        match self {
            Role::Human => "human",
            Role::Bot => "bot",
            Role::Unknown(raw) => raw,
        }
    }
}

impl Default for Role {
    fn default() -> Self {
        Role::Unknown(String::new())
    }
}

impl<'de> Deserialize<'de> for Role {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(Role::from_raw(&raw))
    }
}

impl RunState {
    /// Reads a wire state word, keeping an unknown one as it arrived.
    pub fn from_raw(raw: &str) -> Self {
        match raw {
            "needs_you" => RunState::NeedsYou,
            "working" => RunState::Working,
            "scheduled" => RunState::Scheduled,
            "done" => RunState::Done,
            "stopped" => RunState::Stopped,
            "failed" => RunState::Failed,
            "recurring" => RunState::Recurring,
            other => RunState::Unknown(other.to_string()),
        }
    }

    /// The wire state word, or the raw text of an unknown one.
    pub fn as_str(&self) -> &str {
        match self {
            RunState::NeedsYou => "needs_you",
            RunState::Working => "working",
            RunState::Scheduled => "scheduled",
            RunState::Done => "done",
            RunState::Stopped => "stopped",
            RunState::Failed => "failed",
            RunState::Recurring => "recurring",
            RunState::Unknown(raw) => raw,
        }
    }
}

impl Default for RunState {
    fn default() -> Self {
        RunState::Unknown(String::new())
    }
}

impl<'de> Deserialize<'de> for RunState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(RunState::from_raw(&raw))
    }
}

impl ItemState {
    /// Reads a wire state word, keeping an unknown one as it arrived.
    pub fn from_raw(raw: &str) -> Self {
        match raw {
            "open" => ItemState::Open,
            "answered" => ItemState::Answered,
            "expired" => ItemState::Expired,
            other => ItemState::Unknown(other.to_string()),
        }
    }

    /// The wire state word, or the raw text of an unknown one.
    pub fn as_str(&self) -> &str {
        match self {
            ItemState::Open => "open",
            ItemState::Answered => "answered",
            ItemState::Expired => "expired",
            ItemState::Unknown(raw) => raw,
        }
    }
}

impl Default for ItemState {
    fn default() -> Self {
        ItemState::Unknown(String::new())
    }
}

impl<'de> Deserialize<'de> for ItemState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(ItemState::from_raw(&raw))
    }
}

/// Reads exactly `width` ASCII digits at `start`, or None when any byte is not a digit.
fn digits_at(bytes: &[u8], start: usize, width: usize) -> Option<u32> {
    let end = start.checked_add(width)?;
    let field = bytes.get(start..end)?;
    let mut value = 0u32;
    for byte in field {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + u32::from(byte - b'0');
    }
    Some(value)
}

/// Whether the byte at `index` is `expected`.
fn byte_is(bytes: &[u8], index: usize, expected: u8) -> bool {
    bytes.get(index) == Some(&expected)
}

/// Whether a year is a leap year by the Gregorian rule.
fn is_leap_year(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// The number of days a month holds, or None when the month is out of range.
fn days_in_month(year: u32, month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

/// The day count since 1970-01-01 for a civil date, by the days-from-civil arithmetic.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = (if year >= 0 { year } else { year - 399 }) / 400;
    let year_of_era = year - era * 400;
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The civil date of a day count since 1970-01-01, by the civil-from-days arithmetic.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// The end of a standing grant as the prompt writes it: `HH:MM UTC` when it falls within 24 hours
/// of now, and `YYYY-MM-DD HH:MM UTC` otherwise, so a later day is never read as today.
pub fn until_label(now: EpochMs, until: EpochMs) -> String {
    const DAY_MS: i64 = 86_400_000;
    let days = until.div_euclid(DAY_MS);
    let of_day = until.rem_euclid(DAY_MS);
    let hour = of_day / 3_600_000;
    let minute = (of_day % 3_600_000) / 60_000;
    if until.saturating_sub(now) <= DAY_MS {
        return format!("{hour:02}:{minute:02} UTC");
    }
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

/// Parses an ISO 8601 UTC timestamp into milliseconds since the epoch.
pub fn parse_utc(text: &str) -> Option<EpochMs> {
    let bytes = text.as_bytes();
    // The shortest accepted shape is `YYYY-MM-DDTHH:MM:SSZ`.
    if bytes.len() < 20 {
        return None;
    }

    let year = digits_at(bytes, 0, 4)?;
    if !byte_is(bytes, 4, b'-') {
        return None;
    }
    let month = digits_at(bytes, 5, 2)?;
    if !byte_is(bytes, 7, b'-') {
        return None;
    }
    let day = digits_at(bytes, 8, 2)?;
    if !byte_is(bytes, 10, b'T') {
        return None;
    }
    let hour = digits_at(bytes, 11, 2)?;
    if !byte_is(bytes, 13, b':') {
        return None;
    }
    let minute = digits_at(bytes, 14, 2)?;
    if !byte_is(bytes, 16, b':') {
        return None;
    }
    let second = digits_at(bytes, 17, 2)?;

    let mut cursor = 19;
    let mut millis = 0i64;
    if byte_is(bytes, cursor, b'.') {
        cursor += 1;
        let start = cursor;
        while bytes.get(cursor).is_some_and(u8::is_ascii_digit) {
            cursor += 1;
        }
        let fraction = bytes.get(start..cursor)?;
        if fraction.is_empty() || fraction.len() > 9 {
            return None;
        }
        // A fraction is truncated to whole milliseconds, so only its first three digits count.
        let mut digits = fraction.iter();
        for _ in 0..3 {
            let digit = digits.next().map_or(0, |byte| i64::from(byte - b'0'));
            millis = millis * 10 + digit;
        }
    }
    if !byte_is(bytes, cursor, b'Z') || cursor + 1 != bytes.len() {
        return None;
    }

    if !(1..=12).contains(&month) {
        return None;
    }
    let month_days = days_in_month(year, month)?;
    if !(1..=month_days).contains(&day) {
        return None;
    }
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }

    let days = days_from_civil(i64::from(year), i64::from(month), i64::from(day));
    let seconds =
        days * 86_400 + i64::from(hour) * 3_600 + i64::from(minute) * 60 + i64::from(second);
    Some(seconds * 1_000 + millis)
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::BotId;

    #[test]
    fn missing_key_takes_default() {
        let row: ActivityRow = serde_json::from_str(
            r#"{"botId":"hello","identity":"skilled-scratch/hello","state":"working","at":"2026-11-25T21:12:04.000Z"}"#,
        )
        .expect("an activity row with the four required keys parses");
        assert!(row.actor.is_none());
        assert!(row.run_id.is_none());
        assert!(row.schedule.is_none());

        let status: StatusPayload = serde_json::from_str(r#"{"rows": []}"#)
            .expect("a status payload with no version parses");
        assert_eq!(status.version, 1);

        let item: InboxItem = serde_json::from_str(
            r#"{"id":"20261125T211204Z-7c1e9a40","botId":"hello","question":"Ship the release?","state":"open","at":"2026-11-25T21:12:04.000Z","expiresAt":"2026-11-26T21:12:04.000Z"}"#,
        )
        .expect("an inbox item with no options key parses");
        assert!(item.options.is_empty());
    }

    #[test]
    fn unknown_state_keeps_raw() {
        let row: ActivityRow = serde_json::from_str(
            r#"{"botId":"hello","identity":"skilled-scratch/hello","state":"paused-forever","at":"2026-11-25T21:12:04.000Z"}"#,
        )
        .expect("an activity row with an unknown state parses");
        assert_eq!(row.state, RunState::Unknown("paused-forever".into()));

        let item: InboxItem = serde_json::from_str(
            r#"{"id":"20261125T211204Z-7c1e9a40","botId":"hello","question":"Ship the release?","state":"snoozed","at":"2026-11-25T21:12:04.000Z","expiresAt":"2026-11-26T21:12:04.000Z"}"#,
        )
        .expect("an inbox item with an unknown state parses");
        assert_eq!(item.state, ItemState::Unknown("snoozed".into()));

        assert_eq!(RunState::from_raw("needs_you"), RunState::NeedsYou);
        assert_eq!(RunState::from_raw("needs_you").as_str(), "needs_you");
    }

    #[test]
    fn null_options_parse_as_empty() {
        let null_item: InboxItem = serde_json::from_str(
            r#"{"id":"20261125T211204Z-7c1e9a40","botId":"hello","question":"Ship the release?","state":"open","at":"2026-11-25T21:12:04.000Z","options":null,"expiresAt":"2026-11-26T21:12:04.000Z"}"#,
        )
        .expect("an inbox item with null options parses");
        assert!(null_item.options.is_empty());

        let listed: InboxItem = serde_json::from_str(
            r#"{"id":"20261125T210504Z-3f9d2b11","botId":"digest","question":"Which channel?","state":"open","at":"2026-11-25T21:05:04.000Z","options":["email","chat"],"expiresAt":"2026-11-26T21:05:04.000Z"}"#,
        )
        .expect("an inbox item with two options parses");
        assert_eq!(
            listed.options,
            vec!["email".to_string(), "chat".to_string()]
        );
    }

    /// The runtime's activity rows carry a live run's progress and its status read names what
    /// waits in other identities, under the field names the runtime writes. Each is optional.
    #[test]
    fn the_runtime_progress_and_waiting_elsewhere_fields_parse() {
        let activity: ActivityPayload = serde_json::from_str(
            r#"{"version":1,"groups":[{"id":"working","title":"Working","rows":[
                {"botId":"nightly","identity":"a/b","state":"working","at":"x",
                 "reason":null,"detail":null,
                 "progress":{"outputBytes":2048,"lastOutputAt":"2026-11-25T21:12:04.000Z","lastEvent":"assistant"}},
                {"botId":"digest","identity":"a/b","state":"failed","at":"x",
                 "reason":"timeout","detail":"class runtime","progress":null}]}]}"#,
        )
        .unwrap_or_default();
        let rows = &activity.groups[0].rows;
        let progress = rows[0].progress.clone().unwrap_or_default();
        assert_eq!(progress.output_bytes, 2048);
        assert_eq!(progress.last_event.as_deref(), Some("assistant"));
        assert_eq!(rows[1].reason.as_deref(), Some("timeout"));
        assert_eq!(rows[1].detail.as_deref(), Some("class runtime"));
        assert!(rows[1].progress.is_none());

        let status: StatusPayload = serde_json::from_str(
            r#"{"version":1,"rows":[],"checkout":{"identity":"a/b","bots":[],"lastBot":null,
                "waitingElsewhere":[{"identity":"c/d","waiting":2},{"identity":"e/f","waiting":1}]}}"#,
        )
        .unwrap_or_default();
        let checkout = status.checkout.unwrap_or_default();
        assert_eq!(checkout.waiting_elsewhere.len(), 2);
        assert_eq!(checkout.waiting_elsewhere[0].identity, "c/d");
        assert_eq!(checkout.waiting_elsewhere[0].waiting, 2);
        let older: StatusPayload = serde_json::from_str(
            r#"{"version":1,"rows":[],"checkout":{"identity":"a/b","bots":[]}}"#,
        )
        .unwrap_or_default();
        assert!(older
            .checkout
            .unwrap_or_default()
            .waiting_elsewhere
            .is_empty());
    }

    #[test]
    fn parse_utc_reads_the_runtime_shape() {
        assert_eq!(parse_utc("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            parse_utc("2026-11-25T21:14:04.000Z"),
            Some(1_795_641_244_000)
        );
        assert_eq!(parse_utc("2026-11-25T21:14:04Z"), Some(1_795_641_244_000));
        assert_eq!(parse_utc("2026-11-25T21:14:04.5Z"), Some(1_795_641_244_500));
        assert!(parse_utc("2024-02-29T00:00:00Z").is_some());
    }

    #[test]
    fn parse_utc_refuses_other_shapes() {
        for text in [
            "2026-11-25T21:14:04",
            "2026-11-25T21:14:04+01:00",
            "2026-11-25",
            "",
            "2026-13-01T00:00:00Z",
            "2023-02-29T00:00:00Z",
            "2026-11-25T24:00:00Z",
        ] {
            assert!(parse_utc(text).is_none(), "{text} must not parse");
        }
    }

    #[test]
    fn transcript_parses_every_role() {
        let transcript: Transcript = serde_json::from_str(
            r#"{"version":1,"conversationId":"hello","messages":[
 {"schemaVersion":1,"id":"m1","conversationId":"hello","botId":"hello","role":"human","text":"hi","at":"2026-11-25T21:02:12.000Z","runId":null,"by":"ada"},
 {"schemaVersion":1,"id":"m2","conversationId":"hello","botId":"hello","role":"bot","text":"hello","at":"2026-11-25T21:03:40.000Z","runId":"r1","by":"bot"},
 {"schemaVersion":1,"id":"m3","conversationId":"hello","botId":"hello","role":"system","text":"x","at":"2026-11-25T21:04:00.000Z","runId":null,"by":"bot"}]}"#,
        )
        .expect("a transcript with three roles parses");
        assert_eq!(transcript.version, 1);
        assert_eq!(transcript.conversation_id, "hello");
        assert_eq!(transcript.messages.len(), 3);
        assert_eq!(transcript.messages[0].role, Role::Human);
        assert_eq!(transcript.messages[1].role, Role::Bot);
        assert_eq!(
            transcript.messages[2].role,
            Role::Unknown("system".to_string())
        );
        assert_eq!(transcript.messages[0].run_id, None);
        assert_eq!(transcript.messages[1].run_id, Some("r1".to_string()));
    }

    #[test]
    fn sample_payloads_parse() {
        let status: StatusPayload = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/payloads/status.json"
        )))
        .expect("the status sample parses");
        assert_eq!(status.rows.len(), 7);
        assert_eq!(
            status.rows.iter().filter(|row| row.kind == "bot").count(),
            4
        );
        assert_eq!(status.version, 1);
        assert_eq!(
            status.updated_at.as_deref(),
            Some("2026-11-25T21:13:52.000Z")
        );
        assert_eq!(status.listeners.len(), 1);
        assert_eq!(status.listeners[0].channel, "telegram");
        assert_eq!(status.listeners[0].state, "up");

        let activity: ActivityPayload = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/payloads/activity.json"
        )))
        .expect("the activity sample parses");
        assert_eq!(activity.groups.len(), 7);
        let rows: usize = activity.groups.iter().map(|group| group.rows.len()).sum();
        assert_eq!(rows, 10);

        let inbox: InboxPayload = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/payloads/inbox.json"
        )))
        .expect("the inbox sample parses");
        assert_eq!(inbox.items.len(), 3);
        assert_eq!(
            inbox.items[1].options,
            vec!["email".to_string(), "chat".to_string()]
        );
        assert_eq!(inbox.items[2].state, ItemState::Expired);

        let routines: RoutinesPayload = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/payloads/routines.json"
        )))
        .expect("the routines sample parses");
        assert_eq!(routines.routines.len(), 2);
        assert_eq!(routines.routines[0].bot_id, BotId("digest".into()));
        assert_eq!(routines.routines[0].failure_streak, 0);
        assert_eq!(
            routines.routines[0].next_fire_at.as_deref(),
            Some("2026-12-01T00:15:00.000Z")
        );
        assert_eq!(
            routines.routines[1]
                .last_run
                .as_ref()
                .map(|run| run.outcome.as_str()),
            Some("failed")
        );
        assert_eq!(
            routines.routines[1]
                .missed
                .as_ref()
                .map(|missed| missed.count),
            Some(1)
        );
    }

    #[test]
    fn status_without_listeners_reads_empty() {
        let status: StatusPayload = serde_json::from_str(r#"{"rows": []}"#)
            .expect("a status payload with no listeners key parses");
        assert!(status.listeners.is_empty());
    }

    /// A bot row carries the last run it dispatched, so a sidebar line can tell why a run ended and
    /// a run the payload names no class for still parses.
    #[test]
    fn status_last_run_parses() {
        let status: StatusPayload = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/payloads/status.json"
        )))
        .expect("the status sample parses");
        let last_run = status.rows[0]
            .last_run
            .as_ref()
            .expect("the first row names the run it dispatched");
        assert_eq!(last_run.exit_reason.as_deref(), Some("disabled"));
        assert_eq!(
            last_run.dispatched_at.as_deref(),
            Some("2026-11-25T20:14:04.000Z")
        );
        assert!(last_run.exit_class.is_none());

        let parked = status.rows[1]
            .last_run
            .as_ref()
            .expect("the second row names the run it dispatched");
        assert_eq!(parked.exit_class.as_deref(), Some("operator"));

        let absent: StatusRow =
            serde_json::from_str(r#"{"kind":"needs-you"}"#).expect("a row with no last run parses");
        assert!(absent.last_run.is_none());

        let null: StatusRow = serde_json::from_str(r#"{"kind":"bot","lastRun":null}"#)
            .expect("a row whose last run is null parses");
        assert!(null.last_run.is_none());
    }

    /// A bot row carries what the health page reads: its flags, its path state, the launchd jobs as
    /// launchd reported them, its holder and its fix. A job's run count and exit code, a number or
    /// the word `unknown`, never stop a row from parsing.
    #[test]
    fn status_health_fields_parse() {
        let status: StatusPayload = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/payloads/status.json"
        )))
        .expect("the status sample parses");
        let archive = &status.rows[0];
        assert_eq!(archive.flags, vec!["ok".to_string()]);
        assert_eq!(archive.path_state.as_deref(), Some("present"));
        assert_eq!(archive.installed, Some(true));
        assert_eq!(
            archive.launchd,
            vec![LaunchdJob {
                label: "com.skilled.bots.skilled-scratch_2fhello.archive.0".to_string(),
                presence: "not-loaded".to_string(),
                state: "not loaded".to_string(),
            }]
        );
        assert!(archive.reinstall.is_empty());
        assert_eq!(archive.fix, None);
        assert_eq!(archive.held_by, None);
        let digest = &status.rows[1];
        assert_eq!(digest.flags, vec!["held".to_string()]);
        assert_eq!(digest.held_by.as_deref(), Some("20261125T210504Z-3f9d2b11"));
        assert_eq!(digest.launchd[0].presence, "loaded");

        let stale: StatusRow = serde_json::from_str(
            r#"{"kind":"bot","botId":"d","state":"needs-reinstall","flags":["missing","needs-reinstall"],
                "path":"/new","pathState":"missing","previousPath":"/old","installed":true,
                "launchd":[{"label":"l","presence":"unknown","state":"unknown","runs":"unknown","lastExitCode":"unknown"}],
                "reinstall":["checkout moved"],"fix":"bots schedule install d","heldBy":null}"#,
        )
        .expect("a row that needs a reinstall parses");
        assert_eq!(stale.previous_path.as_deref(), Some("/old"));
        assert_eq!(stale.reinstall, vec!["checkout moved".to_string()]);
        assert_eq!(stale.fix.as_deref(), Some("bots schedule install d"));
        assert_eq!(stale.launchd[0].presence, "unknown");
    }

    /// A row from an older payload names none of the health fields and still parses, each field
    /// empty, so the screen keeps reading a runtime that predates them.
    #[test]
    fn status_row_without_health_fields_parses_empty() {
        let older: StatusRow =
            serde_json::from_str(r#"{"kind":"bot","identity":"o/r","botId":"b","state":"ok"}"#)
                .expect("an older bot row parses");
        assert_eq!(older.bot_id, "b");
        assert!(older.flags.is_empty());
        assert_eq!(older.path_state, None);
        assert_eq!(older.previous_path, None);
        assert_eq!(older.installed, None);
        assert!(older.launchd.is_empty());
        assert!(older.reinstall.is_empty());
        assert_eq!(older.fix, None);
        assert_eq!(older.held_by, None);
    }

    /// A grant ending within a day reads as a bare time, and exactly 24 hours is still within.
    #[test]
    fn ui_30_until_label_writes_the_time_within_a_day() {
        let now = 1_795_641_244_000;
        assert_eq!(until_label(now, now + 3_600_000), "22:14 UTC");
        assert_eq!(until_label(now, now + 86_400_000), "21:14 UTC");
    }

    /// A grant ending past a day carries its date, so a later day is never read as today.
    #[test]
    fn ui_30_until_label_writes_the_date_past_a_day() {
        let now = 1_795_641_244_000;
        assert_eq!(until_label(now, now + 90_000_000), "2026-11-26 22:14 UTC");
        assert_eq!(
            until_label(now, now + 86_400_000 + 60_000),
            "2026-11-26 21:15 UTC"
        );
    }

    /// The civil-from-days arithmetic inverts the days-from-civil one, era and leap day included.
    #[test]
    fn civil_from_days_inverts_days_from_civil() {
        for (year, month, day) in [
            (1970, 1, 1),
            (2000, 2, 29),
            (2026, 11, 25),
            (1969, 12, 31),
            (2400, 3, 1),
        ] {
            assert_eq!(
                civil_from_days(days_from_civil(year, month, day)),
                (year, month, day)
            );
        }
        assert_eq!(until_label(0, 951_868_799_000), "2000-02-29 23:59 UTC");
        assert_eq!(until_label(0, -1_800_000), "23:30 UTC");
    }
}
