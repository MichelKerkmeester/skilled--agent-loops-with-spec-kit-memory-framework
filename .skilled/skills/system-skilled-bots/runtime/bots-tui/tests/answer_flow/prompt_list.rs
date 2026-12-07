// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Flow Prompt List Tests
// ───────────────────────────────────────────────────────────────────

//! The prompt's numbered list, its typed-answer row and its wrap and scroll, checked from the drawn frame and the argv log.

use ratatui::backend::TestBackend;

use super::support::*;
use bots_tui::app::App;
use bots_tui::ids::ItemId;
use bots_tui::keys::Key;
use bots_tui::model::InboxItem;
use bots_tui::state::{Msg, Phase};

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
        let approve = line_row(&drawn, "    1. Approve once");
        assert_eq!(drawn[approve + 1].trim_end(), "    2. Deny", "{drawn:#?}");
        assert_eq!(
            drawn[approve + 2].trim_end(),
            "    3. Type an answer…",
            "the typed row does not end the decision list: {drawn:#?}"
        );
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
        assert!(app.settle(SETTLE), "the digit lands");
        assert_eq!(answers(fx), vec![answer_line(fx, "deny", HELLO, "deny")]);
    });

    flow("ui-05-digit-in-choice", "ok", |app, fx| {
        open(app, DIGEST);
        press(app, Key::Down);
        press(app, Key::Down);
        assert_eq!(app.state.overlay_view.cursor, Some(1));
        let drawn = draw(app);
        assert!(
            drawn.iter().any(|row| row.trim_end() == "  ❯ 2. chat"),
            "the cursor mark does not stand on the chosen reply: {drawn:#?}"
        );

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

/// A digit on a row the view hides moves the cursor there and sends nothing.
#[test]
fn ui_05_a_digit_on_a_hidden_row_moves_the_cursor_and_sends_nothing() {
    flow("ui-05-digit-hidden", "ok", |app, fx| {
        let options: Vec<String> = (1..=12).map(|n| format!("option {n}")).collect();
        land(app, long_item(options));
        // A body of eighteen rows holds eleven of the panel's lines, so the ninth reply waits
        // below the view and the digit that names it may not send.
        app.handle(Msg::Resize { cols: 80, rows: 18 });
        open(app, LONG);

        assert_eq!(press(app, Key::Char('9')), None, "the digit sends no quit");
        assert!(app.settle(SETTLE), "the digit sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
        assert_eq!(app.state.overlay_view.cursor, Some(8));
        assert_eq!(phase(app), Some(Phase::Idle));

        assert_eq!(
            press(app, Key::Char('9')),
            None,
            "the second digit sends no quit"
        );
        assert!(app.settle(SETTLE), "the second digit lands");
        assert_eq!(answers(fx), vec![answer_line(fx, "once", LONG, "option 9")]);
    });
}

/// A choice list ends with the typed-answer row, and t opens it from either shape.
#[test]
fn ui_03_a_choice_list_ends_with_type_an_answer_and_t_sends_a_typed_line_once() {
    flow("ui-03-type-row", "ok", |app, fx| {
        open(app, DIGEST);
        let drawn = draw(app);
        let typed = line_row(&drawn, "    4. Type an answer…");
        assert_eq!(
            typed,
            line_row(&drawn, "    3. Deny") + 1,
            "the typed row does not end the choice list: {drawn:#?}"
        );
        assert!(drawn[23].contains("t type"), "{}", drawn[23]);
        assert!(!drawn[23].contains("y approve once"), "{}", drawn[23]);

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
        // A frame of fifteen rows holds eleven of the panel's lines, so the list pages.
        app.handle(Msg::Resize { cols: 80, rows: 15 });
        open(app, LONG);
        let (cols, rows) = (80u16, 15u16);
        // The panel's rule is its first row and the row above the status bar is its last one.
        let rule = above_panel(&draw_at(app, cols, rows)).len();
        let floor = rows - 2;

        let first = draw_at(app, cols, rows);
        let text = frame_text(&first);
        let question = long_question();
        for word in question.split(' ') {
            assert!(text.contains(word), "{word} is not drawn");
        }
        assert!(marker_count(&first, '↑').is_none(), "{first:#?}");
        let below = marker_count(&first, '↓').unwrap_or_else(|| panic!("{first:#?}"));
        assert!(below > 0, "the panel counts no hidden row: {first:#?}");
        assert_eq!(
            first
                .iter()
                .position(|row| row.trim_start().starts_with('↓')),
            Some(usize::from(floor)),
            "the marker does not stand on the panel's last row: {first:#?}"
        );

        press(app, Key::PageDown);
        let paged = draw_at(app, cols, rows);
        let above = marker_count(&paged, '↑').unwrap_or_else(|| panic!("{paged:#?}"));
        assert_eq!(
            above, below,
            "the two ends of one page count different rows"
        );
        assert_eq!(
            paged
                .iter()
                .position(|row| row.trim_start().starts_with('↑')),
            Some(rule + 1),
            "the marker does not stand under the rule: {paged:#?}"
        );
        assert!(marker_count(&paged, '↓').is_none(), "{paged:#?}");

        press(app, Key::PageUp);
        assert_eq!(app.state.overlay_view.top, 0);
        let back = draw_at(app, cols, rows);
        assert_eq!(marker_count(&back, '↓'), Some(below), "{back:#?}");
        assert!(marker_count(&back, '↑').is_none(), "{back:#?}");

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

/// Enter on a row only partly in view pages toward it and sends nothing.
#[test]
fn ui_04_enter_on_a_partly_shown_row_pages_and_sends_nothing() {
    flow("ui-04-partly-shown", "ok", |app, fx| {
        let long_option = format!(
            "the long option {}",
            (0..20)
                .map(|index| format!("tail{index:02}"))
                .collect::<Vec<String>>()
                .join(" ")
        );
        let mut options: Vec<String> = (1..=12).map(|n| format!("option {n}")).collect();
        options[4] = long_option;
        land(app, long_item(options));
        // A frame of fifteen rows ends inside the wrapped option, so the row the cursor lands on
        // is only partly shown and Enter may not send it.
        app.handle(Msg::Resize { cols: 80, rows: 15 });
        open(app, LONG);

        for _ in 0..5 {
            press(app, Key::Down);
        }
        assert_eq!(app.state.overlay_view.cursor, Some(4));
        press(app, Key::PageUp);
        assert_eq!(
            app.state.overlay_view.cursor,
            Some(4),
            "the page keeps a row it still partly shows"
        );

        let top = app.state.overlay_view.top;
        assert_eq!(press(app, Key::Enter), None, "the Enter sends no quit");
        assert!(app.settle(SETTLE), "the Enter sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
        assert_ne!(
            app.state.overlay_view.top, top,
            "the view pages toward the row"
        );
    });
}

/// Paging a cursor's row out of view drops the cursor, and Enter then sends nothing.
#[test]
fn ui_04_paging_a_cursor_row_out_of_view_drops_the_cursor() {
    flow("ui-04-page-drops-cursor", "ok", |app, fx| {
        let options: Vec<String> = (1..=13).map(|n| format!("option {n}")).collect();
        land(app, long_item(options));
        // A body of eighteen rows pages past the first reply in one press, so the cursor's row
        // leaves the view and the key that would send it lets go.
        app.handle(Msg::Resize { cols: 80, rows: 18 });
        open(app, LONG);

        press(app, Key::Down);
        assert_eq!(app.state.overlay_view.cursor, Some(0));
        for _ in 0..3 {
            if app.state.overlay_view.cursor.is_none() {
                break;
            }
            press(app, Key::PageDown);
        }
        assert_eq!(app.state.overlay_view.cursor, None);

        assert_eq!(press(app, Key::Enter), None, "the Enter sends no quit");
        assert!(app.settle(SETTLE), "the Enter sends nothing");
        assert!(answers(fx).is_empty(), "{:?}", answers(fx));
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
