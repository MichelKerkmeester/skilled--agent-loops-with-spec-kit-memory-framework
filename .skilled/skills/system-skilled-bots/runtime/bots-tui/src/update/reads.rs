// ───────────────────────────────────────────────────────────────────
// MODULE: Read Replies
// ───────────────────────────────────────────────────────────────────

//! Reads and their replies in the reducer: refresh, fetches, generations and identity.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{BotId, EpochMs, ItemId, Surface, Tab};
use crate::layout::chat::{chat_lines, chat_max_scroll, chat_width};
use crate::model::{
    parse_utc, ActivityGroup, ActivityRow, InboxItem, Role, Routine, RunState, StatusPayload,
    Transcript,
};

use super::chat::{off_rest_lines, reconcile_picker};
use super::lists::reconcile_selection;
use super::overlay::reconcile_overlay;
use crate::state::{
    finished_run, open_count, read_failure_text, Announced, Effect, Finished, Payload, Read,
    ReadError, Remote, Source, State, StatusLine,
};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Issues a fetch for every surface that is due and not already in flight, the status read alone
/// until one names the own identity.
///
/// The inbox read and the surfaces beside it are answered by one child, so the fetches a refresh
/// issues together become one `FetchRefresh`. A chat read names one bot, so it keeps its own call,
/// and a surface that is the only one due keeps its plain fetch.
pub fn refresh(state: &mut State) -> Vec<Effect> {
    let mut effects = Vec::new();
    // A status read is the only one that names the own identity, so every other read would draw
    // another checkout's rows until one lands.
    if state.identity_pending() {
        if let Some(effect) = issue_fetch(&mut state.status, Surface::Status, None) {
            effects.push(effect);
        }
    } else {
        if let Some(effect) = issue_fetch(&mut state.inbox, Surface::Inbox, None) {
            effects.push(effect);
        }
        // The tab strip every tab shares reports the Activity read, so every tab reads it, in
        // the same call as the inbox.
        if let Some(effect) = issue_fetch(&mut state.activity, Surface::Activity, None) {
            effects.push(effect);
        }
        match state.active_tab {
            Tab::Activity => {}
            Tab::Routines => {
                if let Some(effect) = issue_fetch(&mut state.routines, Surface::Routines, None) {
                    effects.push(effect);
                }
            }
            Tab::Chat => {
                if let Some(effect) = issue_chat_fetch(state) {
                    effects.push(effect);
                }
            }
            Tab::Inbox => {}
        }
        if let Some(effect) = issue_fetch(&mut state.status, Surface::Status, None) {
            effects.push(effect);
        }
        effects = merge_refresh(effects);
    }
    state.next_poll_at = state.now + if state.quiet { 10_000 } else { 5_000 };
    state.quiet = true;
    effects
}

/// Merges the plain fetches one refresh issued into the one call that answers them together.
///
/// The inbox read is the call's own verb, so a merge needs it, and a surface that is the only one
/// due keeps its plain fetch. A chat read names one bot, so it never joins the call and keeps its
/// own effect where it was.
pub(super) fn merge_refresh(effects: Vec<Effect>) -> Vec<Effect> {
    let reads: Vec<(Surface, u64)> = effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Fetch {
                surface,
                generation,
                ..
            } => match surface {
                Surface::Inbox | Surface::Activity | Surface::Routines | Surface::Status => {
                    Some((*surface, *generation))
                }
                Surface::Chat => None,
            },
            _ => None,
        })
        .collect();
    let inbox = reads.iter().any(|(surface, _)| *surface == Surface::Inbox);
    if !inbox || reads.len() < 2 {
        return effects;
    }
    let mut kept = Vec::new();
    let mut at = None;
    for effect in effects {
        match effect {
            Effect::Fetch {
                surface: Surface::Inbox | Surface::Activity | Surface::Routines | Surface::Status,
                ..
            } => {
                at.get_or_insert(kept.len());
            }
            other => kept.push(other),
        }
    }
    let at = at.expect("a merge needs a fetch to replace");
    kept.insert(at, Effect::FetchRefresh { reads });
    kept
}

/// Stores one read's reply and reconciles the selection and the overlay.
pub fn on_fetched(
    state: &mut State,
    surface: Surface,
    generation: u64,
    outcome: Result<Read, ReadError>,
) {
    // A reply to a fetch that a newer fetch has replaced says nothing about the surface now.
    if generation_of(state, surface) != generation {
        return;
    }
    set_in_flight(state, surface, false);
    // A selection holds cells, so the text under it is read before and after the read: a read that
    // moves other text under it clears it, and the release then copies nothing.
    let selected = state
        .selection
        .map(|selection| selection.text(&crate::selection::frame(state)));
    on_read(state, surface, generation, outcome);
    if let (Some(before), Some(selection)) = (selected, state.selection) {
        if selection.text(&crate::selection::frame(state)) != before {
            state.selection = None;
            state.press = None;
        }
    }
}

