// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Flow Typing Tests
// ───────────────────────────────────────────────────────────────────

//! The typed line's caret: where a character lands and where the panel draws the cursor.

use super::support::*;
use bots_tui::app::App;
use bots_tui::keys::Key;
use bots_tui::screens;
use bots_tui::Options;
use ratatui::backend::TestBackend;
use ratatui::Terminal;

/// The typed line the open prompt holds.
fn buffer(app: &App<'_, TestBackend>) -> String {
    app.state
        .overlay
        .as_ref()
        .expect("the prompt stays open")
        .buffer
        .clone()
}

/// The caret the typed line holds.
fn caret(app: &App<'_, TestBackend>) -> usize {
    app.state
        .overlay
        .as_ref()
        .expect("the prompt stays open")
        .caret
}

/// Draws the shell at 80x24 and returns the column the cursor sits in.
fn cursor_column(app: &App<'_, TestBackend>) -> u16 {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, &app.state, &Options::default()))
        .expect("the frame draws");
    terminal.backend().cursor_position().x
}

/// A character lands at the caret while a start of line Backspace deletes nothing and End reaches the length.
#[test]
fn ui_20_a_typed_answer_inserts_at_the_caret() {
    flow(
        "ui_20-a-typed-answer-inserts-at-the-caret",
        "ok",
        |app, fx| {
            open(app, DIGEST);
            assert_eq!(press(app, Key::Char('t')), None, "the type key quits not");
            type_text(app, "ac");
            assert_eq!(press(app, Key::Left), None, "the move key quits not");
            type_text(app, "b");
            assert_eq!(buffer(app), "abc");
            assert_eq!(caret(app), 2, "the caret follows the inserted character");

            press(app, Key::Home);
            press(app, Key::Backspace);
            assert_eq!(
                buffer(app),
                "abc",
                "a start of line Backspace keeps the line"
            );
            assert_eq!(caret(app), 0, "a start of line Backspace keeps the caret");

            press(app, Key::End);
            assert_eq!(caret(app), 3, "End reaches the length of the line");

            assert!(app.settle(SETTLE));
            assert_reads_logged(fx);
            let written = answers(fx);
            assert!(written.is_empty(), "{written:?}");
        },
    );
}

/// The drawn cursor follows the caret, so the caret at 3 draws two columns right of the caret at 1.
#[test]
fn ui_20_the_answer_cursor_follows_the_caret() {
    flow(
        "ui_20-the-answer-cursor-follows-the-caret",
        "ok",
        |app, _fx| {
            open(app, HELLO);
            press(app, Key::Char('t'));
            type_text(app, "abc");

            press(app, Key::Home);
            press(app, Key::Right);
            assert_eq!(caret(app), 1);
            let near = cursor_column(app);

            press(app, Key::End);
            assert_eq!(caret(app), 3);
            let far = cursor_column(app);

            assert_eq!(
                far,
                near + 2,
                "the caret at 3 draws two columns right of the caret at 1"
            );
        },
    );
}
