// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Tests
// ───────────────────────────────────────────────────────────────────

//! The chat tab: its frames against the approved chat mockups, and the flows behind them.
//! An integration test file is a crate root, so each group names its file under `tests/chat/`.

mod common;
#[path = "chat/flow.rs"]
mod flow;
#[path = "chat/identity.rs"]
mod identity;
#[path = "chat/snapshot.rs"]
mod snapshot;
#[path = "chat/support.rs"]
mod support;

use bots_tui::components::pane_frame::Composer;
use bots_tui::ids::{BotId, Surface, Tab};
use bots_tui::keys::Key;
use bots_tui::layout::chat::chat_notice;
use bots_tui::layout::chat::ChatLine;
use bots_tui::layout::frame::body_rect;
use bots_tui::model::{ConversationSummary, Message, Role, StatusPayload, StatusRow, Transcript};
use bots_tui::screens;
use bots_tui::screens::chat::chat_pane;
use bots_tui::state::{
    ChatError, ChatMode, ChatSending, Effect, FailKind, Msg, NoticeKey, Palette, Payload, Read,
    Size, Source, State, StatusLine,
};
use bots_tui::style::look::{Look, Tier};
use bots_tui::style::sheet::SHEET;
use bots_tui::style::Theme;
use bots_tui::update::update;
use bots_tui::Options;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Terminal;
use unicode_width::UnicodeWidthStr;

use support::{draw_frame, land, land_chat, now};

// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Redesign Fixtures
// ───────────────────────────────────────────────────────────────────

/// One message of a chat fixture, written at the fixture instant by the name a case gives it.
fn message(role: Role, text: &str, by: &str) -> Message {
    Message {
        id: format!("m-{by}-{}", text.len()),
        bot_id: support::HELLO.to_string(),
        role,
        text: text.to_string(),
        at: support::NOW.to_string(),
        run_id: None,
        by: by.to_string(),
    }
}

/// The operator's question and the reply it got, both written at the fixture instant, so every
/// turn of the conversation is under a minute old and reads `now`.
fn fresh_transcript() -> Transcript {
    Transcript {
        version: 1,
        conversation_id: support::HELLO.to_string(),
        messages: vec![
            message(Role::Human, "what changed on main since yesterday?", "ada"),
            message(
                Role::Bot,
                "Three merges: the lint fix, the changelog and the CI cache bump.",
                "bot",
            ),
        ],
    }
}

/// A chat state at one terminal size, with the status and inbox fixtures landed and the given
/// transcript on the chat surface.
fn chat_state_at(cols: u16, rows: u16, transcript: Transcript) -> State {
    let mut state = support::base(cols, rows);
    land(&mut state, Surface::Chat, Payload::Chat(transcript));
    state
}

/// The words of one drawn line, so a case reads the row the pane drew.
fn words(line: &Line<'static>) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

/// The pane's own lines at one look, which is where a case reads the turn it is about.
fn body_lines(state: &State, look: &Look) -> Vec<Line<'static>> {
    chat_pane(state, look, body_rect(state)).0.lines
}

/// The first line of the operator's turn, as the pane draws it behind its bar.
fn turn_line(state: &State, look: &Look) -> Line<'static> {
    body_lines(state, look)
        .into_iter()
        .find(|line| words(line).starts_with("\u{258e} "))
        .expect("the operator's turn is drawn")
}

/// One drawn line in a row of its own, so a case can read its cells and their weights.
fn drawn_line(line: Line<'static>, width: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, 1)).expect("the test terminal opens");
    terminal
        .draw(|frame| frame.render_widget(Paragraph::new(line), frame.area()))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// The composer one chat frame draws, read for its rules and its row.
fn composer_at(state: &State, look: &Look) -> Composer {
    chat_pane(state, look, body_rect(state))
        .1
        .expect("the pane keeps a composer")
}

/// A conversation of ten short turns.
fn ten_turns() -> Transcript {
    short_turns(10)
}

/// A conversation of `count` short turns, so a test can pick a length that fills its window.
fn short_turns(count: usize) -> Transcript {
    let messages = (1..=count)
        .map(|index| {
            let role = if index % 2 == 1 {
                Role::Human
            } else {
                Role::Bot
            };
            let by = if index % 2 == 1 { "ada" } else { "bot" };
            message(role, &format!("msg-{index:02}"), by)
        })
        .collect();
    Transcript {
        version: 1,
        conversation_id: support::HELLO.to_string(),
        messages,
    }
}

/// The row the input frame's top edge draws, which names the bot after its corner.
fn top_rule_row(frame: &[String]) -> usize {
    let head = format!("\u{256d}\u{2500} {} ", support::HELLO);
    frame
        .iter()
        .position(|row| support::inner(row).starts_with(&head))
        .expect("the input frame's top edge is drawn")
}

/// The last row above the composer's block that draws something inside the pane, which is the
/// newest turn's facts line wherever the transcript is anchored. The row above the rule names the
/// ask when a body folds one, so that row is stepped over first.
fn newest_turn_row(state: &State, frame: &[String]) -> usize {
    let mut stop = top_rule_row(frame);
    if frame[stop - 1].contains("asks:") {
        stop -= 1;
    }
    (0..stop)
        .rev()
        .find(|row| !pane_row(state, frame, *row).trim().is_empty())
        .expect("a turn is drawn")
}

/// The cells of one frame row that stand inside the pane, past the bots sidebar and its divider,
/// with the trailing blanks taken off. A case reads the pane's own row rather than the column
/// beside it.
fn pane_row(state: &State, frame: &[String], row: usize) -> String {
    let start = usize::from(body_rect(state).x);
    let cells: String = frame[row].chars().skip(start).collect();
    support::inner(&cells)
}

/// The operator's turn is plain text on the page at every tier and under mono: no cell of the
/// turn carries a background, so the bar alone names it. A band that came back at a rich
/// tier would pass a case that read the words alone.
#[test]
fn vr_09_operator_turn_is_plain_text_on_the_page() {
    let state = chat_state_at(80, 24, fresh_transcript());
    for (tier, mono) in [(Tier::Rgb, false), (Tier::C256, false), (Tier::C256, true)] {
        let look = Look::new(&SHEET, tier, mono, false);
        let cells = drawn_line(turn_line(&state, &look), 80);
        for cell in 0..80u16 {
            assert!(
                cells[(cell, 0)].bg == Color::Reset,
                "the turn draws a background at {cell} at {tier:?} with mono {mono}"
            );
        }
    }
}

/// The line under a reply is its facts line alone: the bot, the separator and an age, in the muted
/// ink. A facts line that grew a clock time or a month would read differently on two days of one
/// conversation, and one that lost its ink would stop telling a reply from the facts it carries.
#[test]
fn vr_09_reply_metadata_is_one_muted_line_after_the_text() {
    let state = chat_state_at(80, 24, fresh_transcript());
    let look = Look::new(&SHEET, Tier::C256, false, false);
    let lines = body_lines(&state, &look);
    let reply = lines
        .iter()
        .position(|line| words(line).starts_with("\u{25cf} "))
        .expect("the reply is drawn");
    let facts = lines.get(reply + 1).expect("the reply keeps a facts line");
    let separator = look.glyph(|glyphs| glyphs.separator);
    let drawn = words(facts);
    assert_eq!(drawn.trim(), format!("{} {separator} now", support::HELLO));
    // The transcript stands on the page, so a facts line takes the page's muted ink and no fill.
    assert_eq!(
        facts.style,
        look.role(|roles| roles.hint),
        "the facts line takes the muted ink"
    );
    assert!(
        !drawn.contains(':'),
        "the facts line names a clock time: {drawn:?}"
    );
    for month in [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ] {
        assert!(
            !drawn.contains(month),
            "the facts line names the month {month}: {drawn:?}"
        );
    }
}

/// The composer's prompt takes the typing weight while a draft is written and the resting weight
/// when it is not, and the frame keeps one role in both. A prompt that stayed bold once the draft
/// was sent would read as a line still being written, and a frame that took the typing weight
/// would redraw while the text inside it changed. The prompt stands two cells in, past the frame's
/// side and the blank inside it.
#[test]
fn vr_09_composer_mark_turns_bold_while_typing() {
    let look = Look::new(&SHEET, Tier::C256, false, false);
    let rule = look.role(|roles| roles.composer_frame);
    let hint = look.role(|roles| roles.hint);
    let typing = look.role(|roles| roles.composer_rule_typing);

    let mut state = chat_state_at(80, 24, fresh_transcript());
    let at_rest = composer_at(&state, &look);
    let mark = drawn_line(at_rest.lines[0].clone(), 80);
    assert_eq!(
        mark[(2, 0)].modifier,
        hint.add_modifier,
        "the prompt at rest takes no muted weight"
    );
    assert!(
        !mark[(2, 0)].modifier.contains(Modifier::BOLD),
        "the prompt draws bold at rest"
    );
    for drawn in [
        at_rest.top.clone().expect("the top rule draws"),
        at_rest.bottom.clone().expect("the bottom rule draws"),
    ] {
        assert_eq!(
            drawn_line(drawn, 80)[(0, 0)].modifier,
            rule.add_modifier,
            "a resting rule takes the typing weight"
        );
    }

    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "zq7".to_string();
    state.chat_view.caret = 3;
    let writing = composer_at(&state, &look);
    let mark = drawn_line(writing.lines[0].clone(), 80);
    assert_eq!(
        mark[(2, 0)].modifier,
        typing.add_modifier,
        "the prompt takes no typing weight while a draft is written"
    );
    assert!(
        mark[(2, 0)].modifier.contains(Modifier::BOLD),
        "the prompt draws no bold while a draft is written"
    );
    for drawn in [
        writing.top.clone().expect("the top rule draws"),
        writing.bottom.clone().expect("the bottom rule draws"),
    ] {
        assert_eq!(
            drawn_line(drawn, 80)[(0, 0)].modifier,
            rule.add_modifier,
            "a rule turns bold while a draft is written"
        );
    }
}

/// A body of eight rows gives the composer one bare row and a body of nine gives it the two rules
/// as well. A rule drawn one row early costs the transcript the row the design spent on the newest
/// turn, and a bare row drawn one row late costs the transcript its last two rows for nothing.
#[test]
fn vr_09_composer_is_one_bare_row_under_nine_body_rows() {
    let look = Look::new(&SHEET, Tier::C256, false, false);

    let short = chat_state_at(80, 12, fresh_transcript());
    assert_eq!(short.body_rows(), 8, "80x12 leaves a body of eight rows");
    let composer = composer_at(&short, &look);
    assert!(
        composer.top.is_none(),
        "the short composer draws a top rule"
    );
    assert!(
        composer.bottom.is_none(),
        "the short composer draws a bottom rule"
    );
    assert_eq!(
        composer.lines.len(),
        1,
        "the short composer takes more than its one row"
    );

    let tall = chat_state_at(80, 13, fresh_transcript());
    assert_eq!(tall.body_rows(), 9, "80x13 leaves a body of nine rows");
    let composer = composer_at(&tall, &look);
    assert!(
        composer.top.is_some(),
        "the tall composer draws no top rule"
    );
    assert!(
        composer.bottom.is_some(),
        "the tall composer draws no bottom rule"
    );
    assert_eq!(
        composer.lines.len(),
        1,
        "the tall composer takes more than its one row"
    );
}

/// The folded ask stands on the row above the composer's top rule beside the sidebar in a body of
/// 28 rows or more. A narrower body hands the same sentence to the status row, so one ask is never
/// said twice and never arrives cut in half.
#[test]
fn vr_09_folded_ask_draws_from_28_body_rows() {
    let state = chat_state_at(140, 39, fresh_transcript());
    assert_eq!(state.body_rows(), 35, "140x39 leaves a body of 35 rows");
    let drawn = draw_frame(&state, 140, 39);
    assert!(
        drawn[2].contains('\u{2502}'),
        "the sidebar is not drawn beside the pane: {:?}",
        drawn[2]
    );
    let above = &drawn[top_rule_row(&drawn) - 1];
    assert!(
        above.contains("asks:"),
        "the folded ask is not drawn above the rule: {above:?}"
    );
    assert!(
        above.contains("Alt+2"),
        "the folded ask names no key: {above:?}"
    );

    let state = chat_state_at(46, 35, fresh_transcript());
    assert_eq!(state.body_rows(), 31, "46x35 leaves a body of 31 rows");
    let drawn = draw_frame(&state, 46, 35);
    for row in &drawn {
        assert!(
            !row.contains("asks:"),
            "a body beside no sidebar folds the ask: {row:?}"
        );
    }
    // The tab strip counts what waits on the Inbox tab, so a body that folds no ask still says it.
    assert!(
        drawn[0].contains("2 (2)"),
        "the tab strip counts no waiting item: {:?}",
        drawn[0]
    );
}

/// Every body keeps its newest turn above the input, a desktop one as much as a phone one, so the
/// conversation meets the place the reader types and the air stands above the first turn. A window
/// that fills up keeps that same bottom edge.
#[test]
fn vr_09_newest_turn_meets_the_input_at_every_size() {
    let caption_of = |frame: &[String]| {
        frame
            .iter()
            .position(|row| row.contains("messages"))
            .expect("the caption is drawn")
    };

    for (cols, rows) in [(140u16, 40u16), (80u16, 24u16), (46u16, 36u16)] {
        let state = chat_state_at(cols, rows, fresh_transcript());
        let drawn = draw_frame(&state, cols, rows);
        let caption = caption_of(&drawn);
        assert!(
            pane_row(&state, &drawn, caption + 1).is_empty(),
            "a body of {cols}x{rows} starts its transcript at the top: {:?}",
            drawn[caption + 1]
        );
        assert_eq!(
            pane_row(&state, &drawn, newest_turn_row(&state, &drawn)).trim(),
            format!("{} \u{b7} now", support::HELLO),
            "the newest facts line is not the last turn row at {cols}x{rows}"
        );
    }

    let state = chat_state_at(140, 40, short_turns(14));
    let drawn = draw_frame(&state, 140, 40);
    assert_eq!(
        pane_row(&state, &drawn, newest_turn_row(&state, &drawn)).trim(),
        format!("{} \u{b7} now", support::HELLO),
        "the newest facts line is not the last row above the ask"
    );
}

/// A conversation of turns at four different heights, so a desktop window that cannot hold it
/// drops whole turns and its last cut lands short of the rows it has to draw in.
fn turns_of_different_heights() -> Transcript {
    let messages = vec![
        message(Role::Human, "what changed on main since yesterday?", "ada"),
        message(
            Role::Bot,
            "Three merges: the lint fix, the changelog and the CI cache bump.",
            "bot",
        ),
        message(
            Role::Human,
            "did the cache bump land\nbefore the changelog?\nI want the release note\nin the right order.\nand the digest names the\nlint fix first either way",
            "ada",
        ),
        message(Role::Bot, "It landed first.", "bot"),
        message(
            Role::Human,
            "then tag 1.4.0 tonight,\nand leave 1.3.9 alone\nuntil the digest runs.\nNo hurry on the notes:\nthe release can wait\na day if it must,\nand the changelog can\nfollow it tomorrow.",
            "ada",
        ),
        message(Role::Bot, "Noted.", "bot"),
    ];
    Transcript {
        version: 1,
        conversation_id: support::HELLO.to_string(),
        messages,
    }
}

/// A desktop window that cannot hold the whole conversation ends on the newest turn, not on a blank
/// row: the rows its last whole-turn cut left over stand above its lines. A window scrolled up
/// spends its last row on the marker that jumps back down, and a conversation that fits whole
/// keeps its empty rows under its lines. The turns here stand at four heights, so the cut lands
/// short of the rows the window has and a case that read the last turn drawn would miss the air.
#[test]
fn vr_09_a_desktop_window_that_cannot_hold_the_conversation_ends_on_its_last_row() {
    let state = chat_state_at(100, 30, turns_of_different_heights());
    let drawn = draw_frame(&state, 100, 30);
    assert!(
        drawn.iter().any(|row| row.contains("lines above")),
        "the window holds the whole conversation, so its cut leaves no air: {drawn:#?}"
    );
    let rule = top_rule_row(&drawn);
    // The pane keeps one blank row between the transcript's lines and the composer's rule.
    assert_eq!(
        pane_row(&state, &drawn, rule - 1).trim(),
        "",
        "the row above the composer's rule is not the pane's blank: {drawn:#?}"
    );
    assert_eq!(
        pane_row(&state, &drawn, rule - 2).trim(),
        format!("{} \u{b7} now", support::HELLO),
        "the newest facts line is not the transcript's last row: {drawn:#?}"
    );

    let mut scrolled = chat_state_at(100, 30, turns_of_different_heights());
    update(&mut scrolled, Msg::Key(Key::Up));
    assert!(
        scrolled.chat_view.scroll_from_bottom > 0,
        "the window did not scroll"
    );
    let drawn = draw_frame(&scrolled, 100, 30);
    let rule = top_rule_row(&drawn);
    assert!(
        drawn.iter().any(|row| row.contains("Jump to bottom")),
        "the scrolled window draws no jump marker: {drawn:#?}"
    );
    assert!(
        pane_row(&scrolled, &drawn, rule - 2).contains("Jump to bottom"),
        "the jump marker is not the transcript's last row: {drawn:#?}"
    );
}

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

    // The picker's own key sits in the main context, so typing is left before it opens. Esc
    // would stop the send that is out, so Ctrl+C leaves instead.
    update(&mut state, Msg::Key(Key::Ctrl('c')));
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
            conversation: None,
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
            text: format!("hello: not sent: hi: {line}"),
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

    // The shortest frame still draws the highlighted bot, so the bot Enter picks is the bot on
    // screen, and the pane's title stays on its rule rather than taking a picker row.
    state.size = Size { cols: 24, rows: 8 };
    let rows = draw_frame(&state, 24, 8);
    assert!(
        rows.iter().any(|row| row.contains("\u{276f} bot12")),
        "the shortest frame does not draw the highlighted bot: {rows:#?}"
    );
    assert!(
        rows[1].contains("choose a bot")
            && !rows[2..].iter().any(|row| row.contains("choose a bot")),
        "the picker's title leaves its rule: {rows:#?}"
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

/// An empty draft in typing mode draws the dim hint that names the bot one blank cell past the
/// prompt, because the caret holds the cell between them. One typed character removes the hint and
/// a send in flight keeps it away.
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
        .find_map(|(y, text)| text.find("\u{276f}   Message hello").map(|at| (y, at)))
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
        assert!(!row.contains("Message hello"), "{row}");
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
        assert!(!row.contains("Message hello"), "{row}");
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
        ..ConversationSummary::default()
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
        support::in_pane(&rows[hello_row + 1]),
        "     standup",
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
        rows.iter().any(|row| support::in_pane(row) == "   digest"),
        "the other bot's row is not drawn: {rows:#?}"
    );
    assert!(
        support::in_pane(&rows[hello_row + 1]).trim().is_empty(),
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

/// A chat state typing the given draft with the caret at the given character.
fn typing(draft: &str, caret: usize) -> State {
    let mut state = support::base(80, 24);
    land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = draft.to_string();
    state.chat_view.caret = caret;
    state
}

/// Ctrl+W takes the word before the caret, Alt+B steps back one word and Ctrl+K takes the rest of
/// the line, as a shell edits its line. Ctrl+W's word runs to white space, so punctuation goes
/// with it.
#[test]
fn tx_02_word_and_line_deletes_edit_the_draft_like_a_shell() {
    let mut state = typing("run a.b", 7);
    update(&mut state, Msg::Key(Key::Ctrl('w')));
    assert_eq!(state.chat_view.draft, "run ");

    let mut state = typing("run the report", 14);

    assert!(update(&mut state, Msg::Key(Key::Ctrl('w'))).is_empty());
    assert_eq!(state.chat_view.draft, "run the ");
    assert_eq!(state.chat_view.caret, 8);

    update(&mut state, Msg::Key(Key::Alt('b')));
    assert_eq!(state.chat_view.caret, 4);
    update(&mut state, Msg::Key(Key::Ctrl('k')));
    assert_eq!(state.chat_view.draft, "run ");
    assert_eq!(state.chat_view.caret, 4);

    // Ctrl+A and Ctrl+E reach the line ends, and Alt+F steps forward over one word.
    update(&mut state, Msg::Key(Key::Ctrl('a')));
    assert_eq!(state.chat_view.caret, 0);
    update(&mut state, Msg::Key(Key::Alt('f')));
    assert_eq!(state.chat_view.caret, 3);
    update(&mut state, Msg::Key(Key::Ctrl('e')));
    assert_eq!(state.chat_view.caret, 4);
}

/// Ctrl+Y puts back what Ctrl+K or Ctrl+W took, and Alt+D takes the word after the caret without
/// keeping it, so Ctrl+Y still puts back the earlier text.
#[test]
fn tx_02_put_back_and_next_word_delete() {
    let mut state = typing("run the report", 3);
    update(&mut state, Msg::Key(Key::Ctrl('k')));
    assert_eq!(state.chat_view.draft, "run");
    update(&mut state, Msg::Key(Key::Ctrl('y')));
    assert_eq!(state.chat_view.draft, "run the report");
    assert_eq!(state.chat_view.caret, 14);

    let mut state = typing("run the report", 14);
    update(&mut state, Msg::Key(Key::Ctrl('w')));
    assert_eq!(state.chat_view.draft, "run the ");
    update(&mut state, Msg::Key(Key::Ctrl('y')));
    assert_eq!(state.chat_view.draft, "run the report");

    let mut state = typing("run the report", 3);
    update(&mut state, Msg::Key(Key::Ctrl('k')));
    update(&mut state, Msg::Key(Key::Ctrl('a')));
    update(&mut state, Msg::Key(Key::Alt('d')));
    assert_eq!(state.chat_view.draft, "");
    update(&mut state, Msg::Key(Key::Ctrl('y')));
    assert_eq!(state.chat_view.draft, " the report");

    let mut state = typing("run the report", 8);
    update(&mut state, Msg::Key(Key::Alt('d')));
    assert_eq!(state.chat_view.draft, "run the ");
    assert_eq!(state.chat_view.caret, 8);
}

/// With Option not sent as Meta, macOS sends Option+B and Option+F as the characters ∫ and ƒ, and
/// they land in the draft as text. Ctrl+U still clears the draft.
#[test]
fn tx_02_option_characters_are_text_and_ctrl_u_still_clears() {
    let mut state = typing("run", 3);
    update(&mut state, Msg::Key(Key::Char('∫')));
    update(&mut state, Msg::Key(Key::Char('ƒ')));
    assert_eq!(state.chat_view.draft, "run∫ƒ");
    assert_eq!(state.chat_view.caret, 5);

    update(&mut state, Msg::Key(Key::Ctrl('u')));
    assert_eq!(state.chat_view.draft, "");
    assert_eq!(state.chat_view.caret, 0);
}

/// Shift+Enter and Alt+Enter add a line feed while a chat draft is typed, and a backslash before
/// Enter becomes one in every terminal. Ctrl+J still adds one.
#[test]
fn tx_11_modified_enter_and_backslash_enter_add_a_line_feed() {
    for key in [Key::ShiftEnter, Key::AltEnter, Key::Ctrl('j')] {
        let mut state = typing("a", 1);
        let effects = update(&mut state, Msg::Key(key));
        assert!(effects.is_empty(), "{key:?} sent: {effects:?}");
        assert_eq!(state.chat_view.draft, "a\n", "{key:?}");
        assert_eq!(state.chat_view.caret, 2, "{key:?}");
    }

    let mut state = typing("a\\", 2);
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(state.chat_view.draft, "a\n");
    assert_eq!(state.chat_view.caret, 2);

    // The backslash counts where it stands just before the caret, not at the draft's end.
    let mut state = typing("a\\b", 2);
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(state.chat_view.draft, "a\nb");
    assert_eq!(state.chat_view.caret, 2);
}

/// A backslash that is not just before the caret leaves Enter sending, and outside a chat draft a
/// modified Enter is the plain Enter a terminal without the modifier sends.
#[test]
fn tx_11_enter_still_sends_without_a_backslash_and_elsewhere() {
    let mut state = typing("a\\ ", 3);
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::ChatSend { .. })),
        "{effects:?}"
    );

    // In the picker Shift+Enter keeps the highlighted bot, as Enter does. The picker lists bots, so
    // Enter leaves it, and a Shift+Enter that did nothing would stay behind.
    let mut plain = state_on_chat();
    update(&mut plain, Msg::Key(Key::Char('b')));
    assert_eq!(plain.chat_view.mode, ChatMode::Picking);
    let mut shifted = plain.clone();
    let enter = update(&mut plain, Msg::Key(Key::Enter));
    let shift = update(&mut shifted, Msg::Key(Key::ShiftEnter));
    assert_eq!(plain.chat_view.mode, ChatMode::Main);
    assert!(plain.chat_view.bot.is_some());
    assert_eq!(shift, enter);
    assert_eq!(shifted.chat_view.mode, plain.chat_view.mode);
    assert_eq!(shifted.chat_view.bot, plain.chat_view.bot);
}

