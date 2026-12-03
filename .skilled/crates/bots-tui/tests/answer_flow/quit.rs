// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Flow Quit Tests
// ───────────────────────────────────────────────────────────────────

//! The quit path, which never waits for an answer child and leaves its unread streams null.

use std::time::{Duration, Instant};

use super::common::fixture::Fixture;
use super::support::*;
use bots_tui::keys::Key;
use bots_tui::state::Msg;

/// Writes one marker file beside the log, which the fixture holds a call on or lets it go with.
fn write_marker(fx: &Fixture, name: &str) {
    std::fs::write(fx.dir.join(name), "").expect("the marker is written");
}

/// Polls the fixture log until one line matches, so a test waits on the child rather than on a fixed sleep.
fn wait_for_line(fx: &Fixture, line: &str, limit: Duration) -> bool {
    let started = Instant::now();
    loop {
        if fx.logged().iter().any(|logged| logged == line) {
            return true;
        }
        if started.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A quit returns at once while the answer child still runs, and its unread stdout is null.
#[test]
fn quit_does_not_wait_for_answer() {
    flow(
        "af-quit-does-not-wait-for-answer",
        "hold-answer",
        |app, fx| {
            open(app, HELLO);
            assert_eq!(
                press(app, Key::Char('y')),
                None,
                "the approve key sends no quit"
            );
            assert!(
                wait_for_line(fx, "fixture-answer-started", Duration::from_secs(5)),
                "{:?}",
                fx.logged()
            );

            let started = Instant::now();
            assert_eq!(app.handle(Msg::InputClosed), Some(0));
            assert!(
                started.elapsed() < Duration::from_millis(1000),
                "the quit waited {:?} for the answer child",
                started.elapsed()
            );

            let logged = fx.logged();
            assert!(
                !logged.iter().any(|line| line == "fixture-answer-done"),
                "the loop returned before the child exited: {logged:?}"
            );
            // Stderr stays a pipe because a refused answer's line is read from it.
            assert!(
                logged
                    .iter()
                    .any(|line| line.starts_with("fixture-fds stdout=null")),
                "{logged:?}"
            );
            // The answer waits on this marker, so it is still running until the test writes it.
            write_marker(fx, "release-answer");
            assert!(
                wait_for_line(fx, "fixture-answer-done", Duration::from_secs(5)),
                "the child was left running rather than killed: {:?}",
                fx.logged()
            );
        },
    );
}

/// A quit starts a queued answer detached, so its stdin, stdout and stderr are all null.
#[test]
fn quit_starts_a_queued_answer_detached() {
    flow(
        "af-quit-starts-a-queued-answer-detached",
        "slow-hold-answer",
        |app, fx| {
            open(app, HELLO);
            // The reads before this one ran unheld, so the hold is written once they have landed.
            write_marker(fx, "hold-reads");
            app.handle(Msg::Tick {
                now: NOW_MS + 10_000,
            });
            assert!(
                wait_for_line(fx, "fixture-read-held", Duration::from_secs(5)),
                "{:?}",
                fx.logged()
            );
            assert_eq!(
                press(app, Key::Char('y')),
                None,
                "the approve key queues the answer behind the running read"
            );

            let started = Instant::now();
            assert_eq!(app.handle(Msg::InputClosed), Some(0));
            assert!(
                started.elapsed() < Duration::from_millis(1500),
                "the quit waited {:?} for the queued answer",
                started.elapsed()
            );
            // The answer waits on this marker, so it is still running until the test writes it.
            write_marker(fx, "release-answer");

            assert!(
                wait_for_line(
                    fx,
                    "fixture-fds stdout=null stderr=null",
                    Duration::from_secs(5)
                ),
                "{:?}",
                fx.logged()
            );
            assert!(
                wait_for_line(fx, "fixture-answer-done", Duration::from_secs(5)),
                "{:?}",
                fx.logged()
            );
        },
    );
}

/// The hold scenarios wait on marker files, so a fixed sleep of a second or more cannot come back.
#[test]
fn pf_15_fixed_sleeps_do_not_come_back() {
    let fixture = include_str!("../fixtures/bots");
    let quit = include_str!("quit.rs");

    // The block is read between the line that opens it and the line that closes it, so the
    // sleeps of the other scenarios are left alone.
    let opens = concat!(
        "if [ \"$SCENARIO\" = \"hold-answer\" ]",
        " || [ \"$SCENARIO\" = \"slow-hold-answer\" ]; then"
    );
    let closes = concat!("SCENARIO=", "\"ok\"");
    let from = fixture.find(opens).expect("the hold block opens");
    let rest = &fixture[from..];
    let to = rest.find(closes).expect("the hold block closes");
    let block = &rest[..to];

    // Both search strings are built here, so this test never matches its own source text.
    let sleep = concat!("s", "leep ");
    for line in block.lines() {
        let Some(at) = line.find(sleep) else {
            continue;
        };
        let seconds: f64 = line[at + sleep.len()..]
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .parse()
            .unwrap_or(0.0);
        assert!(
            seconds < 1.0,
            "a fixed sleep came back in the hold block: {line}"
        );
    }

    let thread_sleep = concat!("thread::", "sleep(");
    for line in quit.lines() {
        let Some(at) = line.find(thread_sleep) else {
            continue;
        };
        let millis: u64 = line[at + thread_sleep.len()..]
            .split_once("from_millis(")
            .and_then(|(_, tail)| tail.split_once(')'))
            .and_then(|(digits, _)| digits.trim().parse().ok())
            .unwrap_or(u64::MAX);
        assert!(millis <= 50, "a fixed sleep came back in quit.rs: {line}");
    }
}
