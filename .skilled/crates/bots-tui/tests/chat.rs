// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Tests
// ───────────────────────────────────────────────────────────────────

//! The chat tab: its frames against the approved chat mockups, and the flows behind them.
//! An integration test file is a crate root, so each group names its file under `tests/chat/`.

mod common;
#[path = "chat/flow.rs"]
mod flow;
#[path = "chat/snapshot.rs"]
mod snapshot;
#[path = "chat/support.rs"]
mod support;

use bots_tui::keys::Key;
use bots_tui::model::{StatusPayload, StatusRow};
use bots_tui::state::{
    update, BotId, ChatError, ChatMode, ChatSending, Effect, FailKind, Msg, Palette, Payload, Size,
    Source, State, StatusLine, Surface, Tab,
};
use bots_tui::theme::Theme;
use bots_tui::view;
use bots_tui::Options;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use ratatui::Terminal;

use support::{draw_frame, land, land_chat, now};

/// A status payload listing one bot row per id, in the order given.
fn status_listing(bots: &[&str]) -> StatusPayload {
    StatusPayload {
        rows: bots
            .iter()
            .map(|bot_id| StatusRow {
                kind: "bot".to_string(),
                bot_id: (*bot_id).to_string(),
                ..StatusRow::default()
            })
            .collect(),
        ..StatusPayload::default()
    }
}

/// A state on the chat tab with no bot chosen, so the picker opens on the first listed bot.
fn state_on_chat() -> State {
    let mut state = State {
        size: Size { cols: 80, rows: 24 },
        now: now(),
        active_tab: Tab::Chat,
        ..State::default()
    };
    land(
        &mut state,
        Surface::Status,
        Payload::Status(status_listing(&["alpha", "charlie", "delta"])),
    );
    state
}

/// Draws the whole shell at 80x24 and returns every row's text and every cell's foreground.
fn draw_cells(state: &State) -> (Vec<String>, Vec<Vec<Color>>) {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| view::draw(frame, state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let rows = (0..24u16)
        .map(|y| (0..80u16).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    let fg = (0..24u16)
        .map(|y| (0..80u16).map(|x| buffer[(x, y)].fg).collect())
        .collect();
    (rows, fg)
}

/// A status read that adds a bot above the highlighted one leaves the highlight on its own bot.
#[test]
fn io_06_f107_picker_keeps_the_highlighted_bot_across_a_status_read() {
    let mut state = state_on_chat();
    update(&mut state, Msg::Key(Key::Char('b')));
    assert_eq!(state.chat_view.mode, ChatMode::Picking);
    update(&mut state, Msg::Key(Key::Down));

    land(
        &mut state,
        Surface::Status,
        Payload::Status(status_listing(&["alpha", "bravo", "charlie", "delta"])),
    );

    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.bot, Some(BotId("charlie".to_string())));
}

/// A send stays with the bot it went to, so another bot's conversation draws no sending word and
/// a refusal does not land in that bot's draft.
#[test]
fn io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another() {
    let mut state = State {
        size: Size { cols: 80, rows: 24 },
        now: now(),
        active_tab: Tab::Chat,
        ..State::default()
    };
    land(
        &mut state,
        Surface::Status,
        Payload::Status(status_listing(&["digest", "hello"])),
    );
    state.chat_view.bot = Some(BotId("hello".to_string()));
    land_chat(&mut state, "chat-transcript.json");

    update(&mut state, Msg::Key(Key::Enter));
    for c in "hi".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(
        effects,
        vec![Effect::ChatSend {
            bot: BotId("hello".to_string()),
            text: "hi".to_string(),
        }]
    );

    // The picker's own key sits in the main context, so Esc leaves typing before it opens.
    update(&mut state, Msg::Key(Key::Esc));
    update(&mut state, Msg::Key(Key::Char('b')));
    assert_eq!(state.chat_view.mode, ChatMode::Picking);
    update(&mut state, Msg::Key(Key::Up));
    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.bot, Some(BotId("digest".to_string())));

    land_chat(&mut state, "chat-transcript.json");
    for row in draw_frame(&state, 80, 24) {
        assert!(!row.contains("sending"), "{row}");
        assert!(!row.contains("working"), "{row}");
    }

    let line = "bots: chat --message exited 2: nothing appended".to_string();
    update(
        &mut state,
        Msg::ChatSent {
            bot: BotId("hello".to_string()),
            text: "hi".to_string(),
            outcome: Err(ChatError {
                kind: FailKind::Exit(2),
                line: line.clone(),
            }),
        },
    );
    assert_eq!(state.chat_view.draft, "");
    assert_eq!(
        state.last_error,
        Some(StatusLine {
            source: Source::ChatSend,
            text: line,
        })
    );
}

/// The picker draws a window around the highlighted bot, so a long list keeps it on screen.
#[test]
fn io_06_f112_the_picker_windows_to_the_highlighted_bot() {
    let mut state = State {
        size: Size { cols: 80, rows: 16 },
        now: now(),
        active_tab: Tab::Chat,
        ..State::default()
    };
    let bots: Vec<String> = (1..=12).map(|n| format!("bot{n:02}")).collect();
    let listed: Vec<&str> = bots.iter().map(String::as_str).collect();
    land(
        &mut state,
        Surface::Status,
        Payload::Status(status_listing(&listed)),
    );
    update(&mut state, Msg::Key(Key::Char('b')));
    assert_eq!(state.chat_view.mode, ChatMode::Picking);
    for _ in 0..11 {
        update(&mut state, Msg::Key(Key::Down));
    }
    assert_eq!(
        state.chat_view.picker_selected,
        Some(BotId("bot12".to_string()))
    );

    let rows = draw_frame(&state, 80, 16);
    assert!(
        rows.iter().any(|row| row.contains("\u{203a} bot12")),
        "the highlighted bot is not drawn: {rows:#?}"
    );
    for row in &rows {
        assert!(
            !row.contains("bot01"),
            "the first bot is still drawn: {row}"
        );
    }

    // A body of one row gives its only row to the highlighted bot, so the bot Enter picks is the
    // bot on screen.
    state.size = Size { cols: 24, rows: 8 };
    let rows = draw_frame(&state, 24, 8);
    assert!(
        rows[3].contains("bot12"),
        "a body of one row does not draw the highlighted bot: {:?}",
        rows[3]
    );
    assert!(
        !rows[3].contains("choose a bot"),
        "a body of one row draws the picker title instead of the bot: {:?}",
        rows[3]
    );
}

