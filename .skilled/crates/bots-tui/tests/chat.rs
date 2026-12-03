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
use bots_tui::model::{ConversationSummary, StatusPayload, StatusRow};
use bots_tui::screens;
use bots_tui::state::{
    update, BotId, ChatError, ChatMode, ChatSending, Effect, FailKind, Msg, Palette, Payload, Read,
    Size, Source, State, StatusLine, Surface, Tab,
};
use bots_tui::style::Theme;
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
        .draw(|frame| screens::draw(frame, state, &Options::default()))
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
        rows.iter().any(|row| row.contains("\u{276f} bot12")),
        "the highlighted bot is not drawn: {rows:#?}"
    );
    for row in &rows {
        assert!(
            !row.contains("bot01"),
            "the first bot is still drawn: {row}"
        );
    }

    // The shortest frame draws one picker row, and that row is the highlighted bot, so the bot
    // Enter picks is the bot on screen.
    state.size = Size { cols: 24, rows: 8 };
    let rows = draw_frame(&state, 24, 8);
    assert!(
        rows[4].contains("bot12"),
        "the shortest frame does not draw the highlighted bot: {:?}",
        rows[4]
    );
    assert!(
        !rows[4].contains("choose a bot"),
        "the picker row draws the pane title instead of the bot: {:?}",
        rows[4]
    );
}

/// Typing in the composer puts the terminal cursor on the cell after the draft.
#[test]
fn io_06_f110_typing_places_the_cursor_after_the_draft() {
    let mut state = support::base(80, 24);
    land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "zq7".to_string();
    state.chat_view.caret = state.chat_view.draft.chars().count();

    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, &state, &Options::default()))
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
        .draw(|frame| screens::draw(frame, &state, &Options::default()))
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
        .draw(|frame| screens::draw(frame, state, &Options::default()))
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
    state.chat_view.caret = state.chat_view.draft.chars().count();

    let (rows, cursor, visible) = draw_cursor(&state);
    let (row, at) = rows
        .iter()
        .enumerate()
        .find_map(|(y, text)| {
            text.find("\u{276f} hi")
                .map(|at| (y, text[..at].chars().count()))
        })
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
        .find_map(|(y, text)| text.find("\u{276f} Enter sends").map(|at| (y, at)))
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
        rows.iter().any(|row| row.contains("\u{276f} x")),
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

/// A chat tab state at 80x24 whose status lists the bots digest and hello, with no bot chosen.
fn two_bot_state() -> State {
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
    state
}

/// One conversation of the last list read, with its name and the time it was last written to.
fn conversation(name: &str, at: &str) -> ConversationSummary {
    ConversationSummary {
        conversation_id: name.to_string(),
        last_message_at: at.to_string(),
    }
}

/// Lands one bot's conversation list as that bot's newest good read, as the worker's reply does.
fn land_conversations(state: &mut State, bot: &BotId, conversations: Vec<ConversationSummary>) {
    update(
        state,
        Msg::ConversationsListed {
            bot: bot.clone(),
            outcome: Ok(Read {
                payload: Payload::Conversations(conversations),
                warning: None,
            }),
        },
    );
}

/// Opening the picker reads the chosen bot's conversations and draws them under its row, and Enter
/// on one of them chooses that conversation.
#[test]
fn io_33_the_picker_lists_and_picks_a_conversation() {
    let mut state = two_bot_state();
    state.chat_view.bot = Some(BotId("hello".to_string()));

    let effects = update(&mut state, Msg::Key(Key::Char('b')));
    assert_eq!(
        effects,
        vec![Effect::ListConversations {
            bot: BotId("hello".to_string()),
        }]
    );
    land_conversations(
        &mut state,
        &BotId("hello".to_string()),
        vec![
            conversation("standup", "2026-11-25T21:10:00.000Z"),
            conversation("hello", "2026-11-25T21:04:00.000Z"),
        ],
    );

    let rows = draw_frame(&state, 80, 24);
    let hello_row = rows
        .iter()
        .position(|row| row.contains("\u{276f} hello"))
        .expect("the chosen bot's row is drawn");
    assert_eq!(
        rows[hello_row + 1].trim_end(),
        "    standup",
        "the conversation is not drawn under its bot: {rows:#?}"
    );

    update(&mut state, Msg::Key(Key::Down));
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.conversation.as_deref(), Some("standup"));
    assert_eq!(state.chat_view.mode, ChatMode::Main);
    assert!(
        effects.iter().any(|effect| matches!(
            effect,
            Effect::FetchConversation { bot, conversation, .. }
                if *bot == BotId("hello".to_string()) && conversation.as_str() == "standup"
        )),
        "{effects:?}"
    );
}

