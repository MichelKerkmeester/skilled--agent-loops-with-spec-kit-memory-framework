// ───────────────────────────────────────────────────────────────────
// MODULE: Bots CLI Client
// ───────────────────────────────────────────────────────────────────

//! Runs the bots verbs as child processes, the two chat calls included.

/// The program and the argv of every verb.
mod argv;
/// Starts, waits for and kills a child process.
mod child;
/// Turns a child's stdout and stderr into payloads, lines and refusals.
mod parse;
/// The read calls: status, lists, refresh and transcripts.
mod read;
/// The write calls: answers, operator verbs and the chat send.
mod write;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::atomic::AtomicBool;
#[cfg(test)]
use std::time::Duration;

#[cfg(test)]
use crate::ids::{BotId, ItemId, Surface};
#[cfg(test)]
use crate::state::{FailKind, Payload, Scope};

pub use argv::{verb, Program};
pub use parse::{
    first_line, parse_conversations, parse_payload, parse_transcript, parse_transcript_as,
    refusal_name, run_helper,
};
pub use read::{chat_list, chat_transcript, chat_transcript_in, read, read_refresh};
pub use write::{
    answer, answer_detached, chat_send, chat_send_in, chat_send_watched, rename, send_verb,
    send_verb_detached, send_verb_unbounded,
};

use parse::{check_version_for, exit_line, no_payload_for};

// ───────────────────────────────────────────────────────────────────
// 2. TESTS
// ───────────────────────────────────────────────────────────────────

/// A fresh temporary directory for one test, removed when the test drops it.
///
/// Every run of the suite makes a folder per test, so a folder the run left behind would pile up
/// in the temporary directory run after run. The guard derefs to the path, so a test reads it as
/// one.
#[cfg(test)]
// Not every test module calls this helper.
#[allow(dead_code)]
pub(crate) fn test_dir(name: &str) -> TestDir {
    let path = std::env::temp_dir().join(format!("bots-tui-{}-{}", std::process::id(), name));
    if path.exists() {
        let _ = std::fs::remove_dir_all(&path);
    }
    let _ = std::fs::create_dir_all(&path);
    TestDir(path)
}

/// One test's temporary directory, removed with everything in it when the guard drops.
#[cfg(test)]
#[derive(Debug)]
pub(crate) struct TestDir(PathBuf);

#[cfg(test)]
impl std::ops::Deref for TestDir {
    type Target = PathBuf;

    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

#[cfg(test)]
impl AsRef<Path> for TestDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

#[cfg(test)]
impl Drop for TestDir {
    fn drop(&mut self) {
        // A folder a test still holds open is left for the next run's fresh start to remove.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The fixture program one test runs, with its log path and its scenario.
#[cfg(test)]
// Not every test module calls this helper.
#[allow(dead_code)]
pub(crate) fn test_program(log: &Path, scenario: &str) -> Program {
    Program {
        program: PathBuf::from("bash"),
        leading: vec![
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bots").to_string(),
            "--fixture-log".to_string(),
            log.display().to_string(),
            "--fixture-scenario".to_string(),
            scenario.to_string(),
        ],
        repo: PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        read_timeout: Duration::from_secs(10),
        answer_timeout: Duration::from_secs(30),
    }
}

#[cfg(test)]
mod tests {
    use super::child::{poll_step, wait_with, Stop};
    use super::write::{cli_line, without_progress, LAST_CHAT_STDERR};
    use super::*;
    use std::sync::atomic::Ordering;
    use std::time::Instant;

    /// The expected argv, so a comparison reads as the command line it names.
    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn program_defaults_to_node_and_bots_cjs() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        assert_eq!(program.program, PathBuf::from("node"));
        assert_eq!(program.leading, strings(&["/s/.skilled/bin/bots.cjs"]));
        assert_eq!(program.read_timeout, Duration::from_secs(10));
        assert_eq!(program.answer_timeout, Duration::from_secs(30));
        assert_eq!(
            program.read_argv(Surface::Status),
            strings(&[
                "/s/.skilled/bin/bots.cjs",
                "status",
                "--json",
                "--repo",
                "/r"
            ])
        );
    }

    #[test]
    fn answer_argv_carries_scope() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        let once = program.answer_argv(&ItemId("x".into()), "hold", Scope::Once);
        assert_eq!(
            &once[once.len() - 8..],
            strings(&["answer", "--scope", "once", "--repo", "/r", "--", "x", "hold"]).as_slice()
        );
        let deny = program.answer_argv(&ItemId("x".into()), "hold", Scope::Deny);
        assert_eq!(
            &deny[deny.len() - 8..],
            strings(&["answer", "--scope", "deny", "--repo", "/r", "--", "x", "hold"]).as_slice()
        );
    }

