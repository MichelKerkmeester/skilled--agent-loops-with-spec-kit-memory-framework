// ───────────────────────────────────────────────────────────────────
// MODULE: Bot Identity Tests
// ───────────────────────────────────────────────────────────────────

//! A bot's alias where the screen names it, a conversation's title in the Chat tab, the key that
//! renames a conversation and the at-sign list that offers a bot's alias.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use bots_tui::cli::Program;
use bots_tui::components::footer_keys;
use bots_tui::components::sidebar::{compact_lines, sidebar_lines};
use bots_tui::components::status_line::status_text;
use bots_tui::ids::{BotId, Surface, Tab};
use bots_tui::keys::{FooterLine, Key};
use bots_tui::model::{
    ActivityPayload, ConversationList, ConversationSummary, Message, Role, RunState, StatusPayload,
    Transcript,
};
use bots_tui::state::{
    bot_name, bot_name_with_id, help_lines, AnswerError, AnswerOk, ChatMode, Effect, FailKind,
    Finished, Msg, Payload, Read, ReadError, Size, State,
};
use bots_tui::style::look::{Look, Tier};
use bots_tui::style::sheet::SHEET;
use bots_tui::text::title_line;
use bots_tui::update::update;
use ratatui::text::Line;

use super::support::{self, draw_frame, hello, land, land_chat, now};

// ───────────────────────────────────────────────────────────────────
// 2. HELPERS
// ───────────────────────────────────────────────────────────────────

/// A look over the sheet at a colour tier, for the parts drawn outside a frame.
fn look() -> Look {
    Look::new(&SHEET, Tier::C256, false, false)
}

