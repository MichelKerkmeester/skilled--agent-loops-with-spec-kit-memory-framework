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
use crate::state::{
    activity_key, AnswerOk, ChatMode, Command, Msg, Phase, Remote, Scope, Size, State,
};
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

/// On a list tab the walk passes over a bot the list holds no row for, such as a bot that never
/// ran, so the keys never stall on the last bot that has one.
#[test]
fn alt_j_on_a_list_passes_a_bot_with_no_row() {
    let mut state = desk();
    state.active_tab = Tab::Inbox;
    // The column reads beta, gamma, alpha, and alpha has no item on the Inbox tab.
    state.inbox_view.selected = Some(ItemId("i1".to_string()));
    press(&mut state, Key::Alt('j'));
    assert_eq!(
        state.inbox_view.selected,
        Some(ItemId("i2".to_string())),
        "the walk stalled on gamma"
    );
    press(&mut state, Key::Alt('k'));
    assert_eq!(
        state.inbox_view.selected,
        Some(ItemId("i1".to_string())),
        "the walk back stalled on beta"
    );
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

/// A chat send names its run once, and the Activity read that later sees the same run finish
/// stays quiet whether it lands inside the line's window or after it has closed.
#[test]
fn a_finished_send_is_named_once_when_the_read_lands_late() {
    use crate::model::ActivityGroup;
    for read_at in [13_000, 16_000] {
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
        state.now = read_at;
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
            "the read at {read_at} named the run again"
        );
    }
}

/// A send names only its own run: another run of the same bot that was at work when the send
/// returned still draws its own finish when a later read sees it end.
#[test]
fn a_send_leaves_another_run_of_its_bot_to_finish_on_its_own() {
    use crate::model::{parse_utc, ActivityGroup};
    let mut state = desk();
    state.now = 10_000;
    let row = |run: &str, state: RunState, at: &str| ActivityRow {
        bot_id: "alpha".to_string(),
        state,
        run_id: Some(run.to_string()),
        at: at.to_string(),
        ..ActivityRow::default()
    };
    let group = |rows: Vec<ActivityRow>| {
        vec![ActivityGroup {
            id: "today".to_string(),
            title: "Today".to_string(),
            rows,
        }]
    };
    let scheduled = "2026-12-01T00:01:00.000Z";
    let sent = "2026-12-01T00:05:00.000Z";
    state.activity.rows = group(vec![row("s1", RunState::Working, scheduled)]);
    state.chat_view.sending = Some(crate::state::ChatSending {
        bot: BotId("alpha".to_string()),
        text: "hello".to_string(),
        removed: 0,
        started_at: parse_utc(sent).expect("the time parses"),
    });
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
    let read = |state: &mut State, rows: Vec<ActivityGroup>| {
        let generation = state.activity.generation;
        update(
            state,
            Msg::Fetched {
                surface: crate::ids::Surface::Activity,
                generation,
                outcome: Ok(crate::state::Read {
                    payload: crate::state::Payload::Activity(rows),
                    warning: None,
                }),
            },
        );
    };
    state.now = 13_000;
    read(
        &mut state,
        group(vec![
            row("r9", RunState::Done, "2026-12-01T00:05:30.000Z"),
            row("s1", RunState::Working, scheduled),
        ]),
    );
    state.now = 73_000;
    read(
        &mut state,
        group(vec![
            row("r9", RunState::Done, "2026-12-01T00:05:30.000Z"),
            row("s1", RunState::Done, scheduled),
        ]),
    );
    assert_eq!(
        state.finished.as_ref().map(|finished| finished.until),
        Some(73_000 + crate::state::FINISHED_MS),
        "the scheduled run's finish was taken for the send's"
    );
}