/// The row of a drawn frame that holds the input frame's top edge, the one that names the bot.
fn composer_top_rule(frame: &[String]) -> String {
    frame
        .iter()
        .rev()
        .find(|row| row.contains("╭─ hello "))
        .cloned()
        .unwrap_or_else(|| panic!("no input frame names the bot: {frame:#?}"))
}

/// Ctrl+S sets the draft aside and draws the stash mark in the composer's top rule, and a second
/// Ctrl+S puts the text back and drops the mark.
#[test]
fn tx_13_ctrl_s_stashes_the_draft_and_brings_it_back() {
    let mut state = typing("run the report", 14);
    state.chat_view.bot = Some(BotId("hello".into()));
    let before = composer_top_rule(&draw_frame(&state, 80, 24));
    assert!(!before.contains("stash"), "{before}");

    assert!(update(&mut state, Msg::Key(Key::Ctrl('s'))).is_empty());
    assert_eq!(state.chat_view.draft, "");
    assert_eq!(state.chat_view.caret, 0);
    assert_eq!(state.chat_view.stash, "run the report");
    let stashed = composer_top_rule(&draw_frame(&state, 80, 24));
    assert!(stashed.trim_end().ends_with(" stash ─╮"), "{stashed}");

    update(&mut state, Msg::Key(Key::Ctrl('s')));
    assert_eq!(state.chat_view.draft, "run the report");
    assert_eq!(state.chat_view.caret, 14);
    assert_eq!(state.chat_view.stash, "");
    let back = composer_top_rule(&draw_frame(&state, 80, 24));
    assert!(!back.contains("stash"), "{back}");
}

/// With a stash and a draft Ctrl+S swaps the two, and with neither it leaves the composer empty and
/// draws no mark.
#[test]
fn tx_13_ctrl_s_swaps_a_draft_with_the_stash_and_ignores_an_empty_pair() {
    let mut state = typing("second", 6);
    state.chat_view.stash = "first".to_string();
    update(&mut state, Msg::Key(Key::Ctrl('s')));
    assert_eq!(state.chat_view.draft, "first");
    assert_eq!(state.chat_view.caret, 5);
    assert_eq!(state.chat_view.stash, "second");

    let mut state = typing("", 0);
    state.chat_view.bot = Some(BotId("hello".into()));
    update(&mut state, Msg::Key(Key::Ctrl('s')));
    assert_eq!(state.chat_view.draft, "");
    assert_eq!(state.chat_view.stash, "");
    let rule = composer_top_rule(&draw_frame(&state, 80, 24));
    assert!(!rule.contains("stash"), "{rule}");
}

/// Thirty numbered lines, the long paste the chip cases land.
fn thirty_lines() -> String {
    (1..=30)
        .map(|n| format!("line {n}"))
        .collect::<Vec<String>>()
        .join("\n")
}

/// A thirty-line bracketed paste draws as one chip naming its lines, and the fake CLI receives all
/// thirty lines on send.
#[test]
fn tx_27_a_long_paste_draws_one_chip_and_sends_in_full() {
    let fx = common::fixture::fixture("tx-27-paste-chip", "ok");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    let mut app = bots_tui::app::App::new(&mut terminal, fx.program.clone(), Options::default());
    app.handle(Msg::Resize { cols: 80, rows: 24 });
    app.state.active_tab = Tab::Chat;
    app.state.chat_view.bot = Some(BotId("hello".into()));
    assert_eq!(app.handle(Msg::Tick { now: now() }), None);
    assert!(
        app.settle(std::time::Duration::from_secs(10)),
        "the first reads land"
    );

    assert_eq!(app.handle(Msg::Key(Key::Enter)), None);
    assert_eq!(app.handle(Msg::Key(Key::Char('>'))), None);
    assert_eq!(app.handle(Msg::Paste(thirty_lines())), None);
    assert_eq!(app.state.chat_view.draft, ">[pasted 30 lines]");
    let drawn = draw_frame(&app.state, 80, 24);
    assert_eq!(
        drawn
            .iter()
            .filter(|row| row.contains("[pasted 30 lines]"))
            .count(),
        1,
        "{drawn:#?}"
    );
    assert!(
        !drawn.iter().any(|row| row.contains("line 2")),
        "{drawn:#?}"
    );

    assert_eq!(app.handle(Msg::Key(Key::Enter)), None);
    assert!(
        app.settle(std::time::Duration::from_secs(10)),
        "the send lands"
    );
    let logged = fx.logged();
    let first = logged
        .iter()
        .find(|line| line.starts_with("fixture-chat-stdin "))
        .unwrap_or_else(|| panic!("no send reached the fake CLI: {logged:#?}"));
    assert_eq!(first, "fixture-chat-stdin >line 1");
    let more: Vec<&String> = logged
        .iter()
        .filter(|line| line.starts_with("fixture-chat-stdin-more "))
        .collect();
    assert_eq!(more.len(), 29, "{logged:#?}");
    assert_eq!(more[28], "fixture-chat-stdin-more line 30");
}

/// Backspace just after a chip takes the whole chip, a paste of ten lines lands as its text, and a
/// Backspace anywhere else takes one character.
#[test]
fn tx_27_backspace_after_a_chip_removes_it_whole() {
    let mut state = typing("", 0);
    update(&mut state, Msg::Paste(thirty_lines()));
    update(&mut state, Msg::Key(Key::Char('!')));
    assert_eq!(state.chat_view.draft, "[pasted 30 lines]!");
    update(&mut state, Msg::Key(Key::Backspace));
    assert_eq!(state.chat_view.draft, "[pasted 30 lines]");
    update(&mut state, Msg::Key(Key::Backspace));
    assert_eq!(state.chat_view.draft, "");
    assert_eq!(state.chat_view.caret, 0);
    assert!(state.chat_view.pastes.is_empty());

    let ten = (1..=10)
        .map(|n| format!("row {n}"))
        .collect::<Vec<String>>()
        .join("\n");
    update(&mut state, Msg::Paste(ten.clone()));
    assert_eq!(state.chat_view.draft, ten);
    assert!(state.chat_view.pastes.is_empty());

    // Eleven lines are the first count over ten, so they land as a chip.
    let mut state = typing("", 0);
    let eleven = (1..=11)
        .map(|n| format!("row {n}"))
        .collect::<Vec<String>>()
        .join("\n");
    update(&mut state, Msg::Paste(eleven));
    assert_eq!(state.chat_view.draft, "[pasted 11 lines]");
}

/// The text a key's effects send to the bot, or a panic naming the effects when none is a send.
fn sent_text(effects: &[Effect]) -> String {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::ChatSend { text, .. } => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no send: {effects:?}"))
}

/// A chip set aside with Ctrl+S survives the send of another draft, so it still sends in full
/// when it comes back.
#[test]
fn tx_27_a_stashed_chip_sends_in_full_after_another_send() {
    let mut state = typing("", 0);
    update(&mut state, Msg::Paste(thirty_lines()));
    update(&mut state, Msg::Key(Key::Ctrl('s')));
    update(&mut state, Msg::Key(Key::Char('h')));
    update(&mut state, Msg::Key(Key::Char('i')));
    assert_eq!(sent_text(&update(&mut state, Msg::Key(Key::Enter))), "hi");
    state.chat_view.sending = None;

    update(&mut state, Msg::Key(Key::Ctrl('s')));
    assert_eq!(state.chat_view.draft, "[pasted 30 lines]");
    assert_eq!(
        sent_text(&update(&mut state, Msg::Key(Key::Enter))),
        thirty_lines()
    );
}

/// Ctrl+W just after a chip takes the whole chip, and Ctrl+Y puts back a chip that still sends in
/// full.
#[test]
fn tx_27_ctrl_w_takes_a_chip_whole_and_ctrl_y_brings_it_back() {
    let mut state = typing("", 0);
    update(&mut state, Msg::Paste(thirty_lines()));
    update(&mut state, Msg::Key(Key::Ctrl('w')));
    assert_eq!(state.chat_view.draft, "");
    assert_eq!(state.chat_view.caret, 0);

    update(&mut state, Msg::Key(Key::Ctrl('y')));
    assert_eq!(state.chat_view.draft, "[pasted 30 lines]");
    assert_eq!(
        sent_text(&update(&mut state, Msg::Key(Key::Enter))),
        thirty_lines()
    );
}

/// The caret never rests inside a chip: Left from a chip's end lands on its start, so a typed
/// character goes before the chip and the chip still sends in full.
#[test]
fn tx_27_the_caret_steps_over_a_chip_and_typing_keeps_it_whole() {
    let mut state = typing("", 0);
    update(&mut state, Msg::Paste(thirty_lines()));
    update(&mut state, Msg::Key(Key::Left));
    assert_eq!(state.chat_view.caret, 0);
    update(&mut state, Msg::Key(Key::Right));
    assert_eq!(state.chat_view.caret, 17);
    update(&mut state, Msg::Key(Key::Left));
    update(&mut state, Msg::Key(Key::Char('x')));
    assert_eq!(state.chat_view.draft, "x[pasted 30 lines]");
    assert_eq!(
        sent_text(&update(&mut state, Msg::Key(Key::Enter))),
        format!("x{}", thirty_lines())
    );
}

/// Ctrl+U keeps the whole paste as the history line, so the recalled line sends in full after
/// another send.
#[test]
fn tx_27_ctrl_u_keeps_the_full_paste_in_the_history() {
    let mut state = typing("", 0);
    update(&mut state, Msg::Paste(thirty_lines()));
    update(&mut state, Msg::Key(Key::Ctrl('u')));
    update(&mut state, Msg::Key(Key::Char('h')));
    update(&mut state, Msg::Key(Key::Char('i')));
    assert_eq!(sent_text(&update(&mut state, Msg::Key(Key::Enter))), "hi");
    state.chat_view.sending = None;

    update(&mut state, Msg::Key(Key::Up));
    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(
        sent_text(&update(&mut state, Msg::Key(Key::Enter))),
        thirty_lines()
    );
}

/// A paste whose own text quotes the label a later chip gets still sends as pasted, and the later
/// chip still sends its own paste.
#[test]
fn tx_27_a_paste_quoting_a_later_chip_label_sends_unchanged() {
    let mut quoting = (1..=11)
        .map(|n| format!("log {n}"))
        .collect::<Vec<String>>()
        .join("\n");
    quoting.push_str("\nthe screen said [pasted 30 lines] here");
    let mut state = typing("", 0);
    update(&mut state, Msg::Paste(quoting.clone()));
    update(&mut state, Msg::Key(Key::Char(' ')));
    update(&mut state, Msg::Paste(thirty_lines()));
    assert_eq!(state.chat_view.draft, "[pasted 12 lines] [pasted 30 lines]");
    assert_eq!(
        sent_text(&update(&mut state, Msg::Key(Key::Enter))),
        format!("{quoting} {}", thirty_lines())
    );
}

/// A chip draft kept aside while Up recalls a history line comes back with Down and still sends in
/// full.
#[test]
fn tx_27_a_chip_draft_kept_aside_by_up_sends_in_full_after_down() {
    let mut state = typing("", 0);
    update(&mut state, Msg::Key(Key::Char('h')));
    update(&mut state, Msg::Key(Key::Char('i')));
    assert_eq!(sent_text(&update(&mut state, Msg::Key(Key::Enter))), "hi");
    state.chat_view.sending = None;

    update(&mut state, Msg::Paste(thirty_lines()));
    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(state.chat_view.draft, "hi");
    update(&mut state, Msg::Key(Key::Down));
    assert_eq!(state.chat_view.draft, "[pasted 30 lines]");
    assert_eq!(
        sent_text(&update(&mut state, Msg::Key(Key::Enter))),
        thirty_lines()
    );
}

/// A chip put back twice with Ctrl+Y sends its paste once for each copy.
#[test]
fn tx_27_a_chip_put_back_twice_sends_the_paste_twice() {
    let mut state = typing("", 0);
    update(&mut state, Msg::Paste(thirty_lines()));
    update(&mut state, Msg::Key(Key::Ctrl('w')));
    update(&mut state, Msg::Key(Key::Ctrl('y')));
    update(&mut state, Msg::Key(Key::Char(' ')));
    update(&mut state, Msg::Key(Key::Ctrl('y')));
    assert_eq!(state.chat_view.draft, "[pasted 30 lines] [pasted 30 lines]");
    assert_eq!(
        sent_text(&update(&mut state, Msg::Key(Key::Enter))),
        format!("{} {}", thirty_lines(), thirty_lines())
    );
}

/// A chip pasted later but standing earlier in the draft still sends its paste, so the chips fill
/// in the order they stand and not the order they were pasted.
#[test]
fn tx_27_a_chip_pasted_before_an_older_chip_sends_in_draft_order() {
    let twelve = (1..=12)
        .map(|n| format!("note {n}"))
        .collect::<Vec<String>>()
        .join("\n");
    let mut state = typing("", 0);
    update(&mut state, Msg::Paste(thirty_lines()));
    update(&mut state, Msg::Key(Key::Home));
    assert_eq!(state.chat_view.caret, 0);
    update(&mut state, Msg::Paste(twelve.clone()));
    assert_eq!(state.chat_view.draft, "[pasted 12 lines][pasted 30 lines]");
    assert_eq!(
        sent_text(&update(&mut state, Msg::Key(Key::Enter))),
        format!("{twelve}{}", thirty_lines())
    );
}

/// A draft set aside with Ctrl+S is an unsent draft too, so with an empty composer the exit hint
/// still names the draft it would drop.
#[test]
fn tx_13_a_stashed_draft_counts_as_unsent_for_the_exit_hint() {
    let mut state = typing("", 0);
    state.chat_view.bot = Some(BotId("hello".into()));
    state.chat_view.stash = "run the report".to_string();
    assert!(update(&mut state, Msg::Key(Key::Ctrl('d'))).is_empty());
    assert_eq!(
        bots_tui::state::exit_hint_text(&state, 80),
        Some("Second Ctrl+D quits and drops the unsent draft to hello".to_string())
    );
}

/// The Chat pane with the bot chosen, in one of the five states a bot's transcript read can
/// leave it in.
fn chat_in(state_name: &str, cols: u16, rows: u16) -> State {
    let mut state = support::base(cols, rows);
    state.active_tab = Tab::Chat;
    state.chat_view.bot = Some(BotId(support::HELLO.to_string()));
    let empty = Transcript {
        version: 1,
        conversation_id: support::HELLO.to_string(),
        messages: Vec::new(),
    };
    match state_name {
        "loading" => {}
        "failed" => {
            state.chat.error = Some("bots: chat --transcript --json exited 1: boom".to_string());
        }
        "stale" => {
            land(&mut state, Surface::Chat, Payload::Chat(fresh_transcript()));
            state.chat.error = Some("bots: chat --transcript --json exited 1: boom".to_string());
        }
        "empty" => land(&mut state, Surface::Chat, Payload::Chat(empty)),
        _ => land(&mut state, Surface::Chat, Payload::Chat(fresh_transcript())),
    }
    state
}

/// The rows a frame draws and the cell its cursor stands on, when it shows one.
fn frame_and_cursor(state: &State, cols: u16, rows: u16) -> (Vec<String>, Option<(u16, u16)>) {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, &Options::default()))
        .expect("the frame draws");
    let backend = terminal.backend();
    let buffer = backend.buffer();
    let drawn = (0..rows)
        .map(|y| (0..cols).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    let cursor = backend
        .cursor_visible()
        .then(|| backend.cursor_position())
        .map(|at| (at.x, at.y));
    (drawn, cursor)
}

