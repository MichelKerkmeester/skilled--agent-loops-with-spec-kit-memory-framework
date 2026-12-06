// ───────────────────────────────────────────────────────────────────
// MODULE: Attention
// ───────────────────────────────────────────────────────────────────

//! What needs the operator next: the open items in the order they wait, the bots in the order
//! they ask for attention, and the runs that finished since the operator last looked at a bot.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::cmp::Reverse;

use crate::ids::{ItemId, Tab};
use crate::model::{parse_utc, InboxItem, ItemState, RunState, StatusLastRun, StatusRow};

use super::{ActivityKey, State};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The age of the last good Activity read past which its working rows describe the last poll
/// rather than the screen, so no bot is said to be working from it.
const FRESH_MS: i64 = 30_000;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Whether an inbox item still waits on this screen's answer: open, not answered from here and
/// with no answer out.
fn waiting(state: &State, item: &InboxItem) -> bool {
    item.state == ItemState::Open
        && !state.answered.iter().any(|mark| mark.id == item.id)
        && !state.pending_answers.contains(&item.id)
}

/// The items that wait on an answer, oldest first by the time each was asked, the id breaking a
/// tie. The inbox read lists the newest first, so the order is set here rather than taken from it.
pub fn waiting_items(state: &State) -> Vec<&InboxItem> {
    let mut items: Vec<&InboxItem> = state
        .inbox
        .rows
        .iter()
        .filter(|item| waiting(state, item))
        .collect();
    items.sort_by(|left, right| {
        left.at
            .cmp(&right.at)
            .then_with(|| left.id.0.cmp(&right.id.0))
    });
    items
}

/// The item that waits after `after` in the oldest-first order, wrapping to the oldest, or the
/// oldest waiting item when `after` names none or names an item that no longer waits.
pub fn next_needs_you(state: &State, after: Option<&ItemId>) -> Option<ItemId> {
    let items = waiting_items(state);
    let Some(after) = after else {
        return items.first().map(|item| item.id.clone());
    };
    match items.iter().position(|item| &item.id == after) {
        Some(at) => items
            .get(at + 1)
            .or_else(|| items.first())
            .map(|item| item.id.clone()),
        None => {
            // An answered item has left the list, so the walk goes on from where it stood.
            let stood = state.inbox.rows.iter().find(|item| &item.id == after);
            stood
                .and_then(|gone| {
                    items.iter().find(|item| {
                        (item.at.as_str(), item.id.0.as_str())
                            > (gone.at.as_str(), gone.id.0.as_str())
                    })
                })
                .or_else(|| items.first())
                .map(|item| item.id.clone())
        }
    }
}

/// Whether the last good Activity read holds a working row for this bot, while that read is fresh
/// enough to describe the screen rather than the poll before it.
pub fn bot_working(state: &State, bot: &str) -> bool {
    let Some(at) = state.activity.last_ok_at else {
        return false;
    };
    if state.now - at >= FRESH_MS {
        return false;
    }
    state
        .activity
        .rows
        .iter()
        .flat_map(|group| group.rows.iter())
        .any(|row| row.bot_id == bot && row.state == RunState::Working)
}

/// Whether a last run failed, by the class its exit carries.
///
/// A parked run carries the operator class and waits on an answer, so it has not failed. Every
/// other operator exit has, and the four automatic classes always have.
pub fn run_failed(run: &StatusLastRun) -> bool {
    match run.exit_class.as_deref() {
        Some("author" | "environment" | "hub" | "budget") => true,
        Some("operator") => run.exit_reason.as_deref() != Some("awaiting-decision"),
        _ => false,
    }
}

/// The bot rows of the status payload.
fn bot_rows(state: &State) -> impl Iterator<Item = &StatusRow> {
    state
        .status
        .rows
        .rows
        .iter()
        .filter(|row| row.kind == "bot")
}

/// The run id a bot's last run carries, empty when it names none.
fn last_run_id(row: &StatusRow) -> &str {
    row.last_run
        .as_ref()
        .and_then(|run| run.run_id.as_deref())
        .unwrap_or_default()
}