/// The walk keeps its order across a status read that lands between two steps, so a failed bot
/// shown on the way still holds its place until the walk ends.
#[test]
fn alt_j_keeps_its_order_across_a_status_read() {
    let mut state = desk();
    state.inbox.rows = vec![open("i1", "w", "2026-12-01T00:01:00.000Z")];
    let failed = |id: &str, run: &str| {
        let mut row = bot(id, run);
        if let Some(last) = row.last_run.as_mut() {
            last.exit_reason = Some("failed".to_string());
            last.exit_class = Some("author".to_string());
        }
        row
    };
    state.status.rows.rows = vec![
        bot("w", "r1"),
        bot("x", "r1"),
        bot("y", "r1"),
        failed("f", "r1"),
    ];
    state.seen_runs.clear();
    crate::state::baseline_seen(&mut state);
    state.status.rows.rows[3] = failed("f", "r2");
    state.chat_view.bot = Some(BotId("w".to_string()));
    let shown = |state: &State| {
        state
            .chat_view
            .bot
            .as_ref()
            .map(|bot| bot.0.clone())
            .unwrap_or_default()
    };
    let mut walk = vec![shown(&state)];
    for step in 0..4 {
        press(&mut state, Key::Alt('j'));
        walk.push(shown(&state));
        if step == 0 {
            let rows = state.status.rows.clone();
            let generation = state.status.generation;
            update(
                &mut state,
                Msg::Fetched {
                    surface: crate::ids::Surface::Status,
                    generation,
                    outcome: Ok(crate::state::Read {
                        payload: crate::state::Payload::Status(rows),
                        warning: None,
                    }),
                },
            );
        }
    }
    assert_eq!(walk, ["w", "f", "x", "y", "w"]);

    // Any other key ends the walk, and the failed bot it showed takes its seen place.
    press(&mut state, Key::Down);
    let order: Vec<String> = crate::state::bots_by_attention(&state)
        .into_iter()
        .map(|row| row.bot_id.clone())
        .collect();
    assert_eq!(order.last().map(String::as_str), Some("f"));
}

/// Alt+J walks the column in the order it stood before each step, so a failed bot that stops
/// being news once it is shown does not drop to the bottom and make the walk skip the bots after
/// it.
#[test]
fn alt_j_walks_past_an_unseen_bot_without_skipping() {
    let mut state = desk();
    state.inbox.rows = vec![open("i1", "w", "2026-12-01T00:01:00.000Z")];
    let failed = |id: &str, run: &str| {
        let mut row = bot(id, run);
        if let Some(last) = row.last_run.as_mut() {
            last.exit_reason = Some("failed".to_string());
            last.exit_class = Some("author".to_string());
        }
        row
    };
    state.status.rows.rows = vec![
        bot("w", "r1"),
        bot("x", "r1"),
        bot("y", "r1"),
        failed("f", "r1"),
    ];
    state.seen_runs.clear();
    crate::state::baseline_seen(&mut state);
    state.status.rows.rows[3] = failed("f", "r2");
    state.chat_view.bot = Some(BotId("w".to_string()));
    let order: Vec<String> = crate::state::bots_by_attention(&state)
        .into_iter()
        .map(|row| row.bot_id.clone())
        .collect();
    assert_eq!(order, ["w", "f", "x", "y"]);
    let mut walk = vec!["w".to_string()];
    for _ in 0..4 {
        press(&mut state, Key::Alt('j'));
        walk.push(
            state
                .chat_view
                .bot
                .as_ref()
                .map(|bot| bot.0.clone())
                .unwrap_or_default(),
        );
    }
    assert_eq!(walk, ["w", "f", "x", "y", "w"]);
}

/// A half-typed answer left behind by the next-waiting key comes back when its prompt opens again.
#[test]
fn alt_n_keeps_a_half_typed_answer() {
    let mut state = desk();
    press(&mut state, Key::Alt('n'));
    press(&mut state, Key::Char('t'));
    press(&mut state, Key::Char('o'));
    press(&mut state, Key::Char('k'));
    assert_eq!(
        state.overlay.as_ref().map(|open| open.buffer.as_str()),
        Some("ok")
    );
    press(&mut state, Key::Alt('n'));
    assert_eq!(
        state.overlay.as_ref().map(|open| open.item_id.0.as_str()),
        Some("i2")
    );
    press(&mut state, Key::Alt('n'));
    let open = state.overlay.as_ref().expect("the prompt is open");
    assert_eq!(open.item_id.0, "i1");
    assert_eq!(open.buffer, "ok", "the typed answer came back");
    assert_eq!(open.phase, Phase::Typing);
    assert_eq!(open.caret, 2);
}

/// Whether any effect writes: an answer, a verb or a chat send, the effects nothing here may ask
/// for before the operator presses Enter.
fn writes(effects: &[crate::state::Effect]) -> bool {
    use crate::state::Effect;
    effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::Answer { .. }
                | Effect::Verb { .. }
                | Effect::ChatSend { .. }
                | Effect::ChatSendTo { .. }
        )
    })
}