/// An empty conversation list draws the bot rows alone, and Enter still chooses the bot row it
/// lands on rather than a conversation.
#[test]
fn io_33_an_empty_list_draws_only_the_bots() {
    let mut state = two_bot_state();
    state.chat_view.bot = Some(BotId("hello".to_string()));

    update(&mut state, Msg::Key(Key::Char('b')));
    land_conversations(&mut state, &BotId("hello".to_string()), Vec::new());

    let rows = draw_frame(&state, 80, 24);
    let hello_row = rows
        .iter()
        .position(|row| row.contains("\u{276f} hello"))
        .expect("the chosen bot's row is drawn");
    assert!(
        rows.iter().any(|row| row.trim_end() == "  digest"),
        "the other bot's row is not drawn: {rows:#?}"
    );
    assert!(
        rows[hello_row + 1].trim().is_empty(),
        "a row is drawn under the bot: {rows:#?}"
    );

    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.conversation, None);
    assert_eq!(state.chat_view.mode, ChatMode::Main);
}

/// Enter on a bot row returns the pane to that bot's own conversation, so a name kept over the same
/// bot's row is dropped and that bot's own read is issued in place of the named one.
#[test]
fn io_33_picking_the_bot_row_returns_to_its_own_conversation() {
    let mut state = two_bot_state();
    state.chat_view.bot = Some(BotId("hello".to_string()));
    state.chat_view.conversation = Some("standup".to_string());
    land_conversations(
        &mut state,
        &BotId("hello".to_string()),
        vec![conversation("standup", "2026-11-25T21:10:00.000Z")],
    );

    update(&mut state, Msg::Key(Key::Char('b')));
    assert_eq!(
        state.chat_view.picker_conversation.as_deref(),
        Some("standup"),
        "the picker does not open on the chosen conversation"
    );
    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(
        state.chat_view.picker_selected,
        Some(BotId("hello".to_string())),
        "the highlight is not on the hello row"
    );
    assert!(
        state.chat_view.picker_conversation.is_none(),
        "the highlight still names the conversation above the bot row"
    );

    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.bot, Some(BotId("hello".to_string())));
    assert_eq!(state.chat_view.conversation, None);
    assert_eq!(state.chat_view.mode, ChatMode::Main);
    assert!(
        effects.iter().any(|effect| matches!(
            effect,
            Effect::Fetch {
                surface: Surface::Chat,
                bot: Some(bot),
                ..
            } if *bot == BotId("hello".to_string())
        )),
        "{effects:?}"
    );
}

/// Up on the second row of a two row draft keeps the text and puts the caret at the same column of
/// the row above, and Down puts the caret back at the draft's end.
#[test]
fn ui_18_up_in_a_two_row_draft_moves_the_caret_and_keeps_the_text() {
    let mut state = support::base(80, 24);
    land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "ab\ncd".to_string();
    state.chat_view.caret = state.chat_view.draft.chars().count();
    assert_eq!(state.chat_view.caret, 5);

    let effects = update(&mut state, Msg::Key(Key::Up));
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(state.chat_view.draft, "ab\ncd");
    assert_eq!(state.chat_view.caret, 2);

    let effects = update(&mut state, Msg::Key(Key::Down));
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(state.chat_view.draft, "ab\ncd");
    assert_eq!(state.chat_view.caret, 5);
}

/// Up on the first row of a two row draft recalls the previous sent line, as it does on a draft of
/// one row.
#[test]
fn ui_18_up_on_the_first_row_recalls_history() {
    let mut state = support::base(80, 24);
    land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.history = vec!["old".to_string()];
    state.chat_view.history_index = None;
    state.chat_view.draft = "ab\ncd".to_string();
    state.chat_view.caret = 1;

    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(state.chat_view.draft, "old");
}

/// A caret column past the end of the row above lands on that row's end rather than on the same
/// column of the row below.
#[test]
fn ui_18_a_short_row_takes_the_caret_to_its_end() {
    let mut state = support::base(80, 24);
    land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "a\nlong".to_string();
    state.chat_view.caret = state.chat_view.draft.chars().count();
    assert_eq!(state.chat_view.caret, 6);

    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(state.chat_view.draft, "a\nlong");
    assert_eq!(state.chat_view.caret, 1);
}
