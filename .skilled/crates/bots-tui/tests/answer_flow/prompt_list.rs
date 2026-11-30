// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Flow Prompt List Tests
// ───────────────────────────────────────────────────────────────────

//! The prompt's numbered list, its typed-answer row and its wrap and scroll, checked from the drawn frame and the argv log.

use ratatui::backend::TestBackend;

use super::support::*;
use bots_tui::app::App;
use bots_tui::keys::Key;
use bots_tui::model::InboxItem;
use bots_tui::state::{ItemId, Phase};

/// The id the long-question item carries, so a test can open it by name.
const LONG: &str = "20261125T211404Z-0400aaaa";

/// The 58 words the long question asks, 405 characters in all.
fn long_question() -> String {
    (0..58)
        .map(|index| format!("word{index:02}"))
        .collect::<Vec<String>>()
        .join(" ")
}

/// A review item carrying the long question and the given options.
fn long_item(options: Vec<String>) -> InboxItem {
    InboxItem {
        id: ItemId(LONG.to_string()),
        bot_id: "longq".to_string(),
        kind: None,
        question: long_question(),
        options,
        ..review_item()
    }
}

/// Lands one item in the inbox beside the fixture's own rows.
fn land(app: &mut App<'_, TestBackend>, item: InboxItem) {
    let mut rows = app.state.inbox.rows.clone();
    rows.push(item);
    inject_inbox(app, rows);
}

/// The drawn rows as one text, so a word can be looked for across a wrap.
fn frame_text(drawn: &[String]) -> String {
    drawn.join("\n")
}