/// Stores one read's reply, once `on_fetched` has matched its generation.
pub(super) fn on_read(
    state: &mut State,
    surface: Surface,
    generation: u64,
    outcome: Result<Read, ReadError>,
) {
    // A transcript read that lands while the window is scrolled keeps the window where it was, so
    // the lines the read added above it do not move it.
    let before =
        if surface == Surface::Chat && outcome.is_ok() && state.chat_view.scroll_from_bottom > 0 {
            Some(chat_lines(state, chat_width(state)).len())
        } else {
            None
        };
    match outcome {
        Ok(read) => {
            let snapshot = rows_snapshot(state, surface);
            // The rows as they stood, so an answered item a read no longer lists stays drawn.
            let previous = if surface == Surface::Inbox {
                std::mem::take(&mut state.inbox.rows)
            } else {
                Vec::new()
            };
            store_read(state, surface, read.payload);
            // The first read of a conversation sets the history from its own human lines, so Up
            // recalls what was said rather than only what this session sent.
            if surface == Surface::Chat {
                seed_history(state);
            }
            match read.warning {
                Some(text) => {
                    state.last_error = Some(StatusLine {
                        source: Source::Read(surface),
                        text,
                    });
                }
                None => {
                    if matches!(&state.last_error, Some(line) if line.source == Source::Read(surface))
                    {
                        state.last_error = None;
                    }
                }
            }
            if surface == Surface::Inbox {
                keep_answered_rows(state, generation, previous);
            }
            // A status read is the only one that names the own identity, so it filters every pane.
            if surface == Surface::Status {
                learn_identity(state);
            }
            keep_own_rows(state);
            if surface == Surface::Status {
                add_defined_bots(state);
            }
            // Any read can drop another identity's status rows, so the trusted aliases are worked
            // out again once the rows are final.
            crate::state::rebuild_aliases(state);
            // A read that finds rows the surface did not hold is news, so the next poll waits five
            // seconds. The comparison runs after the own-rows filter, so another checkout's rows do
            // not count as news.
            if rows_changed(state, &snapshot) {
                state.quiet = false;
            }
            // The tab strip, the bell and the title count the same rows, so the count is taken once
            // the read's rows are final.
            if surface == Surface::Inbox {
                state.open_count = Some(open_count(state));
            }
        }
        Err(error) => {
            // A failed read is not a quiet poll, so the next one comes sooner.
            state.quiet = false;
            mark_read_failed(state, surface, error.line.clone());
            // The surface keeps the raw line for its fields, and the status row says it in words.
            state.last_error = Some(StatusLine {
                source: Source::Read(surface),
                text: read_failure_text(&error.line),
            });
        }
    }
    if let Some(before) = before {
        let after = chat_lines(state, chat_width(state)).len();
        state.chat_view.scroll_from_bottom = (state.chat_view.scroll_from_bottom
            + after.saturating_sub(before))
        .min(chat_max_scroll(state));
        // The lines the read added can leave the kept place among the ones under the window at
        // rest, which the whole-transcript viewer owns.
        off_rest_lines(state);
    }
    reconcile_selection(state, surface);
    if surface == Surface::Inbox {
        reconcile_overlay(state);
    }
    // A status read can drop a row the selection or an open overlay still names, so both move now.
    if surface == Surface::Status {
        reconcile_selection(state, Surface::Activity);
        reconcile_selection(state, Surface::Inbox);
        reconcile_overlay(state);
        // The picker's rows come from the same read, so its highlight follows the bot it names.
        reconcile_picker(state);
    }
}

/// The rows one surface held before a read landed, so the read's own rows can be compared to them.
pub(super) enum RowsSnapshot {
    /// The `status --json` rows.
    Status(StatusPayload),
    /// The `activity --json` groups.
    Activity(Vec<ActivityGroup>),
    /// The `inbox --json` items.
    Inbox(Vec<InboxItem>),
    /// The `routines --json` rows.
    Routines(Vec<Routine>),
    /// The `chat --transcript --json` messages.
    Chat(Transcript),
}