/// In every Chat state that has a bot the composer is drawn, so `Enter` and `hi` draw the prompt
/// and `hi` with the cursor on the cell after it, at four sizes.
#[test]
fn chat_composer_draws_in_every_state_with_a_bot() {
    for (cols, rows) in [(80u16, 24u16), (92, 12), (46, 36), (141, 40)] {
        for name in ["loading", "failed", "stale", "empty", "rows"] {
            let mut state = chat_in(name, cols, rows);
            update(&mut state, Msg::Key(Key::Enter));
            update(&mut state, Msg::Key(Key::Char('h')));
            update(&mut state, Msg::Key(Key::Char('i')));
            assert_eq!(state.chat_view.draft, "hi", "{name} at {cols}x{rows}");
            let (drawn, cursor) = frame_and_cursor(&state, cols, rows);
            let Some((y, x)) = find(&drawn, "\u{276f} hi") else {
                panic!(
                    "{name} at {cols}x{rows} drew no composer:\n{}",
                    drawn.join("\n")
                );
            };
            let after = u16::try_from(x + 4).expect("a column of the frame");
            let y = u16::try_from(y).expect("a row of the frame");
            assert_eq!(cursor, Some((after, y)), "{name} at {cols}x{rows} cursor");
        }
    }
}

/// A refusal no typed line can fix draws the composer held: its row names the reason and
/// `Enter` does not enter typing.
#[test]
fn chat_composer_draws_held_on_a_refusal_typing_cannot_fix() {
    for reason in ["bot-unknown", "identity-unknown"] {
        for (cols, rows) in [(80u16, 24u16), (92, 12), (141, 40)] {
            held_composer_case(reason, cols, rows);
        }
    }
}

/// A draft whose last row fills the composer's width moves the caret to a new row, so the cursor
/// stays drawn inside the body at a narrow width.
#[test]
fn chat_the_caret_wraps_to_a_new_row_when_the_draft_fills_its_row() {
    for (cols, rows) in [(24u16, 8u16), (24, 10), (30, 10)] {
        for words in [1usize, 3, 4, 8] {
            let mut state = chat_in("rows", cols, rows);
            update(&mut state, Msg::Key(Key::Enter));
            for c in "word ".repeat(words).chars() {
                update(&mut state, Msg::Key(Key::Char(c)));
            }
            let (drawn, cursor) = frame_and_cursor(&state, cols, rows);
            let Some((x, y)) = cursor else {
                panic!(
                    "{words} words at {cols}x{rows} hid the cursor:\n{}",
                    drawn.join("\n")
                );
            };
            assert!(
                x < cols && y < rows,
                "{words} words at {cols}x{rows}: {x},{y}"
            );
        }
    }
    // Only the last line gets the caret's empty row: a full first line runs straight on into the
    // second, in the drawn frame and in the wrapped rows alike.
    let (cols, rows) = (24u16, 24u16);
    let mut state = chat_in("rows", cols, rows);
    update(&mut state, Msg::Key(Key::Enter));
    // One draft row holds what the pane's rules, its margins and the composer's mark leave.
    let width = bots_tui::layout::chat::chat_draft_width(&state);
    for c in "x".repeat(width).chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    update(&mut state, Msg::Key(Key::Ctrl('j')));
    update(&mut state, Msg::Key(Key::Char('b')));
    let (drawn, _) = frame_and_cursor(&state, cols, rows);
    let first = drawn
        .iter()
        .position(|row| row.contains(&format!("\u{276f} {}", "x".repeat(width))))
        .unwrap_or_else(|| panic!("no full first line:\n{}", drawn.join("\n")));
    assert_eq!(
        support::inner(&drawn[first + 1]),
        "b",
        "a blank row between the lines:\n{}",
        drawn.join("\n")
    );
    // The caret at the end of the full first line still stands on a cell inside the frame.
    update(&mut state, Msg::Key(Key::Left));
    update(&mut state, Msg::Key(Key::Left));
    let (_, cursor) = frame_and_cursor(&state, cols, rows);
    let (x, y) = cursor.expect("the caret stays drawn at the end of the full line");
    assert!(x < cols && y < rows, "{x},{y}");
    let draft = format!("{}\nb", "x".repeat(width));
    assert_eq!(
        bots_tui::text::draft::wrap_draft(&draft, width),
        vec!["x".repeat(width), "b".to_string()]
    );
}

/// A held composer is told to type nowhere: not in the footer, not in the body, whatever the
/// conversation holds, and the refusal's next step stays drawn once rows are drawn.
#[test]
fn chat_a_held_composer_offers_no_typing_and_keeps_its_step() {
    for name in ["loading", "empty", "rows"] {
        for (cols, rows) in [(80u16, 24u16), (141, 40)] {
            let mut state = chat_in(name, cols, rows);
            support::fail_chat(
                &mut state,
                "bots: chat --transcript --json exited 4: {\"version\":1,\"reason\":\"bot-unknown\",\"class\":null,\"detail\":\"hello\"}",
            );
            let (drawn, _) = frame_and_cursor(&state, cols, rows);
            let all = drawn.join("\n");
            for offer in ["Enter type", "Press Enter", "type + Enter", "Enter to type"] {
                assert!(
                    !all.contains(offer),
                    "{name} at {cols}x{rows} offers {offer:?}:\n{all}"
                );
            }
            assert!(
                all.contains("Press b to choose another bot"),
                "{name} at {cols}x{rows} drew no step:\n{all}"
            );
        }
        // At 24x8 the body has no room for the welcome block or the step row, so the step is not
        // drawn there, and still nothing offers typing.
        let mut state = chat_in(name, 24, 8);
        support::fail_chat(
            &mut state,
            "bots: chat --transcript --json exited 4: {\"version\":1,\"reason\":\"bot-unknown\",\"class\":null,\"detail\":\"hello\"}",
        );
        let (drawn, _) = frame_and_cursor(&state, 24, 8);
        let all = drawn.join("\n");
        for offer in ["Enter type", "Press Enter", "type + Enter", "Enter to type"] {
            assert!(
                !all.contains(offer),
                "{name} at 24x8 offers {offer:?}:\n{all}"
            );
        }
        assert!(!all.contains("Press b"), "{name} at 24x8:\n{all}");
    }
}

/// One held-composer case: a read refused for `reason` at one terminal size.
fn held_composer_case(reason: &str, cols: u16, rows: u16) {
    let mut state = chat_in("loading", cols, rows);
    state.chat.error = Some(format!(
        "bots: chat --transcript --json exited 4: {{\"version\":1,\"reason\":\"{reason}\",\"class\":null,\"detail\":\"hello\"}}"
    ));
    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(
        state.chat_view.mode,
        ChatMode::Main,
        "{reason} at {cols}x{rows}"
    );
    let (drawn, _) = frame_and_cursor(&state, cols, rows);
    let composer = drawn
        .iter()
        .rfind(|row| row.contains('\u{276f}'))
        .unwrap_or_else(|| panic!("{cols}x{rows} drew no composer:\n{}", drawn.join("\n")));
    assert!(composer.contains("hello"), "{composer}");
    assert!(!composer.contains("Enter to type"), "{composer}");
}

/// The theme list is exclusive, so a wheel step under it scrolls no transcript and moves nothing.
#[test]
fn tx_17_the_wheel_does_nothing_under_the_theme_list() {
    let mut state = chat_state_at(80, 24, ten_turns());
    state.active_tab = Tab::Chat;
    state.mouse = true;
    state.chat_view.bot = Some(BotId("hello".into()));
    assert!(bots_tui::layout::chat::chat_max_scroll(&state) >= 2);
    update(&mut state, Msg::Key(Key::Alt('t')));
    assert!(state.themes.is_some(), "Alt+T opened the list");
    let open = state.clone();
    update(&mut state, Msg::Wheel { up: true });
    update(&mut state, Msg::Wheel { up: true });
    assert_eq!(state.chat_view.scroll_from_bottom, 0);
    assert_eq!(state, open, "a wheel step moved the screen under the list");
}

/// Under the flag a wheel step over the transcript scrolls it one step each way, and while a
/// draft is typed the wheel still scrolls and never walks the history.
#[test]
fn tx_26_a_wheel_step_scrolls_the_transcript_one_step() {
    let mut state = chat_state_at(80, 24, ten_turns());
    state.active_tab = Tab::Chat;
    state.mouse = true;
    state.chat_view.bot = Some(BotId("hello".into()));
    assert!(bots_tui::layout::chat::chat_max_scroll(&state) >= 2);
    update(&mut state, Msg::Wheel { up: true });
    update(&mut state, Msg::Wheel { up: true });
    assert_eq!(state.chat_view.scroll_from_bottom, 2);
    update(&mut state, Msg::Wheel { up: false });
    assert_eq!(state.chat_view.scroll_from_bottom, 1);

    state.chat_view.mode = bots_tui::state::ChatMode::Typing;
    state.chat_view.history = vec!["older line".to_string()];
    update(&mut state, Msg::Wheel { up: true });
    assert_eq!(state.chat_view.scroll_from_bottom, 2);
    assert_eq!(state.chat_view.draft, "");
}

/// A conversation of ten turns at four heights, some of them wrapped over several lines, so a
/// desktop window holds fewer lines than the conversation and no turn divides its rows evenly.
fn turns_at_four_heights() -> Transcript {
    let heights = [1usize, 4, 2, 6, 1, 3, 5, 2, 1, 4];
    let messages = heights
        .iter()
        .enumerate()
        .map(|(at, height)| {
            let (role, by) = if at % 2 == 0 {
                (Role::Human, "ada")
            } else {
                (Role::Bot, "bot")
            };
            let text: Vec<String> = (1..=*height)
                .map(|line| format!("turn {} line {line}", at + 1))
                .collect();
            message(role, &text.join("\n"), by)
        })
        .collect();
    Transcript {
        version: 1,
        conversation_id: support::HELLO.to_string(),
        messages,
    }
}

/// The rows one scrolled window draws between its two markers: the lines above the scroll position,
/// with the blank that sets the jump marker off its last line left out. A window at the very top of
/// the conversation has nothing above it, so its first row is a blank in place of the marker and
/// the lines start under it.
fn rows_between_the_markers(window: &[ChatLine]) -> Vec<ChatLine> {
    let head = window
        .iter()
        .position(|line| matches!(line, ChatLine::Earlier(..) | ChatLine::EarlierLines(_)))
        .unwrap_or(0);
    let tail = window
        .iter()
        .rposition(|line| matches!(line, ChatLine::Newer(_)))
        .expect("a scrolled window ends on the jump marker");
    let mut rows = window[head + 1..tail].to_vec();
    // The blank row the earlier marker keeps under it, and the one the jump marker keeps above it.
    if matches!(rows.first(), Some(ChatLine::Blank)) {
        rows.remove(0);
    }
    if matches!(rows.last(), Some(ChatLine::Blank)) {
        rows.pop();
    }
    rows
}

/// The count the earlier marker of one window names. A window that names no count has only lines of
/// the first message above it, and one whose first row is blank has nothing above it at all, so
/// both stand above zero whole messages.
fn earlier_count(window: &[ChatLine]) -> usize {
    window
        .iter()
        .find_map(|line| match line {
            ChatLine::Earlier(n, _) => Some(*n),
            ChatLine::EarlierLines(_) => Some(0),
            _ => None,
        })
        .unwrap_or(0)
}

/// One notch of the wheel moves the scrolled transcript by exactly one line at every turn height:
/// every row the window has is filled with the lines above the scroll position, cut by line rather
/// than at the start of a turn, so the top of the pane never flips between a whole message and a
/// run of blank rows. The count above the window falls only as a message really leaves it, and the
/// last notch reaches the first message's first line.
///
/// The first notch is exempt from the one-line step alone: it is where the jump marker's rows
/// appear, and the window at rest keeps the rows its whole-turn cut gives it.
#[test]
fn tx_26_every_wheel_notch_moves_the_transcript_one_line() {
    let mut state = chat_state_at(100, 30, turns_at_four_heights());
    let rows = bots_tui::layout::chat::chat_window_rows(&state);
    let width = bots_tui::layout::chat::chat_width(&state);
    let most = bots_tui::layout::chat::chat_max_scroll(&state);
    assert!(rows > 6, "the window holds {rows} transcript rows");
    assert!(most > 8, "the conversation notches only {most} times");

    let mut counted = Vec::new();
    let mut previous: Option<Vec<ChatLine>> = None;
    for scroll in 1..=most {
        state.chat_view.scroll_from_bottom = scroll;
        let window = bots_tui::layout::chat::chat_window(&state, width, rows);
        assert_eq!(
            window.len(),
            rows,
            "scroll {scroll} fills {} of the window's {rows} rows, so blank rows stand in it: \
             {window:?}",
            window.len()
        );
        let lines = rows_between_the_markers(&window);
        assert!(
            !lines.is_empty(),
            "scroll {scroll} draws no line: {window:?}"
        );
        counted.push(earlier_count(&window));
        if let Some(previous) = previous.as_ref() {
            assert_eq!(
                &lines[1..],
                &previous[..previous.len() - 1],
                "scroll {scroll} does not draw the lines of scroll {} moved down one row: \
                 {window:?}",
                scroll - 1
            );
        }
        previous = Some(lines);
    }

    // The marker counts the messages wholly above the window, so scrolling up through the
    // transcript uncovers them: the count falls by at most the one message a notch can reach and
    // never rises.
    for (at, pair) in counted.windows(2).enumerate() {
        assert!(
            pair[1] <= pair[0],
            "the count rises from {} to {} at scroll {}: {counted:?}",
            pair[0],
            pair[1],
            at + 2
        );
        assert!(
            pair[0] - pair[1] <= 1,
            "the count falls from {} to {} at scroll {}, more messages than left the window: \
             {counted:?}",
            pair[0],
            pair[1],
            at + 2
        );
    }
    assert_eq!(
        counted.last().copied(),
        Some(0),
        "the last notch has no message above it: {counted:?}"
    );

    let window = bots_tui::layout::chat::chat_window(&state, width, rows);
    let first = bots_tui::layout::chat::chat_lines(&state, width)[0].clone();
    assert!(
        window.contains(&first),
        "the first message's first line is not in the top window: {window:?}"
    );
}

/// The place one frame's conversation lines take in the whole transcript, so two frames are read as
/// the lines they draw. A frame draws a run of whole lines, so a run that stands twice, or that
/// stands nowhere, is a frame the case cannot read.
fn run_at(all: &[ChatLine], rows: &[ChatLine]) -> usize {
    assert!(
        !rows.is_empty() && rows.len() <= all.len(),
        "a frame of {} lines over {}",
        rows.len(),
        all.len()
    );
    let found: Vec<usize> = (0..=all.len() - rows.len())
        .filter(|at| all[*at..*at + rows.len()] == rows[..])
        .collect();
    assert_eq!(
        found.len(),
        1,
        "the frame's {} lines stand at {found:?} of the transcript: {rows:?}",
        rows.len()
    );
    found[0]
}

/// The transcript lines a window at rest draws, as a range of `chat_lines`, with the marker rows
/// above them and the marker row under a turn too tall for the window left out.
///
/// A window at rest opens either on its earlier marker and the blank under it, on the two blanks of
/// a first turn taller than the window, or on a line of the conversation itself. It never opens on
/// a blank of the conversation, since the transcript opens on a line of its first message.
fn rest_run(all: &[ChatLine], window: &[ChatLine]) -> std::ops::Range<usize> {
    let head = match window {
        [ChatLine::Earlier(..), ChatLine::Blank, ..]
        | [ChatLine::EarlierLines(_), ChatLine::Blank, ..]
        | [ChatLine::Blank, ChatLine::Blank, ..] => 2,
        _ => 0,
    };
    let tail = if matches!(window.last(), Some(ChatLine::Below(_))) {
        window.len() - 1
    } else {
        window.len()
    };
    assert!(head <= tail, "the window draws no line: {window:?}");
    let rows = &window[head..tail];
    let at = run_at(all, rows);
    at..at + rows.len()
}

/// Every line of the transcript is drawn on some frame of the walk, and each frame shares one line
/// with the one before it, so no line of the conversation is only a page away from what is drawn.
fn assert_no_line_undrawn(all: &[ChatLine], frames: &[std::ops::Range<usize>], walk: &str) {
    let missed: Vec<usize> = (0..all.len())
        .filter(|at| !frames.iter().any(|frame| frame.contains(at)))
        .collect();
    assert!(
        missed.is_empty(),
        "the {walk} walk draws no line {missed:?}: {frames:?}"
    );
}

/// A page up or down leaves no line of the conversation undrawn: each page ends on the first line
/// the window drew before the key, so the reader walks the transcript a window at a time and never
/// steps over a line.
///
/// The page from the window at rest ends on the line that window opened on, since the window at
/// rest keeps the rows its whole-turn cut leaves rather than filling every row it has. The last
/// page stops at the top of the transcript and draws the lines left over.
#[test]
fn tx_26_page_up_and_down_leave_no_line_undrawn() {
    let mut state = chat_at_rest(100, 30, turns_at_four_heights());
    let width = bots_tui::layout::chat::chat_width(&state);
    let rows = bots_tui::layout::chat::chat_window_rows(&state);
    let most = bots_tui::layout::chat::chat_max_scroll(&state);
    let all = bots_tui::layout::chat::chat_lines(&state, width);
    assert!(rows > 6, "the window holds {rows} transcript rows");
    assert!(most > 8, "the conversation pages only {most} lines");

    let rest = rest_run(
        &all,
        &bots_tui::layout::chat::chat_window(&state, width, rows),
    );
    let mut scrolls = vec![0usize];
    let mut frames = vec![rest.clone()];
    for _ in 0..64 {
        let before = state.chat_view.scroll_from_bottom;
        update(&mut state, Msg::Key(Key::PageUp));
        if state.chat_view.scroll_from_bottom == before {
            break;
        }
        let window = bots_tui::layout::chat::chat_window(&state, width, rows);
        let lines = rows_between_the_markers(&window);
        let at = run_at(&all, &lines);
        frames.push(at..at + lines.len());
        scrolls.push(state.chat_view.scroll_from_bottom);
    }
    assert!(frames.len() > 2, "the page keys draw {frames:?}");
    assert_eq!(
        scrolls.last().copied(),
        Some(most),
        "the page up walk stops at the top: {scrolls:?}"
    );
    for (at, pair) in frames.windows(2).enumerate() {
        assert!(
            pair[1].end > pair[0].start,
            "the page at scroll {} skips over the line {} the window drew before it: {frames:?}",
            scrolls[at + 1],
            pair[0].start
        );
        if scrolls[at + 1] != most {
            assert_eq!(
                pair[1].end,
                pair[0].start + 1,
                "the page at scroll {} shares no single line with the window before it: {frames:?}",
                scrolls[at + 1]
            );
        }
    }
    assert_no_line_undrawn(&all, &frames, "page up");

    // The same walk back down draws the same lines one page at a time and stops at the window at
    // rest, which takes its own cut.
    let mut down = vec![frames.last().expect("a page up draws a frame").clone()];
    for _ in 0..64 {
        if state.chat_view.scroll_from_bottom == 0 {
            break;
        }
        update(&mut state, Msg::Key(Key::PageDown));
        if state.chat_view.scroll_from_bottom == 0 {
            down.push(rest.clone());
            break;
        }
        let window = bots_tui::layout::chat::chat_window(&state, width, rows);
        let lines = rows_between_the_markers(&window);
        let at = run_at(&all, &lines);
        down.push(at..at + lines.len());
    }
    assert_eq!(
        state.chat_view.scroll_from_bottom, 0,
        "the page down walk stops at rest"
    );
    assert_eq!(
        down.last(),
        Some(&rest),
        "the page down walk ends on the window at rest: {down:?}"
    );
    for pair in down.windows(2) {
        if pair[1] == rest {
            continue;
        }
        assert_eq!(
            pair[1].start,
            pair[0].end - 1,
            "the page down from {} draws {} above the line it leaves: {down:?}",
            pair[0].end,
            pair[1].start
        );
    }
    assert_no_line_undrawn(&all, &down, "page down");
}