/// The command menu lists each waiting question as an `answer` entry, oldest first, after the
/// commands and before the keys, with its text made printable; with nothing waiting it lists none.
#[test]
fn the_menu_lists_each_waiting_item_oldest_first() {
    let mut state = desk();
    state.inbox.rows[1].question = "Merge\u{1b}[31m now?".to_string();
    press(&mut state, Key::Ctrl('p'));
    let listed = crate::state::palette_listed(&state);
    let answers: Vec<(usize, &str)> = listed
        .iter()
        .enumerate()
        .filter(|(_, entry)| matches!(entry.command, Command::Answer(_)))
        .map(|(at, entry)| (at, entry.detail.as_str()))
        .collect();
    assert_eq!(
        answers
            .iter()
            .map(|(_, detail)| *detail)
            .collect::<Vec<_>>(),
        ["gamma: Question i1?", "beta: Merge?[31m now?"],
        "{listed:?}"
    );
    let bot = listed
        .iter()
        .position(|entry| entry.command == Command::Bot)
        .expect("the bot command is listed");
    let first_key = listed
        .iter()
        .position(|entry| matches!(entry.command, Command::Key(_)))
        .expect("the keys are listed");
    assert!(answers.iter().all(|(at, _)| *at > bot && *at < first_key));

    // A question the payload left empty still lists its item, named by its bot, so it stays
    // reachable from the menu.
    let mut blank = desk();
    blank.inbox.rows[0].question = String::new();
    press(&mut blank, Key::Ctrl('p'));
    assert!(crate::state::palette_listed(&blank).iter().any(|entry| {
        entry.command == Command::Answer(ItemId("i1".to_string())) && entry.detail == "gamma: "
    }));

    let mut quiet = desk();
    quiet.inbox.rows.clear();
    press(&mut quiet, Key::Ctrl('p'));
    assert!(!crate::state::palette_listed(&quiet)
        .iter()
        .any(|entry| matches!(entry.command, Command::Answer(_))));
}

/// Choosing an `answer` entry lands where the next-waiting key would: the Inbox tab, that row and
/// its prompt, with the menu closed and nothing sent. A typed bot name narrows the list to its
/// question first.
#[test]
fn a_menu_answer_lands_where_alt_n_would() {
    let mut walked = desk();
    press(&mut walked, Key::Alt('n'));
    press(&mut walked, Key::Alt('n'));

    let mut state = desk();
    press(&mut state, Key::Ctrl('p'));
    for c in "beta".chars() {
        press(&mut state, Key::Char(c));
    }
    let listed = crate::state::palette_listed(&state);
    assert_eq!(
        listed.first().map(|entry| entry.command.clone()),
        Some(Command::Answer(ItemId("i2".to_string()))),
        "{listed:?}"
    );
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert!(!writes(&effects), "{effects:?}");
    assert!(state.palette.is_none());
    assert_eq!(state.active_tab, Tab::Inbox);
    assert_eq!(state.inbox_view.selected, walked.inbox_view.selected);
    assert_eq!(
        state.overlay.as_ref().map(|open| open.item_id.clone()),
        walked.overlay.as_ref().map(|open| open.item_id.clone())
    );
    assert_eq!(
        state.overlay.as_ref().map(|open| open.item_id.0.as_str()),
        Some("i2")
    );
}

/// A question whose word opens with the typed letters never outranks the key those letters name,
/// nor arms Enter: `ref` runs `r refresh` with the answer listed below it, and a needle only the
/// question holds lists the answer with no row armed, so Enter opens nothing.
#[test]
fn a_question_word_never_arms_its_answer() {
    let mut state = desk();
    state.inbox.rows[0].question = "refresh the docs?".to_string();
    press(&mut state, Key::Ctrl('p'));
    for c in "ref".chars() {
        press(&mut state, Key::Char(c));
    }
    let listed = crate::state::palette_listed(&state);
    assert_eq!(
        listed.first().map(|entry| entry.command.clone()),
        Some(Command::Key("r refresh")),
        "{listed:?}"
    );
    assert!(
        listed
            .iter()
            .any(|entry| entry.command == Command::Answer(ItemId("i1".to_string()))),
        "the question still lists its answer: {listed:?}"
    );
    assert!(crate::state::palette_armed(&state));
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert!(state.palette.is_none());
    assert!(state.overlay.is_none(), "no prompt opened");
    assert_eq!(state.active_tab, Tab::Chat);
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, crate::state::Effect::FetchRefresh { .. })),
        "{effects:?}"
    );

    let mut state = desk();
    state.inbox.rows[0].question = "refresh the docs?".to_string();
    press(&mut state, Key::Ctrl('p'));
    for c in "docs".chars() {
        press(&mut state, Key::Char(c));
    }
    let listed = crate::state::palette_listed(&state);
    assert_eq!(
        listed.first().map(|entry| entry.command.clone()),
        Some(Command::Answer(ItemId("i1".to_string()))),
        "{listed:?}"
    );
    assert!(!crate::state::palette_armed(&state));
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert!(!writes(&effects), "{effects:?}");
    assert!(state.overlay.is_none(), "an unarmed Enter opens no prompt");
}