/// The rows the surface holds now, cloned so a landed read can be compared to them.
pub(super) fn rows_snapshot(state: &State, surface: Surface) -> RowsSnapshot {
    match surface {
        Surface::Status => RowsSnapshot::Status(state.status.rows.clone()),
        Surface::Activity => RowsSnapshot::Activity(state.activity.rows.clone()),
        Surface::Inbox => RowsSnapshot::Inbox(state.inbox.rows.clone()),
        Surface::Routines => RowsSnapshot::Routines(state.routines.rows.clone()),
        Surface::Chat => RowsSnapshot::Chat(state.chat.rows.clone()),
    }
}

/// Whether the surface's rows differ from the snapshot taken before the read landed.
pub(super) fn rows_changed(state: &State, snapshot: &RowsSnapshot) -> bool {
    match snapshot {
        RowsSnapshot::Status(rows) => state.status.rows != *rows,
        RowsSnapshot::Activity(rows) => state.activity.rows != *rows,
        RowsSnapshot::Inbox(rows) => state.inbox.rows != *rows,
        RowsSnapshot::Routines(rows) => state.routines.rows != *rows,
        RowsSnapshot::Chat(rows) => state.chat.rows != *rows,
    }
}

/// Sets the history from the conversation's own human lines the first time a bot's read lands.
///
/// A line equal to the one before it is stored once, so a repeated line does not fill the history.
/// A later read of the same bot leaves the history alone, so the lines sent since stay in it.
pub(super) fn seed_history(state: &mut State) {
    let bot = state.chat_view.bot.clone();
    if state.chat_view.history_bot == bot {
        return;
    }
    let mut history: Vec<String> = Vec::new();
    for message in &state.chat.rows.messages {
        if message.role != Role::Human {
            continue;
        }
        if history.last() == Some(&message.text) {
            continue;
        }
        history.push(message.text.clone());
    }
    state.chat_view.history = history;
    state.chat_view.history_bot = bot;
    state.chat_view.history_index = None;
}

/// The generation the newest fetch for this surface was issued at.
pub(super) fn generation_of(state: &State, surface: Surface) -> u64 {
    match surface {
        Surface::Status => state.status.generation,
        Surface::Activity => state.activity.generation,
        Surface::Inbox => state.inbox.generation,
        Surface::Routines => state.routines.generation,
        Surface::Chat => state.chat.generation,
    }
}

/// Marks whether a fetch for this surface is still out.
pub(super) fn set_in_flight(state: &mut State, surface: Surface, in_flight: bool) {
    match surface {
        Surface::Status => state.status.in_flight = in_flight,
        Surface::Activity => state.activity.in_flight = in_flight,
        Surface::Inbox => state.inbox.in_flight = in_flight,
        Surface::Routines => state.routines.in_flight = in_flight,
        Surface::Chat => state.chat.in_flight = in_flight,
    }
}

/// Puts a finished run on the status row. A failure still in its window holds the line against
/// runs that only finished well, which join its count, and a newer failure replaces it. A line that
/// already names the same bot and outcome keeps its own window, because a chat send names its run
/// when it returns and the Activity read that sees the same run finish comes later.
pub(super) fn note_finished(state: &mut State, fresh: Finished) {
    let now = state.now;
    if let Some(held) = &state.finished {
        if now < held.until && held.bot == fresh.bot && held.state == fresh.state && fresh.more == 0
        {
            return;
        }
    }
    state.finished = Some(match state.finished.take() {
        Some(held)
            if held.state == RunState::Failed
                && now < held.until
                && fresh.state != RunState::Failed =>
        {
            Finished {
                more: held.more + fresh.more + 1,
                ..held
            }
        }
        _ => fresh,
    });
}

/// The clock difference a run's start may show against the send that started it.
const SEND_SLACK_MS: EpochMs = 2_000;

/// The send's announcement with its run named: the first run of its bot, at work in the last read
/// or listed in this one, that began no earlier than the send. A run already named stays.
fn name_send_run(
    mut announced: Announced,
    before: &[ActivityGroup],
    after: &[ActivityGroup],
) -> Announced {
    if announced.run.is_some() {
        return announced;
    }
    let began_after_send = |row: &ActivityRow| match announced.since {
        Some(since) => parse_utc(&row.at).is_some_and(|at| at + SEND_SLACK_MS >= since),
        None => true,
    };
    let rows = |groups: &[ActivityGroup]| -> Vec<ActivityRow> {
        groups
            .iter()
            .flat_map(|group| group.rows.iter())
            .filter(|row| row.bot_id == announced.bot && row.run_id.is_some())
            .cloned()
            .collect()
    };
    let working_before = rows(before)
        .into_iter()
        .filter(|row| row.state == RunState::Working);
    let run = working_before
        .chain(rows(after))
        .find(|row| began_after_send(row))
        .and_then(|row| row.run_id);
    announced.run = run;
    announced
}