/// One Up on a reply taller than the window stays on the lines in view. The window at rest shows
/// that reply from its start and names the lines under it, so the first Up opens the scrolled
/// window over the same lines rather than on the ones the marker said were hidden, and one Down
/// draws the window at rest again.
#[test]
fn tx_26_the_first_up_on_a_tall_reply_stays_on_the_lines_in_view() {
    let mut reply = String::from("# Handoff notes\n");
    for at in 1..=40 {
        reply.push_str(&format!("- line {at:02} of the runbook\n"));
    }
    let mut state = chat_at_rest(
        80,
        24,
        Transcript {
            version: 1,
            conversation_id: support::HELLO.to_string(),
            messages: vec![
                message(Role::Human, "write the handoff notes", "ada"),
                message(Role::Bot, &reply, "bot"),
            ],
        },
    );
    let width = bots_tui::layout::chat::chat_width(&state);
    let rows = bots_tui::layout::chat::chat_window_rows(&state);
    let all = bots_tui::layout::chat::chat_lines(&state, width);
    let before = bots_tui::layout::chat::chat_window(&state, width, rows);
    let rest = rest_run(&all, &before);
    assert!(
        matches!(before.last(), Some(ChatLine::Below(_))),
        "the window at rest ends on the marker under a tall turn: {before:?}"
    );
    assert!(rest.end < all.len(), "the reply hides lines below it");
    let base = all.len() - rest.end;
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(
        drawn.contains("more lines") && drawn.contains("Ctrl+O"),
        "the window at rest names the lines under it:\n{drawn}"
    );

    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(
        state.chat_view.scroll_from_bottom,
        base + 1,
        "one Up from rest opens the scrolled window over the at-rest one"
    );
    let window = bots_tui::layout::chat::chat_window(&state, width, rows);
    let lines = rows_between_the_markers(&window);
    let at = run_at(&all, &lines);
    let frame = at..at + lines.len();
    assert!(
        frame.start == rest.start || frame.start + 1 == rest.start,
        "one Up throws the window from the line {} to the line {}: {frame:?} of {rest:?}",
        rest.start,
        frame.start
    );
    assert!(
        frame.end <= rest.end,
        "one Up draws the lines the window at rest left under it: {frame:?} of {rest:?}"
    );

    update(&mut state, Msg::Key(Key::Down));
    assert_eq!(
        state.chat_view.scroll_from_bottom, 0,
        "one Down takes the scroll back to rest"
    );
    assert_eq!(
        bots_tui::layout::chat::chat_window(&state, width, rows),
        before,
        "one Down draws the window at rest again"
    );
}

/// One human message and one bot reply of a heading and forty numbered lines at 80x24, the reply
/// taller than the transcript window so the window at rest leaves lines of it under the marker.
fn tall_reply_state() -> State {
    let mut reply = String::from("# Handoff notes\n");
    for at in 1..=40 {
        reply.push_str(&format!("- line {at:02} of the runbook\n"));
    }
    chat_at_rest(
        80,
        24,
        Transcript {
            version: 1,
            conversation_id: support::HELLO.to_string(),
            messages: vec![
                message(Role::Human, "write the handoff notes", "ada"),
                message(Role::Bot, &reply, "bot"),
            ],
        },
    )
}

/// The tall reply with the transcript search open on `query` and `Enter` pressed, so the search
/// stands on the newest match of it.
fn searched_tall_reply(query: &str) -> State {
    let mut state = tall_reply_state();
    update(&mut state, Msg::Key(Key::Ctrl('f')));
    type_text(&mut state, query);
    update(&mut state, Msg::Key(Key::Enter));
    state
}

/// The index in `chat_lines` of the display line the open transcript search stands on.
fn searched_line(state: &State) -> usize {
    let search = state
        .transcript_search
        .as_ref()
        .expect("the search is open");
    bots_tui::layout::chat::transcript_matches(state)[search.at]
}

/// The line a search jump stands on is one of the lines the window draws, wherever in the
/// transcript it lies, including among the lines a reply taller than the window leaves under it.
/// `Down` and `Up` take the scroll off the searched line as they take it off any other line.
#[test]
fn tx_26_a_search_hit_under_a_tall_reply_is_drawn() {
    let state = searched_tall_reply("line 38");
    let width = bots_tui::layout::chat::chat_width(&state);
    let rows = bots_tui::layout::chat::chat_window_rows(&state);
    let all = bots_tui::layout::chat::chat_lines(&state, width);
    let hit = searched_line(&state);
    assert!(
        matches!(&all[hit], ChatLine::Text(text) if text.line.contains("line 38")),
        "the search does not stand on the line 38: {:?}",
        all[hit]
    );
    let window = bots_tui::layout::chat::chat_window(&state, width, rows);
    let drawn: Vec<&str> = window
        .iter()
        .filter_map(|line| match line {
            ChatLine::Text(text) => Some(text.line.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        window.contains(&all[hit]),
        "the jump leaves the line {hit} out of the window, at scroll {} of {} base lines:\n{}",
        state.chat_view.scroll_from_bottom,
        bots_tui::layout::chat::chat_scroll(&state).base,
        drawn.join("\n")
    );

    // A hit higher up the reply stands further from the transcript's end, and is drawn too.
    let state = searched_tall_reply("line 2");
    let width = bots_tui::layout::chat::chat_width(&state);
    let rows = bots_tui::layout::chat::chat_window_rows(&state);
    let all = bots_tui::layout::chat::chat_lines(&state, width);
    let hit = searched_line(&state);
    let window = bots_tui::layout::chat::chat_window(&state, width, rows);
    let drawn: Vec<&str> = window
        .iter()
        .filter_map(|line| match line {
            ChatLine::Text(text) => Some(text.line.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        window.contains(&all[hit]),
        "the jump leaves the line {hit} out of the window, at scroll {} of {} base lines:\n{}",
        state.chat_view.scroll_from_bottom,
        bots_tui::layout::chat::chat_scroll(&state).base,
        drawn.join("\n")
    );

    let mut state = searched_tall_reply("line 38");
    update(&mut state, Msg::Key(Key::Down));
    assert_eq!(
        state.chat_view.scroll_from_bottom, 0,
        "one Down from a searched line goes back to rest"
    );

    let mut state = searched_tall_reply("line 38");
    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(
        state.chat_view.scroll_from_bottom,
        bots_tui::layout::chat::chat_scroll(&state).line,
        "one Up from a searched line opens the scrolled window over the at-rest one"
    );
}

/// A scrolled window never says that zero messages are above it. At the top of the conversation
/// nothing is above the window at all, so its first row stands blank and no page up is offered,
/// and a cut that leaves only lines of the first message above it names those lines and no count.
#[test]
fn tx_26_a_scrolled_window_never_counts_zero_earlier_messages() {
    let mut transcript = numbered_transcript(12);
    transcript.messages.insert(
        0,
        message(
            Role::Human,
            "the first question runs over\nseveral lines of its own\nso a cut lands inside it\nbefore any message leaves",
            "ada",
        ),
    );
    let mut state = chat_at_rest(100, 30, transcript);
    let rows = bots_tui::layout::chat::chat_window_rows(&state);
    let width = bots_tui::layout::chat::chat_width(&state);
    let most = bots_tui::layout::chat::chat_max_scroll(&state);
    assert!(rows > 6, "the window holds {rows} transcript rows");
    assert!(most > 8, "the conversation notches only {most} times");

    // Every notch draws its frame, and no notch counts zero messages above the window.
    for scroll in 1..=most {
        state.chat_view.scroll_from_bottom = scroll;
        let drawn = draw_frame(&state, 100, 30);
        assert!(
            !drawn.iter().any(|row| row.contains("0 earlier")),
            "scroll {scroll} counts zero earlier messages:\n{}",
            drawn.join("\n")
        );
    }

    // The last notch reaches the first line of the conversation, so nothing is above the window and
    // its first row stands blank in place of a marker that would page up to nowhere.
    let window = bots_tui::layout::chat::chat_window(&state, width, rows);
    let all = bots_tui::layout::chat::chat_lines(&state, width);
    assert_eq!(
        window[0],
        ChatLine::Blank,
        "the last notch opens on a marker: {window:?}"
    );
    assert!(
        window.contains(&all[0]),
        "the first message's first line is not in the top window: {window:?}"
    );
    let look = Look::new(&SHEET, Tier::C256, false, false);
    let top = words(&body_lines(&state, &look)[0]);
    assert!(
        top.trim().is_empty(),
        "the top window's first row draws {top:?}"
    );

    // A cut inside the first message leaves only that message's own lines above the window, so the
    // marker names them and the page up without a count.
    let cut = (1..=most)
        .find(|scroll| {
            state.chat_view.scroll_from_bottom = *scroll;
            let window = bots_tui::layout::chat::chat_window(&state, width, rows);
            window[2] == all[1] && !window.contains(&all[0])
        })
        .expect("no notch cuts inside the first message");
    state.chat_view.scroll_from_bottom = cut;
    let top = words(&body_lines(&state, &look)[0]);
    assert!(top.contains("line above"), "scroll {cut} draws {top:?}");
    assert!(top.contains("PgUp"), "scroll {cut} draws {top:?}");
}

/// A window at rest whose only turn is taller than the window draws that turn from its start, so
/// nothing is above it and its first row is a blank rather than a count of zero.
#[test]
fn tx_26_a_window_at_rest_with_one_tall_turn_never_counts_zero_earlier() {
    let lines: Vec<String> = (1..=24)
        .map(|at| format!("line {at} of one long answer"))
        .collect();
    let transcript = Transcript {
        version: 1,
        conversation_id: support::HELLO.to_string(),
        messages: vec![message(Role::Human, &lines.join("\n"), "ada")],
    };
    let state = chat_at_rest(100, 30, transcript);
    assert_eq!(
        state.chat_view.scroll_from_bottom, 0,
        "the window is at rest"
    );
    let rows = bots_tui::layout::chat::chat_window_rows(&state);
    let width = bots_tui::layout::chat::chat_width(&state);
    let window = bots_tui::layout::chat::chat_window(&state, width, rows);
    let all = bots_tui::layout::chat::chat_lines(&state, width);
    assert_eq!(window[0], ChatLine::Blank, "the window opens on {window:?}");
    assert!(
        window.contains(&all[0]),
        "the turn is not drawn from its start: {window:?}"
    );
    let drawn = draw_frame(&state, 100, 30);
    assert!(
        !drawn.iter().any(|row| row.contains("0 earlier")),
        "the window counts zero earlier messages:\n{}",
        drawn.join("\n")
    );
    let look = Look::new(&SHEET, Tier::C256, false, false);
    let top = words(&body_lines(&state, &look)[0]);
    assert!(top.trim().is_empty(), "the first row draws {top:?}");
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Rendered Replies
// ───────────────────────────────────────────────────────────────────

/// A chat state whose one reply holds the given markdown, under the operator's question.
fn reply_state(cols: u16, rows: u16, reply: &str) -> State {
    chat_state_at(
        cols,
        rows,
        Transcript {
            version: 1,
            conversation_id: support::HELLO.to_string(),
            messages: vec![
                message(Role::Human, "what is the plan?", "ada"),
                message(Role::Bot, reply, "bot"),
            ],
        },
    )
}

/// Draws the whole shell with the given options and returns every row's cells.
fn draw_with(state: &State, cols: u16, rows: u16, options: &Options) -> Vec<String> {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, options))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    (0..rows)
        .map(|y| (0..cols).map(|x| buffer[(x, y)].symbol()).collect())
        .collect()
}

/// The row a text is drawn on and the column it starts at, counted in cells.
fn find(rows: &[String], text: &str) -> Option<(usize, usize)> {
    rows.iter().enumerate().find_map(|(at, row)| {
        row.find(text)
            .map(|byte| (at, UnicodeWidthStr::width(&row[..byte])))
    })
}

/// The reply the rendering cases draw: a heading, a list with marks and a fenced block.
const PLAN: &str = "# The plan\n- **first** step\n- second *step*\n```rust\nfn main() {\n    let n = 1;\n}\n```\nDone with `ci.yml`.";

/// A reply's heading, list and fenced block draw as structure: no hash, asterisk or backtick
/// reaches a cell, and the block's lines keep their order and their indent.
#[test]
fn tx_04_a_reply_draws_its_markdown_as_structure() {
    let state = reply_state(80, 24, PLAN);
    let rows = draw_frame(&state, 80, 24);
    let shown = rows.join("\n");
    for marker in ['#', '*', '`'] {
        assert!(!shown.contains(marker), "a {marker:?} was drawn:\n{shown}");
    }
    assert!(find(&rows, "The plan").is_some(), "{shown}");
    assert!(find(&rows, "\u{25e6} first step").is_some(), "{shown}");
    assert!(find(&rows, "\u{25e6} second step").is_some(), "{shown}");
    assert!(find(&rows, "Done with ci.yml.").is_some(), "{shown}");
    let open = find(&rows, "fn main() {").expect("the block's first line");
    let body = find(&rows, "let n = 1;").expect("the block's second line");
    let close = find(&rows, "Done with").expect("the line after the block");
    assert_eq!(body.0, open.0 + 1, "the block's lines keep their order");
    assert_eq!(body.1, open.1 + 4, "the block's indent is kept");
    assert!(close.0 > body.0 + 1, "the closing brace sits between");
}

/// A block line wider than the pane wraps inside the reply's column, and a line of wide
/// characters keeps every one of them, so nothing is cut at the pane's edge.
#[test]
fn tx_04_a_long_block_line_wraps_and_keeps_every_wide_character() {
    let wide = "\u{6f22}".repeat(60);
    let state = reply_state(80, 24, &format!("```\n{wide}\n```"));
    let rows = draw_frame(&state, 80, 24);
    let drawn = rows
        .iter()
        .map(|row| row.matches('\u{6f22}').count())
        .sum::<usize>();
    assert_eq!(drawn, 60, "{}", rows.join("\n"));
    let lines = rows.iter().filter(|row| row.contains('\u{6f22}')).count();
    assert!(lines >= 2, "the line wrapped");
}

/// Under mono and ASCII the reply keeps the same structure: no marker of the source is drawn and
/// the list item opens on the ASCII stand-in.
#[test]
fn tx_04_mono_and_ascii_keep_the_structure() {
    let state = reply_state(80, 24, PLAN);
    let options = Options {
        mono: true,
        ascii: true,
        ..Options::default()
    };
    let rows = draw_with(&state, 80, 24, &options);
    let shown = rows.join("\n");
    for marker in ['#', '*', '`'] {
        assert!(!shown.contains(marker), "a {marker:?} was drawn:\n{shown}");
    }
    assert!(find(&rows, "- first step").is_some(), "{shown}");
    let open = find(&rows, "fn main() {").expect("the block's first line");
    let body = find(&rows, "let n = 1;").expect("the block's second line");
    assert_eq!(body.1, open.1 + 4);
}

/// The operator's own turn draws as it was typed, its stars and backticks kept, while the
/// reply under it draws the same markers as structure.
#[test]
fn tx_04_the_operators_own_turn_keeps_its_markers() {
    let transcript = Transcript {
        version: 1,
        conversation_id: support::HELLO.to_string(),
        messages: vec![
            message(Role::Human, "keep **x** and `y`", "ada"),
            message(Role::Bot, "drew **x** and `y`", "bot"),
        ],
    };
    let mut state = chat_state_at(80, 24, transcript);
    state.active_tab = Tab::Chat;
    state.chat_view.bot = Some(BotId(support::HELLO.to_string()));
    let rows = draw_frame(&state, 80, 24);
    let shown = rows.join("\n");
    assert!(find(&rows, "keep **x** and `y`").is_some(), "{shown}");
    assert!(find(&rows, "drew x and y").is_some(), "{shown}");
}

/// A reply whose fence never closes, as one still being written, draws its code and no
/// backtick, and a reply with no markdown draws as its own text.
#[test]
fn tx_04_an_unclosed_fence_and_a_plain_reply_draw_their_text() {
    let state = reply_state(80, 24, "Here it is:\n```py\nprint(1)");
    let rows = draw_frame(&state, 80, 24);
    assert!(find(&rows, "print(1)").is_some());
    assert!(!rows.join("\n").contains('`'));

    let state = reply_state(80, 24, "No structure in this reply.");
    let rows = draw_frame(&state, 80, 24);
    assert!(find(&rows, "No structure in this reply.").is_some());
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Highlighted Blocks
// ───────────────────────────────────────────────────────────────────

/// The reply the highlight cases draw: one rust block with a keyword and a string.
const RUST_BLOCK: &str = "Try this:\n```rust\nlet greeting = \"hello\";\n```";

/// Draws the shell at 80x24 with the given options and returns its buffer.
fn buffer_with(state: &State, options: &Options) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, options))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// The foreground of the cell where a text starts, on the first row that holds it.
fn fg_at(buffer: &Buffer, text: &str) -> Option<Color> {
    (0..buffer.area.height).find_map(|y| {
        let row: String = (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect();
        let byte = row.find(text)?;
        let x = u16::try_from(UnicodeWidthStr::width(&row[..byte])).ok()?;
        Some(buffer[(x, y)].fg)
    })
}

/// A rust block draws its keyword and its string in two colours, and `Alt+H` on the Chat tab draws
/// the same block in one colour, and a second `Alt+H` brings the colours back.
#[test]
fn tx_19_a_rust_block_draws_two_colours_and_alt_h_draws_one() {
    let mut state = reply_state(80, 24, RUST_BLOCK);
    let options = Options::default();
    let coloured = buffer_with(&state, &options);
    let keyword = fg_at(&coloured, "let greeting").expect("the keyword is drawn");
    let literal = fg_at(&coloured, "\"hello\"").expect("the string is drawn");
    assert_ne!(keyword, Color::Reset, "the keyword takes a colour");
    assert_ne!(literal, Color::Reset, "the string takes a colour");
    assert_ne!(keyword, literal, "the keyword and the string differ");

    assert!(update(&mut state, Msg::Key(Key::Alt('h'))).is_empty());
    let plain = buffer_with(&state, &options);
    assert_eq!(
        fg_at(&plain, "let greeting"),
        fg_at(&plain, "\"hello\""),
        "with highlighting off the block draws in one colour"
    );

    update(&mut state, Msg::Key(Key::Alt('h')));
    let again = buffer_with(&state, &options);
    assert_eq!(fg_at(&again, "let greeting"), Some(keyword));
}

/// `Alt+H` binds on the Chat tab only, and a block tagged with a language the tokenizer does not
/// know, or with none, draws in one colour.
#[test]
fn tx_19_alt_h_binds_on_the_chat_tab_only_and_an_untagged_block_stays_plain() {
    let mut state = reply_state(80, 24, RUST_BLOCK);
    state.active_tab = Tab::Activity;
    update(&mut state, Msg::Key(Key::Alt('h')));
    assert!(
        !state.chat_view.highlight_off,
        "Alt+H acted off the Chat tab"
    );

    for tag in ["", "toml"] {
        let state = reply_state(
            80,
            24,
            &format!("Try this:\n```{tag}\nlet greeting = \"hello\";\n```"),
        );
        let buffer = buffer_with(&state, &Options::default());
        assert_eq!(
            fg_at(&buffer, "let greeting"),
            fg_at(&buffer, "\"hello\""),
            "the block tagged {tag:?} took a colour"
        );
    }
}

/// A diff block draws its removed line in the removed role and its added line in the added
/// role, two different colours on the frame.
#[test]
fn tx_19_a_diff_block_draws_removed_and_added_lines_in_their_roles() {
    let state = reply_state(80, 24, "The change:\n```diff\n-old line\n+new line\n```");
    let options = Options::default();
    let buffer = buffer_with(&state, &options);
    let look = Theme::new(&options).look();
    let removed = fg_at(&buffer, "-old line").expect("the removed line is drawn");
    let added = fg_at(&buffer, "+new line").expect("the added line is drawn");
    assert_eq!(Some(removed), look.role(|roles| roles.code_removed).fg);
    assert_eq!(Some(added), look.role(|roles| roles.code_added).fg);
    assert_ne!(removed, added);
}

/// Mono and ASCII draw the highlighted block with no colour and the same text.
#[test]
fn tx_19_mono_draws_the_block_with_no_colour() {
    let state = reply_state(80, 24, RUST_BLOCK);
    let options = Options {
        mono: true,
        ascii: true,
        ..Options::default()
    };
    let buffer = buffer_with(&state, &options);
    assert_eq!(fg_at(&buffer, "let greeting"), Some(Color::Reset));
    assert_eq!(fg_at(&buffer, "\"hello\""), Some(Color::Reset));
}

/// Each row of a whole frame as text.
fn frame_rows(state: &State, cols: u16, rows: u16) -> Vec<String> {
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(cols, rows))
        .expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, state, &bots_tui::Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    (0..rows)
        .map(|y| (0..cols).map(|x| buffer[(x, y)].symbol()).collect())
        .collect()
}

/// A click on the earlier marker jumps to the first message and a click on the newer marker
/// jumps back to the newest, at four widths, and a click on the row beside a marker moves nothing.
#[test]
fn tx_26_a_click_on_a_transcript_marker_jumps_to_that_end() {
    for cols in [80u16, 100, 120, 140] {
        let mut state = chat_state_at(cols, 24, ten_turns());
        state.active_tab = Tab::Chat;
        state.mouse = true;
        state.chat_view.bot = Some(BotId("hello".into()));
        let most = bots_tui::layout::chat::chat_max_scroll(&state);
        assert!(most >= 2, "{cols}");
        let frame = frame_rows(&state, cols, 24);
        let earlier = frame
            .iter()
            .position(|row| row.contains("lines above"))
            .unwrap_or_else(|| panic!("{cols}: no earlier marker:\n{}", frame.join("\n")));
        let column = frame[earlier]
            .find("lines above")
            .map(|at| frame[earlier][..at].chars().count());
        let column = column.expect("the marker's words") as u16;
        // The blank row under the marker moves nothing.
        update(
            &mut state,
            Msg::Click {
                column,
                row: earlier as u16 + 1,
            },
        );
        assert_eq!(state.chat_view.scroll_from_bottom, 0, "{cols}");
        update(
            &mut state,
            Msg::Click {
                column,
                row: earlier as u16,
            },
        );
        assert_eq!(
            state.chat_view.scroll_from_bottom, most,
            "{cols}: no jump to the start"
        );
        let frame = frame_rows(&state, cols, 24);
        let newer = frame
            .iter()
            .position(|row| row.contains("newer message"))
            .unwrap_or_else(|| panic!("{cols}: no newer marker:\n{}", frame.join("\n")));
        let column = frame[newer]
            .find("newer")
            .map(|at| frame[newer][..at].chars().count());
        update(
            &mut state,
            Msg::Click {
                column: column.expect("the marker's words") as u16,
                row: newer as u16,
            },
        );
        assert_eq!(
            state.chat_view.scroll_from_bottom, 0,
            "{cols}: no jump to the end"
        );
    }
}

/// The cell a text starts on in the drawn frame, column then row.
fn cell_of(state: &State, text: &str) -> (u16, u16) {
    let (drawn, _) = frame_and_cursor(state, state.size.cols, state.size.rows);
    for (y, row) in drawn.iter().enumerate() {
        if let Some(at) = row.find(text) {
            let column = UnicodeWidthStr::width(&row[..at]);
            return (column as u16, y as u16);
        }
    }
    panic!("{text:?} is not drawn:\n{}", drawn.join("\n"));
}

/// A drag in the transcript selects the cells it covers in reading order, draws them in the
/// selection role, and an arrow, Enter or a typed key clears it. A drag that starts off the body
/// selects nothing.
#[test]
fn tx_26_a_drag_selects_transcript_text_and_a_key_clears_it() {
    for (cols, rows) in [(80u16, 24u16), (120, 40)] {
        let mut state = chat_in("rows", cols, rows);
        state.mouse = true;
        update(&mut state, Msg::Key(Key::Esc));
        let (x, y) = cell_of(&state, "Three merges");
        update(&mut state, Msg::Click { column: x, row: y });
        update(
            &mut state,
            Msg::Drag {
                column: x + 11,
                row: y,
            },
        );
        update(&mut state, Msg::Release);
        let selection = state.selection.expect("the drag selects");
        let frame = bots_tui::selection::frame(&state);
        assert_eq!(selection.text(&frame), "Three merges", "{cols}x{rows}");
        let cell = &frame[(x + 3, y)];
        assert!(
            cell.modifier.contains(ratatui::style::Modifier::REVERSED),
            "{cols}x{rows}: the selected cell draws in the selection role"
        );
        assert!(!frame[(x + 12, y)]
            .modifier
            .contains(ratatui::style::Modifier::REVERSED));
        for key in [Key::Down, Key::Enter, Key::Char('x'), Key::Left] {
            let mut cleared = state.clone();
            update(&mut cleared, Msg::Key(key));
            assert_eq!(cleared.selection, None, "{key:?} at {cols}x{rows}");
        }
        // A wheel step, a tab change and a resize each leave the selected cells behind too.
        for (msg, name) in [
            (Msg::Wheel { up: true }, "a wheel step"),
            (Msg::Key(Key::Alt('2')), "a tab change"),
            (
                Msg::Resize {
                    cols: cols + 1,
                    rows,
                },
                "a resize",
            ),
        ] {
            let mut cleared = state.clone();
            update(&mut cleared, msg);
            assert_eq!(cleared.selection, None, "{name} at {cols}x{rows}");
        }
        // A drag that starts on the tab bar or the footer selects nothing.
        for start in [0, rows - 1] {
            let mut off = state.clone();
            update(
                &mut off,
                Msg::Click {
                    column: 2,
                    row: start,
                },
            );
            update(
                &mut off,
                Msg::Drag {
                    column: x + 5,
                    row: y,
                },
            );
            assert_eq!(off.selection, None, "a drag from row {start}");
        }
        // Without capture no drag reaches the screen as a selection.
        let mut native = chat_in("rows", cols, rows);
        update(&mut native, Msg::Click { column: x, row: y });
        update(
            &mut native,
            Msg::Drag {
                column: x + 11,
                row: y,
            },
        );
        assert_eq!(native.selection, None);
        // Nor does a double-click or a triple-click.
        for count in [2, 3] {
            update(
                &mut native,
                Msg::MultiClick {
                    column: x + 2,
                    row: y,
                    count,
                },
            );
            assert_eq!(native.selection, None, "a {count}-click without capture");
        }
    }
}

/// A double-click selects the word under the pointer without the punctuation after it, and a
/// triple-click the whole drawn row.
#[test]
fn tx_26_a_double_click_selects_a_word_and_a_triple_click_its_line() {
    let mut state = chat_in("rows", 80, 24);
    state.mouse = true;
    update(&mut state, Msg::Key(Key::Esc));
    let (x, y) = cell_of(&state, "merges");
    update(
        &mut state,
        Msg::MultiClick {
            column: x + 2,
            row: y,
            count: 2,
        },
    );
    let frame = bots_tui::selection::frame(&state);
    let word = state.selection.expect("a double-click selects");
    assert_eq!(word.text(&frame), "merges");
    update(
        &mut state,
        Msg::MultiClick {
            column: x + 2,
            row: y,
            count: 3,
        },
    );
    let line = state.selection.expect("a triple-click selects");
    let (drawn, _) = frame_and_cursor(&state, 80, 24);
    // The line is the row's text inside the pane's rule, never the rule itself.
    assert_eq!(line.text(&frame), support::inner(&drawn[usize::from(y)]));
    assert!(line.text(&frame).contains("Three merges"));
}

/// The release after a drag asks for the copy of the selected text, Ctrl+Shift+C asks for it
/// too, and with nothing selected Ctrl+Shift+C does nothing at all, never the exit Ctrl+C is.
#[test]
fn tx_26_a_release_and_ctrl_shift_c_copy_the_selection() {
    use bots_tui::state::{Effect, TOAST_MS};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    assert_eq!(
        bots_tui::event::map_key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT
        )),
        Some(Key::CopySelection)
    );
    assert_eq!(
        bots_tui::event::map_key(KeyEvent::new(
            KeyCode::Char('C'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT
        )),
        Some(Key::CopySelection)
    );
    assert_eq!(
        bots_tui::event::map_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Some(Key::Ctrl('c'))
    );
    let mut state = chat_in("rows", 80, 24);
    state.mouse = true;
    update(&mut state, Msg::Key(Key::Esc));
    let none = update(&mut state, Msg::Key(Key::CopySelection));
    assert!(none.is_empty());
    assert!(
        state.exit_hint.is_none(),
        "the copy key is not the exit key"
    );
    let (x, y) = cell_of(&state, "Three merges");
    update(&mut state, Msg::Click { column: x, row: y });
    update(
        &mut state,
        Msg::Drag {
            column: x + 11,
            row: y,
        },
    );
    let effects = update(&mut state, Msg::Release);
    assert_eq!(
        effects,
        vec![Effect::Copy {
            text: "Three merges".to_string()
        }]
    );
    assert_eq!(
        update(&mut state, Msg::Key(Key::CopySelection)),
        vec![Effect::Copy {
            text: "Three merges".to_string()
        }]
    );
    // A release with no drag behind it copies nothing.
    assert!(update(&mut state, Msg::Release).is_empty());
    // The tools' answer becomes a toast on the status row for its few seconds.
    update(
        &mut state,
        Msg::Copied(bots_tui::clipboard::Copied {
            chars: 12,
            via: vec!["pbcopy".to_string()],
            failed: Vec::new(),
        }),
    );
    let (drawn, _) = frame_and_cursor(&state, 80, 24);
    assert!(
        drawn
            .iter()
            .any(|row| row.contains("Copied 12 characters with pbcopy")),
        "{}",
        drawn.join("\n")
    );
    state.now += TOAST_MS;
    let (drawn, _) = frame_and_cursor(&state, 80, 24);
    assert!(!drawn.iter().any(|row| row.contains("Copied 12")));
}

/// While the transcript is scrolled up, even by one line, a `Jump to bottom` button stands above
/// the input; a click on it or `End` jumps to the newest line and re-pins the follow, and a
/// transcript at its bottom draws no button.
#[test]
fn tx_26_a_scrolled_transcript_offers_jump_to_bottom() {
    for (cols, rows) in [(80u16, 10u16), (90, 10)] {
        let mut state = chat_in("rows", cols, rows);
        state.mouse = true;
        update(&mut state, Msg::Key(Key::Esc));
        let (drawn, _) = frame_and_cursor(&state, cols, rows);
        assert!(
            !drawn.join("\n").contains("Jump to bottom"),
            "at the bottom"
        );
        for (scroll, name) in [(Key::Up, "one line"), (Key::PageUp, "one page")] {
            let mut up = state.clone();
            update(&mut up, Msg::Key(scroll));
            assert!(
                up.chat_view.scroll_from_bottom > 0,
                "{name} scrolls at {cols}x{rows}, max {}",
                bots_tui::layout::chat::chat_max_scroll(&up)
            );
            let (x, y) = cell_of(&up, "Jump to bottom");
            let composer = frame_and_cursor(&up, cols, rows)
                .0
                .iter()
                .rposition(|row| row.contains('\u{276f}'))
                .expect("a composer row");
            assert!(
                usize::from(y) < composer,
                "{name}: the button stands above the input"
            );
            let mut clicked = up.clone();
            update(
                &mut clicked,
                Msg::Click {
                    column: x + 2,
                    row: y,
                },
            );
            assert_eq!(
                clicked.chat_view.scroll_from_bottom, 0,
                "{name}: the click jumps"
            );
            let (drawn, _) = frame_and_cursor(&clicked, cols, rows);
            assert!(!drawn.join("\n").contains("Jump to bottom"));
            let mut ended = up.clone();
            update(&mut ended, Msg::Key(Key::End));
            assert_eq!(ended.chat_view.scroll_from_bottom, 0, "{name}: End jumps");
            // While typing, End first ends the line, and at the draft's end it jumps.
            let mut typing = up.clone();
            update(&mut typing, Msg::Key(Key::Enter));
            update(&mut typing, Msg::Key(Key::Char('h')));
            update(&mut typing, Msg::Key(Key::Home));
            typing.chat_view.scroll_from_bottom = up.chat_view.scroll_from_bottom;
            update(&mut typing, Msg::Key(Key::End));
            assert_eq!(typing.chat_view.caret, 1);
            assert!(
                typing.chat_view.scroll_from_bottom > 0,
                "{name}: End ends the line first"
            );
            update(&mut typing, Msg::Key(Key::End));
            assert_eq!(
                typing.chat_view.scroll_from_bottom, 0,
                "{name}: then End jumps"
            );
        }
    }
}

/// The page keys read the transcript from a focused composer as they do at rest: `PgUp` moves the
/// window up the conversation while the draft and its caret keep their place, and `PgDn` brings the
/// window back to the newest line.
#[test]
fn composer_page_keys_scroll_and_keep_the_draft() {
    let mut state = chat_in("rows", 80, 10);
    update(&mut state, Msg::Key(Key::Enter));
    for c in "ship it".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    assert_eq!(state.chat_view.mode, ChatMode::Typing);
    assert_eq!(state.chat_view.draft, "ship it");
    assert_eq!(state.chat_view.scroll_from_bottom, 0);
    let caret = state.chat_view.caret;

    update(&mut state, Msg::Key(Key::PageUp));
    let paged = state.chat_view.scroll_from_bottom;
    assert!(paged > 0, "PgUp scrolled nothing from the composer");
    assert_eq!(
        state.chat_view.mode,
        ChatMode::Typing,
        "PgUp took the focus from the composer"
    );
    assert_eq!(state.chat_view.draft, "ship it", "PgUp moved the draft");
    assert_eq!(state.chat_view.caret, caret, "PgUp moved the caret");

    update(&mut state, Msg::Key(Key::PageDown));
    assert_eq!(
        state.chat_view.scroll_from_bottom, 0,
        "PgDn did not come back to the newest line"
    );
    assert_eq!(state.chat_view.draft, "ship it", "PgDn moved the draft");
    assert_eq!(state.chat_view.caret, caret, "PgDn moved the caret");
}

/// Cmd-click or Ctrl-click on an `http` or `https` link in a reply asks to open it, a modified
/// click on any other word opens nothing, and a plain click on the link selects nothing.
#[test]
fn tx_26_a_modified_click_opens_a_web_link_and_a_plain_click_selects_nothing() {
    use bots_tui::state::Effect;
    use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let press = |modifiers| {
        bots_tui::event::map_event(Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 3,
            row: 4,
            modifiers,
        }))
    };
    for modifiers in [KeyModifiers::CONTROL, KeyModifiers::SUPER] {
        assert_eq!(
            press(modifiers),
            Some(Msg::OpenAt { column: 3, row: 4 }),
            "{modifiers:?}"
        );
    }
    assert_eq!(
        press(KeyModifiers::NONE),
        Some(Msg::Click { column: 3, row: 4 })
    );
    let mut transcript = fresh_transcript();
    transcript.messages.push(message(
        Role::Bot,
        "Docs at https://example.com/guide and ftp://example.com/file here.",
        "bot",
    ));
    let mut state = chat_state_at(80, 24, transcript);
    state.active_tab = Tab::Chat;
    state.chat_view.bot = Some(BotId(support::HELLO.to_string()));
    state.mouse = true;
    let (x, y) = cell_of(&state, "https://example.com/guide");
    assert_eq!(
        update(
            &mut state,
            Msg::OpenAt {
                column: x + 9,
                row: y
            }
        ),
        vec![Effect::OpenUrl {
            url: "https://example.com/guide".to_string()
        }]
    );
    let (fx, fy) = cell_of(&state, "ftp://example.com/file");
    assert!(update(
        &mut state,
        Msg::OpenAt {
            column: fx + 2,
            row: fy
        }
    )
    .is_empty());
    let (dx, dy) = cell_of(&state, "Docs");
    assert!(update(
        &mut state,
        Msg::OpenAt {
            column: dx,
            row: dy
        }
    )
    .is_empty());
    update(
        &mut state,
        Msg::Click {
            column: x + 9,
            row: y,
        },
    );
    assert!(update(&mut state, Msg::Release).is_empty());
    assert_eq!(
        state.selection, None,
        "a plain click on a link selects nothing"
    );
}