/// Whether a bot's last run ended after the run the operator last saw for that bot. Run ids sort by
/// the time they started, so the compare reads no clock.
pub fn unseen(state: &State, row: &StatusRow) -> bool {
    let Some(run) = row.last_run.as_ref() else {
        return false;
    };
    // A run with no exit is still going, and a run going on is not news yet.
    if run.exit_reason.is_none() && run.exit_class.is_none() {
        return false;
    }
    let id = last_run_id(row);
    match state.seen_runs.iter().find(|(bot, _)| bot == &row.bot_id) {
        Some((_, seen)) => id > seen.as_str(),
        None => false,
    }
}

/// How many bots ended a run the operator has not looked at, which the Activity tab counts.
pub fn unseen_count(state: &State) -> usize {
    bot_rows(state).filter(|row| unseen(state, row)).count()
}

/// The bot the main pane draws, which the column of bots marks: the bot the selected row belongs
/// to on a list tab and the bot whose conversation the chat pane shows.
pub fn shown_bot(state: &State) -> Option<&str> {
    match state.active_tab {
        // A folded group's heading names no bot.
        Tab::Activity => match state.activity_view.selected.as_ref()? {
            ActivityKey::Run { bot_id, .. } | ActivityKey::Slot { bot_id, .. } => {
                Some(bot_id.as_str())
            }
            ActivityKey::Heading { .. } => None,
        },
        Tab::Inbox => {
            let id = state.inbox_view.selected.as_ref()?;
            state
                .inbox
                .rows
                .iter()
                .find(|item| &item.id == id)
                .map(|item| item.bot_id.as_str())
        }
        Tab::Routines => state
            .routines_view
            .selected
            .as_ref()
            .map(|bot| bot.0.as_str()),
        Tab::Chat => state.chat_view.bot.as_ref().map(|bot| bot.0.as_str()),
    }
}

/// Sets the seen runs from status reads. The first read that lands counts every bot's last run as
/// seen, so the runs that ended before the screen looked are not news. A bot a later read names for
/// the first time starts with nothing seen, so a run it has already finished reads as unseen.
pub fn baseline_seen(state: &mut State) {
    if state.status.last_ok_at.is_none() {
        return;
    }
    let first = !state.seen_baselined;
    state.seen_baselined = true;
    let runs: Vec<(String, String)> = bot_rows(state)
        .map(|row| {
            let seen = if first {
                last_run_id(row).to_string()
            } else {
                String::new()
            };
            (row.bot_id.clone(), seen)
        })
        .collect();
    for (bot, run) in runs {
        if !state.seen_runs.iter().any(|(seen, _)| seen == &bot) {
            state.seen_runs.push((bot, run));
        }
    }
}

/// Counts the last run of the bot the main pane draws as seen, so a bot the operator looks at never
/// reads as unseen. A bot no status read has named yet is left to the baseline.
pub fn note_seen(state: &mut State) {
    let Some(shown) = shown_bot(state).map(str::to_string) else {
        return;
    };
    let Some(run) = bot_rows(state)
        .find(|row| row.bot_id == shown)
        .map(|row| last_run_id(row).to_string())
    else {
        return;
    };
    if let Some(entry) = state.seen_runs.iter_mut().find(|(bot, _)| bot == &shown) {
        if entry.1 != run {
            entry.1 = run;
            if !state.held_rank.contains(&shown) {
                state.held_rank.push(shown);
            }
        }
    }
}

/// How much a bot asks for attention, the most first: items waiting on an answer, then a failed
/// run not seen yet, then a run at work, then the rest, and last a bot that has never run.
fn rank(state: &State, row: &StatusRow) -> u8 {
    let bot = row.bot_id.as_str();
    if waiting_items(state).iter().any(|item| item.bot_id == bot) {
        return 0;
    }
    let held = state.held_rank.iter().any(|held| held == bot);
    if row.last_run.as_ref().is_some_and(run_failed) && (unseen(state, row) || held) {
        return 1;
    }
    if bot_working(state, bot) {
        return 2;
    }
    if row.last_run.is_none() {
        return 4;
    }
    3
}

