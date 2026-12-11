// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Flow Tests
// ───────────────────────────────────────────────────────────────────

//! The answer flow, proven from the fake CLI's argv log, so no test needs a terminal.
//! An integration test file is a crate root, so each group names its file under `tests/answer_flow/`.

mod common;
#[path = "answer_flow/lock.rs"]
mod lock;
#[path = "answer_flow/no_write.rs"]
mod no_write;
#[path = "answer_flow/prompt_list.rs"]
mod prompt_list;
#[path = "answer_flow/quit.rs"]
mod quit;
#[path = "answer_flow/refusal.rs"]
mod refusal;
#[path = "answer_flow/support.rs"]
mod support;
#[path = "answer_flow/typing.rs"]
mod typing;
#[path = "answer_flow/writes.rs"]
mod writes;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ratatui::backend::TestBackend;
use ratatui::Terminal;

use bots_tui::cli::{answer, chat_transcript, read, Program};
use bots_tui::ids::{BotId, ItemId, Surface, Tab};
use bots_tui::keys::Key;
use bots_tui::model::Grant;
use bots_tui::model::{ActivityGroup, ActivityRow, InboxItem, ItemState, StatusPayload, StatusRow};
use bots_tui::screens;
use bots_tui::state::{
    Effect, FailKind, Msg, Overlay, PaneState, Payload, Phase, Read, ReadError, Scope, Size, State,
};
use bots_tui::update::answers::on_answered;
use bots_tui::update::update;
use bots_tui::Options;
use support::{
    answer_line, answers, assert_frame, assert_frame_at, draw, draw_at, draw_wide, flow,
    inject_inbox, line_row, open, phase, press, rows_without, DIGEST, HELLO, SETTLE,
};
use unicode_width::UnicodeWidthStr;

/// The generation of the fetch the effects hold for one surface, absent when none is issued.
fn fetch_generation(effects: &[Effect], surface: Surface) -> Option<u64> {
    effects.iter().find_map(|effect| match effect {
        Effect::Fetch {
            surface: issued,
            generation,
            ..
        } if *issued == surface => Some(*generation),
        _ => None,
    })
}

/// Presses `t` and types one line, so the prompt is in text mode with that line on it.
fn type_answer(state: &mut State, text: &str) {
    update(state, Msg::Key(Key::Char('t')));
    for c in text.chars() {
        update(state, Msg::Key(Key::Char(c)));
    }
}

/// Lands the open decision item again carrying a one-kind grant, so its prompt offers the grant row.
fn land_grant(app: &mut bots_tui::app::App<'_, ratatui::backend::TestBackend>, id: &str) {
    let mut item = app
        .state
        .inbox
        .rows
        .iter()
        .find(|item| item.id == ItemId(id.to_string()))
        .cloned()
        .expect("the fixture lists the item");
    item.grants = Some(Grant {
        kind: "send".to_string(),
        rung: "kind".to_string(),
    });
    let mut rows = rows_without(app, id);
    rows.insert(0, item);
    inject_inbox(app, rows);
}

/// The zone every frame in this file reads, so a time the panel draws is the same on every host.
fn utc(_: i64) -> i64 {
    0
}

/// Lands the open decision item again carrying this question, so a case chooses how far the ask
/// the panel puts in front of the operator wraps.
fn land_question(
    app: &mut bots_tui::app::App<'_, ratatui::backend::TestBackend>,
    id: &str,
    question: &str,
) {
    let mut item = app
        .state
        .inbox
        .rows
        .iter()
        .find(|item| item.id == ItemId(id.to_string()))
        .cloned()
        .expect("the fixture lists the item");
    item.question = question.to_string();
    let mut rows = rows_without(app, id);
    rows.insert(0, item);
    inject_inbox(app, rows);
}