/// The groups of a read with one bot's run left out, so comparing two reads skips that run.
fn without_run(groups: &[ActivityGroup], bot: &str, run: &str) -> Vec<ActivityGroup> {
    groups
        .iter()
        .map(|group| ActivityGroup {
            rows: group
                .rows
                .iter()
                .filter(|row| !(row.bot_id == bot && row.run_id.as_deref() == Some(run)))
                .cloned()
                .collect(),
            ..group.clone()
        })
        .collect()
}

/// Stores a successful read's payload when it belongs to this surface.
pub(super) fn store_read(state: &mut State, surface: Surface, payload: Payload) {
    let now = state.now;
    match surface {
        Surface::Status => {
            if let Payload::Status(rows) = payload {
                state.status.rows = rows;
            }
            state.status.last_ok_at = Some(now);
            state.status.error = None;
        }
        Surface::Activity => {
            if let Payload::Activity(rows) = payload {
                // A run that finished between two reads is news the rows alone would not say,
                // except the run a chat send already named when it returned.
                let announced = state
                    .announced
                    .take()
                    .map(|announced| name_send_run(announced, &state.activity.rows, &rows));
                let before = match announced
                    .as_ref()
                    .and_then(|a| a.run.as_ref().map(|r| (a, r)))
                {
                    Some((announced, run)) => {
                        without_run(&state.activity.rows, &announced.bot, run)
                    }
                    None => state.activity.rows.clone(),
                };
                if let Some(fresh) = finished_run(&before, &rows, now) {
                    note_finished(state, fresh);
                }
                // The note waits only while the send's own run is still at work.
                state.announced = announced.filter(|announced| {
                    rows.iter().flat_map(|group| group.rows.iter()).any(|row| {
                        row.bot_id == announced.bot
                            && row.run_id.is_some()
                            && row.run_id == announced.run
                            && row.state == RunState::Working
                    })
                });
                state.activity.rows = rows;
            }
            state.activity.last_ok_at = Some(now);
            state.activity.error = None;
        }
        Surface::Inbox => {
            if let Payload::Inbox(rows) = payload {
                state.inbox.rows = rows;
            }
            state.inbox.last_ok_at = Some(now);
            state.inbox.error = None;
        }
        Surface::Routines => {
            if let Payload::Routines(rows) = payload {
                state.routines.rows = rows;
            }
            state.routines.last_ok_at = Some(now);
            state.routines.error = None;
        }
        Surface::Chat => {
            if let Payload::Chat(rows) = payload {
                state.chat.rows = rows;
            }
            state.chat.last_ok_at = Some(now);
            state.chat.error = None;
        }
    }
}

/// Records one failed read's composed line on its surface.
pub(super) fn mark_read_failed(state: &mut State, surface: Surface, line: String) {
    match surface {
        Surface::Status => state.status.error = Some(line),
        Surface::Activity => state.activity.error = Some(line),
        Surface::Inbox => state.inbox.error = Some(line),
        Surface::Routines => state.routines.error = Some(line),
        Surface::Chat => state.chat.error = Some(line),
    }
}

/// Issues one fetch for a surface that is not already in flight.
pub(super) fn issue_fetch<T>(
    remote: &mut Remote<T>,
    surface: Surface,
    bot: Option<BotId>,
) -> Option<Effect> {
    if remote.in_flight {
        return None;
    }
    remote.generation += 1;
    remote.in_flight = true;
    Some(Effect::Fetch {
        surface,
        bot,
        generation: remote.generation,
    })
}

/// Issues the chat read of the chosen conversation: the named one when the picker chose one, the
/// bot's own otherwise.
pub(super) fn issue_chat_fetch(state: &mut State) -> Option<Effect> {
    let bot = state.chat_view.bot.clone()?;
    let conversation = match state.chat_view.conversation.clone() {
        Some(conversation) => conversation,
        None => return issue_fetch(&mut state.chat, Surface::Chat, Some(bot)),
    };
    if state.chat.in_flight {
        return None;
    }
    state.chat.generation += 1;
    state.chat.in_flight = true;
    Some(Effect::FetchConversation {
        bot,
        conversation,
        generation: state.chat.generation,
    })
}

/// Keeps the answered marks a read issued after the answer can clear, and the rows they mark.
pub(super) fn keep_answered_rows(state: &mut State, generation: u64, previous: Vec<InboxItem>) {
    state
        .answered
        .retain(|mark| mark.inbox_generation >= generation);
    let mut carried = Vec::new();
    for mark in &state.answered {
        if state.inbox.rows.iter().any(|item| item.id == mark.id) {
            continue;
        }
        if let Some(item) = previous.iter().find(|item| item.id == mark.id) {
            carried.push(item.clone());
        }
    }
    state.inbox.rows.extend(carried);
}