/// The words one drawn line holds.
fn text(line: &Line<'_>) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

/// The status fixture with an alias on each named bot row and the same map on the checkout scope.
fn aliased_status(aliases: &[(&str, &str)]) -> StatusPayload {
    let mut status = support::status_fixture();
    for row in &mut status.rows {
        if row.kind != "bot" {
            continue;
        }
        if let Some((_, alias)) = aliases.iter().find(|(bot, _)| *bot == row.bot_id) {
            row.alias = Some((*alias).to_string());
        }
    }
    status
}

/// The chat state at one size with `hello` carrying the alias `helper`, and its transcript landed.
fn helper_state(cols: u16, rows: u16) -> State {
    let mut state = support::base(cols, rows);
    land(
        &mut state,
        Surface::Status,
        Payload::Status(aliased_status(&[("hello", "helper")])),
    );
    land_chat(&mut state, "chat-transcript.json");
    state
}

/// One conversation of a list read, with the title the runtime gave it.
fn titled(name: &str, title: Option<&str>, source: Option<&str>) -> ConversationSummary {
    ConversationSummary {
        conversation_id: name.to_string(),
        last_message_at: support::NOW.to_string(),
        title: title.map(str::to_string),
        title_source: source.map(str::to_string),
    }
}

/// Lands one list read on the chosen bot, as the worker's reply does.
fn land_list(state: &mut State, list: Vec<ConversationSummary>) {
    state.chat_view.listing = true;
    update(
        state,
        Msg::ConversationsListed {
            bot: hello(),
            outcome: Ok(Read {
                payload: Payload::Conversations(list),
                warning: None,
            }),
        },
    );
}

/// Types every character of `text` as one key press each.
fn type_keys(state: &mut State, text: &str) {
    for c in text.chars() {
        update(state, Msg::Key(Key::Char(c)));
    }
}

/// The rename the effects ask for, absent when none does.
fn rename_of(effects: &[Effect]) -> Option<(BotId, Option<String>, String)> {
    effects.iter().find_map(|effect| match effect {
        Effect::RenameConversation {
            bot,
            conversation,
            title,
        } => Some((bot.clone(), conversation.clone(), title.clone())),
        _ => None,
    })
}

// ───────────────────────────────────────────────────────────────────
// 3. ALIAS
// ───────────────────────────────────────────────────────────────────

/// A bot with an alias reads by its alias, the id stays in reach where it must, and a bot without
/// one reads by its id as before.
#[test]
fn id_a_bot_reads_by_its_alias_and_one_without_by_its_id() {
    let state = helper_state(120, 30);
    assert_eq!(bot_name(&state, "hello"), "helper");
    assert_eq!(bot_name_with_id(&state, "hello"), "helper (hello)");
    assert_eq!(bot_name(&state, "digest"), "digest");
    assert_eq!(bot_name_with_id(&state, "digest"), "digest");
}

/// The checkout's alias map names a bot too, for a status read whose rows carry no alias.
#[test]
fn id_the_checkout_alias_map_names_a_bot_its_row_does_not() {
    let mut status = support::status_fixture();
    status.checkout = Some(bots_tui::model::CheckoutScope {
        bots: vec!["digest".to_string(), "hello".to_string()],
        aliases: [("digest".to_string(), "dee".to_string())].into(),
        ..Default::default()
    });
    let mut state = support::base(120, 30);
    land(&mut state, Surface::Status, Payload::Status(status));
    assert_eq!(bot_name(&state, "digest"), "dee");
}

/// An alias outside the alias grammar is runtime text the screen will not draw as a name, so the
/// bot reads by its id: no escape, no capital and nothing over 32 characters stands in for it.
#[test]
fn id_an_alias_outside_the_grammar_reads_as_the_id() {
    for bad in [
        "\u{1b}[2Jgone",
        "Helper",
        "has space",
        "-lead",
        "",
        "a234567890123456789012345678901234",
    ] {
        let mut state = support::base(120, 30);
        land(
            &mut state,
            Surface::Status,
            Payload::Status(aliased_status(&[("hello", bad)])),
        );
        assert_eq!(bot_name(&state, "hello"), "hello", "alias {bad:?}");
    }
}

/// The full bots column names the bot by its alias and its tile takes the alias's first letter.
#[test]
fn id_the_full_bots_column_names_the_bot_by_its_alias() {
    let state = helper_state(140, 40);
    let lines: Vec<String> = sidebar_lines(&state, &look(), None, 30, 40)
        .iter()
        .map(text)
        .collect();
    let joined = lines.join("\n");
    assert!(joined.contains("helper"), "{joined}");
    assert!(
        !lines.iter().any(|line| line.contains(" hello")),
        "{joined}"
    );
}

/// A compact tile is the shortest leading part of the shown name no other shown name shares, so an
/// alias that shares a first letter with another bot takes two letters and every tile stays unique.
#[test]
fn id_a_compact_tile_reads_the_shortest_unique_part_of_the_shown_name() {
    let mut state = support::base(120, 30);
    land(
        &mut state,
        Surface::Status,
        Payload::Status(aliased_status(&[("archive", "dora")])),
    );
    let tiles: Vec<String> = compact_lines(&state, &look(), None, 20)
        .iter()
        .map(|line| text(line).trim_end().to_string())
        .collect();
    let joined = tiles.join("|");
    assert!(tiles.iter().any(|tile| tile.starts_with("DO")), "{joined}");
    assert!(tiles.iter().any(|tile| tile.starts_with("DI")), "{joined}");
    assert!(!tiles.iter().any(|tile| tile.starts_with('A')), "{joined}");
}

/// The Activity rows and the Inbox rows name a bot by its alias.
#[test]
fn id_activity_and_inbox_rows_name_the_bot_by_its_alias() {
    let mut state = helper_state(90, 30);
    let activity: ActivityPayload = serde_json::from_str(
        &std::fs::read_to_string(support::payload_path("activity.json")).expect("reads"),
    )
    .expect("parses");
    land(
        &mut state,
        Surface::Activity,
        Payload::Activity(activity.groups),
    );
    state.active_tab = Tab::Activity;
    let drawn = draw_frame(&state, 90, 30).join("\n");
    assert!(drawn.contains("helper"), "{drawn}");
    state.active_tab = Tab::Inbox;
    let drawn = draw_frame(&state, 90, 30).join("\n");
    assert!(drawn.contains("helper"), "{drawn}");
}

/// The status bar's finished-run notice names the bot by its alias.
#[test]
fn id_the_finished_run_notice_names_the_bot_by_its_alias() {
    let mut state = helper_state(120, 30);
    state.finished = Some(Finished {
        bot: "hello".to_string(),
        state: RunState::Done,
        more: 0,
        until: now() + 5_000,
    });
    let line = status_text(&state, &look());
    assert!(line.contains("helper done"), "{line}");
}

/// A reply's facts line and the chat pane's title name the replying bot by its alias.
#[test]
fn id_the_chat_title_and_a_reply_name_the_bot_by_its_alias() {
    let state = helper_state(80, 24);
    let drawn = draw_frame(&state, 80, 24);
    let joined = drawn.join("\n");
    assert!(joined.contains("helper \u{b7} "), "{joined}");
    assert!(
        drawn.iter().any(|row| row.contains("  helper \u{b7}")),
        "{joined}"
    );
}

/// The picker's bot row keeps the id beside the alias, so the id is always one key away.
#[test]
fn id_the_picker_bot_row_keeps_the_id_beside_the_alias() {
    let mut state = helper_state(80, 24);
    state.chat_view.mode = ChatMode::Picking;
    state.chat_view.picker_selected = Some(hello());
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("helper (hello)"), "{drawn}");
}