/// Enter on no row sends nothing, and a digit picks the row the list shows at that position.
#[test]
fn ui_05_enter_twice_sends_nothing_and_a_digit_picks_the_shown_row() {
    flow("ui-05-enter-twice", "ok", |app, fx| {
        select(app, HELLO);
        press(app, Key::Enter);
        let overlay = app.state.overlay.as_ref().expect("the overlay opens");
        assert_eq!(overlay.item_id, ItemId(HELLO.to_string()));

        assert_eq!(
            press(app, Key::Enter),
            None,
            "the second Enter sends no quit"
        );
        assert_eq!(phase(app), Some(Phase::Idle));
        assert_eq!(app.state.overlay_view.cursor, None);
        assert!(app.settle(SETTLE), "the second Enter sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));

        let drawn = draw(app);
        assert!(drawn[8].starts_with(" │   1. Approve once"), "{}", drawn[8]);
        assert!(drawn[9].starts_with(" │   2. Deny"), "{}", drawn[9]);
        assert!(
            drawn[10].starts_with(" │   3. Type an answer…"),
            "{}",
            drawn[10]
        );
        assert_eq!(
            drawn[22].trim_end(),
            "↑↓ move · 1-9 pick · t type · n deny · y approve once · Esc close"
        );

        assert_eq!(press(app, Key::Char('2')), None, "the digit sends no quit");
        assert!(app.settle(SETTLE), "the digit lands");
        assert_eq!(answers(fx), vec![answer_line(fx, "deny", HELLO, "deny")]);
    });

    flow("ui-05-digit-in-choice", "ok", |app, fx| {
        open(app, DIGEST);
        press(app, Key::Down);
        press(app, Key::Down);
        assert_eq!(app.state.overlay_view.cursor, Some(1));
        let drawn = draw(app);
        assert!(drawn[9].starts_with(" │ ❯ 2. chat"), "{}", drawn[9]);

        press(app, Key::Esc);
        assert_eq!(phase(app), None);
        open(app, DIGEST);
        press(app, Key::Up);
        assert_eq!(app.state.overlay_view.cursor, Some(3));

        assert_eq!(press(app, Key::Char('1')), None, "the digit sends no quit");
        assert!(app.settle(SETTLE), "the digit lands");
        assert_eq!(answers(fx), vec![answer_line(fx, "once", DIGEST, "email")]);
    });
}

/// A choice list ends with the typed-answer row, and t opens it from either shape.
#[test]
fn ui_03_a_choice_list_ends_with_type_an_answer_and_t_sends_a_typed_line_once() {
    flow("ui-03-type-row", "ok", |app, fx| {
        open(app, DIGEST);
        let drawn = draw(app);
        assert!(
            drawn[11].starts_with(" │   4. Type an answer…"),
            "{}",
            drawn[11]
        );
        assert!(drawn[22].contains("t type"), "{}", drawn[22]);
        assert!(!drawn[22].contains("y approve once"), "{}", drawn[22]);

        press(app, Key::Char('t'));
        assert_eq!(phase(app), Some(Phase::Typing));
        type_text(app, "both please");
        press(app, Key::Enter);
        assert!(app.settle(SETTLE), "the typed line lands");
        assert_eq!(
            answers(fx),
            vec![answer_line(fx, "once", DIGEST, "both please")]
        );
    });

    flow("ui-03-type-row-by-cursor", "ok", |app, fx| {
        open(app, DIGEST);
        press(app, Key::Up);
        press(app, Key::Enter);
        assert_eq!(phase(app), Some(Phase::Typing));
        assert!(app.settle(SETTLE), "opening the typed line sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
    });
}

/// A long question with twelve options pages, and the last option is picked from the list.
#[test]
fn ui_04_a_long_question_with_twelve_options_pages_and_picks_the_last_option() {
    flow("ui-04-long-twelve", "ok", |app, fx| {
        let options: Vec<String> = (1..=12).map(|n| format!("option {n}")).collect();
        land(app, long_item(options));
        open(app, LONG);

        let first = draw(app);
        let text = frame_text(&first);
        let question = long_question();
        for word in question.split(' ') {
            assert!(text.contains(word), "{word} is not drawn");
        }
        assert!(!first[3].contains('↑'), "{}", first[3]);
        assert!(first[19].contains('↓'), "{}", first[19]);

        press(app, Key::PageDown);
        let paged = draw(app);
        assert!(paged[3].contains('↑'), "{}", paged[3]);

        press(app, Key::Up);
        press(app, Key::Up);
        press(app, Key::Up);
        assert_eq!(app.state.overlay_view.cursor, Some(11));
        let drawn = draw(app);
        assert!(
            drawn.iter().any(|row| row.contains("❯ 12. option 12")),
            "{drawn:?}"
        );

        press(app, Key::Enter);
        assert!(app.settle(SETTLE), "the pick lands");
        assert_eq!(
            answers(fx),
            vec![answer_line(fx, "once", LONG, "option 12")]
        );
    });
}

/// A 400 character question draws every word at 80 by 24, and a long option wraps over several rows.
#[test]
fn io_01_a_400_character_question_draws_every_word_at_80_by_24_and_long_options_wrap() {
    flow("io-01-long-wrap", "ok", |app, fx| {
        let long_option = format!(
            "the long option {}",
            (0..20)
                .map(|index| format!("tail{index:02}"))
                .collect::<Vec<String>>()
                .join(" ")
        );
        let last = "the last option".to_string();
        land(
            app,
            long_item(vec!["short".to_string(), long_option.clone(), last]),
        );
        open(app, LONG);

        let drawn = draw(app);
        let text = frame_text(&drawn);
        let question = long_question();
        for word in question.split(' ') {
            assert!(text.contains(word), "{word} is not drawn");
        }
        for word in long_option.split(' ') {
            assert!(text.contains(word), "{word} is not drawn");
        }
        for row in &drawn[4..=18] {
            if row.contains("Type an answer…") {
                continue;
            }
            assert!(!row.contains('…'), "{row}");
        }
        let first_tail = drawn
            .iter()
            .position(|row| row.contains("tail00"))
            .expect("the first tail is drawn");
        let last_tail = drawn
            .iter()
            .position(|row| row.contains("tail19"))
            .expect("the last tail is drawn");
        assert_ne!(first_tail, last_tail, "the long option takes one row");

        press(app, Key::Char('3'));
        press(app, Key::Char('3'));
        assert!(app.settle(SETTLE), "the pick lands");
        assert_eq!(
            answers(fx),
            vec![answer_line(fx, "once", LONG, "the last option")]
        );
    });
}