/// A link longer than the transcript row wraps, and a Cmd-click or Ctrl-click on either half opens
/// the whole link, read from the reply's text rather than from the one drawn row.
#[test]
fn tx_26_a_modified_click_on_either_half_of_a_wrapped_link_opens_it_whole() {
    use bots_tui::state::Effect;
    let url = "https://example.com/a/very/long/path/that/keeps/going/and/going/until/it/wraps/the/row/index.html";
    let mut transcript = fresh_transcript();
    transcript
        .messages
        .push(message(Role::Bot, &format!("See {url} now."), "bot"));
    let mut state = chat_state_at(80, 24, transcript);
    state.active_tab = Tab::Chat;
    state.chat_view.bot = Some(BotId(support::HELLO.to_string()));
    state.mouse = true;
    let (x, y) = cell_of(&state, "https://example.com/a/");
    let (drawn, _) = frame_and_cursor(&state, 80, 24);
    let first = drawn[usize::from(y)]
        .trim_end()
        .trim_end_matches('\u{2502}')
        .trim_end();
    assert!(
        !first.contains("index.html"),
        "the link wraps:\n{}",
        drawn.join("\n")
    );
    let last = UnicodeWidthStr::width(first) as u16 - 1;
    let next = drawn[usize::from(y) + 1].as_str();
    let start = next
        .chars()
        .position(|c| c == 'w')
        .and_then(|at| u16::try_from(at).ok())
        .expect("the link's tail is drawn");
    for (column, row, half) in [
        (x + 3, y, "head"),
        (last, y, "head's end"),
        (start, y + 1, "tail"),
    ] {
        assert_eq!(
            update(&mut state, Msg::OpenAt { column, row }),
            vec![Effect::OpenUrl {
                url: url.to_string()
            }],
            "a click on the {half} at {column},{row}:\n{}",
            drawn.join("\n")
        );
    }
}

/// A drag over wrapped turns copies the messages' own text: a wrapped line joins back into one
/// line with no break and no indent, a wrapped link pastes whole, and the turns' facts lines stay
/// out of the copy.
#[test]
fn tx_26_a_drag_over_wrapped_turns_copies_the_message_text() {
    use bots_tui::state::Effect;
    let url = "https://example.com/a/very/long/path/that/keeps/going/and/going/until/it/wraps/the/row/index.html";
    let mut transcript = fresh_transcript();
    transcript
        .messages
        .push(message(Role::Bot, &format!("See {url} now."), "bot"));
    let mut state = chat_state_at(80, 24, transcript);
    state.active_tab = Tab::Chat;
    state.chat_view.bot = Some(BotId(support::HELLO.to_string()));
    state.mouse = true;
    let (x, y) = cell_of(&state, "Three merges");
    let (ex, ey) = cell_of(&state, "index.html now.");
    update(&mut state, Msg::Click { column: x, row: y });
    update(
        &mut state,
        Msg::Drag {
            column: ex + 14,
            row: ey,
        },
    );
    assert_eq!(
        update(&mut state, Msg::Release),
        vec![Effect::Copy {
            text: format!(
                "Three merges: the lint fix, the changelog and the CI cache bump.\n\nSee {url} now."
            )
        }]
    );
}

/// A read that changes the text under a held drag clears the selection, so the release copies
/// nothing the operator did not select; a read that leaves that text where it was keeps it.
#[test]
fn tx_26_a_read_that_moves_the_text_under_a_selection_clears_it() {
    let mut state = chat_in("rows", 80, 24);
    state.mouse = true;
    update(&mut state, Msg::Key(Key::Esc));
    let (x, y) = cell_of(&state, "Three merges");
    update(&mut state, Msg::Click { column: x, row: y });
    update(
        &mut state,
        Msg::Drag {
            column: x + 11,
            row: y,
        },
    );
    let mut same = state.clone();
    land(&mut same, Surface::Chat, Payload::Chat(fresh_transcript()));
    assert!(
        same.selection.is_some(),
        "the same text keeps the selection"
    );
    let mut longer = fresh_transcript();
    for n in 0..6 {
        longer
            .messages
            .push(message(Role::Bot, &format!("Another reply {n}"), "bot"));
    }
    land(&mut state, Surface::Chat, Payload::Chat(longer));
    assert_eq!(state.selection, None);
    assert!(update(&mut state, Msg::Release).is_empty());
}

/// A transcript of `n` turns, each one line, numbered so a frame names which ones it draws.
fn numbered_transcript(n: usize) -> Transcript {
    let mut transcript = fresh_transcript();
    transcript.messages = (1..=n)
        .map(|at| {
            let mut one = message(Role::Bot, &format!("reply number {at}"), "bot");
            one.id = format!("m-{at}");
            one
        })
        .collect();
    transcript
}

/// A Chat state on `hello` at rest, the composer not focused, with this transcript landed.
fn chat_at_rest(cols: u16, rows: u16, transcript: Transcript) -> State {
    let mut state = chat_state_at(cols, rows, transcript);
    state.active_tab = Tab::Chat;
    state.chat_view.bot = Some(BotId(support::HELLO.to_string()));
    state
}