/// A status payload carrying the new keys parses them, and one without them reads as before.
#[test]
fn id_the_status_payload_reads_the_alias_keys() {
    let status: StatusPayload = serde_json::from_str(
        r#"{"version":1,"rows":[{"kind":"bot","identity":"a/b","botId":"pb-other","state":"ok","alias":"ada"}],
            "checkout":{"identity":"a/b","bots":["pb-other"],"aliases":{"pb-other":"ada"}}}"#,
    )
    .expect("parses");
    assert_eq!(status.rows[0].alias.as_deref(), Some("ada"));
    let scope = status.checkout.expect("scope");
    assert_eq!(
        scope.aliases.get("pb-other").map(String::as_str),
        Some("ada")
    );
    let old: StatusPayload =
        serde_json::from_str(r#"{"version":1,"rows":[{"kind":"bot","botId":"x"}]}"#)
            .expect("parses");
    assert_eq!(old.rows[0].alias, None);
}

// ───────────────────────────────────────────────────────────────────
// 4. TITLES
// ───────────────────────────────────────────────────────────────────

/// The list payload's alias, title and title source parse, and the fixture carries them.
#[test]
fn id_the_list_payload_reads_titles_and_the_alias() {
    let list: ConversationList = serde_json::from_str(
        &std::fs::read_to_string(support::payload_path("chat-list.json")).expect("reads"),
    )
    .expect("parses");
    assert_eq!(list.alias, None);
    assert_eq!(
        list.conversations[0].title.as_deref(),
        Some("Standup notes")
    );
    assert_eq!(
        list.conversations[0].title_source.as_deref(),
        Some("operator")
    );
    assert_eq!(list.conversations[1].title_source.as_deref(), Some("auto"));
}

/// The pane's title names the conversation's title between the bot and the count, and a
/// conversation with no title draws today's caption.
#[test]
fn id_the_chat_title_names_the_conversation_title() {
    let mut state = helper_state(80, 24);
    land_list(
        &mut state,
        vec![titled("hello", Some("Release notes"), Some("operator"))],
    );
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(
        drawn.contains("helper \u{b7} Release notes \u{b7} "),
        "{drawn}"
    );
    land_list(&mut state, vec![titled("hello", None, None)]);
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(!drawn.contains("Release notes"), "{drawn}");
    assert!(drawn.contains("helper \u{b7} "), "{drawn}");
}

/// The picker draws each named conversation by its title, with its id after it, and one without a
/// title by its id alone.
#[test]
fn id_the_picker_draws_a_conversation_by_its_title_and_id() {
    let mut state = helper_state(80, 24);
    land_list(
        &mut state,
        vec![
            titled("standup", Some("Standup notes"), Some("operator")),
            titled("retro", None, None),
        ],
    );
    state.chat_view.mode = ChatMode::Picking;
    state.chat_view.picker_selected = Some(hello());
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("Standup notes (standup)"), "{drawn}");
    assert!(drawn.contains("    retro"), "{drawn}");
}

/// A title is untrusted text: control characters, bidi overrides and zero-width characters leave
/// it, a run of blanks becomes one space, the joiner that builds an emoji stays, and a title with
/// nothing printable left is no title.
#[test]
fn id_a_title_is_made_safe_to_draw() {
    assert_eq!(
        title_line("\u{1b}[31mred\u{1b}[0m title").as_deref(),
        Some("[31mred [0m title")
    );
    assert_eq!(
        title_line("ab\u{202e}cd\u{200b}ef\u{feff}").as_deref(),
        Some("abcdef")
    );
    assert_eq!(
        title_line("one\n\ttwo   three").as_deref(),
        Some("one two three")
    );
    assert_eq!(
        title_line("\u{1f468}\u{200d}\u{1f4bb} dev").as_deref(),
        Some("\u{1f468}\u{200d}\u{1f4bb} dev")
    );
    assert_eq!(title_line(" \u{200b}\u{1b} "), None);
}

/// A long title, a wide one and one of zero-width marks draw inside the pane at every width
/// without a panic, and no drawn row is wider than the terminal.
#[test]
fn id_long_and_wide_titles_draw_within_the_pane() {
    let long = "x".repeat(10_000);
    let wide = "\u{7d71}\u{8a08}\u{5831}\u{544a}".repeat(40);
    let marks = format!("a{}", "\u{301}".repeat(500));
    for title in [long.as_str(), wide.as_str(), marks.as_str()] {
        for (cols, rows) in [(24, 8), (40, 12), (80, 24), (140, 40)] {
            let mut state = helper_state(cols, rows);
            land_list(
                &mut state,
                vec![
                    titled("hello", Some(title), Some("operator")),
                    titled("standup", Some(title), Some("auto")),
                ],
            );
            for mode in [ChatMode::Main, ChatMode::Picking] {
                state.chat_view.mode = mode;
                state.chat_view.picker_selected = Some(hello());
                let drawn = draw_frame(&state, cols, rows);
                assert_eq!(drawn.len(), usize::from(rows));
            }
        }
    }
    let mut state = helper_state(80, 24);
    land_list(
        &mut state,
        vec![titled("hello", Some(&wide), Some("operator"))],
    );
    // A wide character takes two cells, and the test backend reads the second as a blank.
    let drawn = draw_frame(&state, 80, 24);
    let title_row = drawn
        .iter()
        .find(|row| row.contains("\u{7d71}"))
        .expect("drawn");
    assert!(title_row.contains("helper \u{b7} \u{7d71}"), "{title_row}");
    assert!(
        title_row.contains("\u{2026}"),
        "a cut title ends on the ellipsis: {title_row}"
    );
    // The cut title stays inside the pane's text columns, so the cells where a box's side and
    // the blank before it once stood stay blank.
    let cells: Vec<char> = title_row.chars().collect();
    assert_eq!(
        (cells[cells.len() - 3], cells[cells.len() - 2]),
        (' ', ' '),
        "{title_row}"
    );
}