    /// A standing grant names its length, so the runtime never refuses the answer for a missing expiry.
    #[test]
    fn ui_30_answer_argv_carries_the_standing_scope_and_its_hours() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        let always = program.answer_argv(&ItemId("x".into()), "approve", Scope::Always(1));
        assert_eq!(
            &always[always.len() - 10..],
            strings(&[
                "answer",
                "--scope",
                "always",
                "--expires",
                "1",
                "--repo",
                "/r",
                "--",
                "x",
                "approve"
            ])
            .as_slice()
        );
    }

    #[test]
    fn child_stdin_is_null() {
        const SCRIPT: &str = r#"if [ -t 0 ]; then echo "bots: stdin is a terminal" >&2; exit 3; fi; if IFS= read -r -t 2 line; then echo "bots: stdin had data" >&2; exit 3; fi; printf '{"version":1,"rows":[]}'"#;
        let program = Program {
            program: PathBuf::from("bash"),
            leading: strings(&["-c", SCRIPT, "bots"]),
            repo: PathBuf::from("/r"),
            read_timeout: Duration::from_secs(10),
            answer_timeout: Duration::from_secs(30),
        };
        let cancel = AtomicBool::new(false);
        let outcome = read(&program, Surface::Status, &cancel);
        assert!(outcome.is_ok(), "{outcome:?}");
    }