/// The newest change a bot row reads: its newest waiting item, else the start of its last run.
fn newest_change(state: &State, row: &StatusRow) -> i64 {
    let asked = waiting_items(state)
        .into_iter()
        .filter(|item| item.bot_id == row.bot_id)
        .filter_map(|item| parse_utc(&item.at))
        .max();
    asked
        .or_else(|| {
            row.last_run
                .as_ref()
                .and_then(|run| run.dispatched_at.as_deref())
                .and_then(parse_utc)
        })
        .unwrap_or(i64::MIN)
}

/// The bot rows of the status payload in attention order: by rank, then the newest change first,
/// then the payload's own order, so the bot that needs the operator most stands at the top.
pub fn bots_by_attention(state: &State) -> Vec<&StatusRow> {
    let mut rows: Vec<&StatusRow> = bot_rows(state).collect();
    rows.sort_by_key(|row| (rank(state, row), Reverse(newest_change(state, row))));
    rows
}

/// The bot after or before the shown one in attention order, wrapping, or the first bot when the
/// main pane shows none.
pub fn step_bot(state: &State, forward: bool) -> Option<String> {
    step_order(state, forward).into_iter().next()
}

/// Every bot but the shown one, in the order a walk meets them from the shown one, wrapping: the
/// next bot first. With no bot shown the walk starts at the top of the column.
///
/// A list tab may hold no row for a bot, so the walk tries each in turn until one can be shown.
pub fn step_order(state: &State, forward: bool) -> Vec<String> {
    let bots: Vec<&str> = bots_by_attention(state)
        .into_iter()
        .map(|row| row.bot_id.as_str())
        .collect();
    let Some(at) = shown_bot(state).and_then(|shown| bots.iter().position(|bot| *bot == shown))
    else {
        return bots.iter().map(|bot| bot.to_string()).collect();
    };
    let count = bots.len();
    (1..count)
        .map(|step| {
            let index = if forward {
                (at + step) % count
            } else {
                (at + count - step) % count
            };
            bots[index].to_string()
        })
        .collect()
}