// ───────────────────────────────────────────────────────────────────
// 5. RENAME
// ───────────────────────────────────────────────────────────────────

/// `t` on the Chat tab opens the rename prompt for the conversation on screen, typing fills it,
/// and `Enter` asks for the rename with the title as typed and closes the prompt.
#[test]
fn id_the_rename_key_opens_a_prompt_and_enter_renames() {
    let mut state = helper_state(80, 24);
    update(&mut state, Msg::Key(Key::Char('t')));
    assert!(state.rename.is_some(), "t opens the prompt");
    type_keys(&mut state, "Release notes");
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("Release notes"), "{drawn}");
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(
        rename_of(&effects),
        Some((hello(), None, "Release notes".to_string()))
    );
    assert!(state.rename.is_none());

    state.chat_view.conversation = Some("standup".to_string());
    update(&mut state, Msg::Key(Key::Char('t')));
    type_keys(&mut state, "Daily");
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(
        rename_of(&effects),
        Some((hello(), Some("standup".to_string()), "Daily".to_string()))
    );
}

/// `Esc` closes the prompt and asks for nothing, and `Backspace` takes the last character.
#[test]
fn id_esc_cancels_the_rename() {
    let mut state = helper_state(80, 24);
    update(&mut state, Msg::Key(Key::Char('t')));
    type_keys(&mut state, "abc");
    update(&mut state, Msg::Key(Key::Backspace));
    assert_eq!(state.rename.as_ref().map(|r| r.text.as_str()), Some("ab"));
    let effects = update(&mut state, Msg::Key(Key::Esc));
    assert!(state.rename.is_none());
    assert_eq!(rename_of(&effects), None);
    assert_eq!(
        state.chat_view.draft, "",
        "the prompt typed nothing into the draft"
    );
}

/// A refused rename draws the CLI's own line on the notice row above the composer, for each reason
/// the CLI gives.
#[test]
fn id_a_refused_rename_shows_on_the_notice_row() {
    for line in [
        "bots: title-too-long: 81 of 80 characters",
        "bots: title-secret: title holds a literal of key vault:pb-token",
        "bots: conversation-missing: no conversation standup",
        "bots: chat --rename needs a title",
    ] {
        let mut state = helper_state(80, 24);
        update(
            &mut state,
            Msg::Renamed {
                bot: hello(),
                conversation: None,
                title: "x".to_string(),
                outcome: Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: None,
                    rerun: None,
                    line: line.to_string(),
                }),
            },
        );
        let drawn = draw_frame(&state, 80, 24);
        // The composer is the last prompt mark on the frame; the ones above it open turns.
        let composer = drawn
            .iter()
            .rposition(|row| row.contains("\u{276f}"))
            .expect("the composer draws");
        let notice = drawn[..composer].join("\n");
        assert!(notice.contains(&line[6..]), "{line}\n{}", drawn.join("\n"));
    }
}

/// A rename that landed reads the list again, so the pane's title names the new title.
#[test]
fn id_a_landed_rename_reads_the_list_again() {
    let mut state = helper_state(80, 24);
    let effects = update(
        &mut state,
        Msg::Renamed {
            bot: hello(),
            conversation: None,
            title: "Release notes".to_string(),
            outcome: Ok(AnswerOk { warning: None }),
        },
    );
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::ListConversations { bot } if *bot == hello())),
        "{effects:?}"
    );
}

/// A landed transcript read of the chosen bot reads its conversation list when that list was never
/// read, so the pane's title can name the conversation without the picker being opened first; a
/// list that holds the conversation is not read again on the next poll.
#[test]
fn id_a_landed_transcript_reads_its_conversation_list_once() {
    let mut state = support::base(80, 24);
    let generation = state.chat.generation;
    let effects = update(
        &mut state,
        Msg::Fetched {
            surface: Surface::Chat,
            generation,
            outcome: Ok(Read {
                payload: Payload::Chat(support::transcript("chat-transcript.json")),
                warning: None,
            }),
        },
    );
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::ListConversations { bot } if *bot == hello())),
        "{effects:?}"
    );
    land_list(
        &mut state,
        vec![titled("hello", Some("Release notes"), Some("auto"))],
    );
    let generation = state.chat.generation;
    let effects = update(
        &mut state,
        Msg::Fetched {
            surface: Surface::Chat,
            generation,
            outcome: Ok(Read {
                payload: Payload::Chat(support::transcript("chat-transcript.json")),
                warning: None,
            }),
        },
    );
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::ListConversations { .. })),
        "{effects:?}"
    );
}

