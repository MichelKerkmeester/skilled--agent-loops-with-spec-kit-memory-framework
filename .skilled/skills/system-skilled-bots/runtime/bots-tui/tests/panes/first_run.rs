// ───────────────────────────────────────────────────────────────────
// MODULE: First Run Pane Tests
// ───────────────────────────────────────────────────────────────────

//! The check page the three list panes draw while the repository holds no bot.

use super::support::*;
use bots_tui::ids::Tab;
use bots_tui::model::StatusPayload;
use bots_tui::state::{Payload, Size, State};
use bots_tui::Options;

/// A status payload from a repository with no bot whose index has not been built.
fn no_bot_status() -> StatusPayload {
    StatusPayload::default()
}

/// A state on one tab whose status read landed and names no bot.
fn first_run_state(cols: u16, rows: u16, tab: Tab) -> State {
    let mut state = State {
        size: Size { cols, rows },
        now: now(),
        active_tab: tab,
        ..State::default()
    };
    land(&mut state, Payload::Status(no_bot_status()));
    state
}

/// The check page names what answered, what is missing and how to install the first bot, on every
/// list tab, so a repository with no bot still says where the reader stands.
#[test]
fn io_30_a_repository_with_no_bot_draws_the_check_page() {
    for tab in [Tab::Activity, Tab::Inbox, Tab::Routines] {
        let state = first_run_state(80, 24, tab);
        let drawn = draw_frame(&state, 80, 24, Options::default());
        let frame = drawn.join("\n");
        assert!(frame.contains("Your AI teammate"), "{tab:?}: {frame}");
        assert!(frame.contains("bots CLI"), "{tab:?}: {frame}");
        assert!(frame.contains("status index"), "{tab:?}: {frame}");
        assert!(frame.contains("not built yet"), "{tab:?}: {frame}");
        assert!(frame.contains("bot none installed"), "{tab:?}: {frame}");
        assert!(
            frame.contains("/bots:create to write the first one"),
            "{tab:?}: {frame}"
        );
    }
}

/// The check page names the one command that sets the repository up.
#[test]
fn fs_09_the_first_run_page_names_bots_setup() {
    for tab in [Tab::Activity, Tab::Inbox, Tab::Routines] {
        let state = first_run_state(80, 24, tab);
        let drawn = draw_frame(&state, 80, 24, Options::default());
        let frame = drawn.join("\n");
        assert!(
            frame.contains("bots setup sets up this repository and its first bot."),
            "{tab:?}: {frame}"
        );
    }
}

/// A repository that lists a bot draws its own pane and never the check page.
#[test]
fn io_30_a_repository_with_a_bot_never_draws_it() {
    let mut state = base(80, 24, Tab::Activity);
    land(&mut state, Payload::Activity(activity_fixture()));
    let drawn = draw_frame(&state, 80, 24, Options::default());
    let frame = drawn.join("\n");
    assert!(!frame.contains("Your AI teammate"), "{frame}");
}

/// The index line says the index is built when the payload names a build time.
#[test]
fn io_30_the_index_line_says_built_when_it_is() {
    let mut state = first_run_state(80, 24, Tab::Activity);
    land(
        &mut state,
        Payload::Status(StatusPayload {
            built_at: Some("2026-11-25T21:13:52.000Z".to_string()),
            ..StatusPayload::default()
        }),
    );
    let drawn = draw_frame(&state, 80, 24, Options::default());
    let frame = drawn.join("\n");
    assert!(frame.contains("status index built"), "{frame}");
    assert!(!frame.contains("not built yet"), "{frame}");
    assert!(!frame.contains("bots status --rebuild"), "{frame}");
}

/// A screen whose status read has not landed draws no check page, so a wait never reads as a miss.
#[test]
fn io_30_no_status_read_draws_no_check_page() {
    let state = State {
        size: Size { cols: 80, rows: 24 },
        now: now(),
        active_tab: Tab::Activity,
        ..State::default()
    };
    let drawn = draw_frame(&state, 80, 24, Options::default());
    let frame = drawn.join("\n");
    assert!(!frame.contains("Your AI teammate"), "{frame}");
}

/// The check page draws no byte at or above 0x80 under the ascii flag.
#[test]
fn io_30_the_check_page_is_ascii_under_the_flag() {
    let ascii = Options {
        ascii: true,
        ..Options::default()
    };
    let state = first_run_state(80, 24, Tab::Activity);
    let drawn = draw_frame(&state, 80, 24, ascii);
    for (y, row) in drawn.iter().enumerate() {
        assert!(
            row.is_ascii(),
            "row {y} draws a byte at or above 0x80: {row:?}"
        );
    }
}
