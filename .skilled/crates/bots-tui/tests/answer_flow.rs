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
#[path = "answer_flow/writes.rs"]
mod writes;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ratatui::backend::TestBackend;
use ratatui::Terminal;

use bots_tui::cli::{answer, read, Program};
use bots_tui::model::{ActivityGroup, ActivityRow, StatusPayload, StatusRow};
use bots_tui::state::{
    on_answered, update, Effect, FailKind, ItemId, Msg, Payload, Read, Scope, Size, State, Surface,
    Tab,
};
use bots_tui::view;
use bots_tui::Options;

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

/// A write that passes its deadline names the exact command that re-runs it, in the error line
/// and in the status row the operator reads.
#[test]
fn io_16_f105_a_timed_out_answer_names_the_command_to_re_run() {
    let program = Program {
        program: PathBuf::from("bash"),
        leading: vec!["-c".to_string(), "sleep 5".to_string(), "bots".to_string()],
        repo: PathBuf::from("/r"),
        read_timeout: Duration::from_secs(10),
        answer_timeout: Duration::from_secs(1),
    };
    let cancel = AtomicBool::new(false);
    let error = answer(
        &program,
        &ItemId("x".to_string()),
        "hold on",
        Scope::Once,
        &cancel,
    )
    .expect_err("the write passes its deadline");
    assert_eq!(error.kind, FailKind::Timeout);
    assert!(
        error
            .line
            .ends_with("Re-run: bots answer --scope once --repo /r -- x 'hold on'"),
        "{}",
        error.line
    );

    let mut state = State {
        size: Size {
            cols: 160,
            rows: 24,
        },
        ..State::default()
    };
    on_answered(
        &mut state,
        ItemId("x".to_string()),
        "hold on".to_string(),
        Scope::Once,
        Err(error),
    );

    let mut terminal = Terminal::new(TestBackend::new(160, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| view::draw(frame, &state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let status: String = (0..160).map(|x| buffer[(x, 21)].symbol()).collect();
    assert!(
        status.contains("bots answer --scope once --repo /r -- x 'hold on'"),
        "{status}"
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
        .draw(|frame| view::draw(frame, &state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let rows: Vec<String> = (0..24)
        .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    assert!(rows.iter().any(|row| row.contains("hello")), "{rows:?}");
    assert!(!rows.iter().any(|row| row.contains("digest")), "{rows:?}");
}