/// The exact line the fake CLI logs for the standing grant the confirm line sends.
fn standing_line(fx: &common::fixture::Fixture, id: &str) -> String {
    format!(
        "answer --scope always --expires 1 --repo {} -- {id} approve",
        fx.dir.display()
    )
}

/// A write that passes its deadline names the exact command that re-runs it, and the prompt draws
/// the whole command at the narrowest size the screen supports.
#[test]
fn io_16_f105_a_timed_out_answer_names_the_command_to_re_run() {
    let repo = "/Users/ada/code/the-long-checkout-path-x";
    assert_eq!(repo.len(), 40);
    let id = "20261124T090000Z-0badf00d";
    assert_eq!(id.len(), 25);
    let command = format!("bots answer --scope once --repo {repo} -- {id} approve");
    let program = Program {
        program: PathBuf::from("bash"),
        leading: vec!["-c".to_string(), "sleep 5".to_string(), "bots".to_string()],
        repo: PathBuf::from(repo),
        read_timeout: Duration::from_secs(10),
        answer_timeout: Duration::from_secs(1),
    };
    let cancel = AtomicBool::new(false);
    let error = answer(
        &program,
        &ItemId(id.to_string()),
        "approve",
        Scope::Once,
        &cancel,
    )
    .expect_err("the write passes its deadline");
    assert_eq!(error.kind, FailKind::Timeout);
    assert_eq!(
        error.line,
        "bots-ui: answer timed out after 1s, it may have landed"
    );
    assert_eq!(error.rerun.as_deref(), Some(command.as_str()));

    let item = InboxItem {
        id: ItemId(id.to_string()),
        bot_id: "hello".to_string(),
        question: "Ship the release?".to_string(),
        state: ItemState::Open,
        at: "2026-11-24T09:00:00.000Z".to_string(),
        expires_at: "2026-11-25T09:00:00.000Z".to_string(),
        ..InboxItem::default()
    };
    let mut state = State {
        size: Size { cols: 80, rows: 24 },
        active_tab: Tab::Inbox,
        ..State::default()
    };
    state.inbox.rows = vec![item.clone()];
    state.overlay = Some(Overlay {
        item_id: item.id.clone(),
        options: Vec::new(),
        item,
        phase: Phase::Sending,
        buffer: String::new(),
        caret: 0,
        rerun: None,
    });
    on_answered(
        &mut state,
        ItemId(id.to_string()),
        "approve".to_string(),
        Scope::Once,
        Err(error),
    );

    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, &state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let rows: Vec<String> = (0..24)
        .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    for row in &rows {
        assert!(
            UnicodeWidthStr::width(row.as_str()) <= 80,
            "a row is wider than the terminal: {row}"
        );
    }
    // The status row is one row wide, so it draws the failure line alone rather than a cut command.
    assert!(
        rows[23]
            .trim_end()
            .ends_with("\u{2717} bots-ui: answer timed out after 1s, it may have landed"),
        "{:?}",
        rows[23]
    );
    // The panel wraps the command, so the rows joined back up hold it whole.
    let joined = rows
        .iter()
        .map(|row| {
            row.chars()
                .filter(|c| {
                    !matches!(
                        c,
                        '\u{2502}' | '\u{250c}' | '\u{2510}' | '\u{2514}' | '\u{2518}' | '\u{2500}'
                    )
                })
                .collect::<String>()
        })
        .map(|row| row.trim().to_string())
        .collect::<Vec<String>>()
        .join(" ");
    assert!(joined.contains(&command), "{joined}");

    // The typed line is the last content line, so the cursor lands on it and not on the command.
    let mut narrow = state.clone();
    type_answer(&mut state, "hold");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, &state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let rows: Vec<String> = (0..24)
        .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    let typed = rows
        .iter()
        .position(|row| row.contains("> hold"))
        .unwrap_or_else(|| panic!("the typed line draws: {rows:#?}"));
    assert_eq!(
        usize::from(terminal.backend().cursor_position().y),
        typed,
        "the cursor sits on the typed line: {rows:#?}"
    );

    // The narrow screen scrolls to the typed line, so the row the operator types on is drawn.
    update(&mut narrow, Msg::Resize { cols: 60, rows: 14 });
    type_answer(&mut narrow, "hold");
    let mut terminal = Terminal::new(TestBackend::new(60, 14)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, &narrow, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let rows: Vec<String> = (0..14)
        .map(|y| (0..60).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    assert!(
        rows.iter().any(|row| row.contains("> hold")),
        "the typed line draws at 60x14: {rows:#?}"
    );
}

/// A read the quit flag stops is reported as cancelled, so the screen never calls a quit a timeout.
#[test]
fn io_16_f030_a_read_cancelled_at_quit_is_not_a_timeout() {
    let program = Program {
        program: PathBuf::from("bash"),
        leading: vec!["-c".to_string(), "sleep 5".to_string(), "bots".to_string()],
        repo: PathBuf::from("/r"),
        read_timeout: Duration::from_secs(10),
        answer_timeout: Duration::from_secs(30),
    };
    let cancel = AtomicBool::new(true);
    let error = read(&program, Surface::Status, &cancel).expect_err("the quit flag stops the read");
    assert_eq!(error.kind, FailKind::Cancelled);
    assert_ne!(error.kind, FailKind::Timeout);
    assert!(error.line.contains("stopped at quit"), "{}", error.line);
}

/// A payload without its envelope key is an error, so the pane never draws an empty list for it.
#[test]
fn io_16_f108_a_payload_without_its_envelope_key_is_an_error() {
    let program = Program {
        program: PathBuf::from("bash"),
        leading: vec![
            "-c".to_string(),
            "printf '{\"version\":1}'".to_string(),
            "bots".to_string(),
        ],
        repo: PathBuf::from("/r"),
        read_timeout: Duration::from_secs(10),
        answer_timeout: Duration::from_secs(30),
    };
    let cancel = AtomicBool::new(false);
    for surface in [
        Surface::Status,
        Surface::Activity,
        Surface::Inbox,
        Surface::Routines,
    ] {
        let error = read(&program, surface, &cancel)
            .expect_err("a payload without its envelope key is an error");
        assert_eq!(error.kind, FailKind::Parse, "{surface:?}: {}", error.line);
    }

    let bot = BotId("hello".to_string());
    let error = chat_transcript(&program, &bot, &cancel)
        .expect_err("a transcript without its messages key is an error");
    assert_eq!(error.kind, FailKind::Parse, "{}", error.line);
    assert!(
        error.line.contains("printed no payload") && error.line.contains("messages"),
        "the missing messages key is the failure, not the conversation: {}",
        error.line
    );

    let with_messages = Program {
        leading: vec![
            "-c".to_string(),
            "printf '{\"version\":1,\"conversationId\":\"hello\",\"messages\":[]}'".to_string(),
            "bots".to_string(),
        ],
        ..program.clone()
    };
    let outcome = chat_transcript(&with_messages, &bot, &cancel)
        .expect("a transcript that carries its messages key parses");
    match outcome.payload {
        Payload::Chat(transcript) => assert!(transcript.messages.is_empty(), "{transcript:?}"),
        other => panic!("expected a chat payload, got {other:?}"),
    }

    let present = Program {
        leading: vec![
            "-c".to_string(),
            "printf '{\"version\":1,\"items\":[]}'".to_string(),
            "bots".to_string(),
        ],
        ..program
    };
    let outcome = read(&present, Surface::Inbox, &cancel).expect("a present empty list parses");
    match outcome.payload {
        Payload::Inbox(items) => assert!(items.is_empty(), "{items:?}"),
        other => panic!("expected an inbox payload, got {other:?}"),
    }
}

/// The first poll reads the status first, so no pane draws another checkout's rows before it lands.
#[test]
fn io_16_f109_the_first_poll_draws_no_foreign_rows() {
    let mut state = State {
        size: Size { cols: 80, rows: 24 },
        active_tab: Tab::Activity,
        checkout: Some("/own".to_string()),
        ..State::default()
    };
    assert!(state.identity_pending());

    let effects = update(&mut state, Msg::Tick { now: 1 });
    assert_eq!(
        effects,
        vec![Effect::Fetch {
            surface: Surface::Status,
            bot: None,
            generation: 1,
        }]
    );

    let effects = update(
        &mut state,
        Msg::Fetched {
            surface: Surface::Status,
            generation: 1,
            outcome: Ok(Read {
                payload: Payload::Status(StatusPayload {
                    rows: vec![
                        StatusRow {
                            kind: "bot".to_string(),
                            identity: "own/hello".to_string(),
                            bot_id: "hello".to_string(),
                            path: Some("/own".to_string()),
                            ..StatusRow::default()
                        },
                        StatusRow {
                            kind: "bot".to_string(),
                            identity: "other/digest".to_string(),
                            bot_id: "digest".to_string(),
                            path: Some("/other".to_string()),
                            ..StatusRow::default()
                        },
                    ],
                    ..StatusPayload::default()
                }),
                warning: None,
            }),
        },
    );
    assert!(!state.identity_pending());
    let activity = fetch_generation(&effects, Surface::Activity)
        .expect("the status read issues the activity read");
    assert!(
        fetch_generation(&effects, Surface::Inbox).is_some(),
        "the status read issues the inbox read"
    );

    update(
        &mut state,
        Msg::Fetched {
            surface: Surface::Activity,
            generation: activity,
            outcome: Ok(Read {
                payload: Payload::Activity(vec![ActivityGroup {
                    id: "needs-you".to_string(),
                    title: "Needs you".to_string(),
                    rows: vec![
                        ActivityRow {
                            identity: "own/hello".to_string(),
                            bot_id: "hello".to_string(),
                            ..ActivityRow::default()
                        },
                        ActivityRow {
                            identity: "other/digest".to_string(),
                            bot_id: "digest".to_string(),
                            ..ActivityRow::default()
                        },
                    ],
                }]),
                warning: None,
            }),
        },
    );

    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, &state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let rows: Vec<String> = (0..24)
        .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    assert!(rows.iter().any(|row| row.contains("hello")), "{rows:?}");
    assert!(!rows.iter().any(|row| row.contains("digest")), "{rows:?}");
}

/// A failed first status read gives every pane the cause instead of leaving them loading.
#[test]
fn io_16_a_failed_status_read_marks_the_three_waiting_panes() {
    let error = "bots: status --json exited 1: index locked".to_string();
    let mut state = State {
        checkout: Some("/own".to_string()),
        ..State::default()
    };
    state.status.generation = 1;

    update(
        &mut state,
        Msg::Fetched {
            surface: Surface::Status,
            generation: 1,
            outcome: Err(ReadError {
                kind: FailKind::Exit(1),
                line: error.clone(),
            }),
        },
    );

    assert_eq!(state.inbox.error.as_deref(), Some(error.as_str()));
    assert_eq!(state.inbox.pane_state(), PaneState::Error);
    assert_eq!(state.activity.error.as_deref(), Some(error.as_str()));
    assert_eq!(state.activity.pane_state(), PaneState::Error);
    assert_eq!(state.routines.error.as_deref(), Some(error.as_str()));
    assert_eq!(state.routines.pane_state(), PaneState::Error);
}

/// The prompt offers the grant as row two, and picking it waits on a confirm line before it writes.
#[test]
fn io_31_the_prompt_offers_the_grant_as_row_two_and_waits_on_a_confirm_line() {
    flow("io-31-grant-row", "ok", |app, fx| {
        app.state.local_offset = utc;
        land_grant(app, HELLO);
        open(app, HELLO);

        let drawn = draw(app);
        let approve = line_row(&drawn, "    1. Approve once");
        assert_eq!(
            drawn[approve + 1].trim_end(),
            "    2. Approve and stop asking for send from hello until 22:14",
            "the grant does not stand as row two: {drawn:#?}"
        );
        assert_eq!(
            drawn[approve + 2].trim_end(),
            "    3. Deny",
            "the deny row does not follow the grant: {drawn:#?}"
        );
        assert_eq!(
            drawn[approve + 3].trim_end(),
            "    4. Type an answer…",
            "the typed row does not end the list: {drawn:#?}"
        );
        assert_frame("Decision overlay, grant present", &drawn, &[]);
        assert_frame_at(
            "Decision overlay, grant present",
            120,
            40,
            &draw_wide(app),
            &[],
        );

        assert_eq!(press(app, Key::Char('2')), None, "the digit sends no quit");
        assert!(app.settle(SETTLE), "the digit sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
        assert_eq!(phase(app), Some(Phase::Idle));
        assert!(app.state.overlay_view.confirm);

        let drawn = draw(app);
        assert!(
            drawn.iter().any(|row| row.trim_end()
                == "  Approve this and stop asking for send from hello until 22:14?"),
            "{drawn:?}"
        );
        assert!(
            drawn
                .iter()
                .any(|row| row.trim_end() == "  waiting for Enter · nothing is written yet"),
            "{drawn:?}"
        );
        for label in ["Enter confirm", "Esc back", "Ctrl+D exit"] {
            assert!(drawn[23].contains(label), "{label}: {}", drawn[23]);
        }

        press(app, Key::Enter);
        assert!(app.settle(SETTLE), "the standing answer lands");
        assert_eq!(answers(fx), vec![standing_line(fx, HELLO)]);
    });
}

/// Only a decision item that carries a grant draws the grant row, and typing hides it.
#[test]
fn ui_30_only_a_decision_item_with_a_grant_draws_the_grant_row() {
    flow("ui-30-grant-row-only", "ok", |app, fx| {
        app.state.local_offset = utc;
        open(app, HELLO);
        let drawn = draw(app);
        assert!(
            !drawn
                .iter()
                .any(|row| row.contains("Approve and stop asking")),
            "{drawn:?}"
        );
        assert_eq!(
            line_row(&drawn, "    2. Deny"),
            line_row(&drawn, "    1. Approve once") + 1,
            "the decision item without a grant does not draw deny as row two: {drawn:#?}"
        );
        press(app, Key::Esc);

        land_grant(app, DIGEST);
        land_grant(app, HELLO);
        open(app, DIGEST);
        let drawn = draw(app);
        assert!(
            !drawn
                .iter()
                .any(|row| row.contains("Approve and stop asking")),
            "{drawn:?}"
        );
        press(app, Key::Esc);

        open(app, HELLO);
        let drawn = draw(app);
        assert!(
            drawn.iter().any(|row| row.trim_end()
                == "    2. Approve and stop asking for send from hello until 22:14"),
            "{drawn:?}"
        );

        press(app, Key::Char('t'));
        assert_eq!(phase(app), Some(Phase::Typing));
        let drawn = draw(app);
        assert!(
            !drawn
                .iter()
                .any(|row| row.contains("Approve and stop asking")),
            "{drawn:?}"
        );

        assert!(app.settle(SETTLE), "no key here sends anything");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
    });
}

/// The cursor or a digit opens the confirm line, and only Enter on it sends the standing answer.
#[test]
fn ui_30_the_cursor_or_a_digit_opens_the_confirm_line_and_only_enter_sends() {
    flow("ui-30-cursor-or-digit", "ok", |app, fx| {
        land_grant(app, HELLO);
        open(app, HELLO);

        press(app, Key::Down);
        press(app, Key::Down);
        assert_eq!(app.state.overlay_view.cursor, Some(1));

        assert_eq!(press(app, Key::Enter), None, "the Enter sends no quit");
        assert!(app.settle(SETTLE), "the Enter sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
        assert!(app.state.overlay_view.confirm);

        assert_eq!(press(app, Key::Esc), None, "the Esc sends no quit");
        assert!(app.settle(SETTLE), "the Esc sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
        assert!(!app.state.overlay_view.confirm);
        assert_eq!(app.state.overlay_view.cursor, Some(1));
        assert_eq!(phase(app), Some(Phase::Idle));
        let drawn = draw(app);
        for label in [
            "↑↓ move",
            "1-9 pick",
            "t type",
            "n deny",
            "y approve once",
            "Esc close",
        ] {
            assert!(drawn[23].contains(label), "{label}: {}", drawn[23]);
        }

        assert_eq!(press(app, Key::Char('2')), None, "the digit sends no quit");
        assert!(app.settle(SETTLE), "the digit sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
        assert!(app.state.overlay_view.confirm);

        press(app, Key::Enter);
        assert!(app.settle(SETTLE), "the standing answer lands");
        assert_eq!(answers(fx), vec![standing_line(fx, HELLO)]);
    });
}

/// No letter key picks the grant row, and no letter key acts while its confirm line is open.
#[test]
fn ui_30_no_letter_key_picks_the_grant_row() {
    flow("ui-30-no-letter-key", "ok", |app, fx| {
        land_grant(app, HELLO);
        open(app, HELLO);

        for c in ('a'..='z').chain('A'..='Z') {
            if matches!(c, 'n' | 't' | 'y') {
                continue;
            }
            assert_eq!(press(app, Key::Char(c)), None, "{c} sends no quit");
            assert!(!app.state.overlay_view.confirm, "{c} opens no confirm line");
            assert_eq!(phase(app), Some(Phase::Idle), "{c} keeps the list");
        }
        assert!(app.settle(SETTLE), "no letter sends anything");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));

        press(app, Key::Char('2'));
        assert!(app.state.overlay_view.confirm);

        for c in ('a'..='z').chain('A'..='Z') {
            assert_eq!(press(app, Key::Char(c)), None, "{c} sends no quit");
            assert!(app.state.overlay_view.confirm, "{c} keeps the confirm line");
            assert_eq!(phase(app), Some(Phase::Idle), "{c} keeps the list");
        }
        assert!(app.settle(SETTLE), "no letter sends anything");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));

        press(app, Key::Esc);
        press(app, Key::Char('y'));
        assert!(app.settle(SETTLE), "the once answer lands");
        assert_eq!(answers(fx), vec![answer_line(fx, "once", HELLO, "approve")]);
    });
}

/// The `y` key approves only once the panel shows the ask. A question scrolled above the view
/// leaves the key returning no answer and the drawn status naming what to read first, and the
/// same key sends the approval as soon as the last line of the question is in the view.
#[test]
fn vr_10_approve_waits_until_the_ask_is_shown() {
    flow("vr-10-approve-waits", "ok", |app, fx| {
        // The question wraps over two lines of the smallest panel and the grant gives the item
        // four replies, so the ask and the end of the panel cannot stand in the view together.
        land_question(app, HELLO, "Ship it before the freeze?");
        land_grant(app, HELLO);
        app.handle(Msg::Resize { cols: 24, rows: 8 });
        open(app, HELLO);

        for _ in 0..3 {
            press(app, Key::PageDown);
        }
        let drawn = draw_at(app, 24, 8);
        assert!(
            drawn.iter().any(|row| row.contains("read the ask first")),
            "{drawn:?}"
        );
        assert!(
            !drawn.iter().any(|row| row.contains("freeze?")),
            "the ask is above the view: {drawn:?}"
        );

        assert_eq!(press(app, Key::Char('y')), None, "the y sends no quit");
        assert!(app.settle(SETTLE), "the y sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
        assert_eq!(phase(app), Some(Phase::Idle));

        for _ in 0..3 {
            press(app, Key::PageUp);
        }
        let drawn = draw_at(app, 24, 8);
        assert!(
            drawn.iter().any(|row| row.contains("freeze?")),
            "the ask is in the view: {drawn:?}"
        );

        press(app, Key::Char('y'));
        assert!(app.settle(SETTLE), "the once answer lands");
        assert_eq!(answers(fx), vec![answer_line(fx, "once", HELLO, "approve")]);
    });
}

/// After a refusal the panel draws the refusal's own line under the replies, so the panel pages
/// sooner than an idle one. Across phone and desktop widths, short heights and every page step,
/// the `y` key may approve only while the drawn view holds the last line of the question.
#[test]
fn vr_10_a_refused_panel_never_approves_an_ask_out_of_view() {
    flow("vr-10-refused-sweep", "refuse-item-busy", |app, fx| {
        land_question(app, HELLO, "Ship it before the freeze?");
        open(app, HELLO);
        press(app, Key::Char('y'));
        assert!(app.settle(SETTLE), "the refusal lands");
        assert_eq!(
            phase(app),
            Some(Phase::Refused("bots: item-busy".to_string()))
        );
        assert_eq!(answers(fx).len(), 1);

        let (mut hidden, mut approved) = (0, 0);
        for cols in [24u16, 30, 40, 46, 60, 80, 92] {
            for rows in 8u16..=15 {
                app.handle(Msg::Resize { cols, rows });
                for _ in 0..8 {
                    press(app, Key::PageUp);
                }
                for step in 0..8 {
                    let drawn = draw_at(app, cols, rows);
                    let shown = drawn.iter().any(|row| row.contains("freeze?"));
                    let mut probe = app.state.clone();
                    let effects = update(&mut probe, Msg::Key(Key::Char('y')));
                    let approves = effects.iter().any(
                        |effect| matches!(effect, Effect::Answer { text, .. } if text == "approve"),
                    );
                    if !shown {
                        hidden += 1;
                    }
                    if approves {
                        approved += 1;
                    }
                    assert!(
                        shown || !approves,
                        "{cols}x{rows} after {step} PageDown approves an ask out of view: {drawn:#?}"
                    );
                    press(app, Key::PageDown);
                }
            }
        }
        assert!(hidden > 0, "the sweep never hides the ask");
        assert!(approved > 0, "the sweep never shows the ask");
        assert_eq!(answers(fx).len(), 1, "the sweep itself writes nothing");
    });
}

/// The typed answer takes the readline keys the chat draft takes, and none of them writes.
#[test]
fn tx_02_the_typed_answer_edits_like_a_shell() {
    flow("tx-02-typed-answer-readline", "ok", |app, fx| {
        open(app, HELLO);
        press(app, Key::Char('t'));
        assert_eq!(phase(app), Some(Phase::Typing));
        support::type_text(app, "run the report");
        let buffer = |app: &bots_tui::app::App<'_, TestBackend>| {
            let open = app.state.overlay.as_ref().expect("the overlay stays open");
            (open.buffer.clone(), open.caret)
        };

        press(app, Key::Ctrl('w'));
        assert_eq!(buffer(app), ("run the ".to_string(), 8));
        press(app, Key::Alt('b'));
        press(app, Key::Ctrl('k'));
        assert_eq!(buffer(app), ("run ".to_string(), 4));
        press(app, Key::Ctrl('y'));
        assert_eq!(buffer(app), ("run the ".to_string(), 8));
        press(app, Key::Ctrl('a'));
        press(app, Key::Alt('d'));
        assert_eq!(buffer(app), (" the ".to_string(), 0));
        press(app, Key::Alt('f'));
        assert_eq!(buffer(app).1, 4);
        press(app, Key::Ctrl('e'));
        assert_eq!(buffer(app).1, 5);

        assert!(app.settle(SETTLE), "no readline key sends anything");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
    });
}