/// A path with one trailing slash removed, so two spellings of one checkout compare equal.
pub(super) fn trim_slash(path: &str) -> &str {
    path.strip_suffix('/').unwrap_or(path)
}

/// The identity of the status bot row whose path is the checkout, absent when no row names it.
pub fn own_identity(status: &StatusPayload, checkout: &str) -> Option<String> {
    let wanted = trim_slash(checkout);
    status
        .rows
        .iter()
        .filter(|row| row.kind == "bot" && !row.identity.is_empty())
        .find(|row| {
            row.path
                .as_deref()
                .is_some_and(|path| trim_slash(path) == wanted)
        })
        .map(|row| row.identity.clone())
}

/// Whether the last status read named the checkout it was made from, so every row of another
/// identity is dropped even while the checkout has no identity of its own.
pub(super) fn scoped(state: &State) -> bool {
    state.status.rows.checkout.is_some()
}

/// Reads the own identity and the foreign items out of the status rows the last read stored.
///
/// A payload that names the checkout gives the identity outright. An older payload leaves it to the
/// bot row whose path is the checkout.
pub(super) fn learn_identity(state: &mut State) {
    let own = match &state.status.rows.checkout {
        Some(scope) => scope.identity.clone(),
        None => state
            .checkout
            .as_deref()
            .and_then(|checkout| own_identity(&state.status.rows, checkout)),
    };
    state.foreign_items = if own.is_some() || scoped(state) {
        state
            .status
            .rows
            .rows
            .iter()
            .filter(|row| row.kind == "needs-you" && own.as_deref() != Some(row.identity.as_str()))
            .filter_map(|row| row.item_id.clone().map(ItemId))
            .collect()
    } else {
        Vec::new()
    };
    state.own_identity = own;
}

/// Adds a bot row for every bot the checkout defines that the status read lists no row for, a bot
/// that has never run or been installed, so the column of bots names every bot the repository
/// holds. The row carries no run, so the column draws it last with its idle mark.
pub(super) fn add_defined_bots(state: &mut State) {
    let Some(scope) = state.status.rows.checkout.clone() else {
        return;
    };
    let identity = state.own_identity.clone().unwrap_or_default();
    for bot in scope.bots {
        let listed = state
            .status
            .rows
            .rows
            .iter()
            .any(|row| row.kind == "bot" && row.bot_id == bot);
        if !listed {
            state.status.rows.rows.push(crate::model::StatusRow {
                kind: "bot".to_string(),
                identity: identity.clone(),
                bot_id: bot,
                state: "never-run".to_string(),
                ..crate::model::StatusRow::default()
            });
        }
    }
}