/// A desk whose `beta` bot has a failed run selected on the Activity tab.
fn failed_on_activity(reason: Option<&str>, detail: Option<&str>) -> State {
    let mut state = desk();
    state.active_tab = Tab::Activity;
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![ActivityRow {
            bot_id: "beta".to_string(),
            state: RunState::Failed,
            at: "2026-12-01T00:03:00.000Z".to_string(),
            run_id: Some("r9".to_string()),
            reason: reason.map(str::to_string),
            detail: detail.map(str::to_string),
            ..ActivityRow::default()
        }],
    };
    state.activity_view.selected = Some(activity_key(&group, &group.rows[0]));
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);
    state
}

/// On a selected failed Activity row, the ask key opens the Chat tab on its bot with an unsent
/// line naming the run and its reason, ready to send with Enter; a run with no reason still asks.
#[test]
fn a_failed_row_becomes_an_unsent_chat_draft() {
    let mut state = failed_on_activity(Some("timeout"), Some("budget"));
    let effects = update(&mut state, Msg::Key(Key::Char('a')));
    assert!(!writes(&effects), "{effects:?}");
    assert_eq!(state.active_tab, Tab::Chat);
    assert_eq!(state.chat_view.bot, Some(BotId("beta".to_string())));
    assert_eq!(
        state.chat_view.draft,
        "Run r9 failed: timeout (budget). What went wrong?"
    );
    assert_eq!(state.chat_view.mode, ChatMode::Typing);
    assert_eq!(state.chat_view.caret, state.chat_view.draft.chars().count());

    let mut bare = failed_on_activity(None, None);
    press(&mut bare, Key::Char('a'));
    assert_eq!(bare.chat_view.draft, "Run r9 failed. What went wrong?");

    // A bot the Chat tab cannot reach has no conversation to ask in, so the key does nothing.
    let mut stranger = failed_on_activity(Some("timeout"), None);
    stranger.activity.rows[0].rows[0].bot_id = "zeta".to_string();
    let group = stranger.activity.rows[0].clone();
    stranger.activity_view.selected = Some(activity_key(&group, &group.rows[0]));
    assert!(update(&mut stranger, Msg::Key(Key::Char('a'))).is_empty());
    assert_eq!(stranger.active_tab, Tab::Activity);
}

/// Off the Activity tab the key asks about the shown bot's last run, the one the bots column
/// marks, and the footer names it there.
#[test]
fn the_shown_bots_failed_run_becomes_a_draft_from_another_tab() {
    let mut state = desk();
    if let Some(run) = state.status.rows.rows[0].last_run.as_mut() {
        run.exit_reason = Some("hub-down".to_string());
        run.exit_class = Some("hub".to_string());
    }
    assert!(crate::components::footer_keys::labels(&state, FooterLine::One).contains(&"a ask"));
    let effects = update(&mut state, Msg::Key(Key::Char('a')));
    assert!(!writes(&effects), "{effects:?}");
    assert_eq!(state.chat_view.bot, Some(BotId("alpha".to_string())));
    assert_eq!(
        state.chat_view.draft,
        "Run r1 failed: hub-down (hub). What went wrong?"
    );

    // A last run that ended well offers nothing.
    let calm = desk();
    assert!(!crate::components::footer_keys::labels(&calm, FooterLine::One).contains(&"a ask"));
}