/// The rename key stands in the help list and on the status bar's key line, and while the prompt
/// is open the key line offers none of the keys the prompt takes.
#[test]
fn id_the_rename_key_is_in_the_help_and_the_key_line() {
    let mut state = helper_state(120, 40);
    let help = help_lines(&state).join("\n");
    assert!(help.contains("t title"), "{help}");
    let line = footer_keys::labels(&state, FooterLine::Two);
    assert!(line.contains(&"t title"), "{line:?}");
    update(&mut state, Msg::Key(Key::Char('t')));
    let line = footer_keys::labels(&state, FooterLine::One);
    assert!(!line.contains(&"Enter type"), "{line:?}");
}

/// The rename runs `bots chat --rename <title> [--conversation <id>] --repo <checkout> -- <bot>`
/// as one argument each, so no shell ever reads the title.
#[test]
fn id_the_rename_argv_passes_the_title_as_one_argument() {
    let program = Program::production(
        std::path::Path::new("/skilled"),
        std::path::Path::new("/repo"),
    );
    let argv = program.chat_rename_argv(&hello(), None, "a; rm -rf ~ $(x)");
    assert_eq!(
        argv,
        [
            "/skilled/.skilled/bin/bots.cjs",
            "chat",
            "--rename",
            "a; rm -rf ~ $(x)",
            "--repo",
            "/repo",
            "--",
            "hello"
        ]
    );
    let argv = program.chat_rename_argv(&hello(), Some("standup"), "Daily");
    assert_eq!(
        argv,
        [
            "/skilled/.skilled/bin/bots.cjs",
            "chat",
            "--rename",
            "Daily",
            "--conversation",
            "standup",
            "--repo",
            "/repo",
            "--",
            "hello"
        ]
    );
}

// ───────────────────────────────────────────────────────────────────
// 6. AT-ALIAS IN THE COMPOSER
// ───────────────────────────────────────────────────────────────────

/// The at-sign list offers a bot's alias and id once a letter is typed, ahead of the files, and
/// `Enter` puts the address in the draft with its at-sign.
#[test]
fn id_the_at_list_offers_aliases_and_inserts_the_address() {
    let mut state = helper_state(80, 24);
    update(&mut state, Msg::Key(Key::Enter));
    update(&mut state, Msg::Key(Key::Char('@')));
    let id = state.file_list.as_ref().expect("the list opens").id;
    update(
        &mut state,
        Msg::FilesListed {
            id,
            files: vec!["help.md".to_string(), "src/main.rs".to_string()],
        },
    );
    type_keys(&mut state, "hel");
    let matches = bots_tui::state::file_list_matches(&state);
    assert_eq!(
        matches.first().map(String::as_str),
        Some("@helper"),
        "{matches:?}"
    );
    assert!(matches.contains(&"@hello".to_string()), "{matches:?}");
    assert!(matches.contains(&"help.md".to_string()), "{matches:?}");
    update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(state.chat_view.draft, "@helper");
}

/// With nothing typed after the at-sign the list offers the files alone, as before.
#[test]
fn id_an_empty_at_list_offers_files_alone() {
    let mut state = helper_state(80, 24);
    update(&mut state, Msg::Key(Key::Enter));
    update(&mut state, Msg::Key(Key::Char('@')));
    let id = state.file_list.as_ref().expect("the list opens").id;
    update(
        &mut state,
        Msg::FilesListed {
            id,
            files: vec!["a.rs".to_string()],
        },
    );
    assert_eq!(bots_tui::state::file_list_matches(&state), vec!["a.rs"]);
}

/// A draft holding `@helper` draws as typed and sends unchanged, so the CLI that resolves the
/// alias receives it.
#[test]
fn id_a_draft_with_an_alias_address_draws_and_sends_unchanged() {
    let mut state = helper_state(80, 24);
    update(&mut state, Msg::Key(Key::Enter));
    type_keys(&mut state, "hi ");
    update(&mut state, Msg::Key(Key::Char('@')));
    update(&mut state, Msg::Key(Key::Esc));
    type_keys(&mut state, "helper ship it");
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("hi @helper ship it"), "{drawn}");
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert!(
        effects.iter().any(|effect| matches!(
            effect,
            Effect::ChatSend { text, .. } if text == "hi @helper ship it"
        )),
        "{effects:?}"
    );
}