/// Drops every row the last status read places under another identity, so no pane names one.
pub(super) fn keep_own_rows(state: &mut State) {
    if state.own_identity.is_none() && !scoped(state) {
        return;
    }
    let own = state.own_identity.clone();
    let mine = |identity: &str| own.as_deref() == Some(identity);
    state.status.rows.rows.retain(|row| mine(&row.identity));
    for group in &mut state.activity.rows {
        group.rows.retain(|row| mine(&row.identity));
    }
    state.activity.rows.retain(|group| !group.rows.is_empty());
    let foreign = &state.foreign_items;
    state.inbox.rows.retain(|item| !foreign.contains(&item.id));
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::super::test_support::*;
    use super::*;
    use crate::keys::Key;
    use crate::model::ActivityRow;
    use crate::model::StatusRow;
    use crate::state::{
        AnswerOk, ChatOk, FailKind, Msg, PaneState, Phase, Scope, Size, Verb, FINISHED_MS,
    };
    use crate::update::update;

    #[test]
    fn stale_generation_is_dropped() {
        let mut state = State {
            inbox: Remote {
                generation: 2,
                in_flight: true,
                ..Remote::default()
            },
            ..State::default()
        };
        let before = state.inbox.clone();
        on_fetched(&mut state, Surface::Inbox, 1, inbox_read(vec![item("a")]));
        assert_eq!(state.inbox.rows, before.rows);
        assert!(state.inbox.in_flight);
        assert_eq!(state.inbox.last_ok_at, before.last_ok_at);

        on_fetched(&mut state, Surface::Inbox, 2, inbox_read(vec![item("a")]));
        assert_eq!(state.inbox.rows, vec![item("a")]);
        assert!(!state.inbox.in_flight);
    }

    /// Every tab reads the inbox, Activity and the status in one call, and the Chat tab adds its
    /// own transcript read beside it.
    #[test]
    fn refresh_reads_activity_on_every_tab() {
        let mut state = State {
            active_tab: Tab::Activity,
            ..State::default()
        };
        let effects = update(&mut state, Msg::Tick { now: 0 });
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 1),
                    (Surface::Activity, 1),
                    (Surface::Status, 1),
                ],
            }]
        );
        assert_eq!(state.next_poll_at, 5000);

        let mut state = State {
            active_tab: Tab::Chat,
            ..State::default()
        };
        let effects = update(&mut state, Msg::Tick { now: 0 });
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
    }

    #[test]
    fn in_flight_surface_is_not_fetched_twice() {
        let mut state = State {
            active_tab: Tab::Activity,
            ..State::default()
        };
        let first = update(&mut state, Msg::Tick { now: 0 });
        assert_eq!(
            first,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 1),
                    (Surface::Activity, 1),
                    (Surface::Status, 1),
                ],
            }]
        );

        let second = update(&mut state, Msg::Tick { now: 5000 });
        assert!(second.is_empty());

        on_fetched(&mut state, Surface::Inbox, 1, inbox_read(vec![item("a")]));
        let third = update(&mut state, Msg::Tick { now: 15000 });
        assert_eq!(
            third,
            vec![Effect::Fetch {
                surface: Surface::Inbox,
                bot: None,
                generation: 2,
            }]
        );
    }

    /// One refresh reads the surfaces it has due in one call, and a chat read keeps its own.
    #[test]
    fn pf_06_refresh_merges_the_due_reads_into_one_call() {
        let mut state = State {
            active_tab: Tab::Activity,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.status.last_ok_at = Some(0);
        let effects = refresh(&mut state);
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 1),
                    (Surface::Activity, 1),
                    (Surface::Status, 1),
                ],
            }]
        );

        let mut state = State {
            active_tab: Tab::Chat,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.status.last_ok_at = Some(0);
        state.chat_view.bot = Some(BotId("hello".to_string()));
        let effects = refresh(&mut state);
        assert_eq!(
            effects,
            vec![
                Effect::FetchRefresh {
                    reads: vec![
                        (Surface::Inbox, 1),
                        (Surface::Activity, 1),
                        (Surface::Status, 1)
                    ],
                },
                Effect::Fetch {
                    surface: Surface::Chat,
                    bot: Some(BotId("hello".to_string())),
                    generation: 1,
                },
            ]
        );

        let mut state = State {
            active_tab: Tab::Activity,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.status.last_ok_at = Some(0);
        state.inbox.in_flight = true;
        let effects = refresh(&mut state);
        assert_eq!(
            effects,
            vec![
                Effect::Fetch {
                    surface: Surface::Activity,
                    bot: None,
                    generation: 1,
                },
                Effect::Fetch {
                    surface: Surface::Status,
                    bot: None,
                    generation: 1,
                },
            ]
        );
    }

    /// A screen whose reads find nothing new polls every ten seconds, and a key, a landed write or
    /// a read that finds new rows brings the five-second poll back.
    #[test]
    fn pf_06_a_quiet_screen_polls_every_ten_seconds() {
        let mut state = State {
            active_tab: Tab::Activity,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.status.last_ok_at = Some(0);
        let effects = refresh(&mut state);
        assert_eq!(state.next_poll_at, 5_000);
        let reads = match &effects[0] {
            Effect::FetchRefresh { reads } => reads.clone(),
            other => panic!("a refresh issues one merged call, got {other:?}"),
        };
        for (surface, generation) in reads {
            on_fetched(&mut state, surface, generation, unchanged(surface));
        }

        let effects = update(&mut state, Msg::Tick { now: 5_000 });
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 2),
                    (Surface::Activity, 2),
                    (Surface::Status, 2),
                ],
            }]
        );
        assert_eq!(state.next_poll_at, 15_000);

        state.now = 6_000;
        let effects = update(&mut state, Msg::Key(Key::Char('z')));
        assert!(effects.is_empty());
        assert_eq!(state.next_poll_at, 11_000);
        assert!(!state.quiet);

        // Every read is still out, so this refresh issues nothing and the screen is quiet again.
        update(&mut state, Msg::Tick { now: 11_000 });
        assert_eq!(state.next_poll_at, 16_000);
        assert!(state.quiet);
        on_fetched(&mut state, Surface::Inbox, 2, inbox_read(vec![item("a")]));
        assert!(!state.quiet);
        let effects = update(&mut state, Msg::Tick { now: 16_000 });
        assert!(!effects.is_empty());
        assert_eq!(state.next_poll_at, 21_000);
    }

    /// A landed write is news, so the next poll comes in five seconds from now.
    #[test]
    fn pf_06_a_landed_write_pulls_the_next_poll_in() {
        let mut state = State {
            now: 20_000,
            next_poll_at: 30_000,
            quiet: true,
            ..State::default()
        };

        // An answer that landed.
        update(
            &mut state,
            Msg::Answered {
                id: ItemId("x".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert_eq!(state.next_poll_at, 25_000);
        assert!(!state.quiet);

        // A verb that landed.
        state.now = 20_000;
        state.next_poll_at = 30_000;
        state.quiet = true;
        update(
            &mut state,
            Msg::VerbSent {
                verb: Verb::Pause,
                bot: BotId("digest".to_string()),
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert_eq!(state.next_poll_at, 25_000);
        // A landed verb reads again at once, and that refresh sets the screen quiet with the poll it
        // just scheduled, so the shorter wait is what the assertion above reads.
        assert!(state.quiet);

        // A chat send that landed.
        state.now = 20_000;
        state.next_poll_at = 30_000;
        state.quiet = true;
        update(
            &mut state,
            Msg::ChatSent {
                bot: BotId("hello".to_string()),
                conversation: None,
                text: "hi".to_string(),
                outcome: Ok(ChatOk {
                    code: 0,
                    warning: None,
                }),
            },
        );
        assert_eq!(state.next_poll_at, 25_000);
        assert!(!state.quiet);
    }

    /// A status read that carries another checkout's row is not news, because the own-rows filter
    /// drops it before the comparison.
    #[test]
    fn pf_06_another_checkouts_rows_are_not_news() {
        let mut state = State {
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        let payload = StatusPayload {
            rows: vec![
                StatusRow {
                    kind: "bot".to_string(),
                    identity: "own/hello".to_string(),
                    path: Some("/r/hello".to_string()),
                    ..StatusRow::default()
                },
                StatusRow {
                    kind: "bot".to_string(),
                    identity: "other/far".to_string(),
                    path: Some("/r/far".to_string()),
                    ..StatusRow::default()
                },
            ],
            ..StatusPayload::default()
        };
        state.status.generation = 1;
        deliver(
            &mut state,
            Surface::Status,
            1,
            Payload::Status(payload.clone()),
        );
        assert_eq!(state.own_identity, Some("own/hello".to_string()));

        state.quiet = true;
        state.status.generation = 2;
        deliver(&mut state, Surface::Status, 2, Payload::Status(payload));
        assert!(state.quiet);
    }

    #[test]
    fn failed_fetch_keeps_rows() {
        let mut state = State {
            inbox: Remote {
                generation: 1,
                ..Remote::default()
            },
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Inbox,
            1,
            inbox_read(vec![item("a"), item("b")]),
        );
        state.inbox.generation = 2;
        let line = "bots: inbox --json exited 1: index locked".to_string();
        on_fetched(
            &mut state,
            Surface::Inbox,
            2,
            Err(ReadError {
                kind: FailKind::Exit(1),
                line: line.clone(),
            }),
        );
        assert_eq!(state.inbox.rows.len(), 2);
        assert_eq!(state.inbox.error, Some(line.clone()));
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::Read(Surface::Inbox),
                text: line,
            })
        );
        assert_eq!(state.inbox.pane_state(), PaneState::Stale);
    }

    #[test]
    fn clean_read_clears_only_its_own_line() {
        let mut state = State {
            status: Remote {
                generation: 1,
                ..Remote::default()
            },
            last_error: Some(StatusLine {
                source: Source::Answer,
                text: "bots: answer-not-approver".to_string(),
            }),
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Status,
            1,
            Ok(Read {
                payload: Payload::Status(StatusPayload::default()),
                warning: None,
            }),
        );
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::Answer,
                text: "bots: answer-not-approver".to_string(),
            })
        );

        state.status.generation = 2;
        state.last_error = Some(StatusLine {
            source: Source::Read(Surface::Status),
            text: "bots: status --json exited 1".to_string(),
        });
        on_fetched(
            &mut state,
            Surface::Status,
            2,
            Ok(Read {
                payload: Payload::Status(StatusPayload::default()),
                warning: None,
            }),
        );
        assert_eq!(state.last_error, None);
    }

    /// A run id that differs is a different run, so only the same bot's same run id finishing
    /// is named.
    #[test]
    fn tx_08_finished_run_matches_by_bot_and_run() {
        let row = |run_id: &str, state: RunState| ActivityRow {
            bot_id: "hello".to_string(),
            state,
            run_id: Some(run_id.to_string()),
            ..ActivityRow::default()
        };
        let groups = |rows: Vec<ActivityRow>| {
            vec![ActivityGroup {
                id: "today".to_string(),
                title: "Today".to_string(),
                rows,
            }]
        };
        let now = 1_000_000;

        assert_eq!(
            finished_run(
                &groups(vec![row("r1", RunState::Working)]),
                &groups(vec![row("r2", RunState::Done)]),
                now
            ),
            None
        );
        assert_eq!(
            finished_run(
                &groups(vec![row("r1", RunState::Working)]),
                &groups(vec![row("r1", RunState::Failed)]),
                now
            ),
            Some(Finished {
                bot: "hello".to_string(),
                state: RunState::Failed,
                more: 0,
                until: now + FINISHED_MS,
            })
        );
    }

    /// A status read that names the own identity drops every foreign row before a pane draws it.
    #[test]
    fn foreign_identity_rows_reach_no_pane() {
        let mut state = State {
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.inbox.generation = 1;
        deliver(
            &mut state,
            Surface::Inbox,
            1,
            Payload::Inbox(inbox_payload()),
        );
        state.activity.generation = 1;
        deliver(
            &mut state,
            Surface::Activity,
            1,
            Payload::Activity(activity_payload()),
        );
        state.status.generation = 1;
        deliver(
            &mut state,
            Surface::Status,
            1,
            Payload::Status(status_payload()),
        );

        assert_eq!(state.own_identity, Some("own/hello".to_string()));
        assert_eq!(
            state
                .status
                .rows
                .rows
                .iter()
                .filter(|row| row.kind == "bot")
                .count(),
            1
        );
        assert!(!state
            .activity
            .rows
            .iter()
            .flat_map(|group| group.rows.iter())
            .any(|row| row.identity == "other/far"));
        assert!(!state.activity.rows.iter().any(|group| group.id == "done"));
        assert_eq!(state.inbox.rows.len(), 1);
        assert_eq!(state.inbox.rows[0].id, ItemId("O1".to_string()));
        assert_ne!(state.inbox_view.selected, Some(ItemId("F1".to_string())));

        state.activity.generation = 2;
        deliver(
            &mut state,
            Surface::Activity,
            2,
            Payload::Activity(activity_payload()),
        );
        assert!(!state
            .activity
            .rows
            .iter()
            .flat_map(|group| group.rows.iter())
            .any(|row| row.identity == "other/far"));
    }

    /// An overlay opened on a foreign item before the identity is known goes gone and answers nothing.
    #[test]
    fn foreign_item_cannot_be_answered() {
        let mut state = State {
            size: Size { cols: 80, rows: 24 },
            active_tab: Tab::Inbox,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.inbox.generation = 1;
        deliver(
            &mut state,
            Surface::Inbox,
            1,
            Payload::Inbox(inbox_payload()),
        );
        state.inbox_view.selected = Some(ItemId("F1".to_string()));

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty());
        assert_eq!(phase_of(&state), Some(Phase::Idle));

        state.activity.generation = 1;
        deliver(
            &mut state,
            Surface::Activity,
            1,
            Payload::Activity(activity_payload()),
        );
        state.status.generation = 1;
        deliver(
            &mut state,
            Surface::Status,
            1,
            Payload::Status(status_payload()),
        );
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        for key in [Key::Char('y'), Key::Char('n')] {
            let effects = update(&mut state, Msg::Key(key));
            assert!(!answers(&effects), "{key:?} answered a foreign item");
        }

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());

        state.inbox_view.selected = Some(ItemId("F1".to_string()));
        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
    }

    /// A checkout no status bot row names leaves the own identity unknown, so nothing is dropped.
    #[test]
    fn unknown_identity_keeps_every_row() {
        let mut state = State {
            checkout: Some("/elsewhere".to_string()),
            ..State::default()
        };
        state.inbox.generation = 1;
        deliver(
            &mut state,
            Surface::Inbox,
            1,
            Payload::Inbox(inbox_payload()),
        );
        state.activity.generation = 1;
        deliver(
            &mut state,
            Surface::Activity,
            1,
            Payload::Activity(activity_payload()),
        );
        state.status.generation = 1;
        deliver(
            &mut state,
            Surface::Status,
            1,
            Payload::Status(status_payload()),
        );

        assert_eq!(state.own_identity, None);
        assert_eq!(state.inbox.rows.len(), 2);
        assert_eq!(state.status.rows.rows.len(), 4);
        assert_eq!(state.activity.rows.len(), 2);
    }
}