/// The bots whose last run failed, each with that run's id, for the notice a failed run posts.
pub fn failed_runs(state: &State) -> Vec<(String, String)> {
    bot_rows(state)
        .filter(|row| row.last_run.as_ref().is_some_and(run_failed))
        .map(|row| (row.bot_id.clone(), last_run_id(row).to_string()))
        .collect()
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::{Grant, InboxItem};
    use crate::state::{AnsweredRow, Outcome, Remote};

    fn item(id: &str, bot: &str, at: &str) -> InboxItem {
        InboxItem {
            id: ItemId(id.to_string()),
            bot_id: bot.to_string(),
            kind: None,
            question: format!("question {id}"),
            state: ItemState::Open,
            at: at.to_string(),
            options: Vec::new(),
            expires_at: String::new(),
            grants: None::<Grant>,
        }
    }

    fn bot(id: &str, run: Option<(&str, &str, Option<&str>)>) -> StatusRow {
        StatusRow {
            kind: "bot".to_string(),
            bot_id: id.to_string(),
            last_run: run.map(|(run_id, at, class)| StatusLastRun {
                run_id: Some(run_id.to_string()),
                dispatched_at: Some(at.to_string()),
                exit_reason: Some("done".to_string()),
                exit_class: class.map(str::to_string),
            }),
            ..StatusRow::default()
        }
    }

    fn with_inbox(items: Vec<InboxItem>) -> State {
        State {
            inbox: Remote {
                rows: items,
                last_ok_at: Some(1),
                ..Remote::default()
            },
            ..State::default()
        }
    }

    /// The next item is the one after the given one, wrapping, and an answered or pending item is
    /// skipped.
    #[test]
    fn next_needs_you_steps_oldest_first_and_wraps() {
        let mut state = with_inbox(vec![
            item("a", "x", "2026-12-01T00:00:00Z"),
            item("b", "y", "2026-12-01T00:01:00Z"),
            item("c", "z", "2026-12-01T00:02:00Z"),
        ]);
        let id = |s: &str| ItemId(s.to_string());
        assert_eq!(next_needs_you(&state, None), Some(id("a")));
        assert_eq!(next_needs_you(&state, Some(&id("a"))), Some(id("b")));
        assert_eq!(next_needs_you(&state, Some(&id("c"))), Some(id("a")));
        state.answered.push(AnsweredRow {
            id: id("b"),
            outcome: Outcome::Answered,
            inbox_generation: 0,
        });
        state.pending_answers.push(id("c"));
        assert_eq!(next_needs_you(&state, Some(&id("a"))), Some(id("a")));
        state.pending_answers.push(id("a"));
        assert_eq!(next_needs_you(&state, Some(&id("a"))), None);
    }

    /// The bots sort by attention: a waiting item first, then a failed run not seen, then the rest
    /// by their newest change.
    #[test]
    fn bots_sort_by_attention_then_newest_change() {
        let mut state = with_inbox(vec![item("q", "zed", "2026-12-01T00:00:00Z")]);
        state.status = Remote {
            rows: crate::model::StatusPayload {
                rows: vec![
                    bot(
                        "alpha",
                        Some(("20261201T010000Z-a", "2026-12-01T01:00:00Z", None)),
                    ),
                    bot(
                        "beta",
                        Some(("20261201T020000Z-b", "2026-12-01T02:00:00Z", None)),
                    ),
                    bot(
                        "fail",
                        Some(("20261201T000500Z-f", "2026-12-01T00:05:00Z", Some("author"))),
                    ),
                    bot("zed", None),
                ],
                ..Default::default()
            },
            last_ok_at: Some(1),
            ..Remote::default()
        };
        state.seen_runs = vec![
            ("alpha".to_string(), String::new()),
            ("beta".to_string(), String::new()),
            ("fail".to_string(), String::new()),
            ("zed".to_string(), String::new()),
        ];
        let order: Vec<&str> = bots_by_attention(&state)
            .into_iter()
            .map(|row| row.bot_id.as_str())
            .collect();
        assert_eq!(order, ["zed", "fail", "beta", "alpha"]);
        assert_eq!(unseen_count(&state), 3);

        // Once the failed run is seen it ranks with the rest, by its own age.
        state.seen_runs[2].1 = "20261201T000500Z-f".to_string();
        let order: Vec<&str> = bots_by_attention(&state)
            .into_iter()
            .map(|row| row.bot_id.as_str())
            .collect();
        assert_eq!(order, ["zed", "beta", "alpha", "fail"]);
    }

    /// The first status read counts every last run as seen, a later one keeps those, and the shown
    /// bot sees its new run.
    #[test]
    fn note_seen_baselines_then_clears_the_shown_bot() {
        let mut state = State {
            active_tab: Tab::Chat,
            ..State::default()
        };
        let status = |runs: [&str; 2]| Remote {
            rows: crate::model::StatusPayload {
                rows: vec![
                    bot("one", Some((runs[0], "2026-12-01T00:00:00Z", None))),
                    bot("two", Some((runs[1], "2026-12-01T00:00:00Z", None))),
                ],
                ..Default::default()
            },
            last_ok_at: Some(1),
            ..Remote::default()
        };
        state.status = status(["r1", "r1"]);
        baseline_seen(&mut state);
        note_seen(&mut state);
        assert_eq!(unseen_count(&state), 0);
        state.status = status(["r2", "r2"]);
        baseline_seen(&mut state);
        note_seen(&mut state);
        assert_eq!(unseen_count(&state), 2);
        state.chat_view.bot = Some(crate::ids::BotId("two".to_string()));
        note_seen(&mut state);
        assert_eq!(unseen_count(&state), 1);
        assert!(unseen(&state, &state.status.rows.rows[0]));
    }
}