/// `Home` at rest jumps to the first message and `End` back to the newest, drawn on the last
/// transcript row with no newer marker, and the follow holds again. While typing both keys stay
/// with the caret.
#[test]
fn tx_12_home_and_end_jump_to_either_end_of_the_transcript() {
    for (cols, rows) in [(80u16, 24u16), (120, 40)] {
        let mut state = chat_at_rest(cols, rows, numbered_transcript(40));
        update(&mut state, Msg::Key(Key::Home));
        assert_eq!(
            state.chat_view.scroll_from_bottom,
            bots_tui::layout::chat::chat_max_scroll(&state),
            "{cols}x{rows}: Home reaches the top"
        );
        let (drawn, _) = frame_and_cursor(&state, cols, rows);
        let text = drawn.join("\n");
        assert!(
            text.contains("reply number 1\n") || text.contains("reply number 1 "),
            "{text}"
        );
        assert!(!text.contains("reply number 40"), "{text}");
        update(&mut state, Msg::Key(Key::End));
        assert_eq!(state.chat_view.scroll_from_bottom, 0);
        let (drawn, _) = frame_and_cursor(&state, cols, rows);
        let text = drawn.join("\n");
        assert!(text.contains("reply number 40"), "{text}");
        assert!(!text.contains("Jump to bottom"), "{text}");
        // While typing, Home moves the caret and leaves the scroll alone.
        let mut typing = state.clone();
        update(&mut typing, Msg::Key(Key::Enter));
        for c in "hi".chars() {
            update(&mut typing, Msg::Key(Key::Char(c)));
        }
        update(&mut typing, Msg::Key(Key::Home));
        assert_eq!(typing.chat_view.caret, 0);
        assert_eq!(typing.chat_view.scroll_from_bottom, 0);
    }
}

/// `Ctrl+O` opens the whole transcript full screen, from rest or from the focused input; the
/// arrows, the page keys, `Home` and `End` scroll it; `Esc` or `Ctrl+O` closes it and the Chat
/// window is where it was.
#[test]
fn tx_18_the_viewer_reads_the_whole_transcript_and_restores_the_scroll() {
    for (cols, rows) in [(80u16, 24u16), (120, 40)] {
        let mut state = chat_at_rest(cols, rows, numbered_transcript(40));
        for _ in 0..3 {
            update(&mut state, Msg::Key(Key::Up));
        }
        let scroll = state.chat_view.scroll_from_bottom;
        assert!(scroll > 0);
        update(&mut state, Msg::Key(Key::Ctrl('o')));
        let text = frame_and_cursor(&state, cols, rows).0.join("\n");
        assert!(
            text.contains("reply number 40"),
            "the viewer opens on the newest:\n{text}"
        );
        assert!(text.contains("Esc/Ctrl+O close"), "{text}");
        update(&mut state, Msg::Key(Key::Home));
        let drawn = frame_and_cursor(&state, cols, rows).0;
        assert!(
            drawn[1].contains("reply number 1"),
            "Home:\n{}",
            drawn.join("\n")
        );
        update(&mut state, Msg::Key(Key::PageDown));
        update(&mut state, Msg::Key(Key::Down));
        update(&mut state, Msg::Key(Key::PageUp));
        update(&mut state, Msg::Key(Key::Up));
        let drawn = frame_and_cursor(&state, cols, rows).0;
        assert!(
            drawn[1].contains("reply number 1"),
            "back at the top:\n{}",
            drawn.join("\n")
        );
        update(&mut state, Msg::Key(Key::End));
        let text = frame_and_cursor(&state, cols, rows).0.join("\n");
        assert!(text.contains("reply number 40"), "End:\n{text}");
        // A resize keeps the viewer open.
        update(
            &mut state,
            Msg::Resize {
                cols: cols + 4,
                rows,
            },
        );
        update(&mut state, Msg::Key(Key::Esc));
        assert_eq!(
            state.chat_view.scroll_from_bottom, scroll,
            "Esc restores the scroll"
        );
        let text = frame_and_cursor(&state, cols + 4, rows).0.join("\n");
        assert!(!text.contains("Esc/Ctrl+O close"), "{text}");
        update(&mut state, Msg::Key(Key::Ctrl('o')));
        update(&mut state, Msg::Key(Key::Ctrl('o')));
        assert_eq!(
            state.chat_view.scroll_from_bottom, scroll,
            "Ctrl+O closes too"
        );
        // From the focused input the draft stays as typed.
        update(&mut state, Msg::Key(Key::Enter));
        update(&mut state, Msg::Key(Key::Char('h')));
        update(&mut state, Msg::Key(Key::Ctrl('o')));
        let text = frame_and_cursor(&state, cols + 4, rows).0.join("\n");
        assert!(text.contains("Esc/Ctrl+O close"), "{text}");
        update(&mut state, Msg::Key(Key::Char('x')));
        update(&mut state, Msg::Key(Key::Esc));
        assert_eq!(state.chat_view.draft, "h");
        assert_eq!(state.chat_view.mode, bots_tui::state::ChatMode::Typing);
    }
}

/// A reply taller than the pane is read whole in the viewer: walking it from the top with `Down`
/// draws every one of its lines.
#[test]
fn tx_18_a_turn_taller_than_the_pane_is_read_whole_in_the_viewer() {
    let text: Vec<String> = (1..=61).map(|at| format!("tall line {at:02}")).collect();
    let mut transcript = numbered_transcript(2);
    transcript
        .messages
        .push(message(Role::Bot, &text.join("\n"), "bot"));
    let mut state = chat_at_rest(60, 40, transcript);
    update(&mut state, Msg::Key(Key::Ctrl('o')));
    update(&mut state, Msg::Key(Key::Home));
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..80 {
        for row in frame_and_cursor(&state, 60, 40).0 {
            if let Some(at) = row.find("tall line ") {
                seen.insert(row[at..at + 12].to_string());
            }
        }
        update(&mut state, Msg::Key(Key::Down));
    }
    assert_eq!(seen.len(), 61, "{seen:?}");
}

/// A reply taller than the pane at 80x24 shows from its start and says on its last row that more of
/// it is below, with the key that reads it whole, and the marker's row is one the reply gave up.
#[test]
fn a_reply_taller_than_the_pane_says_more_is_below() {
    let text: Vec<String> = (1..=40).map(|at| format!("tall line {at:02}")).collect();
    let mut transcript = numbered_transcript(2);
    transcript
        .messages
        .push(message(Role::Bot, &text.join("\n"), "bot"));
    let state = chat_at_rest(80, 24, transcript);
    let rows = frame_and_cursor(&state, 80, 24).0;
    let text = rows.join("\n");
    assert!(text.contains("tall line 01"), "{text}");
    let marker = rows
        .iter()
        .position(|row| row.contains("more lines") && row.contains("Ctrl+O"))
        .unwrap_or_else(|| panic!("no more-below marker: {text}"));
    let last_shown = rows
        .iter()
        .rposition(|row| row.contains("tall line "))
        .unwrap_or_else(|| panic!("no reply line: {text}"));
    assert_eq!(marker, last_shown + 1, "{text}");
    // The marker counts the lines it hides.
    let shown = rows.iter().filter(|row| row.contains("tall line ")).count();
    assert!(
        rows[marker].contains(&format!("{} more lines", 40 - shown)),
        "{text}"
    );
}

/// A reply that fits its pane draws no more-below marker.
#[test]
fn a_reply_that_fits_draws_no_more_below_marker() {
    let mut transcript = numbered_transcript(2);
    transcript
        .messages
        .push(message(Role::Bot, "short one\nshort two", "bot"));
    let state = chat_at_rest(80, 24, transcript);
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(!text.contains("more lines"), "{text}");
}

/// A Chat state on `hello` with the composer focused, the draft `keep` and this history.
fn typing_with_history(history: &[&str]) -> State {
    let mut state = chat_at_rest(80, 24, fresh_transcript());
    state.chat_view.history = history.iter().map(|line| line.to_string()).collect();
    update(&mut state, Msg::Key(Key::Enter));
    for c in "keep".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    state
}

/// `Ctrl+R` while typing searches the history newest first: typing narrows to the newest line
/// holding the text, `Ctrl+R` again steps older, `Enter` puts the match in the draft and sends
/// nothing, and `Esc` restores the draft. No match, or an empty history, leaves the draft alone.
#[test]
fn tx_05_ctrl_r_searches_the_history_newest_first() {
    let mut state = typing_with_history(&["status", "run triage", "run digest"]);
    update(&mut state, Msg::Key(Key::Ctrl('r')));
    for c in "run".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    assert_eq!(state.chat_view.draft, "run digest");
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(text.contains("history: run"), "{text}");
    update(&mut state, Msg::Key(Key::Ctrl('r')));
    assert_eq!(state.chat_view.draft, "run triage");
    update(&mut state, Msg::Key(Key::Ctrl('r')));
    assert_eq!(
        state.chat_view.draft, "run triage",
        "no older match stays put"
    );
    assert!(
        update(&mut state, Msg::Key(Key::Enter)).is_empty(),
        "Enter sends nothing"
    );
    assert_eq!(state.chat_view.draft, "run triage");
    assert_eq!(state.chat_view.mode, ChatMode::Typing);
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(!text.contains("history: "), "{text}");

    let mut state = typing_with_history(&["status", "run triage", "run digest"]);
    update(&mut state, Msg::Key(Key::Ctrl('r')));
    for c in "run".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    update(&mut state, Msg::Key(Key::Esc));
    assert_eq!(state.chat_view.draft, "keep", "Esc restores the draft");
    assert_eq!(state.chat_view.mode, ChatMode::Typing);

    let mut state = typing_with_history(&["status"]);
    update(&mut state, Msg::Key(Key::Ctrl('r')));
    for c in "zzz".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    assert_eq!(state.chat_view.draft, "keep");
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(text.contains("no match"), "{text}");
    update(&mut state, Msg::Key(Key::Backspace));
    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.draft, "keep", "no match leaves the draft");

    let mut state = typing_with_history(&[]);
    update(&mut state, Msg::Key(Key::Ctrl('r')));
    update(&mut state, Msg::Key(Key::Char('s')));
    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(
        state.chat_view.draft, "keep",
        "an empty history leaves the draft"
    );
}

/// `Ctrl+F` searches the transcript: typing highlights every match, `Enter` brings the newest into
/// view, `n` and `N` step older and newer, and `Esc` closes the search with the scroll restored.
/// A search with no match moves nothing.
#[test]
fn tx_16_ctrl_f_finds_and_steps_through_transcript_matches() {
    let mut transcript = numbered_transcript(40);
    for at in [4usize, 19, 34] {
        transcript.messages[at].text = format!("deploy number {}", at + 1);
    }
    let mut state = chat_at_rest(80, 24, transcript);
    update(&mut state, Msg::Key(Key::Ctrl('f')));
    for c in "deploy".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(text.contains("search: deploy"), "{text}");
    assert_eq!(
        state.chat_view.scroll_from_bottom, 0,
        "typing moves nothing"
    );
    update(&mut state, Msg::Key(Key::Enter));
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(text.contains("deploy number 35"), "Enter:\n{text}");
    let (x, y) = cell_of(&state, "deploy number 35");
    let frame = bots_tui::selection::frame(&state);
    assert!(
        frame[(x + 1, y)]
            .modifier
            .contains(ratatui::style::Modifier::BOLD),
        "a match is highlighted"
    );
    update(&mut state, Msg::Key(Key::Char('n')));
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(text.contains("deploy number 20"), "n:\n{text}");
    update(&mut state, Msg::Key(Key::Char('n')));
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(text.contains("deploy number 5"), "n again:\n{text}");
    update(&mut state, Msg::Key(Key::Char('N')));
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(text.contains("deploy number 20"), "N:\n{text}");
    update(&mut state, Msg::Key(Key::Esc));
    assert_eq!(
        state.chat_view.scroll_from_bottom, 0,
        "Esc restores the scroll"
    );
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(!text.contains("search: "), "{text}");

    // No match: the line says so and Enter moves nothing; from the focused input too.
    update(&mut state, Msg::Key(Key::Enter));
    update(&mut state, Msg::Key(Key::Char('h')));
    update(&mut state, Msg::Key(Key::Ctrl('f')));
    for c in "zzz".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    let text = frame_and_cursor(&state, 80, 24).0.join("\n");
    assert!(text.contains("no match"), "{text}");
    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.scroll_from_bottom, 0);
    update(&mut state, Msg::Key(Key::Esc));
    assert_eq!(state.chat_view.draft, "h", "the draft is kept");
}

/// While turns are cut from the top of the window, its first row names the newest operator line
/// above it beside the earlier count, clipped to the row, and names none when no operator line is
/// above it.
#[test]
fn tx_22_the_earlier_marker_names_the_operator_line_above_the_window() {
    let mut transcript = numbered_transcript(20);
    transcript.messages.insert(
        0,
        message(Role::Human, "status of every bot right now", "ada"),
    );
    transcript
        .messages
        .insert(1, message(Role::Human, "run triage 中文 please", "ada"));
    for (cols, rows) in [(80u16, 24u16), (44, 24)] {
        let state = chat_at_rest(cols, rows, transcript.clone());
        let drawn = frame_and_cursor(&state, cols, rows).0;
        let top = drawn
            .iter()
            .find(|row| row.contains("lines above"))
            .unwrap_or_else(|| panic!("no earlier marker:\n{}", drawn.join("\n")));
        let named = if cols >= 80 { "run triage 中" } else { "run" };
        assert!(top.contains(named), "{cols}: {top}");
        assert!(!top.contains("status of every"), "{cols}: only the newest");
        // The clipped marker stays inside the pane's text columns, so the cell one in from the
        // edge, where a box's side once stood, stays blank.
        assert_eq!(
            top.chars().nth(usize::from(cols) - 2),
            Some(' '),
            "{cols}: {top}"
        );
    }
    let state = chat_at_rest(80, 24, numbered_transcript(20));
    let drawn = frame_and_cursor(&state, 80, 24).0;
    let top = drawn
        .iter()
        .find(|row| row.contains("lines above"))
        .expect("a marker");
    assert!(
        support::inner(top).ends_with("PgUp"),
        "no operator line: {top}"
    );
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Send Outcome Fixes
// ───────────────────────────────────────────────────────────────────

/// A chat on `hello` with the fixture transcript, the composer focused and `hi` sent, so the send
/// is out and the reply is the next message.
fn hello_sent() -> State {
    let mut state = support::base(80, 24);
    land_chat(&mut state, "chat-transcript.json");
    update(&mut state, Msg::Key(Key::Enter));
    for c in "hi".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(effects.len(), 1, "the send goes out: {effects:?}");
    state
}

/// The reply to the `hi` send of `hello_sent`, with the exit code and the line it left.
fn reply(state: &mut State, code: i32, warning: Option<&str>) -> Vec<Effect> {
    update(
        state,
        Msg::ChatSent {
            bot: support::hello(),
            conversation: None,
            text: "hi".to_string(),
            outcome: Ok(bots_tui::state::ChatOk {
                code,
                warning: warning.map(str::to_string),
            }),
        },
    )
}

/// A send whose run failed after the message was appended puts the line back in the draft, so the
/// notice's `Enter sends it again` sends it, and a send that went through with a stray stderr line
/// never offers a resend that would send nothing.
#[test]
fn tx_00_a_failed_send_offers_enter_send_again_only_with_its_text_back() {
    let mut state = hello_sent();
    reply(
        &mut state,
        1,
        Some("bots: chat --message exited 1: run failed"),
    );
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("Enter sends it again"), "{drawn}");
    assert_eq!(
        state.chat_view.draft, "hi",
        "the failed line is back to send again"
    );
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(
        effects,
        vec![Effect::ChatSend {
            bot: support::hello(),
            text: "hi".to_string(),
        }],
        "Enter sends the failed line again"
    );

    let mut state = hello_sent();
    reply(&mut state, 0, Some("bots: a note the send left"));
    assert_eq!(
        state.chat_view.draft, "",
        "a send that went through keeps no draft"
    );
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(!drawn.contains("send again"), "{drawn}");
}

/// A reply with no text draws a muted `(empty reply)` after its mark, never a bare mark.
#[test]
fn tx_00_an_empty_reply_draws_a_muted_empty_reply_line() {
    let mut transcript = fresh_transcript();
    transcript.messages[1].text = String::new();
    let state = chat_state_at(80, 24, transcript);
    let look = Look::new(&SHEET, Tier::C256, true, false);
    let lines = body_lines(&state, &look);
    let empty = lines
        .iter()
        .find(|line| words(line).contains("(empty reply)"))
        .unwrap_or_else(|| {
            panic!(
                "no empty reply line:\n{}",
                lines.iter().map(words).collect::<Vec<_>>().join("\n")
            )
        });
    let span = empty
        .spans
        .iter()
        .find(|span| span.content.contains("(empty reply)"))
        .expect("the words are one span");
    assert_eq!(span.style, look.role(|roles| roles.row_meta), "muted ink");
}

// ───────────────────────────────────────────────────────────────────
// MODULE: Queued Line
// ───────────────────────────────────────────────────────────────────

/// Types each character of `text` into the focused composer.
fn type_text(state: &mut State, text: &str) {
    for c in text.chars() {
        update(state, Msg::Key(Key::Char(c)));
    }
}

/// The text of the queued line, absent when none is held.
fn queued_text(state: &State) -> Option<String> {
    state
        .chat_view
        .queued
        .as_ref()
        .map(|queued| queued.text.clone())
}

/// `Enter` during a send holds the draft as one queued line, drawn in the muted ink on the row
/// directly above the composer, and sends nothing until the first send returns. Then the queued
/// line goes out as typed to the same bot.
#[test]
fn tx_06_enter_during_a_send_queues_the_draft_and_sends_it_when_the_send_returns() {
    let mut state = hello_sent();
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(
        drawn.contains("Enter queue"),
        "the footer offers the queue:\n{drawn}"
    );
    type_text(&mut state, "next one");
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(
        effects,
        Vec::new(),
        "nothing is sent while the first send is out"
    );
    assert_eq!(state.chat_view.draft, "");
    assert_eq!(queued_text(&state).as_deref(), Some("next one"));

    let frame = draw_frame(&state, 80, 24);
    let rule = top_rule_row(&frame);
    assert!(
        frame[rule - 1].contains("next one"),
        "the queued line stands directly above the composer:\n{}",
        frame.join("\n")
    );
    assert!(
        !frame.join("\n").contains("Enter queue"),
        "one line at a time"
    );
    let look = Look::new(&SHEET, Tier::C256, true, false);
    let last = body_lines(&state, &look)
        .pop()
        .expect("the pane draws rows");
    assert!(words(&last).contains("next one"), "{}", words(&last));
    for span in &last.spans {
        assert_eq!(
            last.style.patch(span.style),
            look.role(|roles| roles.row_meta),
            "muted ink"
        );
    }

    let effects = reply(&mut state, 0, None);
    assert!(
        effects.contains(&Effect::ChatSend {
            bot: support::hello(),
            text: "next one".to_string(),
        }),
        "the queued line goes out when the send returns: {effects:?}"
    );
    assert_eq!(queued_text(&state), None);
    assert_eq!(
        state
            .chat_view
            .sending
            .as_ref()
            .map(|sending| sending.text.as_str()),
        Some("next one")
    );
}

/// An empty draft queues nothing, and with a line queued a second `Enter` keeps its draft.
#[test]
fn tx_06_an_empty_draft_or_a_second_enter_queues_nothing() {
    let mut state = hello_sent();
    assert_eq!(update(&mut state, Msg::Key(Key::Enter)), Vec::new());
    assert_eq!(queued_text(&state), None, "an empty draft queues nothing");
    type_text(&mut state, "   ");
    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(queued_text(&state), None, "a blank draft queues nothing");
    update(&mut state, Msg::Key(Key::Ctrl('u')));

    type_text(&mut state, "first");
    update(&mut state, Msg::Key(Key::Enter));
    type_text(&mut state, "second");
    assert_eq!(update(&mut state, Msg::Key(Key::Enter)), Vec::new());
    assert_eq!(queued_text(&state).as_deref(), Some("first"));
    assert_eq!(state.chat_view.draft, "second", "the second draft stays");
}

/// `Up` keeps its meaning and recalls a sent line into the draft, and the queued line goes out as
/// it was typed whatever the draft does meanwhile.
#[test]
fn tx_06_up_recalls_history_and_the_queued_line_stays_as_typed() {
    let mut state = hello_sent();
    type_text(&mut state, "as typed");
    update(&mut state, Msg::Key(Key::Enter));
    update(&mut state, Msg::Key(Key::Up));
    assert!(!state.chat_view.draft.is_empty(), "Up recalls a sent line");
    type_text(&mut state, " edited");
    update(&mut state, Msg::Key(Key::Ctrl('w')));
    assert_eq!(queued_text(&state).as_deref(), Some("as typed"));
    let effects = reply(&mut state, 0, None);
    assert!(
        effects.contains(&Effect::ChatSend {
            bot: support::hello(),
            text: "as typed".to_string(),
        }),
        "{effects:?}"
    );
}

