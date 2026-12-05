// ───────────────────────────────────────────────────────────────────
// MODULE: Attention Tests
// ───────────────────────────────────────────────────────────────────

//! The keys and clicks that take the operator to what needs them: the next waiting item, the
//! answer that moves on, the bots column's order, its click and its keys, the unseen count and the
//! footer that leads with the selected row's action.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{BotId, ItemId, Tab};
use crate::keys::{FooterLine, Key};
use crate::model::{
    ActivityGroup, ActivityRow, InboxItem, ItemState, RunState, StatusLastRun, StatusPayload,
    StatusRow,
};
use crate::state::{activity_key, AnswerOk, ChatMode, Msg, Phase, Remote, Scope, Size, State};
use crate::update::update;

// ───────────────────────────────────────────────────────────────────
// 2. FIXTURES
// ───────────────────────────────────────────────────────────────────

/// An open item of one bot, asked at one instant.
fn open(id: &str, bot: &str, at: &str) -> InboxItem {
    InboxItem {
        id: ItemId(id.to_string()),
        bot_id: bot.to_string(),
        question: format!("Question {id}?"),
        state: ItemState::Open,
        at: at.to_string(),
        ..InboxItem::default()
    }
}

/// A bot row with a last run that ended, under the given run id.
fn bot(id: &str, run: &str) -> StatusRow {
    StatusRow {
        kind: "bot".to_string(),
        bot_id: id.to_string(),
        state: "ok".to_string(),
        last_run: Some(StatusLastRun {
            run_id: Some(run.to_string()),
            dispatched_at: Some("2026-12-01T00:00:00.000Z".to_string()),
            exit_reason: Some("done".to_string()),
            ..StatusLastRun::default()
        }),
        ..StatusRow::default()
    }
}

/// A desktop-wide state on the Chat tab with three bots, two items waiting and a first status read
/// landed, so the bots column draws.
fn desk() -> State {
    let mut state = State {
        size: Size {
            cols: 140,
            rows: 40,
        },
        active_tab: Tab::Chat,
        status: Remote {
            rows: StatusPayload {
                rows: vec![bot("alpha", "r1"), bot("beta", "r1"), bot("gamma", "r1")],
                ..StatusPayload::default()
            },
            last_ok_at: Some(1),
            ..Remote::default()
        },
        inbox: Remote {
            rows: vec![
                open("i1", "gamma", "2026-12-01T00:01:00.000Z"),
                open("i2", "beta", "2026-12-01T00:02:00.000Z"),
            ],
            last_ok_at: Some(1),
            ..Remote::default()
        },
        mouse: true,
        ..State::default()
    };
    state.chat_view.bot = Some(BotId("alpha".to_string()));
    crate::state::baseline_seen(&mut state);
    state
}