/// A draft already in the composer is set aside as Ctrl+S would set it aside, never overwritten,
/// and with a set-aside draft already held the composer is left as it stands.
#[test]
fn the_failure_draft_sets_a_typed_draft_aside() {
    let mut state = failed_on_activity(Some("timeout"), None);
    state.chat_view.draft = "half a line".to_string();
    press(&mut state, Key::Char('a'));
    assert_eq!(
        state.chat_view.draft,
        "Run r9 failed: timeout. What went wrong?"
    );
    assert_eq!(state.chat_view.stash, "half a line");
    let notice = state.toast.as_ref().map(|toast| toast.text.as_str());
    assert!(
        notice.is_some_and(|text| text.contains("Ctrl+S")),
        "{notice:?}"
    );

    // A second press finds its own line in the composer and sets nothing more aside.
    state.active_tab = Tab::Activity;
    state.chat_view.mode = ChatMode::Main;
    press(&mut state, Key::Char('a'));
    assert_eq!(state.chat_view.stash, "half a line");

    let mut full = failed_on_activity(Some("timeout"), None);
    full.chat_view.draft = "mine".to_string();
    full.chat_view.stash = "older".to_string();
    press(&mut full, Key::Char('a'));
    assert_eq!(full.active_tab, Tab::Chat);
    assert_eq!(full.chat_view.draft, "mine");
    assert_eq!(full.chat_view.stash, "older");
    let notice = full.toast.as_ref().map(|toast| toast.text.as_str());
    assert!(
        notice.is_some_and(|text| text.contains("not written")),
        "{notice:?}"
    );
}

/// Gives one bot of the desk a new last run, as a status read that lands would.
fn new_run(state: &mut State, bot_id: &str, run: &str) {
    if let Some(row) = state
        .status
        .rows
        .rows
        .iter_mut()
        .find(|row| row.bot_id == bot_id)
    {
        *row = bot(bot_id, run);
    }
}

/// Whether one bot of the desk reads as unseen.
fn reads_unseen(state: &State, bot_id: &str) -> bool {
    state
        .status
        .rows
        .rows
        .iter()
        .find(|row| row.bot_id == bot_id)
        .is_some_and(|row| crate::state::unseen(state, row))
}

/// While the terminal has lost focus the shown bot's new run stays unseen, and the report that
/// brings focus back marks it seen. A bot the pane stopped showing meanwhile stays unseen.
#[test]
fn focus_a_run_that_lands_unfocused_stays_unseen_until_focus_returns() {
    let mut state = desk();
    update(&mut state, Msg::Focus { focused: false });
    assert_eq!(state.focus, crate::state::Focus::Unfocused);
    new_run(&mut state, "alpha", "r2");
    update(&mut state, Msg::Branch { name: None });
    assert!(reads_unseen(&state, "alpha"), "marked seen while unfocused");
    update(&mut state, Msg::Focus { focused: true });
    assert_eq!(state.focus, crate::state::Focus::Focused);
    assert!(!reads_unseen(&state, "alpha"), "focus came back unseen");

    // A run that lands unfocused on a bot the pane no longer shows when focus returns stays news.
    let mut state = desk();
    update(&mut state, Msg::Focus { focused: false });
    new_run(&mut state, "alpha", "r2");
    update(&mut state, Msg::Branch { name: None });
    state.chat_view.bot = Some(BotId("beta".to_string()));
    update(&mut state, Msg::Focus { focused: true });
    assert!(
        reads_unseen(&state, "alpha"),
        "a bot not shown was marked seen"
    );
}

/// A terminal that never reported focus marks the shown run seen at once, as the screen always
/// did, and so does a focused one.
#[test]
fn focus_unknown_and_focused_mark_the_shown_run_at_once() {
    let mut state = desk();
    assert_eq!(state.focus, crate::state::Focus::Unknown);
    new_run(&mut state, "alpha", "r2");
    update(&mut state, Msg::Branch { name: None });
    assert!(
        !reads_unseen(&state, "alpha"),
        "unknown focus left the run unseen"
    );

    let mut state = desk();
    update(&mut state, Msg::Focus { focused: true });
    new_run(&mut state, "alpha", "r2");
    update(&mut state, Msg::Branch { name: None });
    assert!(
        !reads_unseen(&state, "alpha"),
        "focused left the run unseen"
    );
    // A bot the pane does not show stays news whatever the focus.
    new_run(&mut state, "beta", "r2");
    update(&mut state, Msg::Branch { name: None });
    assert!(reads_unseen(&state, "beta"));
}