/// A send that exits 6 saved its line and queued it behind a bot busy with another run: the line
/// stays out of the draft, the line queued behind it goes out, the transcript is read again, and
/// the notice row carries the CLI's own sentence with no failed mark and no resend key in either
/// composer mode. A waiting line is no run that ended, so nothing is announced as finished or
/// failed. The sentence says nothing about waiting, so the exit code alone is what marks the line.
#[test]
fn tx_06_a_send_that_waits_for_a_busy_bot_is_not_put_back() {
    let waiting = "bots: hello is busy; the line is held for it";
    let mut state = hello_sent();
    type_text(&mut state, "later");
    update(&mut state, Msg::Key(Key::Enter));
    let effects = reply(&mut state, 6, Some(waiting));
    assert_eq!(
        state.chat_view.draft, "",
        "the saved line is back in the draft"
    );
    assert_eq!(queued_text(&state), None);
    assert!(
        effects.contains(&Effect::ChatSend {
            bot: support::hello(),
            text: "later".to_string(),
        }),
        "the line queued behind it goes out: {effects:?}"
    );
    assert!(
        effects.iter().any(|effect| matches!(
            effect,
            Effect::Fetch {
                surface: Surface::Chat,
                ..
            }
        )),
        "the saved line is read back: {effects:?}"
    );
    assert!(
        state.announced.is_none() && state.finished.is_none(),
        "a waiting line names a run that ended: {:?} {:?}",
        state.announced,
        state.finished
    );
    for mode in [ChatMode::Typing, ChatMode::Main] {
        state.chat_view.mode = mode;
        let (line, key) = chat_notice(&state).expect("the notice row holds the waiting line");
        assert_eq!(line.text, waiting, "{mode:?}");
        assert_eq!(
            key, None,
            "{mode:?}: the row draws its failed mark only beside a key, so a plain line has neither"
        );
        let frame = draw_frame(&state, 80, 24);
        let notice = frame
            .iter()
            .position(|line| line.contains("the line is held for it"))
            .unwrap_or_else(|| panic!("{mode:?} draws no notice row:\n{}", frame.join("\n")));
        assert!(
            !frame[notice].contains("send again") && !frame[notice].contains("Enter type"),
            "{mode:?}: {}",
            frame[notice]
        );
        assert!(
            frame[notice]
                .trim_start_matches([' ', '│'])
                .starts_with("bots: hello is busy"),
            "{mode:?}: the row draws no mark before the line: {}",
            frame[notice]
        );
    }
}

/// The next send that lands clean clears the waiting notice, so the row never keeps a sentence
/// about a line that has since run.
#[test]
fn tx_06_a_send_that_lands_clean_clears_the_waiting_notice() {
    let waiting = "bots: hello is busy; the line is held for it";
    let mut state = hello_sent();
    reply(&mut state, 6, Some(waiting));
    let (line, key) = chat_notice(&state).expect("the waiting notice is drawn");
    assert_eq!(line.text, waiting);
    assert_eq!(key, None);

    type_text(&mut state, "again");
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(
        effects,
        vec![Effect::ChatSend {
            bot: support::hello(),
            text: "again".to_string(),
        }],
        "the next line goes out"
    );
    reply(&mut state, 0, None);
    assert_eq!(
        state.last_error, None,
        "the waiting notice outlived the line that ran"
    );
}

/// A first send that fails sends no queued line after it: both lines go back to the draft, the
/// failed one first, so nothing typed is lost and nothing goes out of order.
#[test]
fn tx_06_a_failed_send_returns_the_queued_line_to_the_draft_after_the_failed_one() {
    let mut state = hello_sent();
    type_text(&mut state, "later");
    update(&mut state, Msg::Key(Key::Enter));
    let effects = update(
        &mut state,
        Msg::ChatSent {
            bot: support::hello(),
            conversation: None,
            text: "hi".to_string(),
            outcome: Err(ChatError {
                kind: FailKind::Exit(2),
                line: "bots: chat --message exited 2: nothing appended".to_string(),
            }),
        },
    );
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::ChatSend { .. } | Effect::ChatSendTo { .. })),
        "{effects:?}"
    );
    assert_eq!(queued_text(&state), None);
    assert_eq!(state.chat_view.draft, "hi later");

    let mut state = hello_sent();
    type_text(&mut state, "later");
    update(&mut state, Msg::Key(Key::Enter));
    let effects = reply(
        &mut state,
        1,
        Some("bots: chat --message exited 1: run failed"),
    );
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::ChatSend { .. } | Effect::ChatSendTo { .. })),
        "a failed run sends no queued line: {effects:?}"
    );
    assert_eq!(state.chat_view.draft, "hi later");
}

/// A first send that fails while the operator reads another bot or another conversation puts the
/// queued line into no draft there, and the status row names it, so the line is neither sent
/// nor lost without a word.
#[test]
fn tx_06_a_failed_send_names_a_queued_line_written_for_another_conversation() {
    let refused = || ChatError {
        kind: FailKind::Exit(2),
        line: "bots: chat --message exited 2: nothing appended".to_string(),
    };
    for elsewhere in ["bot", "conversation"] {
        let mut state = hello_sent();
        type_text(&mut state, "later");
        update(&mut state, Msg::Key(Key::Enter));
        if elsewhere == "bot" {
            state.chat_view.bot = Some(bots_tui::ids::BotId("charlie".to_string()));
        } else {
            state.chat_view.conversation = Some("other".to_string());
        }
        update(
            &mut state,
            Msg::ChatSent {
                bot: support::hello(),
                conversation: None,
                text: "hi".to_string(),
                outcome: Err(refused()),
            },
        );
        assert_eq!(queued_text(&state), None);
        assert!(
            !state.chat_view.draft.contains("later"),
            "another {elsewhere}'s draft took the queued line: {:?}",
            state.chat_view.draft
        );
        let line = state.last_error.as_ref().expect("the status row speaks");
        assert!(
            line.text.contains("queued line to hello not sent"),
            "{elsewhere}: {}",
            line.text
        );
    }
}

/// A send that fails after the operator moved to another conversation of the same bot puts its
/// line into no draft there, so `Enter` never sends it to a conversation it was not written for,
/// and the status row still names the failure. A failure on the conversation it came from still
/// puts the line back.
#[test]
fn tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from() {
    let refused = || ChatError {
        kind: FailKind::Exit(2),
        line: "bots: chat --message exited 2: nothing appended".to_string(),
    };
    let mut state = hello_sent();
    let sent_from = state.chat_view.conversation.clone();
    state.chat_view.conversation = Some("other".to_string());
    update(
        &mut state,
        Msg::ChatSent {
            bot: support::hello(),
            conversation: None,
            text: "hi".to_string(),
            outcome: Err(refused()),
        },
    );
    assert!(
        !state.chat_view.draft.contains("hi"),
        "another conversation's draft took the failed line: {:?}",
        state.chat_view.draft
    );
    let line = state.last_error.as_ref().expect("the status row speaks");
    assert!(line.text.contains("nothing appended"), "{}", line.text);

    let mut state = hello_sent();
    assert_eq!(state.chat_view.conversation, sent_from);
    update(
        &mut state,
        Msg::ChatSent {
            bot: support::hello(),
            conversation: None,
            text: "hi".to_string(),
            outcome: Err(refused()),
        },
    );
    assert_eq!(state.chat_view.draft, "hi");
}

/// The resend key sends whatever the draft holds, so a refused line keeps its key only on the
/// conversation it was written for: another conversation shows the refusal without a key, and the
/// key comes back with the conversation the draft belongs to.
#[test]
fn tx_06_a_failed_send_draws_no_resend_key_on_another_conversation() {
    let refused = || ChatError {
        kind: FailKind::Exit(2),
        line: "bots: chat --message exited 2: nothing appended".to_string(),
    };
    let mut state = hello_sent();
    update(
        &mut state,
        Msg::ChatSent {
            bot: support::hello(),
            conversation: None,
            text: "hi".to_string(),
            outcome: Err(refused()),
        },
    );
    assert_eq!(
        state.chat_view.draft, "hi",
        "the failed line is back to send again"
    );
    let (_, key) = chat_notice(&state).expect("the notice row holds the refusal");
    assert_eq!(
        key,
        Some(NoticeKey::Resend),
        "the conversation it was written for keeps its key"
    );

    state.chat_view.conversation = Some("other".to_string());
    let (line, key) = chat_notice(&state).expect("the notice row holds the refusal");
    assert_eq!(
        key, None,
        "the key would send the shared draft into another conversation: {}",
        line.text
    );

    state.chat_view.conversation = None;
    let (_, key) = chat_notice(&state).expect("the notice row holds the refusal");
    assert_eq!(
        key,
        Some(NoticeKey::Resend),
        "the key comes back on the conversation the draft belongs to"
    );
}

/// A refusal that landed while another bot was on screen put the line into no draft there, so its
/// row names the bot and the first words of the line that did not go out.
#[test]
fn tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words() {
    let mut state = hello_sent();
    state.chat_view.bot = Some(BotId("charlie".to_string()));
    update(
        &mut state,
        Msg::ChatSent {
            bot: support::hello(),
            conversation: None,
            text: "please check the weekly digest".to_string(),
            outcome: Err(ChatError {
                kind: FailKind::Exit(2),
                line: "bots: chat --message exited 2: nothing appended".to_string(),
            }),
        },
    );
    assert_eq!(
        state.last_error,
        Some(StatusLine {
            source: Source::ChatSend,
            text:
                "hello: not sent: please check the weekly digest: bots: chat --message exited 2: \
                   nothing appended"
                    .to_string(),
        })
    );
    assert_eq!(
        state.chat_view.draft, "",
        "another bot's draft took no line"
    );
}

/// The quit hint says a queued line is not sent, so a second exit press never drops it unseen.
#[test]
fn tx_06_the_quit_hint_names_a_queued_line_it_drops() {
    let mut state = hello_sent();
    type_text(&mut state, "later");
    update(&mut state, Msg::Key(Key::Enter));
    update(&mut state, Msg::Key(Key::Ctrl('d')));
    let hint = bots_tui::state::exit_hint_text(&state, 80).expect("the hint is armed");
    assert_eq!(hint, "Second Ctrl+D quits · the queued line is not sent");
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("queued line is not sent"), "{drawn}");
}

/// The queued line belongs to its conversation, so another conversation of the same bot draws no
/// queued row.
#[test]
fn tx_06_another_conversation_draws_no_queued_line() {
    let mut state = hello_sent();
    // The queued words are ones no other part of the frame draws, so the case reads the queued
    // row alone.
    type_text(&mut state, "parked-line");
    update(&mut state, Msg::Key(Key::Enter));
    assert!(draw_frame(&state, 80, 24)
        .join("\n")
        .contains("parked-line"));
    state.chat_view.conversation = Some("other".to_string());
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(
        !drawn.contains("queued ·") && !drawn.contains("parked-line"),
        "{drawn}"
    );
}

/// A click on the queued line focuses the composer and leaves the line as typed, and with the
/// queued line drawn under it the notice row's key label still takes its own click.
#[test]
fn tx_06_a_click_on_the_queued_line_focuses_the_composer_and_the_notice_keeps_its_click() {
    let mut state = hello_sent();
    state.mouse = true;
    type_text(&mut state, "waiting");
    update(&mut state, Msg::Key(Key::Enter));
    // Esc would stop the send that is out, so Ctrl+C leaves the input.
    update(&mut state, Msg::Key(Key::Ctrl('c')));
    assert_eq!(state.chat_view.mode, ChatMode::Main);
    let frame = draw_frame(&state, 80, 24);
    let row = frame
        .iter()
        .position(|line| line.contains("waiting"))
        .expect("the queued line is drawn");
    update(
        &mut state,
        Msg::Click {
            column: 6,
            row: row as u16,
        },
    );
    assert_eq!(state.chat_view.mode, ChatMode::Typing, "the click focuses");
    assert_eq!(queued_text(&state).as_deref(), Some("waiting"));
    update(&mut state, Msg::Release);

    update(&mut state, Msg::Key(Key::Ctrl('c')));
    state.last_error = Some(StatusLine {
        source: Source::ChatSend,
        text: "bots: chat --message exited 2: refused".to_string(),
    });
    state.chat_view.notice_target = Some((support::hello(), None));
    let frame = draw_frame(&state, 80, 24);
    let notice = frame
        .iter()
        .position(|line| line.contains("Enter type") && line.contains("refused"))
        .unwrap_or_else(|| panic!("no notice:\n{}", frame.join("\n")));
    assert!(
        frame[notice + 1].contains("waiting"),
        "the queued line stands under the notice"
    );
    let column = frame[notice].find("Enter type").expect("the label") as u16;
    let column = frame[notice][..usize::from(column)].chars().count() as u16;
    update(
        &mut state,
        Msg::Click {
            column: column + 1,
            row: notice as u16,
        },
    );
    assert_eq!(
        state.chat_view.mode,
        ChatMode::Typing,
        "the label's click runs Enter"
    );
}

// ───────────────────────────────────────────────────────────────────
// MODULE: History And Search Review Fixes
// ───────────────────────────────────────────────────────────────────

/// The column of the first cell of `text` on a drawn row, counted in characters.
fn column_of(row: &str, text: &str) -> u16 {
    let at = row
        .find(text)
        .unwrap_or_else(|| panic!("{text:?} not on {row:?}"));
    row[..at].chars().count() as u16
}

/// A tab click with the transcript search or the viewer open closes it, so the new tab's keys
/// work and nothing of the Chat line is left open where nothing draws it.
#[test]
fn tx_16_a_tab_click_closes_the_search_and_the_viewer() {
    for open in ["search", "viewer", "history"] {
        let mut state = chat_at_rest(80, 24, numbered_transcript(40));
        state.mouse = true;
        match open {
            "search" => {
                update(&mut state, Msg::Key(Key::Ctrl('f')));
                type_text(&mut state, "reply");
                update(&mut state, Msg::Key(Key::Enter));
            }
            "viewer" => {
                update(&mut state, Msg::Key(Key::Ctrl('o')));
            }
            _ => {
                update(&mut state, Msg::Key(Key::Enter));
                type_text(&mut state, "hi");
                update(&mut state, Msg::Key(Key::Enter));
                update(&mut state, Msg::Key(Key::Ctrl('r')));
                assert!(state.history_search.is_some());
            }
        }
        let frame = draw_frame(&state, 80, 24);
        let column = column_of(&frame[0], "Activity");
        update(&mut state, Msg::Click { column, row: 0 });
        update(&mut state, Msg::Release);
        assert!(
            state.history_search.is_none(),
            "{open}: history search left open"
        );
        assert_eq!(
            state.active_tab,
            Tab::Activity,
            "{open}: the click moves the tab"
        );
        assert!(
            state.transcript_search.is_none(),
            "{open}: search left open"
        );
        assert!(state.viewer.is_none(), "{open}: viewer left open");
        update(&mut state, Msg::Key(Key::Alt('2')));
        assert_eq!(
            state.active_tab,
            Tab::Inbox,
            "{open}: the new tab's keys work"
        );
    }
}

/// A click on a tab label switches the tab while the composer is focused, as `Alt+1..4` does, and
/// the unsent draft is there unchanged on the way back.
#[test]
fn tx_26_a_tab_click_from_the_focused_composer_switches_and_keeps_the_draft() {
    let mut state = typing_text("half written");
    state.mouse = true;
    assert_eq!(state.chat_view.mode, ChatMode::Typing);
    let frame = draw_frame(&state, 80, 24);
    let column = column_of(&frame[0], "Activity");
    update(&mut state, Msg::Click { column, row: 0 });
    update(&mut state, Msg::Release);
    assert_eq!(state.active_tab, Tab::Activity, "the click moves the tab");

    let frame = draw_frame(&state, 80, 24);
    let column = column_of(&frame[0], "Chat");
    update(&mut state, Msg::Click { column, row: 0 });
    update(&mut state, Msg::Release);
    assert_eq!(state.active_tab, Tab::Chat);
    assert_eq!(state.chat_view.draft, "half written", "the draft is kept");
    assert_eq!(state.chat_view.caret, "half written".chars().count());
}

/// A drag over a viewer line copies that line at every width, the bots sidebar's included, and the
/// copy reads the viewer's own cells rather than the transcript rows hidden under it.
#[test]
fn tx_18_a_drag_in_the_viewer_copies_its_line_beside_the_sidebar_too() {
    for (cols, rows) in [(80u16, 24u16), (140, 40)] {
        let mut state = chat_at_rest(cols, rows, numbered_transcript(40));
        state.mouse = true;
        update(&mut state, Msg::Key(Key::Ctrl('o')));
        let frame = draw_frame(&state, cols, rows);
        let row = frame
            .iter()
            .position(|line| line.contains("reply number 38"))
            .unwrap_or_else(|| panic!("{cols}x{rows}:\n{}", frame.join("\n")));
        let column = column_of(&frame[row], "reply number 38");
        let row = row as u16;
        update(&mut state, Msg::Click { column, row });
        update(
            &mut state,
            Msg::Drag {
                column: column + 14,
                row,
            },
        );
        let effects = update(&mut state, Msg::Release);
        assert!(
            effects.iter().any(
                |effect| matches!(effect, Effect::Copy { text } if text.contains("reply number 38"))
            ),
            "{cols}x{rows}: the drag copied nothing: {effects:?}"
        );
    }
}

/// A click anywhere on the viewer leaves the hidden Chat pane alone, so `Esc` finds the window
/// where it was, and a selection made in the viewer ends with it.
#[test]
fn tx_18_clicks_in_the_viewer_leave_the_chat_window_and_esc_clears_its_selection() {
    for (cols, rows) in [(80u16, 24u16), (140, 40)] {
        let mut state = chat_at_rest(cols, rows, numbered_transcript(40));
        state.mouse = true;
        for _ in 0..5 {
            update(&mut state, Msg::Key(Key::Up));
        }
        let scroll = state.chat_view.scroll_from_bottom;
        update(&mut state, Msg::Key(Key::Ctrl('o')));
        for row in 2..rows - 3 {
            for column in [2, cols / 2] {
                update(&mut state, Msg::Click { column, row });
                update(&mut state, Msg::Release);
            }
        }
        assert!(
            state.viewer.is_some(),
            "{cols}x{rows}: a click closed the viewer"
        );
        assert_eq!(state.active_tab, Tab::Chat);
        update(&mut state, Msg::Click { column: 3, row: 4 });
        update(&mut state, Msg::Drag { column: 12, row: 4 });
        assert!(state.selection.is_some(), "{cols}x{rows}: the drag selects");
        update(&mut state, Msg::Key(Key::Esc));
        assert_eq!(
            state.chat_view.scroll_from_bottom, scroll,
            "{cols}x{rows}: the Chat window moved under the viewer"
        );
        assert_eq!(
            state.selection, None,
            "{cols}x{rows}: the selection outlived the viewer"
        );
    }
}

/// With the composer focused, the transcript search still takes a paste into its text and runs
/// the scroll keys on the transcript, leaving the draft and its caret alone; after `Enter`,
/// `Ctrl+F` takes typing again.
#[test]
fn tx_16_from_the_focused_input_the_search_takes_the_paste_and_the_scroll_keys() {
    let mut state = chat_at_rest(80, 24, numbered_transcript(40));
    update(&mut state, Msg::Key(Key::Enter));
    type_text(&mut state, "h");
    state.chat_view.history = vec!["old line".to_string()];
    update(&mut state, Msg::Key(Key::Ctrl('f')));
    update(&mut state, Msg::Paste("number 3\nmore".to_string()));
    let search = state
        .transcript_search
        .as_ref()
        .expect("the search is open");
    assert_eq!(
        search.query, "number 3",
        "the paste's first line is the search text"
    );
    assert_eq!(state.chat_view.draft, "h");

    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(
        state.chat_view.draft, "h",
        "Up recalled history under the search"
    );
    let after_up = state.chat_view.scroll_from_bottom;
    assert!(after_up > 0, "Up scrolls the transcript");
    update(&mut state, Msg::Key(Key::PageUp));
    assert!(
        state.chat_view.scroll_from_bottom > after_up,
        "PgUp pages up"
    );
    update(&mut state, Msg::Key(Key::Home));
    assert_eq!(state.chat_view.caret, 1, "Home leaves the caret");
    assert_eq!(
        state.chat_view.scroll_from_bottom,
        bots_tui::layout::chat::chat_max_scroll(&state),
        "Home jumps to the first message"
    );
    update(&mut state, Msg::Key(Key::End));
    assert_eq!(
        state.chat_view.scroll_from_bottom, 0,
        "End jumps to the newest"
    );

    update(&mut state, Msg::Key(Key::Enter));
    assert!(!state.transcript_search.as_ref().expect("open").typing);
    update(&mut state, Msg::Key(Key::Ctrl('f')));
    type_text(&mut state, "9");
    assert_eq!(
        state.transcript_search.as_ref().expect("open").query,
        "number 39",
        "Ctrl+F takes typing again"
    );
}