/// A message stored under the resolved id draws its reply under the alias the sender typed.
#[test]
fn id_a_reply_from_an_addressed_bot_names_its_alias() {
    let mut state = helper_state(80, 24);
    land(
        &mut state,
        Surface::Status,
        Payload::Status(aliased_status(&[("hello", "helper"), ("digest", "dee")])),
    );
    land(
        &mut state,
        Surface::Chat,
        Payload::Chat(Transcript {
            version: 1,
            conversation_id: "hello".to_string(),
            messages: vec![
                Message {
                    id: "m1".to_string(),
                    bot_id: "digest".to_string(),
                    role: Role::Human,
                    text: "@dee ping".to_string(),
                    at: support::NOW.to_string(),
                    run_id: None,
                    by: "ada".to_string(),
                },
                Message {
                    id: "m2".to_string(),
                    bot_id: "digest".to_string(),
                    role: Role::Bot,
                    text: "pong".to_string(),
                    at: support::NOW.to_string(),
                    run_id: Some("r1".to_string()),
                    by: "bot".to_string(),
                },
            ],
        }),
    );
    state.size = Size { cols: 80, rows: 24 };
    let drawn = draw_frame(&state, 80, 24).join("\n");
    assert!(drawn.contains("  dee \u{b7}"), "{drawn}");
    assert!(drawn.contains("\u{2192} dee"), "{drawn}");
}

/// The Routines rows name a bot by its alias, the detail column's head keeps the id beside it, and
/// the Chat tab's ask row names the asking bot by its alias.
#[test]
fn id_routines_the_detail_head_and_the_ask_row_name_the_alias() {
    let mut state = support::base(120, 30);
    land(
        &mut state,
        Surface::Status,
        Payload::Status(aliased_status(&[("hello", "helper"), ("digest", "dee")])),
    );
    let routines: bots_tui::model::RoutinesPayload = serde_json::from_str(
        &std::fs::read_to_string(support::payload_path("routines.json")).expect("reads"),
    )
    .expect("parses");
    land(
        &mut state,
        Surface::Routines,
        Payload::Routines(routines.routines),
    );
    state.active_tab = Tab::Routines;
    let drawn = draw_frame(&state, 90, 30).join("\n");
    assert!(drawn.contains("\u{2713} dee"), "{drawn}");
    assert!(!drawn.contains("\u{2713} digest"), "{drawn}");

    let activity: ActivityPayload = serde_json::from_str(
        &std::fs::read_to_string(support::payload_path("activity.json")).expect("reads"),
    )
    .expect("parses");
    land(
        &mut state,
        Surface::Activity,
        Payload::Activity(activity.groups),
    );
    state.active_tab = Tab::Activity;
    let drawn = draw_frame(&state, 120, 30).join("\n");
    assert!(drawn.contains("helper (hello)"), "{drawn}");
    state.active_tab = Tab::Inbox;
    let drawn = draw_frame(&state, 120, 30).join("\n");
    assert!(
        drawn.contains("helper (hello)"),
        "the Inbox detail head: {drawn}"
    );
    state.active_tab = Tab::Routines;
    let drawn = draw_frame(&state, 120, 30).join("\n");
    assert!(
        drawn.contains("dee (digest)"),
        "the Routines detail head: {drawn}"
    );

    // The ask row stands above the composer only beside the bots column, in a tall body.
    state.active_tab = Tab::Chat;
    state.size = Size {
        cols: 140,
        rows: 40,
    };
    land_chat(&mut state, "chat-transcript.json");
    let drawn = draw_frame(&state, 140, 40).join("\n");
    assert!(drawn.contains("helper asks: Ship the release?"), "{drawn}");
}

/// Lands the shipped transcript of `hello` and returns the effects the landing asked for.
fn land_transcript(state: &mut State) -> Vec<Effect> {
    let generation = state.chat.generation;
    update(
        state,
        Msg::Fetched {
            surface: Surface::Chat,
            generation,
            outcome: Ok(Read {
                payload: Payload::Chat(support::transcript("chat-transcript.json")),
                warning: None,
            }),
        },
    )
}

/// A list read the screen asked for on its own, to learn a title, fails quietly: the status bar
/// keeps the notice it had, and the next landing of the same transcript asks for no list again,
/// so a list that keeps failing is not read on every poll.
#[test]
fn id_a_list_read_for_a_title_fails_quietly_and_once() {
    let mut state = support::base(80, 24);
    let effects = land_transcript(&mut state);
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::ListConversations { .. })),
        "{effects:?}"
    );
    state.last_error = Some(bots_tui::state::StatusLine {
        source: bots_tui::state::status::Source::Shell,
        text: "Ctrl+Z: no shell to suspend to".to_string(),
    });
    update(
        &mut state,
        Msg::ConversationsListed {
            bot: hello(),
            outcome: Err(ReadError {
                kind: FailKind::Exit(4),
                line: "bots-ui: chat --list --json printed bot other, not hello".to_string(),
            }),
        },
    );
    let notice = state.last_error.as_ref().map(|line| line.text.clone());
    assert_eq!(notice.as_deref(), Some("Ctrl+Z: no shell to suspend to"));
    let effects = land_transcript(&mut state);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::ListConversations { .. })),
        "{effects:?}"
    );
}

