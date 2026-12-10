// ───────────────────────────────────────────────────────────────────
// MODULE: Status Line
// ───────────────────────────────────────────────────────────────────

//! The status line, outcome marks, toasts and the counts the tab strip, the pane titles and the status bar draw.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{EpochMs, ItemId, Surface};
use crate::model::{ActivityGroup, ActivityRow, RunState};

use super::{refusal_of, refusal_words, waiting, State};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// How long the status row names a run that just finished.
pub const FINISHED_MS: EpochMs = 5_000;

/// A run the newest Activity read saw finish, which the status row names until `until`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finished {
    /// The bot whose run finished.
    pub bot: String,
    /// Done or failed.
    pub state: RunState,
    /// How many other runs finished in the same read, which the row counts after the name.
    pub more: usize,
    /// The instant the status row stops naming it.
    pub until: EpochMs,
}

/// The run a chat send named on the status row when it returned, so an Activity read that later
/// sees that run end does not name it again.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Announced {
    /// The bot the send went to.
    pub bot: String,
    /// When the send started, so a run of the same bot that began before it is never taken for
    /// the send's own. A send whose start is unknown takes the first run at work.
    pub since: Option<EpochMs>,
    /// The send's run once a read has named it.
    pub run: Option<String>,
}

/// A short status-row line: its words, whether it reports a failure, and when it goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    /// The words drawn.
    pub text: String,
    /// The line reports a failure, so it draws with the failed mark.
    pub failed: bool,
    /// The time the line stops being drawn.
    pub until: EpochMs,
}

/// How long a toast stays on the status row.
pub const TOAST_MS: EpochMs = 3_000;

/// One status row message and the call it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusLine {
    /// Which call wrote the line.
    pub source: Source,
    /// The line itself.
    pub text: String,
}

/// Which call wrote a status line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A read of one surface.
    Read(Surface),
    /// The one write.
    Answer,
    /// An operator verb the command menu sent.
    Verb,
    /// The chat pane's send.
    ChatSend,
    /// The chat pane's send, whose line is held behind a bot busy with another run.
    ChatWaiting,
    /// The Chat tab's rename of a conversation.
    Rename,
    /// The loop's own message.
    Shell,
}

/// The word drawn on an answered row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The answer approved the item.
    Approved,
    /// The answer denied the item.
    Denied,
    /// The answer carried a typed line.
    Answered,
}

/// One mark on an answered row, and the inbox generation it was set at.
#[derive(Clone, Debug, PartialEq)]
pub struct AnsweredRow {
    /// The answered item.
    pub id: ItemId,
    /// The word the row draws.
    pub outcome: Outcome,
    /// The inbox generation when the mark was set.
    pub inbox_generation: u64,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Whether a status line is a notice rather than a failure.
///
/// A line carries no severity of its own, so the call it came from decides first: a send whose line
/// waits behind a busy bot reports no failure, it reports a wait, so the row draws neither a mark
/// nor a key beside it. The send that removed hidden characters reports no failure either, and its
/// own text is what marks it a notice, since that text is the whole of what the removal says.
pub fn is_notice(line: &StatusLine) -> bool {
    match line.source {
        Source::ChatWaiting => true,
        Source::ChatSend => {
            line.text.starts_with("Removed ") && line.text.ends_with(" before sending.")
        }
        _ => false,
    }
}

/// The line the status row draws for a failed read: a refusal as its sentence, any other failure
/// as the line it came with.
pub fn read_failure_text(line: &str) -> String {
    match line.lines().next().and_then(refusal_of) {
        Some((reason, detail)) => refusal_words(&reason, &detail).0,
        None => line.to_string(),
    }
}

// Counts the screen draws, kept with the data they count.

/// The items in the inbox that wait on an answer.
///
/// An answer already out leaves the count, so the tab strip agrees with the status line, which
/// walks the waiting list the same predicate builds.
pub fn open_count(state: &State) -> usize {
    state
        .inbox
        .rows
        .iter()
        .filter(|item| waiting(state, item))
        .count()
}

/// The number of bot rows the last status read returned.
pub fn bot_count(state: &State) -> usize {
    state
        .status
        .rows
        .rows
        .iter()
        .filter(|row| row.kind == "bot")
        .count()
}

/// The rows in state working across every group of the last good Activity read.
pub fn working_count(state: &State) -> usize {
    state
        .activity
        .rows
        .iter()
        .flat_map(|group| group.rows.iter())
        .filter(|row| row.state == RunState::Working)
        .count()
}

/// A run that was working in the read before and is done or failed in this one, matched by bot
/// and run id, with a count of the others that finished in the same read.
///
/// A failure leads whatever the read order, so a run that failed is never hidden in the count
/// behind one that finished well. Otherwise the first run in read order leads.
pub fn finished_run(
    before: &[ActivityGroup],
    after: &[ActivityGroup],
    now: EpochMs,
) -> Option<Finished> {
    let finished: Vec<&ActivityRow> = after
        .iter()
        .flat_map(|group| group.rows.iter())
        .filter(|row| matches!(row.state, RunState::Done | RunState::Failed))
        .filter(|row| {
            before
                .iter()
                .flat_map(|group| group.rows.iter())
                .any(|old| {
                    old.bot_id == row.bot_id
                        && old.run_id == row.run_id
                        && old.state == RunState::Working
                })
        })
        .collect();
    let first = finished
        .iter()
        .find(|row| row.state == RunState::Failed)
        .or_else(|| finished.first())?;
    Some(Finished {
        bot: first.bot_id.clone(),
        state: first.state.clone(),
        more: finished.len() - 1,
        until: now + FINISHED_MS,
    })
}

/// Whether the working mark is moving, which is while a chat send is out. The clock ticks
/// faster only then, because a faster tick with nothing moving costs wake-ups and draws
/// nothing new.
pub fn spinner_moving(state: &State) -> bool {
    state.chat_view.sending.is_some()
}

/// Whether the screen draws the first-run page: a status read has landed and it names no bot.
pub fn first_run(state: &State) -> bool {
    state.status.last_ok_at.is_some() && !state.status.rows.rows.iter().any(|row| row.kind == "bot")
}