    #[test]
    fn argv_never_carries_as() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        for surface in [
            Surface::Status,
            Surface::Activity,
            Surface::Inbox,
            Surface::Routines,
        ] {
            let argv = program.read_argv(surface);
            assert!(!argv.iter().any(|item| item == "--as"), "{argv:?}");
        }
        for scope in [Scope::Once, Scope::Deny, Scope::Always(1)] {
            let argv = program.answer_argv(&ItemId("x".into()), "hold", scope);
            assert!(!argv.iter().any(|item| item == "--as"), "{argv:?}");
        }
    }

    #[test]
    fn read_parses_the_fixture() {
        let dir = test_dir("read-parses-the-fixture");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let cancel = AtomicBool::new(false);
        let outcome = read(&program, Surface::Status, &cancel).expect("the fixture answers");
        assert_eq!(outcome.warning, None);
        match outcome.payload {
            Payload::Status(payload) => assert_eq!(payload.rows.len(), 7),
            other => panic!("expected a status payload, got {other:?}"),
        }
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let expected = format!("status --json --repo {}", program.repo.display());
        assert!(calls.lines().any(|line| line == expected), "{calls}");
    }

    #[test]
    fn read_failure_composes_the_line() {
        let dir = test_dir("read-failure-composes-the-line");
        let program = test_program(&dir.join("calls.log"), "fail-status");
        let cancel = AtomicBool::new(false);
        let error = read(&program, Surface::Status, &cancel).expect_err("the fixture fails");
        assert_eq!(error.kind, FailKind::Exit(1));
        assert_eq!(error.line, "bots: status --json exited 1: index locked");
    }

    #[test]
    fn read_warning_keeps_the_payload() {
        let dir = test_dir("read-warning-keeps-the-payload");
        let program = test_program(&dir.join("calls.log"), "warn");
        let cancel = AtomicBool::new(false);
        let outcome = read(&program, Surface::Inbox, &cancel).expect("the fixture answers");
        assert_eq!(
            outcome.warning,
            Some("bots: read failed: item 20261124T090000Z-0badf00d".to_string())
        );
        match outcome.payload {
            Payload::Inbox(items) => assert_eq!(items.len(), 3),
            other => panic!("expected an inbox payload, got {other:?}"),
        }
    }

    #[test]
    fn read_past_timeout_is_killed() {
        let dir = test_dir("read-past-timeout-is-killed");
        let mut program = test_program(&dir.join("calls.log"), "slow");
        program.read_timeout = Duration::from_secs(1);
        let cancel = AtomicBool::new(false);
        let started = Instant::now();
        let error = read(&program, Surface::Status, &cancel).expect_err("the fixture is slow");
        let elapsed = started.elapsed();
        assert_eq!(error.kind, FailKind::Timeout);
        assert_eq!(error.line, "bots-ui: status timed out after 1s");
        assert!(elapsed < Duration::from_millis(1900), "{elapsed:?}");
    }

    /// One refresh call answers every surface it names, and the call is logged once.
    #[test]
    fn pf_06_refresh_reads_every_part() {
        let dir = test_dir("pf-06-refresh-reads-every-part");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let reads = read_refresh(&program, &surfaces, &cancel);
        assert_eq!(reads.len(), 3);
        let mut answered = Vec::new();
        for (surface, outcome) in reads {
            answered.push(surface);
            let read = outcome.expect("the fixture answers every part");
            match (surface, read.payload) {
                (Surface::Inbox, Payload::Inbox(items)) => assert_eq!(items.len(), 3),
                (Surface::Activity, Payload::Activity(groups)) => assert_eq!(groups.len(), 7),
                (Surface::Status, Payload::Status(payload)) => assert_eq!(payload.rows.len(), 7),
                (surface, payload) => panic!("expected a {surface:?} payload, got {payload:?}"),
            }
        }
        assert_eq!(
            answered,
            vec![Surface::Inbox, Surface::Activity, Surface::Status]
        );
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let lines: Vec<&str> = calls.lines().collect();
        assert_eq!(lines.len(), 1, "{calls}");
        assert!(
            lines[0].starts_with("inbox --json --with activity,status"),
            "{calls}"
        );
    }

    /// A part that fails keeps its failure on its own surface, and the others still land.
    #[test]
    fn pf_06_refresh_part_failure_stays_on_its_surface() {
        let dir = test_dir("pf-06-refresh-part-failure-stays-on-its-surface");
        let program = test_program(&dir.join("calls.log"), "fail-status");
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let reads = read_refresh(&program, &surfaces, &cancel);
        assert_eq!(reads.len(), 3);
        assert!(reads[0].1.is_ok(), "{:?}", reads[0].1);
        assert!(reads[1].1.is_ok(), "{:?}", reads[1].1);
        let error = reads[2].1.as_ref().expect_err("the status part fails");
        assert_eq!(error.kind, FailKind::Exit(1));
        assert_eq!(error.line, "bots: status --json exited 1: index locked");
    }

    /// A document that is not JSON fails every surface, because none of them was answered.
    #[test]
    fn pf_06_refresh_bad_document_fails_every_surface() {
        let dir = test_dir("pf-06-refresh-bad-document-fails-every-surface");
        let program = test_program(&dir.join("calls.log"), "refresh-garbage");
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let reads = read_refresh(&program, &surfaces, &cancel);
        assert_eq!(reads.len(), 3);
        let mut lines = Vec::new();
        for (_, outcome) in reads {
            let error = outcome.expect_err("the document does not parse");
            assert_eq!(error.kind, FailKind::Parse);
            lines.push(error.line);
        }
        assert_eq!(lines.len(), 3);
        assert!(lines.windows(2).all(|pair| pair[0] == pair[1]), "{lines:?}");
        assert!(
            lines[0]
                .starts_with("bots-ui: inbox --json --with activity,status printed no payload:"),
            "{}",
            lines[0]
        );
    }

    /// A refresh that passes the read deadline fails every surface when the inbox read alone also passes it.
    #[test]
    fn pf_06_refresh_timeout_fails_every_surface() {
        let dir = test_dir("pf-06-refresh-timeout-fails-every-surface");
        let mut program = test_program(&dir.join("calls.log"), "slow");
        program.read_timeout = Duration::from_secs(1);
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let started = Instant::now();
        let reads = read_refresh(&program, &surfaces, &cancel);
        let elapsed = started.elapsed();
        assert_eq!(reads.len(), 3);
        for (_, outcome) in reads {
            let error = outcome.expect_err("the fixture is slow");
            assert_eq!(error.kind, FailKind::Timeout);
            assert_eq!(error.line, "bots-ui: inbox timed out after 1s");
        }
        assert!(elapsed < Duration::from_millis(2900), "{elapsed:?}");
    }

    /// A refresh that times out still reads the inbox alone, so needs-you items still reach it.
    ///
    /// The fallback read runs under the same deadline as the refresh, and it is the one read here
    /// that must answer, so the case keeps the deadline every answering read in this suite gets.
    /// The fixture holds the refresh until that deadline kills it, so no fixture sleep caps it.
    #[test]
    fn pf_06_refresh_timeout_still_reads_the_inbox() {
        let dir = test_dir("pf-06-refresh-timeout-still-reads-the-inbox");
        let log = dir.join("calls.log");
        let program = test_program(&log, "refresh-slow");
        let cancel = AtomicBool::new(false);
        let surfaces = [Surface::Inbox, Surface::Activity, Surface::Status];
        let reads = read_refresh(&program, &surfaces, &cancel);
        assert_eq!(reads.len(), 3);
        let answered: Vec<Surface> = reads.iter().map(|(surface, _)| *surface).collect();
        assert_eq!(
            answered,
            vec![Surface::Inbox, Surface::Activity, Surface::Status]
        );
        let inbox = reads[0].1.as_ref().expect("the inbox answers at once");
        match &inbox.payload {
            Payload::Inbox(items) => assert_eq!(items.len(), 3),
            payload => panic!("expected an inbox payload, got {payload:?}"),
        }
        for (_, outcome) in &reads[1..] {
            let error = outcome.as_ref().expect_err("the slow part fails");
            assert_eq!(error.kind, FailKind::Timeout);
            assert_eq!(
                error.line,
                format!(
                    "bots-ui: inbox timed out after {}s",
                    program.read_timeout.as_secs()
                )
            );
        }
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its calls");
        let lines: Vec<&str> = calls.lines().collect();
        assert_eq!(lines.len(), 2, "{calls}");
        assert!(
            lines[0].starts_with("inbox --json --with activity,status"),
            "{calls}"
        );
        assert!(lines[1].starts_with("inbox --json"), "{calls}");
        assert!(!lines[1].contains("--with"), "{calls}");
    }

    #[test]
    fn pf_13_the_wait_backs_off_from_ten_to_fifty_milliseconds() {
        assert_eq!(poll_step(0), Duration::from_millis(10));
        assert_eq!(poll_step(1), Duration::from_millis(25));
        assert_eq!(poll_step(2), Duration::from_millis(50));
        assert_eq!(poll_step(9), Duration::from_millis(50));
    }

    /// A wait that went back to a fixed sleep would record the same short step every round.
    #[test]
    fn pf_13_the_child_wait_sleeps_by_the_back_off() {
        let mut child = std::process::Command::new("sleep")
            .arg("0.3")
            .spawn()
            .expect("the test spawns a child to wait on");
        let mut steps = Vec::new();
        let stop = wait_with(
            &mut child,
            Duration::from_secs(10),
            &AtomicBool::new(false),
            |step| {
                steps.push(step);
                std::thread::sleep(step);
            },
        );
        assert!(
            matches!(stop, Stop::Exited(0)),
            "the wait reports the child's own exit"
        );
        assert!(steps.len() >= 3, "{steps:?}");
        assert_eq!(steps[0], Duration::from_millis(10));
        assert_eq!(steps[1], Duration::from_millis(25));
        for step in &steps[2..] {
            assert_eq!(*step, Duration::from_millis(50));
        }
    }

    #[test]
    fn answer_refusal_names_the_reason() {
        let dir = test_dir("answer-refusal-names-the-reason");
        let program = test_program(&dir.join("calls.log"), "refuse-item-expired");
        let cancel = AtomicBool::new(false);
        let error = answer(&program, &ItemId("x".into()), "hold", Scope::Once, &cancel)
            .expect_err("the fixture refuses");
        assert_eq!(error.kind, FailKind::Exit(4));
        assert_eq!(error.refusal, Some("item-expired".to_string()));
        assert_eq!(error.line, "bots: item-expired");
    }

    #[test]
    fn answer_failure_without_stderr_names_the_exit() {
        let dir = test_dir("answer-failure-without-stderr-names-the-exit");
        let program = Program {
            program: "bash".into(),
            leading: vec!["-c".into(), "exit 3".into()],
            repo: dir.to_path_buf(),
            read_timeout: Duration::from_secs(10),
            answer_timeout: Duration::from_secs(30),
        };
        let cancel = AtomicBool::new(false);
        let error = answer(&program, &ItemId("x".into()), "hold", Scope::Once, &cancel)
            .expect_err("the program exits without a line");
        assert_eq!(error.kind, FailKind::Exit(3));
        assert_eq!(error.refusal, None);
        assert_eq!(error.line, "bots-ui: answer exited 3");
    }

    #[test]
    fn answer_success_is_ok() {
        let dir = test_dir("answer-success-is-ok");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let cancel = AtomicBool::new(false);
        let id = ItemId("20261124T090000Z-0badf00d".to_string());
        let outcome = answer(&program, &id, "deny", Scope::Deny, &cancel);
        assert!(outcome.is_ok(), "{outcome:?}");
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let expected = format!(
            "answer --scope deny --repo {} -- {} deny",
            program.repo.display(),
            id.0
        );
        assert!(calls.lines().any(|line| line == expected), "{calls}");
    }

    #[test]
    fn refusal_name_reads_only_kebab_names() {
        assert_eq!(
            refusal_name("bots: item-expired"),
            Some("item-expired".to_string())
        );
        assert_eq!(
            refusal_name("bots: answer-not-approver: detail"),
            Some("answer-not-approver".to_string())
        );
        assert_eq!(refusal_name("bots: index locked"), None);
        assert_eq!(refusal_name("bots: --as needs a tty"), None);
        assert_eq!(refusal_name("item-expired"), None);
    }

    #[test]
    fn newer_version_is_a_failed_read() {
        let error = parse_payload(Surface::Inbox, r#"{"version":2,"items":[]}"#)
            .expect_err("version 2 is newer than this build reads");
        assert_eq!(
            error,
            "bots-ui: inbox --json speaks version 2, the screen reads version 1"
        );
    }

    #[test]
    fn chat_argv_keeps_the_draft_out() {
        let program = Program::production(Path::new("/s"), Path::new("/r"));
        let bot = BotId("hello".to_string());
        let send = program.chat_send_argv(&bot);
        assert_eq!(
            &send[send.len() - 7..],
            strings(&["chat", "--message", "-", "--repo", "/r", "--", "hello"]).as_slice()
        );
        let transcript = program.chat_transcript_argv(&bot);
        assert_eq!(
            &transcript[transcript.len() - 7..],
            strings(&[
                "chat",
                "--transcript",
                "--json",
                "--repo",
                "/r",
                "--",
                "hello"
            ])
            .as_slice()
        );
        assert!(!send.iter().any(|item| item == "--as"), "{send:?}");
        assert!(
            !transcript.iter().any(|item| item == "--as"),
            "{transcript:?}"
        );
    }

    #[test]
    fn chat_transcript_reads_the_fixture() {
        let dir = test_dir("chat-transcript-reads-the-fixture");
        let program = test_program(&dir.join("calls.log"), "ok");
        let cancel = AtomicBool::new(false);
        let bot = BotId("hello".to_string());
        let outcome = chat_transcript(&program, &bot, &cancel).expect("the fixture answers");
        assert_eq!(outcome.warning, None);
        match outcome.payload {
            Payload::Chat(transcript) => assert_eq!(transcript.messages.len(), 4),
            other => panic!("expected a chat payload, got {other:?}"),
        }
    }

    #[test]
    fn chat_transcript_refuses_another_conversation() {
        let dir = test_dir("chat-transcript-refuses-another-conversation");
        let program = test_program(&dir.join("calls.log"), "ok");
        let cancel = AtomicBool::new(false);
        let bot = BotId("digest".to_string());
        let error = chat_transcript(&program, &bot, &cancel).expect_err("the fixture prints hello");
        assert_eq!(error.kind, FailKind::Parse);
        assert!(
            error
                .line
                .ends_with("printed conversation hello, not digest"),
            "{}",
            error.line
        );
    }

    #[test]
    fn chat_transcript_failure_composes_the_line() {
        let dir = test_dir("chat-transcript-failure-composes-the-line");
        let program = test_program(&dir.join("calls.log"), "fail-chat");
        let cancel = AtomicBool::new(false);
        let bot = BotId("hello".to_string());
        let error = chat_transcript(&program, &bot, &cancel).expect_err("the fixture fails");
        assert_eq!(error.kind, FailKind::Exit(1));
        assert_eq!(
            error.line,
            "bots: chat --transcript --json exited 1: index locked"
        );
    }

    #[test]
    fn chat_read_of_the_surface_starts_nothing() {
        let dir = test_dir("chat-read-of-the-surface-starts-nothing");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let cancel = AtomicBool::new(false);
        let error = read(&program, Surface::Chat, &cancel).expect_err("the surface names no bot");
        assert_eq!(error.kind, FailKind::Spawn);
        assert_eq!(error.line, "bots-ui: chat --transcript --json needs a bot");
        assert!(!log.exists(), "the fixture was started");
    }

    #[test]
    fn chat_send_writes_the_draft_on_stdin() {
        let dir = test_dir("chat-send-writes-the-draft-on-stdin");
        let log = dir.join("calls.log");
        let program = test_program(&log, "ok");
        let bot = BotId("hello".to_string());
        let outcome = chat_send(&program, &bot, "hello there").expect("the fixture answers");
        assert_eq!(outcome.code, 0);
        assert_eq!(outcome.warning, None);
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let expected = format!(
            "chat --message - --repo {} -- hello",
            program.repo.display()
        );
        assert!(calls.lines().any(|line| line == expected), "{calls}");
        assert!(
            calls
                .lines()
                .any(|line| line == "fixture-chat-stdin hello there"),
            "{calls}"
        );
        assert!(
            calls
                .lines()
                .any(|line| line == "fixture-chat-fds stdout=null"),
            "{calls}"
        );
        let carrying: Vec<&str> = calls
            .lines()
            .filter(|line| line.contains("hello there"))
            .collect();
        assert_eq!(carrying, vec!["fixture-chat-stdin hello there"], "{calls}");
    }

    #[test]
    fn chat_send_routes_each_code() {
        let bot = BotId("hello".to_string());

        let dir = test_dir("chat-send-routes-each-code-park");
        let program = test_program(&dir.join("calls.log"), "chat-park");
        let outcome = chat_send(&program, &bot, "ship it").expect("exit 5 appended a reply");
        assert_eq!(outcome.code, 5);
        assert_eq!(
            outcome.warning,
            Some("This run waits on you: Alt+N opens the next waiting item.".to_string())
        );

        let dir = test_dir("chat-send-routes-each-code-fail");
        let program = test_program(&dir.join("calls.log"), "chat-fail");
        let outcome = chat_send(&program, &bot, "ship it").expect("exit 1 appended a reply");
        assert_eq!(outcome.code, 1);
        assert_eq!(
            outcome.warning,
            Some("bots: chat --message exited 1: executor exited 1".to_string())
        );

        let dir = test_dir("chat-send-routes-each-code-refuse");
        let program = test_program(&dir.join("calls.log"), "chat-refuse-bot-unknown");
        let error = chat_send(&program, &bot, "ship it").expect_err("exit 4 appended nothing");
        assert_eq!(error.kind, FailKind::Exit(4));
        assert_eq!(error.line, "bots: bot-unknown");

        let dir = test_dir("chat-send-routes-each-code-usage");
        let program = test_program(&dir.join("calls.log"), "chat-usage");
        let error = chat_send(&program, &bot, "ship it").expect_err("exit 2 appended nothing");
        assert_eq!(error.kind, FailKind::Exit(2));
        assert_eq!(error.line, "bots: chat: the message is empty");
    }

    /// A send that exits 6 saved its line and queued it behind a bot busy with another run, so it
    /// lands with the CLI's own sentence as its notice rather than a composed exit line.
    #[test]
    fn tx_06_a_waiting_send_lands_with_the_cli_sentence() {
        const SCRIPT: &str = r#"if IFS= read -r line; then :; fi; printf 'bots: hello is busy with another run; your message waits and runs when it is free\n' >&2; exit 6"#;
        let program = Program {
            program: PathBuf::from("bash"),
            leading: strings(&["-c", SCRIPT, "bots"]),
            repo: PathBuf::from("/r"),
            read_timeout: Duration::from_secs(10),
            answer_timeout: Duration::from_secs(30),
        };
        let bot = BotId("hello".to_string());
        let outcome = chat_send(&program, &bot, "ship it").expect("exit 6 saved the line");
        assert_eq!(outcome.code, 6);
        assert_eq!(
            outcome.warning,
            Some(
                "bots: hello is busy with another run; your message waits and runs when it is free"
                    .to_string()
            )
        );
    }

    #[test]
    fn progress_line_never_becomes_the_warning() {
        let only_progress = without_progress("· hello · working…\n");
        assert_eq!(first_line(&only_progress), None);

        let with_failure = without_progress("· hello · working…\nbots: x\n");
        assert_eq!(first_line(&with_failure), Some("bots: x".to_string()));
    }

    #[test]
    fn quarantine_line_is_preferred_over_last_chat_warning() {
        let stderr =
            "bots: could not save last chat: <detail>\nbots: abc123 quarantined: target-mismatch\n";

        assert_eq!(
            cli_line(stderr),
            Some("bots: abc123 quarantined: target-mismatch".to_string())
        );
    }

    #[test]
    fn warning_is_kept_when_no_quarantine_line_exists() {
        let stderr = "bots: could not save last chat: <detail>\n";

        assert_eq!(
            cli_line(stderr),
            Some("bots: could not save last chat: <detail>".to_string())
        );
    }

    /// A watched send hands each new step its stderr names to the caller while the child runs, in
    /// order and once each, so the working line can follow the run.
    #[test]
    fn a_watched_send_reports_each_new_step() {
        let dir = test_dir("a-watched-send-reports-each-new-step");
        let program = test_program(&dir.join("calls.log"), "chat-steps");
        let bot = BotId("hello".to_string());
        let stop = AtomicBool::new(false);
        let mut steps: Vec<String> = Vec::new();
        let outcome = chat_send_watched(
            &program,
            &bot,
            None,
            "hi",
            &stop,
            Duration::from_secs(5),
            &mut |step: &str| steps.push(step.to_string()),
        )
        .expect("the fixture answers");
        assert_eq!(outcome.code, 0);
        assert_eq!(outcome.warning, None);
        assert_eq!(
            steps,
            vec!["working", "starting", "using a tool", "finishing"]
        );
    }

    /// A stop flag sends the child SIGTERM, and a child that ends its run on it exits on its own
    /// with the run recorded as stopped, well before the grace runs out.
    #[test]
    fn a_stop_flag_ends_a_send_that_honours_sigterm() {
        let dir = test_dir("a-stop-flag-ends-a-send-that-honours-sigterm");
        let log = dir.join("calls.log");
        let program = test_program(&log, "chat-stoppable");
        let bot = BotId("hello".to_string());
        let stop = AtomicBool::new(false);
        let started = Instant::now();
        let outcome = chat_send_watched(
            &program,
            &bot,
            None,
            "hi",
            &stop,
            Duration::from_secs(20),
            &mut |_step: &str| stop.store(true, Ordering::Relaxed),
        )
        .expect("a stopped send still appended its reply");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "{:?}",
            started.elapsed()
        );
        assert_eq!(outcome.code, 1);
        assert_eq!(
            outcome.warning.as_deref(),
            Some("bots: chat --message exited 1: hello run 20261125T211404Z-0f1e2d3c stopped")
        );
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        assert!(
            calls.lines().any(|line| line == "fixture-chat-stopped 1"),
            "{calls}"
        );
    }

    /// A child that ignores SIGTERM is killed with its whole group once the grace runs out, so
    /// nothing the send started outlives it.
    #[test]
    fn a_send_that_ignores_sigterm_is_killed_after_the_grace() {
        let dir = test_dir("a-send-that-ignores-sigterm-is-killed-after-the-grace");
        let log = dir.join("calls.log");
        let program = test_program(&log, "chat-unstoppable");
        let bot = BotId("hello".to_string());
        let stop = AtomicBool::new(false);
        let started = Instant::now();
        let outcome = chat_send_watched(
            &program,
            &bot,
            None,
            "hi",
            &stop,
            Duration::from_millis(300),
            &mut |_step: &str| stop.store(true, Ordering::Relaxed),
        )
        .expect("a killed send is still a send that ran");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "{:?}",
            started.elapsed()
        );
        assert_eq!(outcome.code, -1);

        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        let group: i32 = calls
            .lines()
            .find_map(|line| line.strip_prefix("fixture-chat-pgid "))
            .and_then(|rest| rest.split(' ').next())
            .and_then(|pgid| pgid.parse().ok())
            .expect("the fixture logs its process group");
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            // SAFETY: signal 0 only asks whether any process of the group is left.
            let alive = unsafe { libc::kill(-group, 0) } == 0;
            if !alive {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the send's group outlived the kill"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Every step line the send writes while its run works is the screen's to draw, so three of
    /// them and a warning leave the warning alone.
    #[test]
    fn every_step_line_is_dropped_and_a_warning_stays() {
        let stderr = "· hello · working…\n· hello · starting…\n· hello · using a tool…\nbots: x\n";
        assert_eq!(without_progress(stderr), "bots: x");
    }

    /// The executor's audit note on stderr is a diagnostic of a send that went through, so it is
    /// never the warning a notice draws in the failure ink.
    #[test]
    fn tx_00_an_executor_audit_line_is_not_a_warning() {
        let only_audit = without_progress("[executor-audit] child stdout 812 bytes, not echoed\n");
        assert_eq!(first_line(&only_audit), None);

        let with_failure =
            without_progress("[executor-audit] child stdout 812 bytes, not echoed\nbots: x\n");
        assert_eq!(first_line(&with_failure), Some("bots: x".to_string()));
    }

    #[test]
    fn chat_send_drops_the_progress_line() {
        let dir = test_dir("chat-send-drops-the-progress-line");
        let program = test_program(&dir.join("calls.log"), "ok");
        let bot = BotId("hello".to_string());
        let outcome = chat_send(&program, &bot, "ship it").expect("the fixture answers");
        assert_eq!(outcome.code, 0);
        assert_eq!(outcome.warning, None);
    }

    #[test]
    fn chat_send_failure_warning_has_no_progress_line() {
        let dir = test_dir("chat-send-failure-warning-has-no-progress-line");
        let program = test_program(&dir.join("calls.log"), "chat-fail");
        let bot = BotId("hello".to_string());
        let outcome = chat_send(&program, &bot, "ship it").expect("exit 1 appended a reply");
        let warning = outcome.warning.expect("the failure names a line");
        assert!(!warning.contains("working…"), "{warning}");
    }

    /// The executor writes stderr of its own, which the CLI echoes onto the stream a send's warning
    /// is read from. Those lines report on a run that went through, so a clean send carries no
    /// warning at all.
    #[test]
    fn chat_send_ignores_the_executor_s_own_stderr() {
        let dir = test_dir("chat-send-ignores-the-executor-s-own-stderr");
        let program = test_program(&dir.join("calls.log"), "chat-child-stderr");
        let bot = BotId("hello".to_string());
        let outcome = chat_send(&program, &bot, "ship it").expect("the fixture answers");
        assert_eq!(outcome.code, 0);
        assert_eq!(outcome.warning, None);
    }

    /// The CLI's own line stands after the executor's chatter, so the warning is that line and
    /// never one of the chatter lines before it.
    #[test]
    fn chat_send_names_the_cli_line_after_executor_chatter() {
        let dir = test_dir("chat-send-names-the-cli-line-after-executor-chatter");
        let program = test_program(&dir.join("calls.log"), "chat-child-stderr-then-cli");
        let bot = BotId("hello".to_string());
        let outcome = chat_send(&program, &bot, "ship it").expect("the fixture answers");
        assert_eq!(outcome.code, 0);
        assert_eq!(
            outcome.warning,
            Some(
                "bots: warning: could not remove lineage folder runs/20261125T211404Z-0f1e2d3c: EBUSY"
                    .to_string()
            )
        );
    }

    /// A failed send reads the same stream, so its exit line names the CLI's own line when there is
    /// one, and the first line of any kind when the CLI wrote none.
    #[test]
    fn chat_send_failure_names_the_cli_line_after_executor_chatter() {
        let bot = BotId("hello".to_string());

        let dir = test_dir("chat-send-failure-names-the-cli-line");
        let program = test_program(&dir.join("calls.log"), "chat-child-stderr-then-fail");
        let outcome = chat_send(&program, &bot, "ship it").expect("exit 1 appended a reply");
        assert_eq!(outcome.code, 1);
        assert_eq!(
            outcome.warning,
            Some(
                "bots: chat --message exited 1: warning: could not remove lineage folder runs/20261125T211404Z-0f1e2d3c: EBUSY"
                    .to_string()
            )
        );

        let dir = test_dir("chat-send-failure-falls-back-to-the-first-line");
        let program = test_program(&dir.join("calls.log"), "chat-child-stderr-only-fail");
        let outcome = chat_send(&program, &bot, "ship it").expect("exit 1 appended a reply");
        assert_eq!(outcome.code, 1);
        assert_eq!(
            outcome.warning,
            Some(
                "bots: chat --message exited 1: Warning: No project session found with id 'x'; creating a new session with that id."
                    .to_string()
            )
        );
    }

    #[test]
    fn chat_send_outlives_the_read_deadline() {
        let dir = test_dir("chat-send-outlives-the-read-deadline");
        let log = dir.join("calls.log");
        let mut program = test_program(&log, "chat-slow");
        program.read_timeout = Duration::from_secs(1);
        program.answer_timeout = Duration::from_secs(1);
        let bot = BotId("hello".to_string());
        let started = Instant::now();
        let outcome = chat_send(&program, &bot, "ship it").expect("the fixture answers");
        let elapsed = started.elapsed();
        assert_eq!(outcome.code, 0);
        assert!(elapsed >= Duration::from_secs(2), "{elapsed:?}");
        let calls = std::fs::read_to_string(&log).expect("the fixture logs its call");
        assert!(
            calls.lines().any(|line| line == "fixture-chat-done"),
            "{calls}"
        );
    }

    #[test]
    fn chat_send_leaves_no_stderr_file() {
        let dir = test_dir("chat-send-leaves-no-stderr-file");
        let program = test_program(&dir.join("calls.log"), "chat-fail");
        let bot = BotId("hello".to_string());
        let _ = chat_send(&program, &bot, "ship it");
        // Only the file this send made is checked, so another test's send still in flight in
        // this process cannot fail it.
        let own = LAST_CHAT_STDERR
            .with(|last| last.borrow().clone())
            .expect("the send made a stderr file");
        assert!(own.starts_with(std::env::temp_dir()), "{own:?}");
        assert!(!own.exists(), "{own:?} was left behind");
    }

    /// The stderr file has no name in the temp folder while its send runs, so a screen that quits
    /// or dies mid-send, whose send thread never reaches the cleanup, leaves nothing behind. The
    /// steps still arrive and the CLI's line still becomes the warning, both read from the file.
    #[test]
    fn a_send_in_flight_leaves_no_stderr_file_for_a_quit_to_strand() {
        let dir = test_dir("a-send-in-flight-leaves-no-stderr-file");
        let program = test_program(&dir.join("calls.log"), "chat-steps");
        let bot = BotId("hello".to_string());
        let stop = AtomicBool::new(false);
        let mut named_mid_send: Vec<PathBuf> = Vec::new();
        let mut steps = 0;
        let outcome = chat_send_watched(
            &program,
            &bot,
            None,
            "hi",
            &stop,
            Duration::from_secs(5),
            &mut |_step: &str| {
                steps += 1;
                // A step arrives while the child still runs, which is the moment a quit could
                // end the process before the send cleans up after itself.
                let own = LAST_CHAT_STDERR
                    .with(|last| last.borrow().clone())
                    .expect("the send made a stderr file");
                if own.exists() {
                    named_mid_send.push(own);
                }
            },
        )
        .expect("the fixture answers");
        assert_eq!(outcome.code, 0);
        assert_eq!(steps, 4, "every step is still read from the file");
        assert!(
            named_mid_send.is_empty(),
            "{named_mid_send:?} stood in the temp folder while the send ran"
        );
    }

    /// A list payload that omits the version and carries an unknown key still parses, so a newer
    /// bots build's extra field never blanks the picker. A payload with no conversations key
    /// parses as an empty list, so a bot with no conversation still opens its picker.
    #[test]
    fn io_33_chat_list_tolerates_missing_and_unknown_keys() {
        let bot = BotId("hello".to_string());
        let payload = parse_conversations(
            &bot,
            r#"{"botId":"hello","extra":1,"conversations":[{"conversationId":"a"}]}"#,
        )
        .expect("the payload parses");
        match payload {
            Payload::Conversations(list) => {
                assert_eq!(list.len(), 1);
                assert_eq!(list[0].conversation_id, "a");
                assert!(list[0].last_message_at.is_empty());
            }
            other => panic!("expected a conversation list, got {other:?}"),
        }
        // A payload with no conversations key is read as an empty list.
        let empty = parse_conversations(&BotId("hello".to_string()), r#"{"botId":"hello"}"#)
            .expect("the payload parses");
        match empty {
            Payload::Conversations(list) => assert!(list.is_empty(), "{list:?}"),
            other => panic!("expected a conversation list, got {other:?}"),
        }
    }
}