/// Typing in the composer puts the terminal cursor on the cell after the draft.
#[test]
fn io_06_f110_typing_places_the_cursor_after_the_draft() {
    let mut state = support::base(80, 24);
    land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "zq7".to_string();

    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| view::draw(frame, &state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let rows: Vec<String> = (0..24u16)
        .map(|y| (0..80u16).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    let (row, x0) = rows
        .iter()
        .enumerate()
        .find_map(|(y, text)| text.find("zq7").map(|at| (y, text[..at].chars().count())))
        .expect("the composer draws the draft");
    let cursor = terminal.backend().cursor_position();
    assert_eq!(
        cursor.x,
        u16::try_from(x0 + 3).expect("the column fits a row")
    );
    assert_eq!(
        cursor.y,
        u16::try_from(row).expect("the row fits the screen")
    );

    state.chat_view.draft = String::new();
    terminal
        .draw(|frame| view::draw(frame, &state, &Options::default()))
        .expect("the frame draws");
    let cursor = terminal.backend().cursor_position();
    assert_eq!(cursor.x, u16::try_from(x0).expect("the column fits a row"));
    assert_eq!(
        cursor.y,
        u16::try_from(row).expect("the row fits the screen")
    );
}

/// Draws the whole shell at 80x24 and returns every row's text, the cursor's cell and whether the
/// terminal shows the cursor.
fn draw_cursor(state: &State) -> (Vec<String>, (u16, u16), bool) {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| view::draw(frame, state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    let rows = (0..24u16)
        .map(|y| (0..80u16).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    let cursor = terminal.backend().cursor_position();
    (
        rows,
        (cursor.x, cursor.y),
        terminal.backend().cursor_visible(),
    )
}

/// The terminal cursor follows the chat draft only while typing with no panel open, and is hidden
/// once typing ends, a panel opens or another tab draws.
#[test]
fn ui_01_the_cursor_sits_after_the_draft_only_while_typing() {
    let mut state = support::base(80, 24);
    land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "hi".to_string();

    let (rows, cursor, visible) = draw_cursor(&state);
    let (row, at) = rows
        .iter()
        .enumerate()
        .find_map(|(y, text)| text.find("> hi").map(|at| (y, text[..at].chars().count())))
        .expect("the composer draws the draft");
    assert!(visible, "the cursor is hidden while typing: {rows:#?}");
    assert_eq!(
        cursor.1,
        u16::try_from(row).expect("the row fits the screen"),
        "the cursor is not on the composer row: {rows:#?}"
    );
    assert_eq!(
        cursor.0,
        u16::try_from(at + 4).expect("the column fits a row"),
        "the cursor is not one cell after the draft: {rows:#?}"
    );

    update(&mut state, Msg::Key(Key::Esc));
    assert_ne!(state.chat_view.mode, ChatMode::Typing);
    let (_, _, visible) = draw_cursor(&state);
    assert!(!visible, "the cursor is shown after typing ends");

    state.chat_view.mode = ChatMode::Typing;
    state.palette = Some(Palette::default());
    let (_, _, visible) = draw_cursor(&state);
    assert!(!visible, "the cursor is shown with the palette open");

    state.palette = None;
    state.active_tab = Tab::Activity;
    assert_eq!(state.chat_view.mode, ChatMode::Typing);
    let (_, _, visible) = draw_cursor(&state);
    assert!(!visible, "the cursor is shown on another tab");
}

/// An empty draft in typing mode draws the dim hint that Enter sends, one typed character removes
/// it and a send in flight keeps it away.
#[test]
fn ui_22_an_empty_draft_draws_the_hint_until_a_character_is_typed() {
    let mut state = support::base(80, 24);
    land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = String::new();

    let (rows, fg) = draw_cells(&state);
    let (row, at) = rows
        .iter()
        .enumerate()
        .find_map(|(y, text)| text.find("> Enter sends").map(|at| (y, at)))
        .expect("the composer draws the hint");
    let x = rows[row][..at].chars().count() + 2;
    let dim = Theme::new(&Options::default()).colors().dim;
    assert_eq!(
        fg[row][x], dim,
        "the hint is not drawn dim: {:?}",
        rows[row]
    );

    update(&mut state, Msg::Key(Key::Char('x')));
    let (rows, _) = draw_cells(&state);
    for row in &rows {
        assert!(!row.contains("Enter sends"), "{row}");
    }
    assert!(
        rows.iter().any(|row| row.contains("> x")),
        "the composer does not draw the typed character: {rows:#?}"
    );

    state.chat_view.draft = String::new();
    state.chat_view.sending = Some(ChatSending {
        bot: support::hello(),
        text: "is the release ready?".to_string(),
        removed: 0,
        started_at: support::now(),
    });
    let (rows, _) = draw_cells(&state);
    for row in &rows {
        assert!(!row.contains("Enter sends"), "{row}");
    }
}