/// The welcome block of an empty conversation names its bot by its alias, in the heading and on
/// the line that says where a message goes.
#[test]
fn id_the_welcome_block_names_the_alias() {
    let mut state = support::base(100, 30);
    land(
        &mut state,
        Surface::Status,
        Payload::Status(aliased_status(&[("hello", "helper")])),
    );
    land_chat(&mut state, "chat-empty.json");
    let drawn = draw_frame(&state, 100, 30).join("\n");
    assert!(drawn.contains("send to helper"), "{drawn}");
    assert!(drawn.contains("helper \u{b7} "), "{drawn}");
    assert!(!drawn.contains("send to hello"), "{drawn}");
}

// ───────────────────────────────────────────────────────────────────
// 7. RENAME SAFETY AND ALIAS TRUST
// ───────────────────────────────────────────────────────────────────

/// The screen cell where `text` first draws in the bots column, as (column, row).
fn column_cell(state: &State, cols: u16, rows: u16, text: &str) -> (u16, u16) {
    let drawn = draw_frame(state, cols, rows);
    for (row, line) in drawn.iter().enumerate() {
        let left: String = line.chars().take(30).collect();
        if let Some(at) = left.find(text) {
            let column = left[..at].chars().count();
            return (
                u16::try_from(column).expect("fits"),
                u16::try_from(row).expect("fits"),
            );
        }
    }
    panic!("no {text:?} in the bots column:\n{}", drawn.join("\n"));
}

/// A click on another bot's line in the bots column while the rename prompt is open does not move
/// the chat, so the rename `Enter` asks for still names the conversation on screen.
#[test]
fn id_a_bots_column_click_never_moves_the_chat_under_an_open_rename() {
    let mut state = helper_state(140, 30);
    // The screen opened with `--mouse`, as the bots column takes a click only then.
    state.mouse = true;
    update(&mut state, Msg::Key(Key::Char('t')));
    assert!(state.rename.is_some(), "t opens the prompt");
    let (column, row) = column_cell(&state, 140, 30, "digest");
    update(&mut state, Msg::Click { column, row });
    assert_eq!(
        state.chat_view.bot,
        Some(hello()),
        "the click moved the chat"
    );
    type_keys(&mut state, "X");
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(rename_of(&effects), Some((hello(), None, "X".to_string())));
}

/// When the chosen bot or conversation changes by any path while the prompt is open, the prompt
/// closes, and an `Enter` that meets a prompt for another conversation renames nothing.
#[test]
fn id_a_changed_chat_closes_the_rename_and_renames_nothing() {
    let mut state = helper_state(80, 24);
    update(&mut state, Msg::Key(Key::Char('t')));
    type_keys(&mut state, "X");
    state.chat_view.bot = Some(BotId("digest".to_string()));
    let effects = update(&mut state, Msg::Key(Key::Enter));
    assert_eq!(rename_of(&effects), None, "{effects:?}");
    assert!(state.rename.is_none());

    let mut state = helper_state(80, 24);
    update(&mut state, Msg::Key(Key::Char('t')));
    state.chat_view.conversation = Some("standup".to_string());
    update(&mut state, Msg::Release);
    assert!(
        state.rename.is_none(),
        "a prompt for another conversation stayed open"
    );
}

/// An alias that is another bot's id is never drawn, because the id wins as the CLI reads it.
#[test]
fn id_an_alias_equal_to_another_bots_id_reads_as_the_id() {
    let mut state = support::base(120, 30);
    land(
        &mut state,
        Surface::Status,
        Payload::Status(aliased_status(&[("hello", "digest")])),
    );
    assert_eq!(bot_name(&state, "hello"), "hello");
    assert_eq!(bot_name(&state, "digest"), "digest");
    assert_eq!(bot_name_with_id(&state, "hello"), "hello");
}

/// An alias two bots share names neither of them.
#[test]
fn id_an_alias_two_bots_share_reads_as_each_id() {
    let mut state = support::base(120, 30);
    land(
        &mut state,
        Surface::Status,
        Payload::Status(aliased_status(&[("hello", "ace"), ("digest", "ace")])),
    );
    assert_eq!(bot_name(&state, "hello"), "hello");
    assert_eq!(bot_name(&state, "digest"), "digest");
    update(&mut state, Msg::Key(Key::Enter));
    update(&mut state, Msg::Key(Key::Char('@')));
    let id = state.file_list.as_ref().expect("the list opens").id;
    update(&mut state, Msg::FilesListed { id, files: vec![] });
    type_keys(&mut state, "a");
    let matches = bots_tui::state::file_list_matches(&state);
    assert!(!matches.contains(&"@ace".to_string()), "{matches:?}");
}