/// Forty replies with `deploy` in the eleventh and the thirty-first, and `streamed` more replies
/// after them that also hold it.
fn deploy_transcript(streamed: usize) -> Transcript {
    let mut transcript = numbered_transcript(40);
    transcript.messages[10].text = "deploy eleven".to_string();
    transcript.messages[30].text = "deploy thirty-one".to_string();
    for at in 41..41 + streamed {
        let mut one = message(Role::Bot, &format!("deploy streamed {at}"), "bot");
        one.id = format!("m-{at}");
        transcript.messages.push(one);
    }
    transcript
}

/// Replies that land while the search stands on a match keep its place: the label counts from
/// the newest with the new matches in, and `n` and `N` step from the match on screen.
#[test]
fn tx_16_matches_keep_their_place_while_replies_land() {
    let mut state = chat_at_rest(80, 24, deploy_transcript(0));
    update(&mut state, Msg::Key(Key::Ctrl('f')));
    type_text(&mut state, "deploy");
    update(&mut state, Msg::Key(Key::Enter));
    update(&mut state, Msg::Key(Key::Char('n')));
    let line = bots_tui::layout::chat::chat_search_line(&state).expect("the search line");
    assert!(line.contains("2 of 2"), "{line}");

    land(
        &mut state,
        Surface::Chat,
        Payload::Chat(deploy_transcript(6)),
    );
    let line = bots_tui::layout::chat::chat_search_line(&state).expect("the search line");
    assert!(
        line.contains("8 of 8"),
        "the oldest match is 8 of 8 now: {line}"
    );
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("deploy eleven"), "{drawn}");

    update(&mut state, Msg::Key(Key::Char('N')));
    let line = bots_tui::layout::chat::chat_search_line(&state).expect("the search line");
    assert!(
        line.contains("7 of 8"),
        "N steps newer from the match on screen: {line}"
    );
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("deploy thirty-one"), "{drawn}");
}

/// Whether the effects quit the screen.
fn quits(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|effect| matches!(effect, Effect::Quit { .. }))
}

/// A paste types its first line into the open history search, never into the draft.
#[test]
fn tx_05_a_paste_types_into_the_history_search() {
    let mut state = chat_at_rest(80, 24, numbered_transcript(4));
    update(&mut state, Msg::Key(Key::Enter));
    state.chat_view.history = vec!["alpha line".to_string(), "beta line".to_string()];
    update(&mut state, Msg::Key(Key::Ctrl('r')));
    update(&mut state, Msg::Paste("alp\nignored".to_string()));
    let search = state
        .history_search
        .as_ref()
        .expect("the history search is open");
    assert_eq!(search.query, "alp");
    assert_eq!(
        state.chat_view.draft, "alpha line",
        "the match is previewed"
    );
}

/// With the history search or the viewer open, two `Ctrl+D` presses still quit the screen.
#[test]
fn tx_05_the_exit_keys_pass_through_the_history_search_and_the_viewer() {
    for open in ["history", "viewer"] {
        let mut state = chat_at_rest(80, 24, numbered_transcript(4));
        if open == "history" {
            update(&mut state, Msg::Key(Key::Enter));
            state.chat_view.history = vec!["alpha line".to_string()];
            update(&mut state, Msg::Key(Key::Ctrl('r')));
        } else {
            update(&mut state, Msg::Key(Key::Ctrl('o')));
        }
        let first = update(&mut state, Msg::Key(Key::Ctrl('d')));
        let second = update(&mut state, Msg::Key(Key::Ctrl('d')));
        assert!(
            quits(&first) || quits(&second),
            "{open}: Ctrl+D twice did not quit: {first:?} {second:?}"
        );
    }
}

/// The mouse wheel scrolls the open viewer and leaves the Chat window under it where it was.
#[test]
fn tx_18_the_wheel_scrolls_the_viewer() {
    let mut state = chat_at_rest(80, 24, numbered_transcript(40));
    state.mouse = true;
    update(&mut state, Msg::Key(Key::Ctrl('o')));
    let max = bots_tui::layout::chat::viewer_max(&state);
    update(&mut state, Msg::Wheel { up: true });
    assert_eq!(state.viewer, Some(max - 1), "the wheel scrolls the viewer");
    assert_eq!(
        state.chat_view.scroll_from_bottom, 0,
        "the Chat window stays"
    );
}

/// The transcript search marks its matches on the Chat pane only: never over the viewer and
/// never on another tab.
#[test]
fn tx_16_search_marks_draw_only_on_the_chat_pane() {
    let buffer = |state: &State| {
        let mut terminal =
            Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
        terminal
            .draw(|frame| screens::draw(frame, state, &Options::default()))
            .expect("the frame draws");
        terminal.backend().buffer().clone()
    };
    // Whether the search changes any body cell's look against the same frame without it.
    let marked = |state: &State| {
        let mut plain = state.clone();
        plain.transcript_search = None;
        let (with, without) = (buffer(state), buffer(&plain));
        (2..21u16).any(|y| (0..80u16).any(|x| with[(x, y)].style() != without[(x, y)].style()))
    };
    let mut state = chat_at_rest(80, 24, numbered_transcript(40));
    state.transcript_search = Some(bots_tui::state::TranscriptSearch {
        query: "reply".to_string(),
        ..Default::default()
    });
    assert!(marked(&state), "the pane marks its matches");
    state.viewer = Some(0);
    assert!(!marked(&state), "a mark landed on the viewer");
    state.viewer = None;
    state.active_tab = Tab::Activity;
    assert!(!marked(&state), "a mark landed on another tab");
}

// ───────────────────────────────────────────────────────────────────
// MODULE: External Editor
// ───────────────────────────────────────────────────────────────────

/// With neither `VISUAL` nor `EDITOR` set, `Ctrl+G` leaves the draft as it is and the status row
/// says so; with one set it hands the draft, chips expanded, to that editor.
#[test]
fn tx_15_ctrl_g_with_no_editor_says_so_and_with_one_opens_the_draft() {
    let mut state = chat_at_rest(80, 24, numbered_transcript(4));
    update(&mut state, Msg::Key(Key::Enter));
    type_text(&mut state, "keep me");
    state.editor = None;
    assert_eq!(update(&mut state, Msg::Key(Key::Ctrl('g'))), Vec::new());
    assert_eq!(state.chat_view.draft, "keep me");
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("set VISUAL or EDITOR"), "{drawn}");

    state.editor = Some(vec!["vi".to_string(), "-n".to_string()]);
    let effects = update(&mut state, Msg::Key(Key::Ctrl('g')));
    assert_eq!(
        effects,
        vec![Effect::OpenEditor {
            command: vec!["vi".to_string(), "-n".to_string()],
            draft: "keep me".to_string(),
        }]
    );
}

/// The file comes back as the whole draft without the editor's last line feed, an emptied file
/// empties the draft, and an editor that failed leaves the draft and says why.
#[test]
fn tx_15_the_editor_result_replaces_the_draft_or_names_why_not() {
    let mut state = chat_at_rest(80, 24, numbered_transcript(4));
    update(&mut state, Msg::Key(Key::Enter));
    type_text(&mut state, "before");
    bots_tui::update::chat::on_editor_done(&mut state, Ok("after\nsecond line\n".to_string()));
    assert_eq!(state.chat_view.draft, "after\nsecond line");
    assert_eq!(state.chat_view.caret, "after\nsecond line".chars().count());

    bots_tui::update::chat::on_editor_done(
        &mut state,
        Err("editor exited with status 1".to_string()),
    );
    assert_eq!(
        state.chat_view.draft, "after\nsecond line",
        "a failure keeps the draft"
    );
    let line = state.last_error.as_ref().expect("the status row says why");
    assert!(line.text.contains("exited with status 1"), "{}", line.text);

    bots_tui::update::chat::on_editor_done(&mut state, Ok(String::new()));
    assert_eq!(
        state.chat_view.draft, "",
        "an emptied file empties the draft"
    );
    assert_eq!(
        state.last_error, None,
        "a good return clears the editor's failure"
    );
}

// ───────────────────────────────────────────────────────────────────
// MODULE: At-Sign File List
// ───────────────────────────────────────────────────────────────────

/// A focused composer on `hello` with `text` typed.
fn typing_text(text: &str) -> State {
    let mut state = chat_at_rest(80, 24, numbered_transcript(4));
    update(&mut state, Msg::Key(Key::Enter));
    type_text(&mut state, text);
    state
}

/// Lands a listing on the open file list.
fn land_files(state: &mut State, files: &[&str]) {
    let id = state.file_list.as_ref().expect("the list is open").id;
    update(
        state,
        Msg::FilesListed {
            id,
            files: files.iter().map(|path| path.to_string()).collect(),
        },
    );
}

/// `@` at a word start opens the list and asks once for the files; typing narrows it, the arrows
/// move the highlight and `Enter` puts the highlighted relative path in place of the `@` and its
/// text, sending nothing. The list stands directly above the composer.
#[test]
fn tx_28_at_opens_a_file_list_that_narrows_and_inserts_the_path() {
    let mut state = typing_text("see ");
    let effects = update(&mut state, Msg::Key(Key::Char('@')));
    assert!(
        matches!(effects.as_slice(), [Effect::ListFiles { .. }]),
        "{effects:?}"
    );
    assert_eq!(state.chat_view.draft, "see @");
    land_files(
        &mut state,
        &["README.md", "src/app.rs", "src/lib.rs", "notes/a b 文字.md"],
    );
    let frame = draw_frame(&state, 80, 24);
    let rule = top_rule_row(&frame);
    assert!(
        frame[rule - 1].contains("Enter insert"),
        "{}",
        frame.join("\n")
    );
    assert!(frame.iter().any(|row| row.contains("README.md")));

    let effects = type_effects(&mut state, "src");
    assert!(
        effects.is_empty(),
        "typing asks for no new listing: {effects:?}"
    );
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(!drawn.contains("README.md"), "typing narrows:\n{drawn}");
    update(&mut state, Msg::Key(Key::Down));
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert!(effects.is_empty(), "Enter sends nothing: {effects:?}");
    assert_eq!(state.chat_view.draft, "see src/lib.rs");
    assert_eq!(state.chat_view.caret, "see src/lib.rs".chars().count());
    assert!(state.file_list.is_none());

    // A path with spaces and wide characters goes in whole.
    let mut state = typing_text("");
    update(&mut state, Msg::Key(Key::Char('@')));
    land_files(&mut state, &["notes/a b 文字.md"]);
    type_text(&mut state, "文");
    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.draft, "notes/a b 文字.md");
}

/// Types `text` and gathers every effect the keys gave.
fn type_effects(state: &mut State, text: &str) -> Vec<Effect> {
    text.chars()
        .flat_map(|c| update(state, Msg::Key(Key::Char(c))))
        .collect()
}

/// `@` in the middle of a word is a letter; `Esc` closes the list and keeps the typed text; a
/// space or a `Backspace` that removes the `@` closes it; and with no match the list says `no
/// files`, `Enter` closes it with the text kept and nothing is sent.
#[test]
fn tx_28_the_list_opens_only_at_a_word_start_and_closes_keeping_the_text() {
    let mut state = typing_text("mail");
    assert!(update(&mut state, Msg::Key(Key::Char('@'))).is_empty());
    assert!(state.file_list.is_none(), "a mid-word @ is a letter");
    assert_eq!(state.chat_view.draft, "mail@");

    let mut state = typing_text("");
    update(&mut state, Msg::Key(Key::Char('@')));
    land_files(&mut state, &["a.rs"]);
    type_text(&mut state, "zz");
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("no files"), "{drawn}");
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert!(effects.is_empty());
    assert!(state.file_list.is_none());
    assert_eq!(state.chat_view.draft, "@zz");

    let mut state = typing_text("");
    update(&mut state, Msg::Key(Key::Char('@')));
    type_text(&mut state, "ma");
    update(&mut state, Msg::Key(Key::Esc));
    assert!(state.file_list.is_none());
    assert_eq!(state.chat_view.draft, "@ma");
    assert_eq!(
        state.chat_view.mode,
        ChatMode::Typing,
        "Esc closes only the list"
    );

    let mut state = typing_text("");
    update(&mut state, Msg::Key(Key::Char('@')));
    update(&mut state, Msg::Key(Key::Char(' ')));
    assert!(state.file_list.is_none());
    assert_eq!(state.chat_view.draft, "@ ");

    let mut state = typing_text("x ");
    update(&mut state, Msg::Key(Key::Char('@')));
    update(&mut state, Msg::Key(Key::Backspace));
    assert!(state.file_list.is_none());
    assert_eq!(state.chat_view.draft, "x ");

    // A listing that lands after its list closed is dropped.
    let mut state = typing_text("");
    update(&mut state, Msg::Key(Key::Char('@')));
    let id = state.file_list.as_ref().expect("open").id;
    update(&mut state, Msg::Key(Key::Esc));
    update(
        &mut state,
        Msg::FilesListed {
            id,
            files: vec!["late.rs".to_string()],
        },
    );
    assert!(state.file_list.is_none());
}

/// The list's `@` index stays true to the draft: a click in the composer moves the caret and
/// closes the list, a failed send that rewrites the draft closes it, and an `Enter` on a list
/// whose index no longer stands on an `@` inserts nothing.
#[test]
fn tx_28_a_click_or_a_failed_send_closes_the_list_and_a_stale_index_inserts_nothing() {
    let mut state = typing_text("hello ");
    state.mouse = true;
    update(&mut state, Msg::Key(Key::Char('@')));
    land_files(&mut state, &["a.rs"]);
    let frame = draw_frame(&state, 80, 24);
    let row = frame
        .iter()
        .position(|line| line.contains("hello @"))
        .unwrap_or_else(|| panic!("no composer row:\n{}", frame.join("\n")));
    let byte = frame[row].find("hello @").expect("the draft");
    let column = frame[row][..byte].chars().count() + 1;
    update(
        &mut state,
        Msg::Click {
            column: column as u16,
            row: row as u16,
        },
    );
    update(&mut state, Msg::Release);
    assert!(
        state.file_list.is_none(),
        "a composer click closes the list"
    );
    assert_eq!(state.chat_view.draft, "hello @");

    let mut state = hello_sent();
    update(&mut state, Msg::Key(Key::Char('@')));
    land_files(&mut state, &["i @x.rs", "b.rs"]);
    update(
        &mut state,
        Msg::ChatSent {
            bot: support::hello(),
            conversation: None,
            text: "hi".to_string(),
            outcome: Err(ChatError {
                kind: FailKind::Exit(2),
                line: "bots: chat --message exited 2: nothing appended".to_string(),
            }),
        },
    );
    assert!(
        state.file_list.is_none(),
        "a rewritten draft closes the list"
    );
    assert_eq!(state.chat_view.draft, "hi @");

    let mut state = typing_text("ab");
    state.file_list = Some(bots_tui::state::FileList {
        id: 0,
        at: 0,
        files: Some(vec!["b.rs".to_string()]),
        selected: 0,
    });
    update(&mut state, Msg::Key(Key::Enter));
    assert!(state.file_list.is_none());
    assert_eq!(state.chat_view.draft, "ab", "a stale index inserts nothing");
}

/// The list reads every path and caps only the matches it shows, so a file that sorts past
/// the first 200 paths of a repository is found by typing its name, and no more than 200 matches
/// ever stand in the list for the arrows to reach.
#[test]
fn tx_28_a_file_past_the_first_200_is_found_by_its_name() {
    let repo = Scratch::new("past200");
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&repo.0)
        .status()
        .expect("git runs");
    assert!(init.success());
    for at in 0..250 {
        repo.file(&format!("f{at:03}.rs"));
    }
    repo.file("zeta.rs");
    let listed = bots_tui::data::list_files(&repo.0);
    assert!(
        listed.iter().any(|path| path == "zeta.rs"),
        "the listing reads past 200"
    );

    let mut state = typing_text("");
    update(&mut state, Msg::Key(Key::Char('@')));
    let paths: Vec<&str> = listed.iter().map(String::as_str).collect();
    land_files(&mut state, &paths);
    assert_eq!(
        bots_tui::state::file_list_matches(&state).len(),
        200,
        "at most 200 matches stand in the list"
    );
    for _ in 0..300 {
        update(&mut state, Msg::Key(Key::Down));
    }
    assert_eq!(
        state.file_list.as_ref().map(|list| list.selected),
        Some(199)
    );
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(
        drawn.contains("f199.rs") && !drawn.contains("f200.rs"),
        "{drawn}"
    );

    type_text(&mut state, "zeta");
    assert_eq!(bots_tui::state::file_list_matches(&state), vec!["zeta.rs"]);
    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.draft, "zeta.rs");
}

/// While the file list holds the keys the footer offers none it takes for itself, so no `Enter
/// send` or `Esc leave` stands under a list where `Enter` inserts and `Esc` closes.
#[test]
fn tx_28_the_footer_offers_no_key_the_open_list_takes() {
    let mut state = typing_text("");
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("Enter send"), "{drawn}");
    update(&mut state, Msg::Key(Key::Char('@')));
    land_files(&mut state, &["a.rs"]);
    let drawn = draw_frame(&state, 80, 24).join("\n");
    for label in ["Enter send", "Esc leave", "Ctrl+J new line"] {
        assert!(!drawn.contains(label), "{label}:\n{drawn}");
    }
    assert!(drawn.contains("Enter insert"), "{drawn}");
}

/// A scratch folder named for this process and the case, removed when the test ends.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir =
            std::env::temp_dir().join(format!("bots-tui-files-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the scratch folder is created");
        Scratch(dir)
    }

    fn file(&self, path: &str) {
        let full = self.0.join(path);
        std::fs::create_dir_all(full.parent().expect("a parent")).expect("the folder is made");
        std::fs::write(full, "x").expect("the file is written");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// In a git repository the list is `git ls-files`' tracked and untracked files less the ignored
/// ones and every dot path, sorted, with spaces and non-ASCII names whole. Outside one the folder
/// is walked four levels deep, dot entries left out. Neither listing is capped. A
/// repository whose `git ls-files` fails gives no files.
#[test]
fn tx_28_the_list_reads_git_ls_files_or_walks_the_folder() {
    use bots_tui::data::list_files;

    let repo = Scratch::new("repo");
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&repo.0)
        .status()
        .expect("git runs");
    assert!(init.success());
    for path in [
        "b.rs",
        "a b.txt",
        "日本.md",
        "src/lib.rs",
        ".hidden/x.rs",
        "src/.env",
        "out/skip.log",
    ] {
        repo.file(path);
    }
    std::fs::write(repo.0.join(".gitignore"), "out/\n").expect("the ignore file is written");
    assert_eq!(
        list_files(&repo.0),
        vec!["a b.txt", "b.rs", "src/lib.rs", "日本.md"]
    );

    let plain = Scratch::new("plain");
    for path in [
        "one.rs",
        ".dot/x.rs",
        "a/b/c/four.rs",
        "a/b/c/d/five.rs",
        "a/.e.rs",
    ] {
        plain.file(path);
    }
    assert_eq!(list_files(&plain.0), vec!["a/b/c/four.rs", "one.rs"]);

    let many = Scratch::new("many");
    for at in 0..250 {
        many.file(&format!("f{at:03}.rs"));
    }
    let listed = list_files(&many.0);
    assert_eq!(listed.len(), 250, "the walk reads every file");

    // The repository listing keeps every path too, so a name past the first 200 can be found.
    let big = Scratch::new("big");
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&big.0)
        .status()
        .expect("git runs");
    assert!(init.success());
    for at in 0..201 {
        big.file(&format!("f{at:03}.rs"));
    }
    let listed = list_files(&big.0);
    assert_eq!(listed.len(), 201, "a repository's listing keeps every path");
    assert_eq!(listed.last().map(String::as_str), Some("f200.rs"));

    let broken = Scratch::new("broken");
    broken.file("kept.rs");
    std::fs::write(broken.0.join(".git"), "gitdir: /nonexistent/elsewhere\n")
        .expect("the broken pointer is written");
    assert_eq!(
        list_files(&broken.0),
        Vec::<String>::new(),
        "a failed git gives no files"
    );
}