/// Presses one key.
fn press(state: &mut State, key: Key) {
    update(state, Msg::Key(key));
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

/// From the Chat tab one key opens the oldest waiting item on the Inbox tab, and the same key in
/// the open prompt moves to the next one.
#[test]
fn alt_n_opens_the_next_waiting_item_from_anywhere() {
    let mut state = desk();
    press(&mut state, Key::Alt('n'));
    assert_eq!(state.active_tab, Tab::Inbox);
    let opened = state.overlay.as_ref().map(|open| open.item_id.0.clone());
    assert_eq!(opened.as_deref(), Some("i1"));
    press(&mut state, Key::Alt('n'));
    let opened = state.overlay.as_ref().map(|open| open.item_id.0.clone());
    assert_eq!(opened.as_deref(), Some("i2"));
    press(&mut state, Key::Alt('n'));
    let opened = state.overlay.as_ref().map(|open| open.item_id.0.clone());
    assert_eq!(opened.as_deref(), Some("i1"), "the walk wraps");

    // The inbox read lists the newest first, and the walk still starts at the oldest question.
    let mut newest_first = desk();
    newest_first.inbox.rows.reverse();
    press(&mut newest_first, Key::Alt('n'));
    let opened = newest_first
        .overlay
        .as_ref()
        .map(|open| open.item_id.0.clone());
    assert_eq!(opened.as_deref(), Some("i1"), "oldest first");

    // The key also reaches a composer that is being typed in, and keeps its draft.
    let mut typing = desk();
    typing.chat_view.mode = ChatMode::Typing;
    typing.chat_view.draft = "half a line".to_string();
    press(&mut typing, Key::Alt('n'));
    assert_eq!(typing.active_tab, Tab::Inbox);
    assert!(typing.overlay.is_some());
    assert_eq!(typing.chat_view.draft, "half a line");
}

/// An answer that lands on a prompt the key opened moves on to the next waiting item, and one on a
/// prompt opened with Enter closes it as before.
#[test]
fn a_landed_answer_moves_on_only_after_the_next_key() {
    for (via_key, expected) in [(true, Some("i2")), (false, None)] {
        let mut state = desk();
        if via_key {
            press(&mut state, Key::Alt('n'));
        } else {
            state.active_tab = Tab::Inbox;
            state.inbox_view.selected = Some(ItemId("i1".to_string()));
            press(&mut state, Key::Enter);
        }
        assert!(state.overlay.is_some());
        if let Some(open) = state.overlay.as_mut() {
            open.phase = Phase::Sending;
        }
        state.pending_answers.push(ItemId("i1".to_string()));
        update(
            &mut state,
            Msg::Answered {
                id: ItemId("i1".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        let opened = state.overlay.as_ref().map(|open| open.item_id.0.clone());
        assert_eq!(opened.as_deref(), expected, "opened by the key: {via_key}");
    }
}

/// The bots column puts the bots with a waiting item first, newest item first, ahead of the rest.
#[test]
fn the_bots_column_sorts_by_attention() {
    let state = desk();
    let order: Vec<&str> = crate::state::bots_by_attention(&state)
        .into_iter()
        .map(|row| row.bot_id.as_str())
        .collect();
    assert_eq!(order, ["beta", "gamma", "alpha"]);
    let look = crate::style::look::Look::new(
        &crate::style::sheet::SHEET,
        crate::style::look::Tier::C16,
        false,
        true,
    );
    let lines: Vec<String> = crate::components::sidebar::sidebar_lines(&state, &look, None, 29, 30)
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect()
        })
        .collect();
    let first = |name: &str| lines.iter().position(|line| line.contains(name));
    assert!(
        first("beta") < first("gamma") && first("gamma") < first("alpha"),
        "{lines:#?}"
    );
}

/// A click on a bot's line in the column switches the Chat tab to that bot, and Alt+J and Alt+K
/// step through the bots in the column's order.
#[test]
fn a_click_or_alt_j_k_selects_a_bot() {
    let mut state = desk();
    // The column draws the count, a blank, then three rows per bot: beta, gamma, alpha.
    let body = crate::layout::frame::bands(ratatui::layout::Rect::new(0, 0, 140, 40)).body;
    let gamma_row = body.y + 2 + 3;
    update(
        &mut state,
        Msg::Click {
            column: 6,
            row: gamma_row,
        },
    );
    assert_eq!(state.chat_view.bot, Some(BotId("gamma".to_string())));
    press(&mut state, Key::Alt('j'));
    assert_eq!(state.chat_view.bot, Some(BotId("alpha".to_string())));
    press(&mut state, Key::Alt('j'));
    assert_eq!(
        state.chat_view.bot,
        Some(BotId("beta".to_string())),
        "wraps"
    );
    press(&mut state, Key::Alt('k'));
    assert_eq!(state.chat_view.bot, Some(BotId("alpha".to_string())));

    // On a list tab the keys move to that bot's first row.
    state.active_tab = Tab::Inbox;
    state.inbox_view.selected = Some(ItemId("i2".to_string()));
    press(&mut state, Key::Alt('j'));
    assert_eq!(state.inbox_view.selected, Some(ItemId("i1".to_string())));
}

/// A run that ends while another bot is shown counts on the Activity tab and marks its bot, and
/// showing the bot clears both.
#[test]
fn an_unseen_run_counts_on_the_activity_tab_until_its_bot_is_shown() {
    let mut state = desk();
    state.status.rows.rows[1] = bot("beta", "r2");
    update(
        &mut state,
        Msg::Resize {
            cols: 140,
            rows: 40,
        },
    );
    let tabs = crate::components::tab_bar::row(&state, 140);
    let text: String = tabs.runs.iter().map(|run| run.text.as_str()).collect();
    assert!(text.contains("Activity (1)"), "{text}");
    assert_eq!(crate::state::unseen_count(&state), 1);

    state.chat_view.bot = Some(BotId("beta".to_string()));
    update(
        &mut state,
        Msg::Resize {
            cols: 140,
            rows: 40,
        },
    );
    assert_eq!(crate::state::unseen_count(&state), 0);
    // A bot a later status read names for the first time brings its finished run in as news.
    state.status.rows.rows.push(bot("delta", "r1"));
    crate::state::baseline_seen(&mut state);
    assert_eq!(crate::state::unseen_count(&state), 1);
}

/// On a needs-you row of the Activity tab the footer leads with the key that answers it, and the
/// second line names one exit key.
#[test]
fn the_footer_leads_with_the_selected_rows_action() {
    let mut state = desk();
    let row = ActivityRow {
        bot_id: "beta".to_string(),
        identity: String::new(),
        state: RunState::NeedsYou,
        at: "2026-12-01T00:02:00.000Z".to_string(),
        ..ActivityRow::default()
    };
    let group = ActivityGroup {
        id: "needs_you".to_string(),
        title: "Needs you".to_string(),
        rows: vec![row.clone()],
    };
    state.activity_view.selected = Some(activity_key(&group, &row));
    state.activity = Remote {
        rows: vec![group],
        last_ok_at: Some(1),
        ..Remote::default()
    };
    state.active_tab = Tab::Activity;
    let one = crate::components::footer_keys::labels(&state, FooterLine::One);
    assert_eq!(one.first().copied(), Some("Enter answer"), "{one:?}");
    let two = crate::components::footer_keys::labels(&state, FooterLine::Two);
    assert!(!two.contains(&"Ctrl+C exit"), "{two:?}");
    assert!(two.contains(&"Ctrl+D exit"), "{two:?}");
}

/// A send that ends on the Chat tab names its bot and `done` on the status row, and a background
/// run that ends while the Chat tab is shown names its bot too, because every tab reads Activity.
#[test]
fn the_finish_line_draws_on_the_chat_tab() {
    let look = crate::style::look::Look::new(
        &crate::style::sheet::SHEET,
        crate::style::look::Tier::C16,
        false,
        true,
    );
    let mut state = desk();
    state.now = 10_000;
    update(
        &mut state,
        Msg::ChatSent {
            bot: BotId("alpha".to_string()),
            conversation: None,
            text: "hello".to_string(),
            outcome: Ok(crate::state::ChatOk {
                code: 0,
                warning: None,
            }),
        },
    );
    let text = crate::components::status_line::status_text(&state, &look);
    assert!(text.contains("alpha done"), "{text:?}");

    // The poll on the Chat tab reads Activity, so a run seen working and then done is named.
    let mut state = desk();
    state.checkout = Some("/r/desk".to_string());
    let effects = crate::update::reads::refresh(&mut state);
    let reads_activity = effects.iter().any(|effect| match effect {
        crate::state::Effect::FetchRefresh { reads } => reads
            .iter()
            .any(|(surface, _)| *surface == crate::ids::Surface::Activity),
        crate::state::Effect::Fetch { surface, .. } => *surface == crate::ids::Surface::Activity,
        _ => false,
    });
    assert!(reads_activity, "{effects:?}");
}

/// A send that ends names its bot once, and the Activity read that later sees the same run go from
/// working to done does not stand the line again, so it holds its five seconds.
#[test]
fn a_finished_send_holds_its_window_once() {
    use crate::model::ActivityGroup;
    let mut state = desk();
    state.now = 10_000;
    let row = |state: RunState| ActivityRow {
        bot_id: "alpha".to_string(),
        state,
        run_id: Some("r9".to_string()),
        at: "2026-12-01T00:03:00.000Z".to_string(),
        ..ActivityRow::default()
    };
    let group = |state: RunState| ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![row(state)],
    };
    state.activity.rows = vec![group(RunState::Working)];
    update(
        &mut state,
        Msg::ChatSent {
            bot: BotId("alpha".to_string()),
            conversation: None,
            text: "hello".to_string(),
            outcome: Ok(crate::state::ChatOk {
                code: 0,
                warning: None,
            }),
        },
    );
    let until = state.finished.as_ref().map(|finished| finished.until);
    assert_eq!(until, Some(10_000 + crate::state::FINISHED_MS));

    state.now = 13_000;
    let generation = state.activity.generation;
    update(
        &mut state,
        Msg::Fetched {
            surface: crate::ids::Surface::Activity,
            generation,
            outcome: Ok(crate::state::Read {
                payload: crate::state::Payload::Activity(vec![group(RunState::Done)]),
                warning: None,
            }),
        },
    );
    assert_eq!(
        state.finished.as_ref().map(|finished| finished.until),
        until,
        "the read re-armed the line"
    );
}