/// The trusted aliases are worked out once when a read lands, not again for every drawn name, so a
/// name read between two landings comes from what the last landing found.
#[test]
fn id_the_trusted_aliases_are_built_when_a_read_lands() {
    let mut state = helper_state(120, 30);
    assert_eq!(bot_name(&state, "hello"), "helper");
    for row in &mut state.status.rows.rows {
        if row.bot_id == "hello" {
            row.alias = Some("other".to_string());
        }
    }
    assert_eq!(
        bot_name(&state, "hello"),
        "helper",
        "a drawn name worked the aliases out again"
    );
    land(
        &mut state,
        Surface::Status,
        Payload::Status(aliased_status(&[("hello", "other")])),
    );
    assert_eq!(bot_name(&state, "hello"), "other");
}

/// A paste while the rename prompt is open goes into the title as one line.
#[test]
fn id_a_paste_fills_the_rename_prompt_as_one_line() {
    let mut state = helper_state(80, 24);
    update(&mut state, Msg::Key(Key::Char('t')));
    update(&mut state, Msg::Paste("Release\r\nnotes\u{7}".to_string()));
    assert_eq!(
        state.rename.as_ref().map(|prompt| prompt.text.as_str()),
        Some("Release notes")
    );
    assert_eq!(state.chat_view.draft, "");
}

/// On a narrow pane the prompt keeps the end of what was typed and its caret in view.
#[test]
fn id_a_narrow_prompt_keeps_the_typed_end_in_view() {
    let mut state = helper_state(40, 24);
    update(&mut state, Msg::Key(Key::Char('t')));
    type_keys(&mut state, "abcdefghijklmnopqrstuvwxyz0123");
    let drawn = draw_frame(&state, 40, 24).join("\n");
    assert!(drawn.contains("0123_"), "{drawn}");
}

/// A long title in the picker is cut before the conversation id, so the id stays readable.
#[test]
fn id_the_picker_cuts_a_long_title_before_the_id() {
    let mut state = helper_state(60, 24);
    let long = "a very long title that goes on and on well past the picker's edge";
    land_list(
        &mut state,
        vec![titled("standup", Some(long), Some("operator"))],
    );
    state.chat_view.mode = ChatMode::Picking;
    state.chat_view.picker_selected = Some(hello());
    let drawn = draw_frame(&state, 60, 24).join("\n");
    assert!(drawn.contains("(standup)"), "{drawn}");
}

/// The picker's own list read shows its failure even when a quiet title read was already out.
#[test]
fn id_a_picker_list_read_is_never_quiet() {
    let mut state = helper_state(80, 24);
    state.chat_view.conversations_for = None;
    state.chat_view.listing = true;
    state.chat_view.listing_quiet = true;
    update(&mut state, Msg::Key(Key::Char('b')));
    update(
        &mut state,
        Msg::ConversationsListed {
            bot: hello(),
            outcome: Err(ReadError {
                kind: FailKind::Exit(2),
                line: "bots: the list failed".to_string(),
            }),
        },
    );
    let notice = state.last_error.as_ref().map(|line| line.text.clone());
    assert_eq!(notice.as_deref(), Some("bots: the list failed"));
}

/// The command menu's confirm line names the bot by its alias with its id.
#[test]
fn id_the_confirm_line_names_the_alias_and_the_id() {
    let mut state = support::base(100, 30);
    land(
        &mut state,
        Surface::Status,
        Payload::Status(aliased_status(&[("digest", "dee")])),
    );
    let routines: bots_tui::model::RoutinesPayload = serde_json::from_str(
        &std::fs::read_to_string(support::payload_path("routines.json")).expect("reads"),
    )
    .expect("parses");
    land(
        &mut state,
        Surface::Routines,
        Payload::Routines(routines.routines),
    );
    state.active_tab = Tab::Routines;
    update(&mut state, Msg::Key(Key::Char('/')));
    type_keys(&mut state, "pause");
    update(&mut state, Msg::Key(Key::Enter));
    let drawn = draw_frame(&state, 100, 30);
    let line = drawn
        .iter()
        .find(|line| line.contains("Send bots pause"))
        .unwrap_or_else(|| panic!("no confirm line:\n{}", drawn.join("\n")));
    assert!(line.contains("dee (digest)"), "{line}");
}

/// The answer panel's grant row names the bot by its alias with its id.
#[test]
fn id_the_grant_row_names_the_alias_and_the_id() {
    let mut state = helper_state(100, 30);
    for item in &mut state.inbox.rows {
        if item.bot_id == "hello" {
            item.grants = Some(bots_tui::model::Grant {
                kind: "send".to_string(),
                rung: "kind".to_string(),
            });
        }
    }
    state.active_tab = Tab::Inbox;
    update(&mut state, Msg::Key(Key::Enter));
    assert!(state.overlay.is_some(), "Enter opens the answer panel");
    let drawn = draw_frame(&state, 100, 30).join("\n");
    assert!(drawn.contains("from helper (hello)"), "{drawn}");
}
