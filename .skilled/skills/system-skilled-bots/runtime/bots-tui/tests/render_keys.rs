// ───────────────────────────────────────────────────────────────────
// MODULE: Shell Render Tests
// ───────────────────────────────────────────────────────────────────

//! Proves the shell draws every bound key and holds its bands at both sizes.
//! The body rows are skipped, because the panes own them.

use ratatui::backend::TestBackend;
use ratatui::style::Modifier;
use ratatui::Terminal;

// The resize line's words, read by the resize cases that compare a drawn row against them.
use bots_tui::ids::{BotId, ItemId, Surface, Tab};
use bots_tui::keys::{self, Action, Cond, Context, FooterLine, Key, KeyMatch, Row, When};
use bots_tui::model::{
    parse_utc, ActivityGroup, ActivityRow, InboxItem, ItemState, LastRun, ListenerRow, Routine,
    RunState, StatusLastRun, StatusPayload, StatusRow,
};
use bots_tui::screens;
use bots_tui::state::{
    ChatMode, ChatSending, Command, Effect, FailKind, Help, Msg, Overlay, Palette, Payload, Phase,
    Read, ReadError, Remote, Size, Source, State, StatusLine, Verb,
};
use bots_tui::style::look::Tier;
use bots_tui::style::Theme;
use bots_tui::update::reads::on_fetched;
use bots_tui::update::update;
use bots_tui::Options;

/// The instant a test names, parsed so a bad literal fails loudly.
fn at(text: &str) -> i64 {
    parse_utc(text).expect("the instant parses")
}

/// A status payload with this many bot rows and one needs-you row.
fn bots(n: usize) -> StatusPayload {
    let mut rows: Vec<StatusRow> = (0..n)
        .map(|_| StatusRow {
            kind: "bot".to_string(),
            ..StatusRow::default()
        })
        .collect();
    rows.push(StatusRow {
        kind: "needs-you".to_string(),
        ..StatusRow::default()
    });
    StatusPayload {
        updated_at: Some("2026-11-25T21:13:52.000Z".to_string()),
        stale: false,
        rows,
        ..StatusPayload::default()
    }
}

/// A state that has seen one resize, with a status read that landed twelve seconds ago.
fn shell(cols: u16, rows: u16) -> State {
    let now = at("2026-11-25T21:14:04.000Z");
    State {
        size: Size { cols, rows },
        now,
        active_tab: Tab::Activity,
        status: Remote {
            rows: bots(4),
            last_ok_at: Some(now),
            ..Remote::default()
        },
        inbox: Remote {
            last_ok_at: Some(now),
            ..Remote::default()
        },
        activity: Remote {
            last_ok_at: Some(now),
            ..Remote::default()
        },
        routines: Remote {
            last_ok_at: Some(now),
            ..Remote::default()
        },
        chat: Remote {
            last_ok_at: Some(now),
            ..Remote::default()
        },
        ..State::default()
    }
}

/// Draws one frame at the given size and returns each row's text.
fn draw(state: &State, cols: u16, rows: u16) -> Vec<String> {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, &Options::default()))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer();
    (0..rows)
        .map(|y| {
            let line: String = (0..cols).map(|x| buffer[(x, y)].symbol()).collect();
            line.trim_end().to_string()
        })
        .collect()
}

/// Draws one frame at the given size and returns the buffer, so a test can read cell colours.
fn drawn_buffer(state: &State, cols: u16, rows: u16) -> ratatui::buffer::Buffer {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, &Options::default()))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// Whether a frame row draws nothing but blanks and the side rules of the panes it crosses.
fn blank_in_pane(row: &str) -> bool {
    row.chars().all(|c| c == ' ' || c == '\u{2502}')
}

/// Reduces one key press and returns the effects it asks for.
fn press(state: &mut State, key: Key) -> Vec<Effect> {
    update(state, Msg::Key(key))
}

/// A state on the routines tab with one landed routine selected, so the menu names the `digest` bot.
fn routines_state() -> State {
    let mut state = State {
        active_tab: Tab::Routines,
        ..shell(80, 24)
    };
    state.routines.rows = vec![Routine {
        bot_id: BotId("digest".to_string()),
        ..Routine::default()
    }];
    state.routines.last_ok_at = Some(state.now);
    state.routines_view.selected = Some(BotId("digest".to_string()));
    state
}

/// A routines state whose one landed routine carries a bot id too long for a narrow confirm line.
fn long_id_routines_state() -> State {
    let mut state = routines_state();
    let bot = BotId("a".repeat(60));
    state.routines.rows = vec![Routine {
        bot_id: bot.clone(),
        ..Routine::default()
    }];
    state.routines_view.selected = Some(bot);
    state
}

/// Adds the status bot row the `bot` command reads, so the Chat tab can open on the same bot.
fn with_bot_row(mut state: State) -> State {
    state.status.rows.rows.push(StatusRow {
        kind: "bot".to_string(),
        bot_id: "digest".to_string(),
        ..StatusRow::default()
    });
    state
}

/// A state on the inbox tab with one open item landed and selected, so the menu lists the open command.
fn inbox_with_item() -> State {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    on_fetched(
        &mut state,
        Surface::Inbox,
        0,
        Ok(Read {
            payload: Payload::Inbox(vec![InboxItem {
                id: ItemId("i1".to_string()),
                bot_id: "digest".to_string(),
                question: "Ship the release?".to_string(),
                state: ItemState::Open,
                ..InboxItem::default()
            }]),
            warning: None,
        }),
    );
    state
}

/// The shell bands at 80x24, the rows the panes do not own: the tab strip with the read age at its
/// right end, the blank rows the open chat pane leaves where a box's edges stood, and the status
/// bar of keys.
const SHELL_80X24: [(usize, &str); 4] = [
    (
        0,
        " bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 0s ago",
    ),
    // The chat pane stands open on the page, so the rows its box once took stay blank.
    (1, ""),
    (22, ""),
    (
        23,
        " Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit",
    ),
];

/// The shell bands at 120x40, the same rows at the taller size, where the bar's gap widens and the
/// compact column of bots stands at the body's left.
const SHELL_120X40: [(usize, &str); 4] = [
    (
        0,
        " bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                          read 0s ago",
    ),
    // The compact column stands behind its one thin rule and the chat pane stands open, so the
    // rows their boxes once took draw the rule alone.
    (1, "      │"),
    (38, "      │"),
    (
        39,
        " Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit",
    ),
];

/// Every row of the key table draws its label in the context it binds, on the screen or in the
/// help list for that context.
#[test]
fn every_bound_label_is_drawn() {
    for row in keys::rows() {
        // The help panel lists a row that no footer line draws, so this frame cannot show it.
        if row.line == FooterLine::Help {
            continue;
        }
        let mut state = shell(80, 24);
        let (cols, rows) = match row.context {
            Context::Main => {
                if row.when.contains(&When::ChatTab) {
                    state.active_tab = Tab::Chat;
                    state.chat_view.bot = Some(BotId("hello".to_string()));
                } else {
                    state.active_tab = Tab::Activity;
                }
                (80, 24)
            }
            Context::Inbox => {
                state.active_tab = Tab::Inbox;
                (80, 24)
            }
            Context::List => {
                state.active_tab = if row.when.contains(&When::InboxTab) {
                    Tab::Inbox
                } else {
                    Tab::Activity
                };
                // The answer key binds only on a selected needs-you row.
                if row.when.contains(&When::NeedsYouRow) {
                    state = activity_two_rows(80, 24);
                    let mut group = state.activity.rows[0].clone();
                    group.rows[1].state = RunState::NeedsYou;
                    state.activity_view.selected =
                        Some(bots_tui::state::activity_key(&group, &group.rows[1]));
                    state.activity.rows = vec![group];
                }
                (80, 24)
            }
            Context::Palette => {
                state.active_tab = Tab::Activity;
                state.palette = Some(Palette::default());
                if row.when.contains(&When::Confirming) {
                    state.palette = Some(Palette {
                        confirm: Some((Verb::Pause, BotId("hello".to_string()))),
                        ..Palette::default()
                    });
                }
                (80, 24)
            }
            Context::TooSmall => {
                state.size = Size { cols: 30, rows: 7 };
                (30, 7)
            }
            Context::Chat => {
                state.active_tab = Tab::Chat;
                state.chat_view.bot = Some(BotId("hello".to_string()));
                state.chat_view.mode = if row.when.contains(&When::Picking) {
                    ChatMode::Picking
                } else {
                    ChatMode::Typing
                };
                // The queue key binds only while a send is out.
                if row.when.contains(&When::Sending) {
                    state.chat_view.sending = Some(ChatSending {
                        bot: BotId("hello".to_string()),
                        text: "hi".to_string(),
                        removed: 0,
                        started_at: state.now,
                    });
                }
                (80, 24)
            }
            Context::Help => {
                state.active_tab = Tab::Activity;
                state.help = Some(Help::default());
                (80, 24)
            }
            Context::Themes => {
                state.active_tab = Tab::Activity;
                state.themes = Some(bots_tui::state::ThemeList {
                    selected: 0,
                    opened_with: None,
                });
                (80, 24)
            }
            Context::Health => {
                state.active_tab = Tab::Activity;
                state.health = Some(bots_tui::state::Health::default());
                (80, 24)
            }
            Context::Detail => {
                // The detail is open only over a selected row.
                state = activity_two_rows(80, 24);
                state.detail = true;
                (80, 24)
            }
            Context::Overlay => {
                state.active_tab = Tab::Inbox;
                state.overlay = Some(Overlay {
                    item_id: ItemId("x".to_string()),
                    options: if row.when.contains(&When::Options) {
                        vec!["a".to_string(), "b".to_string()]
                    } else {
                        Vec::new()
                    },
                    item: InboxItem::default(),
                    phase: if row.when.contains(&When::Typing) {
                        Phase::Typing
                    } else {
                        Phase::Idle
                    },
                    buffer: String::new(),
                    caret: 0,
                    rerun: None,
                });
                // The prompt's confirm line is a mode of its own, drawn while its flag is set.
                if row.when.contains(&When::Confirming) {
                    state.overlay_view.confirm = true;
                }
                (80, 24)
            }
        };
        // The way back after a drill binds only while a drill left a tab to return to.
        if row.when.contains(&When::DrillPending) {
            state.drill_origin = Some(bots_tui::state::DrillOrigin::Routines(None));
        }
        // The ask key binds only while a failed run of a chat bot is in reach: the selected
        // Activity row, or the shown bot's last run on the Inbox tab.
        if row.when.contains(&When::FailedRun) {
            let tab = state.active_tab;
            state = with_failed_audit(activity_two_rows(80, 24));
            if tab == Tab::Inbox {
                state.active_tab = Tab::Inbox;
                state.inbox.rows = vec![InboxItem {
                    id: ItemId("i1".to_string()),
                    bot_id: "audit".to_string(),
                    question: "Ship it?".to_string(),
                    state: ItemState::Open,
                    ..InboxItem::default()
                }];
                state.inbox_view.selected = Some(ItemId("i1".to_string()));
            }
        }
        let drawn = draw(&state, cols, rows).join("\n");
        // The status bar draws one key per action and gives way by priority, so a label it leaves
        // out is still found in the help list for the same place.
        let listed = bots_tui::state::help_groups(&state)
            .iter()
            .any(|(_, labels)| labels.contains(&row.label));
        assert!(
            drawn.contains(row.label) || listed,
            "the {:?} row labelled {:?} is neither drawn at {cols}x{rows} nor listed in help:\n{drawn}",
            row.context,
            row.label
        );
    }
}

/// The shell bands at 80x24 hold the rows the panes do not own.
#[test]
fn shell_snapshot_80x24() {
    let state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    let drawn = draw(&state, 80, 24);
    for (index, text) in SHELL_80X24 {
        assert_eq!(drawn[index], text, "row {index}");
    }
}

/// The shell bands at 120x40 hold the same rows at the taller size.
#[test]
fn shell_snapshot_120x40() {
    let state = State {
        active_tab: Tab::Chat,
        ..shell(120, 40)
    };
    let drawn = draw(&state, 120, 40);
    for (index, text) in SHELL_120X40 {
        assert_eq!(drawn[index], text, "row {index}");
    }
}

/// The status bar names the tab keys, help and the exit key on every tab that binds them; the
/// bracket keys stay in the help list.
#[test]
fn footer_names_alt_1_4_brackets_help_ctrl_d() {
    for tab in [Tab::Activity, Tab::Inbox, Tab::Chat] {
        let state = State {
            active_tab: tab,
            ..shell(80, 24)
        };
        let drawn = draw(&state, 80, 24);
        let footer = drawn[23].clone();
        for label in ["Alt+1..4 tabs", "? help", "Ctrl+D exit"] {
            assert!(
                footer.contains(label),
                "{tab:?} does not draw {label:?}:\n{footer}"
            );
        }
    }
}

/// The question mark opens the help panel on the Chat tab, Enter runs nothing there, and a second question mark closes it.
#[test]
fn ui_02_question_mark_on_chat_opens_help_and_a_second_closes_it() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 70)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));

    assert!(press(&mut state, Key::Char('?')).is_empty());
    assert!(
        state.help.is_some(),
        "the question mark opened no help panel"
    );
    assert!(
        state.palette.is_none(),
        "the question mark opened the command menu"
    );
    // One key per row makes the list taller than 24 rows hold, so the frame is tall enough for it.
    let drawn = draw(&state, 80, 70).join("\n");
    // The panel carries no title, so the sections only the Chat tab lists are what says whose
    // keys it draws.
    for text in ["Enter type", "b bot", "Typing a message"] {
        assert!(
            drawn.contains(text),
            "the panel does not draw {text:?}:\n{drawn}"
        );
    }
    // The composer's own theme, health and menu keys sit in the first group, so the group that
    // closes the list takes a page of its own.
    assert!(press(&mut state, Key::PageDown).is_empty());
    let paged = draw(&state, 80, 70).join("\n");
    assert!(
        paged.contains("Choosing a bot"),
        "the panel does not draw the last group:\n{paged}"
    );

    assert!(press(&mut state, Key::Enter).is_empty());
    assert!(state.help.is_some(), "Enter closed the panel");

    assert!(press(&mut state, Key::Char('?')).is_empty());
    assert!(
        state.help.is_none(),
        "a second question mark left the panel open"
    );
}

/// The panel lists the command menu's keys on Activity, Esc closes it, and Ctrl+P still opens the menu.
#[test]
fn ui_02_help_lists_the_menu_and_esc_closes() {
    let mut state = shell(80, 60);
    assert!(press(&mut state, Key::Char('?')).is_empty());
    let drawn = draw(&state, 80, 60).join("\n");
    for text in ["Command menu", "Enter select"] {
        assert!(
            drawn.contains(text),
            "the panel does not draw {text:?}:\n{drawn}"
        );
    }

    assert!(press(&mut state, Key::Esc).is_empty());
    assert!(state.help.is_none(), "Esc left the panel open");

    press(&mut state, Key::Ctrl('p'));
    assert!(state.palette.is_some(), "Ctrl+P opened no command menu");
}

/// A panel taller than the body hides rows, and the arrows move its list one row at a time.
#[test]
fn ui_02_help_scrolls_when_it_does_not_fit() {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(80, 12)
    };
    assert!(press(&mut state, Key::Char('?')).is_empty());
    assert_eq!(state.help.as_ref().map(|help| help.scroll), Some(0));

    let drawn = draw(&state, 80, 12);
    // The panel fills the body, so its view is the rows under its rule up to the body's last one.
    let rule = drawn
        .iter()
        .position(|row| row.trim_end() == format!("  {}", "\u{2500}".repeat(76)))
        .expect("the panel draws its rule");
    let floor = 12 - 2;
    let view: Vec<String> = drawn[rule + 1..=floor].to_vec();

    assert!(press(&mut state, Key::Down).is_empty());
    assert_eq!(state.help.as_ref().map(|help| help.scroll), Some(1));
    // The arrow moves the key list one row, so the view loses its first row and gains the next.
    let scrolled = draw(&state, 80, 12);
    let moved: Vec<String> = scrolled[rule + 1..=floor].to_vec();
    assert_eq!(
        moved[..moved.len() - 1],
        view[1..],
        "the arrow does not move the list one row: {moved:#?}"
    );
    assert_ne!(
        moved.last(),
        view.last(),
        "the list holds no row past the view: {moved:#?}"
    );
}

/// The chat tab draws its own status bar in each of its four modes, one key per action inside
/// the footer width.
#[test]
fn chat_footer_draws_the_four_lines() {
    let cases: [(ChatMode, Option<&str>, &str); 4] = [
        (
            ChatMode::Main,
            None,
            " Alt+1..4 tabs  \u{2191}\u{2193} scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit",
        ),
        (
            ChatMode::Typing,
            None,
            " Enter send   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit",
        ),
        (
            ChatMode::Typing,
            Some("hi"),
            " Enter queue   Ctrl+J new line   Esc stop   ? every key   Ctrl+D exit",
        ),
        (
            ChatMode::Picking,
            None,
            " \u{2191}\u{2193} select   Enter choose   Esc close   Ctrl+D exit",
        ),
    ];
    for (mode, sending, bar) in cases {
        let mut state = State {
            active_tab: Tab::Chat,
            ..shell(80, 24)
        };
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state.chat_view.mode = mode;
        state.chat_view.sending = sending.map(|text| ChatSending {
            bot: BotId("hello".to_string()),
            text: text.to_string(),
            removed: 0,
            started_at: state.now,
        });
        let drawn = draw(&state, 80, 24);
        assert_eq!(drawn[23], bar, "{mode:?} status bar");
        // The labels are single width, so the character count is the display width.
        assert!(
            bar.chars().count() <= 80,
            "{mode:?} draws {bar:?} wider than the footer row"
        );
    }
}

/// The status bar draws each key in the accent, bold, and the words after it in the one quiet
/// footer weight, so a reader finds the keys first and no label comes out lighter or heavier than
/// its neighbour.
#[test]
fn vr_05_footer_keeps_every_label_in_one_muted_weight() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    state.chat_view.mode = ChatMode::Typing;

    let look = Theme::new(&Options::default()).look();
    let key = look.role(|roles| roles.footer_key);
    let words = look.role(|roles| roles.footer);
    assert!(key.add_modifier.contains(Modifier::BOLD), "{key:?}");
    assert!(!words.add_modifier.contains(Modifier::BOLD), "{words:?}");

    let buffer = drawn_buffer(&state, 80, 24);
    let row: String = (0..80).map(|x| buffer[(x, 23)].symbol()).collect();
    let line = bots_tui::components::footer_keys::bar_line(&state, 78);
    assert_eq!(row.trim_end(), format!(" {line}"), "the status bar");
    for label in ["Enter send", "Esc leave", "Ctrl+D exit"] {
        let at = row
            .find(label)
            .unwrap_or_else(|| panic!("no {label:?}: {row}"));
        let at = u16::try_from(row[..at].chars().count()).expect("a column");
        let split = u16::try_from(label.find(' ').expect("a key and its words")).expect("a width");
        for x in at..at + u16::try_from(label.len()).expect("a width") {
            let cell = &buffer[(x, 23)];
            if cell.symbol().trim().is_empty() {
                continue;
            }
            let (want, part) = match x < at + split {
                true => (key, "key"),
                false => (words, "words"),
            };
            assert_eq!(
                cell.fg,
                want.fg.unwrap_or_default(),
                "{label} {part} at {x}"
            );
            assert_eq!(
                cell.modifier.contains(Modifier::BOLD),
                want.add_modifier.contains(Modifier::BOLD),
                "{label} {part} at {x} carries another weight"
            );
        }
    }
}

/// The exit key survives a narrow footer, and the labels that fit are drawn whole in the line's order.
#[test]
fn ui_24_ctrl_d_exit_survives_a_narrow_footer() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    assert_eq!(state.chat_view.mode, ChatMode::Main);

    let narrow = bots_tui::components::footer_keys::key_line(&state, FooterLine::Two, 30);
    assert!(narrow.contains("Ctrl+D exit"), "at 30 columns: {narrow:?}");
    assert_eq!(
        bots_tui::components::footer_keys::key_line(&state, FooterLine::Two, 40),
        "/ commands \u{b7} ? help \u{b7} Ctrl+D exit"
    );

    let drawn = draw(&state, 30, 24);
    assert!(
        drawn[23].contains("Ctrl+D exit"),
        "the 30x24 footer line two is {:?}",
        drawn[23]
    );
}

/// The chat tab stands on the solid accent chip and the activity tab does not.
#[test]
fn chat_tab_carries_the_active_mark() {
    let state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    let drawn = draw(&state, 80, 24);
    // The truecolor tier draws every fill, so the chip is told apart by its colour alone.
    let options = Options {
        tier: Tier::Rgb,
        ..Options::default()
    };
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, &state, &options))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer().clone();
    let chip = Theme::new(&options)
        .look()
        .role(|roles| roles.tab_chip)
        .bg
        .expect("the active tab's chip keeps a fill");
    for (label, active) in [("4 Chat", true), ("1 Activity", false)] {
        let at = drawn[0]
            .find(label)
            .unwrap_or_else(|| panic!("the bar does not draw {label}: {}", drawn[0]));
        let at = u16::try_from(drawn[0][..at].chars().count()).expect("a column");
        for x in at..at + u16::try_from(label.chars().count()).expect("a width") {
            assert_eq!(
                buffer[(x, 0)].bg == chip,
                active,
                "the cell {x} of {label} on the chip: {}",
                drawn[0]
            );
        }
    }
}

/// Below the floor the shell draws the resize line and nothing else.
#[test]
fn too_small_draws_resize_line_only() {
    for (cols, rows) in [(23, 8), (24, 7)] {
        let mut state = shell(cols, rows);
        let drawn = draw(&state, cols, rows);
        assert_eq!(drawn[0].trim_end(), "Too small · Ctrl+D exit");
        for row in &drawn[1..] {
            assert_eq!(row, "", "at {cols}x{rows}");
        }
        for row in &drawn {
            assert!(!row.contains("Activity"), "at {cols}x{rows}: {row}");
        }
        // The line names the one key the screen binds, and that key quits.
        assert_eq!(
            press(&mut state, Key::Ctrl('d')),
            vec![Effect::Quit { code: 0 }],
            "at {cols}x{rows}"
        );
    }
    for cols in 1..=40u16 {
        for rows in 1..=10u16 {
            if cols >= 24 && rows >= 8 {
                continue;
            }
            let state = shell(cols, rows);
            let drawn = draw(&state, cols, rows);
            let expected = if cols >= 23 {
                "Too small · Ctrl+D exit"
            } else {
                "Ctrl+D exit"
            };
            let shown: String = expected.chars().take(usize::from(cols)).collect();
            assert!(
                drawn[0].starts_with(shown.trim_end()),
                "at {cols}x{rows}: {:?}",
                drawn[0]
            );
        }
    }
}

/// An empty Inbox names the keys that still act, but no open or selection keys.
#[test]
fn empty_inbox_footer_omits_list_keys() {
    let state = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    let drawn = draw(&state, 80, 24);
    assert!(!drawn[23].contains("Enter open"), "{}", drawn[23]);
    assert!(!drawn[23].contains("↑↓ select"), "{}", drawn[23]);
    assert!(drawn[23].contains("Alt+1..4 tabs"), "{}", drawn[23]);
    assert!(drawn[23].contains("? help"), "{}", drawn[23]);
}

/// The strip ends on the age of the newest read rather than a bot count, because the bots column
/// already counts the bots.
#[test]
fn header_draws_bot_count() {
    let mut state = shell(80, 24);
    state.status.rows = bots(3);
    let drawn = draw(&state, 80, 24);
    assert_eq!(
        drawn[0],
        " bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 0s ago"
    );
}

/// A stale index draws its age in the flag at the bar's right edge and keeps every tab.
#[test]
fn header_draws_stale_age() {
    let mut state = shell(80, 24);
    state.status.rows = bots(3);
    state.status.rows.stale = true;
    state.now = at("2026-11-25T21:15:52.000Z");
    let drawn = draw(&state, 80, 24);
    assert!(
        drawn[0].starts_with(" bots   1 Activity   2 Inbox   3 Routines   4 Chat"),
        "{}",
        drawn[0]
    );
    assert!(drawn[0].ends_with("stale 2m"), "{}", drawn[0]);
    assert!(!drawn[0].contains("3 bots"), "{}", drawn[0]);
}

/// The header flags each channel whose listener is down, and nothing while every listener is up.
#[test]
fn io_13_header_flags_each_down_listener() {
    let mut state = shell(80, 24);
    state.status.rows.listeners = vec![
        ListenerRow {
            identity: "skilled-scratch/hello".to_string(),
            channel: "telegram".to_string(),
            state: "up".to_string(),
            since: Some("2026-11-25T08:00:00.000Z".to_string()),
        },
        ListenerRow {
            identity: "skilled-scratch/hello".to_string(),
            channel: "slack".to_string(),
            state: "down".to_string(),
            since: None,
        },
        ListenerRow {
            identity: "skilled-scratch/hello".to_string(),
            channel: "signal".to_string(),
            state: "down".to_string(),
            since: None,
        },
        ListenerRow {
            identity: "skilled-scratch/other".to_string(),
            channel: "telegram".to_string(),
            state: "down".to_string(),
            since: None,
        },
    ];
    // The listener flag is the widest one, so only a bar this wide holds it beside the tabs.
    let drawn = draw(&state, 120, 24);
    assert!(
        drawn[0].starts_with(" bots   1 Activity   2 Inbox   3 Routines   4 Chat"),
        "{}",
        drawn[0]
    );
    assert!(
        drawn[0].ends_with("listener down: signal, slack, telegram"),
        "{}",
        drawn[0]
    );

    // The flag ends one column in from the right edge, so its last cell carries the failure ink.
    let buffer = drawn_buffer(&state, 120, 24);
    assert_eq!(
        buffer[(118, 0)].fg,
        Theme::new(&Options::default()).colors().error
    );

    for listener in &mut state.status.rows.listeners {
        listener.state = "up".to_string();
    }
    let drawn = draw(&state, 120, 24);
    assert!(drawn[0].ends_with("read 0s ago"), "{}", drawn[0]);
    assert!(!drawn[0].contains("listener down"), "{}", drawn[0]);
    assert!(drawn[0].starts_with(" bots   1 Activity"), "{}", drawn[0]);

    state.status.rows.listeners = vec![ListenerRow {
        identity: "skilled-scratch/hello".to_string(),
        channel: "slack".to_string(),
        state: "down".to_string(),
        since: None,
    }];
    state.status.rows.stale = true;
    state.now = at("2026-11-25T21:15:52.000Z");
    let drawn = draw(&state, 80, 24);
    assert!(drawn[0].ends_with("stale 2m"), "{}", drawn[0]);
    assert!(!drawn[0].contains("listener down"), "{}", drawn[0]);
}

/// A failed status read keeps the last good rows, flags the failure and draws the failure line.
#[test]
fn header_keeps_the_count_on_error() {
    let mut state = shell(80, 24);
    state.status = Remote {
        generation: 1,
        ..Remote::default()
    };
    on_fetched(
        &mut state,
        Surface::Status,
        1,
        Ok(Read {
            payload: Payload::Status(bots(3)),
            warning: None,
        }),
    );
    state.status.generation = 2;
    on_fetched(
        &mut state,
        Surface::Status,
        2,
        Err(ReadError {
            kind: FailKind::Exit(1),
            line: "bots: index locked".to_string(),
        }),
    );
    let drawn = draw(&state, 80, 24);
    assert_eq!(
        state.status.rows.rows.len(),
        4,
        "the failed read keeps the rows of the last good one"
    );
    assert!(drawn[0].starts_with(" bots   1 Activity"), "{}", drawn[0]);
    assert!(drawn[0].ends_with("status failed"), "{}", drawn[0]);
    assert!(!drawn[0].contains("3 bots"), "{}", drawn[0]);
    assert!(
        drawn[23].ends_with("\u{2717} bots: index locked"),
        "{}",
        drawn[23]
    );
}

/// The status bar draws the first stderr line only, at its right end.
#[test]
fn status_row_draws_first_stderr_line() {
    let mut state = shell(80, 24);
    state.last_error = Some(StatusLine {
        source: Source::Read(Surface::Inbox),
        text: "bots: index locked\nsecond line".to_string(),
    });
    let drawn = draw(&state, 80, 24);
    assert!(
        drawn[23].ends_with("\u{2717} bots: index locked"),
        "{}",
        drawn[23]
    );
    assert!(!drawn.join("\n").contains("second line"));
}

/// The status bar holds its keys alone while no failure is recorded.
#[test]
fn status_row_is_blank_without_error() {
    let drawn = draw(&shell(80, 24), 80, 24);
    assert!(drawn[23].ends_with("Ctrl+D exit"), "{}", drawn[23]);
    assert!(!drawn[23].contains('\u{2717}'), "{}", drawn[23]);
}

/// The status row replaces control characters so a payload cannot move the cursor.
#[test]
fn status_row_strips_control_characters() {
    let mut state = shell(80, 24);
    state.last_error = Some(StatusLine {
        source: Source::Read(Surface::Inbox),
        text: "bots: bad\u{1b}[2Jvalue".to_string(),
    });
    let drawn = draw(&state, 80, 24);
    assert!(
        drawn[23].ends_with("\u{2717} bots: bad?[2Jvalue"),
        "{}",
        drawn[23]
    );
    for row in &drawn {
        assert!(!row.contains('\u{1b}'), "{row:?}");
    }
}

/// The tab strip names the age of the read at its right end, and the status bar names no working
/// count, which the Activity title says, while a failure draws at the bar's right end in the
/// failure ink.
#[test]
fn ui_29_the_status_row_names_the_working_count_and_the_read_age() {
    let read_at = at("2026-11-25T21:14:04.000Z");
    let mut state = shell(80, 24);
    state.now = read_at + 28_000;
    state.activity = Remote {
        rows: vec![ActivityGroup {
            id: "today".to_string(),
            title: "Today".to_string(),
            rows: vec![
                ActivityRow {
                    bot_id: "hello".to_string(),
                    state: RunState::Working,
                    ..ActivityRow::default()
                },
                ActivityRow {
                    bot_id: "digest".to_string(),
                    state: RunState::Working,
                    ..ActivityRow::default()
                },
                ActivityRow {
                    bot_id: "archive".to_string(),
                    state: RunState::Done,
                    ..ActivityRow::default()
                },
            ],
        }],
        last_ok_at: Some(read_at),
        ..Remote::default()
    };
    let theme = Theme::new(&Options::default());

    let drawn = draw(&state, 80, 24);
    assert!(drawn[0].ends_with("read 28s ago"), "{}", drawn[0]);
    assert!(!drawn[23].contains("working"), "{}", drawn[23]);

    state.last_error = Some(StatusLine {
        source: Source::Read(Surface::Activity),
        text: "bots: activity failed".to_string(),
    });
    let buffer = drawn_buffer(&state, 80, 24);
    let row: String = (0..80).map(|x| buffer[(x, 23)].symbol()).collect();
    assert!(
        row.trim_end().ends_with("\u{2717} bots: activity failed"),
        "{row}"
    );
    let mark = row
        .chars()
        .position(|c| c == '\u{2717}')
        .and_then(|at| u16::try_from(at).ok())
        .expect("the failure mark is drawn");
    assert_eq!(buffer[(mark, 23)].fg, theme.colors().error);

    // A screen that has read nothing yet names no age at all.
    state.last_error = None;
    state.activity.last_ok_at = None;
    state.status.last_ok_at = None;
    let drawn = draw(&state, 80, 24);
    assert!(!drawn[0].contains("read "), "{}", drawn[0]);
    assert!(!drawn[23].contains('\u{2717}'), "{}", drawn[23]);
}

/// The menu lists each command once with its own line, and every entry is drawn in the panel.
#[test]
fn palette_lists_every_binding() {
    // Routines names a listed bot, so the menu holds every command that can run there.
    let mut state = with_bot_row(routines_state());
    press(&mut state, Key::Ctrl('p'));
    let entries = bots_tui::state::palette_listed(&state);
    let names: Vec<&str> = entries.iter().map(|entry| entry.command.name()).collect();
    // The commands come first, then the keys of the Routines list in table order.
    assert_eq!(
        names,
        [
            "run",
            "stop",
            "pause",
            "resume",
            "enable",
            "disable",
            "bot",
            "filter",
            "? help",
            "r refresh",
            "Ctrl+L redraw",
            "Alt+T theme",
            "Ctrl+Z suspend",
            "Alt+N next waiting",
            "Alt+S health",
            "Enter open",
            "d detail"
        ]
    );
    for (index, name) in names.iter().enumerate() {
        assert!(
            !names[..index].contains(name),
            "two commands share the name {name:?}"
        );
    }
    // Stop ends the bot's run in flight through the CLI's own verb.
    assert!(
        entries[1].detail.starts_with("bots stop -- "),
        "{:?}",
        entries[1]
    );
    let (cols, rows) = (80u16, 24u16);
    for entry in &entries {
        let drawn = draw(&state, cols, rows);
        // The panel's own rows start on the line that names it and end on the body's last one.
        let first = drawn
            .iter()
            .position(|row| row.starts_with("  Commands"))
            .unwrap_or_else(|| panic!("the menu names itself: {drawn:#?}"));
        let panel = drawn[first..=usize::from(rows) - 2].join("\n");
        assert!(
            panel.contains(entry.detail.as_str()),
            "the menu does not draw {:?}:\n{panel}",
            entry.detail
        );
        press(&mut state, Key::Down);
    }
}

/// The menu lists no exit key: an exit takes a second press of the same key, and a run from the
/// menu closes the menu, so an entry could arm the hint and never quit.
#[test]
fn tx_14_the_menu_lists_no_exit_key() {
    for state in [
        with_bot_row(routines_state()),
        activity_two_rows(80, 24),
        shell(80, 24),
    ] {
        let mut state = state;
        press(&mut state, Key::Ctrl('p'));
        let names: Vec<String> = bots_tui::state::palette_listed(&state)
            .iter()
            .map(|entry| entry.command.name().to_string())
            .collect();
        assert!(!names.is_empty());
        assert!(
            !names.iter().any(|name| name.ends_with(" exit")),
            "{names:?}"
        );
    }
}

/// Typing narrows the menu to the commands that match, and the footer names the menu keys.
#[test]
fn palette_filters_as_the_operator_types() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    press(&mut state, Key::Char('p'));
    press(&mut state, Key::Char('a'));
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(palette.filter, "pa");
    assert_eq!(state.active_tab, Tab::Routines);

    let drawn = draw(&state, 80, 24);
    let first = drawn
        .iter()
        .position(|row| row.starts_with("  Commands"))
        .expect("the menu names itself");
    let panel = drawn[first..=22].join("\n");
    assert!(panel.contains("bots pause -- digest"), "{panel}");
    assert!(!panel.contains("bots run -- digest"), "{panel}");
    for label in [
        "↑↓ select",
        "type to filter",
        "Bksp delete",
        "Enter select",
        "Esc close",
        "Ctrl+D exit",
    ] {
        assert!(drawn[23].contains(label), "{label}: {}", drawn[23]);
    }

    press(&mut state, Key::Char(']'));
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(state.active_tab, Tab::Routines);
    assert_eq!(palette.filter, "pa]");
}

/// Enter runs the command the menu selected, and a menu that lists nothing runs nothing.
#[test]
fn palette_enter_runs_the_selected_action() {
    // A menu the filter empties leaves the palette open on Enter.
    let mut state = shell(80, 24);
    press(&mut state, Key::Ctrl('p'));
    for c in ['z', 'z', 'z'] {
        press(&mut state, Key::Char(c));
    }
    let effects = press(&mut state, Key::Enter);
    assert!(effects.is_empty(), "{effects:?}");
    assert!(state.palette.is_some(), "an empty menu closed on Enter");
    assert_eq!(state.active_tab, Tab::Activity);

    // The inbox lists its open command once an item is selected, and Enter raises that prompt.
    let mut inbox = inbox_with_item();
    press(&mut inbox, Key::Ctrl('p'));
    for c in ['o', 'p', 'e', 'n'] {
        press(&mut inbox, Key::Char(c));
    }
    let effects = press(&mut inbox, Key::Enter);
    assert!(effects.is_empty(), "{effects:?}");
    assert!(inbox.palette.is_none());
    assert!(inbox.overlay.is_some(), "the menu opened no prompt");

    // A row bound in another context, so the keys lookup finds nothing to run here.
    const ELSEWHERE: &[Row] = &[Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Down),
        when: &[],
        action: Action::MoveDown,
        label: "down move",
        description: "Test row",
        line: FooterLine::One,
    }];
    assert_eq!(
        keys::palette_action_in(
            ELSEWHERE.iter(),
            "down move",
            &[Context::Main],
            &Cond::default()
        ),
        None
    );
}

/// Esc closes the menu and leaves the context it opened from live, whether or not it lists a command.
#[test]
fn palette_esc_closes() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    let effects = press(&mut state, Key::Esc);
    assert!(effects.is_empty());
    assert!(state.palette.is_none());
    assert_eq!(state.active_tab, Tab::Routines);
    press(&mut state, Key::Alt('1'));
    assert_eq!(state.active_tab, Tab::Activity);

    press(&mut state, Key::Ctrl('p'));
    assert!(state.palette.is_some());
    let effects = press(&mut state, Key::Ctrl('c'));
    assert!(state.palette.is_none());
    assert!(!effects
        .iter()
        .any(|effect| matches!(effect, Effect::Quit { .. })));
}

/// The menu lists only the commands that run where it was opened, and names a filter that matches nothing.
#[test]
fn ui_08_the_palette_lists_what_runs_here_and_names_a_miss() {
    // Activity names no bot and holds no item, so its menu lists the filter command alone.
    let mut state = shell(80, 24);
    press(&mut state, Key::Ctrl('p'));
    let listed = bots_tui::state::palette_listed(&state);
    // The keys of the list are entries too, so only the commands beside them are counted here.
    assert_eq!(
        listed
            .iter()
            .map(|entry| entry.command.clone())
            .filter(|command| !matches!(command, Command::Key(_)))
            .collect::<Vec<_>>(),
        vec![Command::Filter],
        "the Activity menu lists commands that do not run there: {listed:?}"
    );
    let drawn = draw(&state, 80, 24).join("\n");
    assert!(
        !drawn.contains("open the selected item's prompt"),
        "the Activity menu draws the inbox's command:\n{drawn}"
    );

    // The inbox lists the open command once an item is selected there.
    let mut inbox = inbox_with_item();
    press(&mut inbox, Key::Ctrl('p'));
    let listed = bots_tui::state::palette_listed(&inbox);
    assert!(
        listed
            .iter()
            .any(|entry| entry.command == Command::Key("Enter open")),
        "the Inbox menu drops the command that runs there: {listed:?}"
    );

    for c in ['z', 'z', 'z'] {
        press(&mut state, Key::Char(c));
    }
    let drawn = draw(&state, 80, 24).join("\n");
    assert!(
        drawn.contains("Nothing matches zzz."),
        "the menu does not name a filter that matches nothing:\n{drawn}"
    );
}

/// The menu names the armed position out of its matches on its title line, and since it is as tall
/// as its content the body it docks in holds every entry.
#[test]
fn ui_23_the_palette_fills_the_body_and_counts_the_position() {
    // The routines menu holds the six verbs, the chat command, the filter command, the six keys of
    // the list, the theme key, the next-waiting key and the health key, so a 40-row window must
    // hold seventeen rows.
    let (cols, rows) = (80u16, 40u16);
    let mut state = with_bot_row(routines_state());
    state.size = Size { cols, rows };
    press(&mut state, Key::Ctrl('p'));
    let matches = bots_tui::state::palette_listed(&state).len();
    assert_eq!(matches, 17, "the Routines menu lists {matches} commands");

    let details: Vec<String> = bots_tui::state::palette_listed(&state)
        .into_iter()
        .map(|entry| entry.detail)
        .collect();
    let drawn = draw(&state, cols, rows);
    let title = drawn
        .iter()
        .position(|row| row.starts_with("  Commands"))
        .expect("the menu names itself");
    assert!(
        drawn[title]
            .trim_end()
            .ends_with(&format!("1 of {matches}")),
        "the title line does not carry the position: {}",
        drawn[title]
    );
    let panel = drawn[title..=usize::from(rows) - 2].join("\n");
    let entries = drawn[title..=usize::from(rows) - 2]
        .iter()
        .filter(|row| details.iter().any(|detail| row.contains(detail.as_str())))
        .count();
    assert_eq!(
        entries, matches,
        "the panel draws {entries} command rows, not {matches}:\n{panel}"
    );

    for c in ['z', 'z', 'z'] {
        press(&mut state, Key::Char(c));
    }
    let drawn = draw(&state, cols, rows);
    let title = drawn
        .iter()
        .position(|row| row.starts_with("  Commands"))
        .expect("the menu names itself");
    assert!(
        drawn[title].trim_end().ends_with("0 of 0"),
        "the title line does not name the empty match: {}",
        drawn[title]
    );
}

/// A slash opens the command menu on Routines, and the confirm line holds the verb until a second Enter
/// sends it, so one stray Enter never acts on the bot.
#[test]
fn ui_07_slash_on_routines_pauses_only_after_a_second_enter() {
    let mut state = routines_state();
    press(&mut state, Key::Char('/'));
    assert!(state.palette.is_some(), "the slash opened no command menu");
    for c in ['p', 'a', 'u', 's', 'e'] {
        press(&mut state, Key::Char(c));
    }

    let effects = press(&mut state, Key::Enter);
    assert!(effects.is_empty(), "{effects:?}");
    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(
        palette.confirm,
        Some((Verb::Pause, BotId("digest".to_string())))
    );

    let frame = draw(&state, 80, 24).join("\n");
    for text in [
        "/pause",
        "confirm  Send bots pause -- digest? Nothing is sent before Enter or y.",
        "Enter confirm",
        "Esc back",
    ] {
        assert!(
            frame.contains(text),
            "the frame holds no {text:?}:\n{frame}"
        );
    }

    let effects = press(&mut state, Key::Enter);
    assert_eq!(
        effects,
        vec![Effect::Verb {
            verb: Verb::Pause,
            bot: BotId("digest".to_string()),
        }]
    );
}

/// A slash typed while the menu is open is filter text, so it opens no second menu and no panel.
#[test]
fn ui_07_slash_is_text_inside_the_menu() {
    let mut state = routines_state();
    press(&mut state, Key::Char('/'));

    let effects = press(&mut state, Key::Char('/'));
    assert!(effects.is_empty(), "{effects:?}");
    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(palette.filter, "/");
    assert!(state.help.is_none(), "the slash opened the help panel");
    assert_eq!(state.active_tab, Tab::Routines);

    let drawn = draw(&state, 80, 24);
    assert!(
        drawn.iter().any(|row| row.trim_end() == "  //"),
        "the filter line holds no second slash:\n{}",
        drawn.join("\n")
    );
}

/// A panel too short for the confirm line under its entries gives the line the whole view, so the
/// command the next Enter sends is read whole at the floor size.
#[test]
fn ui_07_a_short_panel_gives_the_confirm_line_the_whole_view() {
    let mut state = routines_state();
    // A body of seven rows holds the menu's head and the confirm line and not one entry, so the
    // line the next key sends takes the whole view and reads whole.
    state.size = Size { cols: 80, rows: 12 };
    press(&mut state, Key::Char('/'));
    for c in ['p', 'a', 'u', 's', 'e'] {
        press(&mut state, Key::Char(c));
    }
    press(&mut state, Key::Enter);

    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(
        palette.confirm,
        Some((Verb::Pause, BotId("digest".to_string())))
    );

    let drawn = draw(&state, 80, 12);
    assert!(
        drawn.iter().any(|row| row.trim_end()
            == "  confirm  Send bots pause -- digest? Nothing is sent before Enter or y."),
        "the short panel does not draw the whole confirm line: {drawn:#?}"
    );
}

/// A verb command waits on the confirm line, and Enter there sends exactly one verb.
#[test]
fn io_12_pause_on_a_routine_waits_for_confirm_then_sends_pause() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    for c in ['p', 'a', 'u', 's', 'e'] {
        press(&mut state, Key::Char(c));
    }
    let effects = press(&mut state, Key::Enter);
    assert!(effects.is_empty(), "{effects:?}");
    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(
        palette.confirm,
        Some((Verb::Pause, BotId("digest".to_string())))
    );

    let drawn = draw(&state, 80, 24).join("\n");
    assert!(
        drawn.contains("confirm  Send bots pause -- digest? Nothing is sent before Enter or y."),
        "{drawn}"
    );

    let effects = press(&mut state, Key::Enter);
    assert_eq!(
        effects,
        vec![Effect::Verb {
            verb: Verb::Pause,
            bot: BotId("digest".to_string()),
        }]
    );
    assert!(state.palette.is_none());
}

/// The confirm line takes y as well as Enter, and both send the one verb and close the menu.
#[test]
fn io_12_confirm_y_sends_like_a_second_enter() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    for c in ['p', 'a', 'u', 's', 'e'] {
        press(&mut state, Key::Char(c));
    }
    press(&mut state, Key::Enter);

    let effects = press(&mut state, Key::Char('y'));
    assert_eq!(
        effects,
        vec![Effect::Verb {
            verb: Verb::Pause,
            bot: BotId("digest".to_string()),
        }]
    );
    assert!(state.palette.is_none());
}

/// Esc on the confirm line goes back to the list and sends nothing.
#[test]
fn io_12_esc_on_the_confirm_line_goes_back_and_sends_nothing() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    for c in ['p', 'a', 'u', 's', 'e'] {
        press(&mut state, Key::Char(c));
    }
    press(&mut state, Key::Enter);

    let effects = press(&mut state, Key::Esc);
    assert!(effects.is_empty(), "{effects:?}");
    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(palette.confirm, None);

    let effects = press(&mut state, Key::Ctrl('c'));
    assert!(effects.is_empty(), "{effects:?}");
    assert!(state.palette.is_none());
}

/// The read commands act at once: bot opens the Chat tab on the named bot and open raises the prompt.
#[test]
fn io_12_read_commands_act_at_once() {
    let mut state = with_bot_row(routines_state());
    press(&mut state, Key::Ctrl('p'));
    for c in ['b', 'o', 't'] {
        press(&mut state, Key::Char(c));
    }
    // The five verb rows rank first because their details open with `bots`, so the bot row is reached by moving down to it.
    let moves = bots_tui::state::palette_listed(&state)
        .iter()
        .position(|entry| entry.command == Command::Bot)
        .expect("the menu lists the bot command");
    for _ in 0..moves {
        press(&mut state, Key::Down);
    }
    let effects = press(&mut state, Key::Enter);
    assert!(state.palette.is_none());
    assert_eq!(state.active_tab, Tab::Chat);
    assert_eq!(state.chat_view.bot, Some(BotId("digest".to_string())));
    assert!(
        effects.iter().any(|effect| matches!(
            effect,
            Effect::Fetch {
                surface: Surface::Chat,
                ..
            }
        )),
        "{effects:?}"
    );
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::Verb { .. })),
        "{effects:?}"
    );

    let mut inbox = inbox_with_item();
    press(&mut inbox, Key::Ctrl('p'));
    for c in ['o', 'p', 'e', 'n'] {
        press(&mut inbox, Key::Char(c));
    }
    press(&mut inbox, Key::Enter);
    assert!(inbox.palette.is_none());
    assert!(inbox.overlay.is_some(), "the open command raised no prompt");
}

/// With no bot named the menu lists no verb, so no operator key can act on nothing.
#[test]
fn io_12_no_bot_lists_no_verb() {
    let mut state = shell(80, 24);
    press(&mut state, Key::Ctrl('p'));
    let listed = bots_tui::state::palette_listed(&state);
    assert!(
        !listed
            .iter()
            .any(|entry| matches!(entry.command, Command::Verb(_))),
        "the Activity menu lists a verb with no bot named: {listed:?}"
    );
}

/// A confirm line the frame cannot show whole sends nothing, so a clipped line never acts on the bot.
#[test]
fn io_12_a_confirm_line_that_does_not_fit_sends_nothing() {
    let mut state = long_id_routines_state();
    state.size = Size { cols: 24, rows: 8 };
    press(&mut state, Key::Ctrl('p'));
    for c in ['p', 'a', 'u', 's', 'e'] {
        press(&mut state, Key::Char(c));
    }
    press(&mut state, Key::Enter);
    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(palette.confirm, Some((Verb::Pause, BotId("a".repeat(60)))));

    let effects = press(&mut state, Key::Enter);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::Verb { .. })),
        "a clipped confirm line sent a verb: {effects:?}"
    );
    let effects = press(&mut state, Key::Char('y'));
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::Verb { .. })),
        "a clipped confirm line sent a verb: {effects:?}"
    );
}

/// A long confirm line wraps inside the full panel, so the whole bot id is read before Enter sends.
#[test]
fn io_12_a_long_confirm_line_wraps_in_the_full_panel() {
    let mut state = long_id_routines_state();
    press(&mut state, Key::Ctrl('p'));
    for c in ['p', 'a', 'u', 's', 'e'] {
        press(&mut state, Key::Char(c));
    }
    press(&mut state, Key::Enter);

    let drawn = draw(&state, 80, 24);
    assert!(
        drawn.join("").contains(&"a".repeat(60)),
        "the panel clips the bot id:\n{}",
        drawn.join("\n")
    );

    let effects = press(&mut state, Key::Enter);
    assert_eq!(
        effects,
        vec![Effect::Verb {
            verb: Verb::Pause,
            bot: BotId("a".repeat(60)),
        }]
    );
}

/// The palette blanks the whole body, so no pane cell shows in the columns beside its border.
#[test]
fn ui_23_the_palette_blanks_the_body_beside_it() {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    on_fetched(
        &mut state,
        Surface::Inbox,
        0,
        Ok(Read {
            payload: Payload::Inbox(vec![InboxItem {
                id: ItemId("hello".to_string()),
                bot_id: "hello".to_string(),
                question: "Ship the release?".to_string(),
                state: ItemState::Open,
                ..InboxItem::default()
            }]),
            warning: None,
        }),
    );
    press(&mut state, Key::Ctrl('p'));
    assert!(state.palette.is_some(), "the palette did not open");

    let buffer = drawn_buffer(&state, 80, 24);
    for y in 3..=19u16 {
        assert_eq!(
            buffer[(0, y)].symbol(),
            " ",
            "row {y} draws a pane cell left of the palette"
        );
        assert_eq!(
            buffer[(79, y)].symbol(),
            " ",
            "row {y} draws a pane cell right of the palette"
        );
    }
}

/// Refreshing reads the visible tab now instead of waiting for the next poll.
#[test]
fn io_25_refresh_reads_the_visible_tab_now() {
    let reads = |effects: &[Effect], wanted: Surface| {
        effects.iter().any(|effect| match effect {
            Effect::Fetch { surface, .. } => *surface == wanted,
            Effect::FetchRefresh { reads } => reads.iter().any(|(surface, _)| *surface == wanted),
            _ => false,
        })
    };

    let mut state = shell(80, 24);
    state.next_poll_at = state.now + 60_000;
    let effects = press(&mut state, Key::Char('r'));
    assert!(reads(&effects, Surface::Activity), "{effects:?}");

    let mut inbox = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    inbox.next_poll_at = inbox.now + 60_000;
    let effects = press(&mut inbox, Key::Char('r'));
    assert!(reads(&effects, Surface::Inbox), "{effects:?}");
}

/// Enter on a needs-you activity row opens that bot's inbox item.
#[test]
fn io_25_drill_on_a_needs_you_row_opens_its_inbox_item() {
    let mut state = shell(80, 24);
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![ActivityRow {
            bot_id: "digest".to_string(),
            state: RunState::NeedsYou,
            run_id: Some("r1".to_string()),
            ..ActivityRow::default()
        }],
    };
    state.activity_view.selected = Some(bots_tui::state::activity_key(&group, &group.rows[0]));
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);
    state.inbox.rows = vec![InboxItem {
        id: ItemId("i1".to_string()),
        bot_id: "digest".to_string(),
        state: ItemState::Open,
        ..InboxItem::default()
    }];
    state.inbox.last_ok_at = Some(state.now);

    let effects = press(&mut state, Key::Enter);
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(state.active_tab, Tab::Inbox);
    assert_eq!(state.inbox_view.selected, Some(ItemId("i1".to_string())));
    let overlay = state.overlay.as_ref().expect("the drill opened no prompt");
    assert_eq!(overlay.item_id, ItemId("i1".to_string()));
}

/// Enter on a needs-you row under an inbox filter opens that row's own item and clears the filter.
#[test]
fn io_25_drill_under_an_inbox_filter_opens_its_own_item() {
    let mut state = shell(80, 24);
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![ActivityRow {
            bot_id: "digest".to_string(),
            state: RunState::NeedsYou,
            run_id: Some("r1".to_string()),
            ..ActivityRow::default()
        }],
    };
    state.activity_view.selected = Some(bots_tui::state::activity_key(&group, &group.rows[0]));
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);
    state.inbox.rows = vec![
        InboxItem {
            id: ItemId("other".to_string()),
            bot_id: "pb-deploy".to_string(),
            state: ItemState::Open,
            ..InboxItem::default()
        },
        InboxItem {
            id: ItemId("i1".to_string()),
            bot_id: "digest".to_string(),
            state: ItemState::Open,
            ..InboxItem::default()
        },
    ];
    state.inbox.last_ok_at = Some(state.now);
    state.filters.inbox = "pb-".to_string();

    let effects = press(&mut state, Key::Enter);
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(state.active_tab, Tab::Inbox);
    let overlay = state.overlay.as_ref().expect("the drill opened no prompt");
    assert_eq!(overlay.item_id, ItemId("i1".to_string()));
    assert_eq!(state.inbox_view.selected, Some(ItemId("i1".to_string())));
    assert!(state.filters.inbox.is_empty(), "the drill kept the filter");
}

/// Enter on a needs-you row with two open items on its bot opens the oldest, since the inbox
/// lists newest first.
#[test]
fn io_25_drill_with_two_open_items_opens_the_oldest() {
    let mut state = shell(80, 24);
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![ActivityRow {
            bot_id: "digest".to_string(),
            state: RunState::NeedsYou,
            run_id: Some("r1".to_string()),
            ..ActivityRow::default()
        }],
    };
    state.activity_view.selected = Some(bots_tui::state::activity_key(&group, &group.rows[0]));
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);
    state.inbox.rows = vec![
        InboxItem {
            id: ItemId("newest".to_string()),
            bot_id: "digest".to_string(),
            state: ItemState::Open,
            at: "2026-11-25T12:00:00Z".to_string(),
            ..InboxItem::default()
        },
        InboxItem {
            id: ItemId("oldest".to_string()),
            bot_id: "digest".to_string(),
            state: ItemState::Open,
            at: "2026-11-25T08:00:00Z".to_string(),
            ..InboxItem::default()
        },
    ];
    state.inbox.last_ok_at = Some(state.now);

    let effects = press(&mut state, Key::Enter);
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(state.active_tab, Tab::Inbox);
    assert_eq!(
        state.inbox_view.selected,
        Some(ItemId("oldest".to_string()))
    );
    let overlay = state.overlay.as_ref().expect("the drill opened no prompt");
    assert_eq!(overlay.item_id, ItemId("oldest".to_string()));
}

/// Enter on a routine moves to Activity and selects the row of the routine's last run.
#[test]
fn io_25_drill_on_a_routine_selects_its_last_run() {
    let mut state = routines_state();
    state.routines.rows[0].last_run = Some(LastRun {
        run_id: "r1".to_string(),
        ..LastRun::default()
    });
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![ActivityRow {
            bot_id: "digest".to_string(),
            state: RunState::Done,
            run_id: Some("r1".to_string()),
            ..ActivityRow::default()
        }],
    };
    let key = bots_tui::state::activity_key(&group, &group.rows[0]);
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);

    press(&mut state, Key::Enter);
    assert_eq!(state.active_tab, Tab::Activity);
    assert_eq!(state.activity_view.selected, Some(key));
}

/// Enter on a routine under an activity filter selects the run's row and clears the filter.
#[test]
fn io_25_drill_from_a_routine_clears_the_activity_filter() {
    let mut state = routines_state();
    state.routines.rows[0].last_run = Some(LastRun {
        run_id: "r1".to_string(),
        ..LastRun::default()
    });
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![ActivityRow {
            bot_id: "digest".to_string(),
            state: RunState::Done,
            run_id: Some("r1".to_string()),
            ..ActivityRow::default()
        }],
    };
    let key = bots_tui::state::activity_key(&group, &group.rows[0]);
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);
    state.filters.activity = "zzz".to_string();

    press(&mut state, Key::Enter);
    assert_eq!(state.active_tab, Tab::Activity);
    assert_eq!(state.activity_view.selected, Some(key));
    assert!(
        state.filters.activity.is_empty(),
        "the drill kept the filter"
    );
}

/// Enter on a done activity row drills nowhere.
#[test]
fn io_25_drill_on_a_done_row_does_nothing() {
    let mut state = shell(80, 24);
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![ActivityRow {
            bot_id: "digest".to_string(),
            state: RunState::Done,
            run_id: Some("r1".to_string()),
            ..ActivityRow::default()
        }],
    };
    state.activity_view.selected = Some(bots_tui::state::activity_key(&group, &group.rows[0]));
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);
    state.inbox.rows = vec![InboxItem {
        id: ItemId("i1".to_string()),
        bot_id: "digest".to_string(),
        state: ItemState::Open,
        ..InboxItem::default()
    }];

    let effects = press(&mut state, Key::Enter);
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(state.active_tab, Tab::Activity);
    assert!(state.overlay.is_none(), "a done row opened a prompt");
}

/// A filter that lands only inside words lists the near matches, arms no row and sends nothing on Enter.
#[test]
fn ui_17_an_inside_word_match_arms_no_row_and_enter_sends_nothing() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    for c in ['a', 'b', 'l', 'e'] {
        press(&mut state, Key::Char(c));
    }

    let named: Vec<&str> = bots_tui::state::palette_listed(&state)
        .iter()
        .map(|entry| entry.command.name())
        .collect();
    assert_eq!(
        named,
        ["enable", "disable"],
        "the inside-word match drops a verb"
    );
    assert!(
        !bots_tui::state::palette_armed(&state),
        "a match inside a word armed a row"
    );

    let drawn = draw(&state, 80, 24);
    let title = drawn
        .iter()
        .position(|row| row.starts_with("  Commands"))
        .expect("the menu names itself");
    assert!(
        drawn[title].trim_end().ends_with("1 of 2"),
        "the title line does not count the matches: {}",
        drawn[title]
    );

    let effects = press(&mut state, Key::Enter);
    assert!(effects.is_empty(), "{effects:?}");
    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(
        palette.confirm, None,
        "Enter armed a row on a match inside a word"
    );
}

/// An arrow on a list where no row is armed arms the first row without moving, so Enter then runs that row.
#[test]
fn ui_17_an_arrow_arms_the_first_row() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    for c in ['a', 'b', 'l', 'e'] {
        press(&mut state, Key::Char(c));
    }

    press(&mut state, Key::Down);
    assert!(
        bots_tui::state::palette_armed(&state),
        "the arrow armed no row"
    );
    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(palette.selected, 0, "the arrow moved the selection");

    press(&mut state, Key::Enter);
    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(
        palette.confirm,
        Some((Verb::Enable, BotId("digest".to_string())))
    );
}

/// A capital letter matches case-blind, and the one word-start match ranks above the matches inside a word.
#[test]
fn ui_17_word_start_matches_rank_first() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    press(&mut state, Key::Char('E'));

    let named: Vec<&str> = bots_tui::state::palette_listed(&state)
        .iter()
        .map(|entry| entry.command.name())
        .collect();
    assert_eq!(named.first().copied(), Some("enable"), "{named:?}");
    assert!(
        bots_tui::state::palette_armed(&state),
        "a word-start match armed no row"
    );
    // The keys whose label holds a word starting with e rank with enable, and the rest follow.
    assert_eq!(
        named,
        [
            "enable",
            "Enter open",
            "run",
            "stop",
            "pause",
            "resume",
            "disable",
            "filter",
            "? help",
            "r refresh",
            "Ctrl+L redraw",
            "Alt+T theme",
            "Ctrl+Z suspend",
            "Alt+N next waiting",
            "Alt+S health",
            "d detail"
        ],
        "the matches inside a word do not follow the word-start match in table order"
    );
}

/// An empty filter arms the top row, and the border carries the position of the row Enter runs.
#[test]
fn ui_17_an_empty_filter_arms_the_top_row() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    assert!(
        bots_tui::state::palette_armed(&state),
        "the empty filter armed no row"
    );

    let drawn = draw(&state, 80, 24);
    let title = drawn
        .iter()
        .position(|row| row.starts_with("  Commands"))
        .expect("the menu names itself");
    let entries = bots_tui::state::palette_listed(&state).len();
    assert!(
        drawn[title]
            .trim_end()
            .ends_with(&format!("1 of {entries}")),
        "the title line does not carry the position: {}",
        drawn[title]
    );
}

/// One Ctrl+D over an unsent draft draws the long hint, and a second Ctrl+D quits with code 0.
#[test]
fn ui_09_one_ctrl_d_over_a_draft_draws_the_hint_and_a_second_quits() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "is the release ready".to_string();

    let effects = press(&mut state, Key::Ctrl('d'));
    assert!(effects.is_empty(), "{effects:?}");
    let drawn = draw(&state, 80, 24).join("\n");
    assert!(
        drawn.contains("Second Ctrl+D quits and drops the unsent draft to hello"),
        "the frame holds no exit hint:\n{drawn}"
    );

    let effects = press(&mut state, Key::Ctrl('d'));
    assert_eq!(effects, vec![Effect::Quit { code: 0 }]);
}

/// Ctrl+C on Activity draws the short hint, and Ctrl+D after it quits with code 0.
#[test]
fn ui_09_ctrl_c_on_activity_draws_the_short_hint() {
    let mut state = shell(80, 24);
    let effects = press(&mut state, Key::Ctrl('c'));
    assert!(effects.is_empty(), "{effects:?}");
    let drawn = draw(&state, 80, 24).join("\n");
    assert!(
        drawn.contains("Second Ctrl+C quits"),
        "the frame holds no exit hint:\n{drawn}"
    );

    let effects = press(&mut state, Key::Ctrl('d'));
    assert_eq!(effects, vec![Effect::Quit { code: 0 }]);
}

/// The hint clears on the second tick after the press and on any other key, so a stale hint never quits.
#[test]
fn ui_09_the_hint_clears_on_the_second_tick_and_on_another_key() {
    let mut state = shell(80, 24);
    press(&mut state, Key::Ctrl('d'));
    assert!(state.exit_hint.is_some(), "the exit key drew no hint");

    let now = state.now;
    update(&mut state, Msg::Tick { now: now + 1_000 });
    assert!(state.exit_hint.is_some(), "one tick cleared the hint");
    update(&mut state, Msg::Tick { now: now + 2_000 });
    assert!(state.exit_hint.is_none(), "the second tick kept the hint");

    let effects = press(&mut state, Key::Ctrl('d'));
    assert!(effects.is_empty(), "{effects:?}");
    assert!(state.exit_hint.is_some(), "the exit key drew no hint");

    press(&mut state, Key::Alt('2'));
    assert!(state.exit_hint.is_none(), "another key kept the hint");
    assert_eq!(state.active_tab, Tab::Inbox);
}

/// While a send is out the screen ticks every quarter second, and the hint still stands a second
/// after the press, because it ages by the clock and not by the count of ticks.
#[test]
fn tx_07_the_exit_hint_stands_a_second_while_a_send_is_out() {
    let mut state = shell(80, 24);
    state.chat_view.sending = Some(ChatSending {
        bot: BotId("hello".to_string()),
        text: "is the release ready?".to_string(),
        removed: 0,
        started_at: state.now,
    });
    assert_eq!(
        bots_tui::event::tick_interval(bots_tui::state::spinner_moving(&state)),
        std::time::Duration::from_millis(250),
        "a send out does not tick every quarter second"
    );

    let now = state.now;
    press(&mut state, Key::Ctrl('d'));
    assert!(state.exit_hint.is_some(), "the exit key drew no hint");

    for ms in [250_i64, 500, 750, 1_000] {
        update(&mut state, Msg::Tick { now: now + ms });
        assert!(
            state.exit_hint.is_some(),
            "{ms} ms after the press cleared the hint"
        );
    }

    update(&mut state, Msg::Tick { now: now + 1_750 });
    assert!(
        state.exit_hint.is_some(),
        "1750 ms after the press cleared the hint"
    );
    update(&mut state, Msg::Tick { now: now + 2_000 });
    assert!(
        state.exit_hint.is_none(),
        "2000 ms after the press kept the hint"
    );
}

/// The too-small screen keeps its single Ctrl+D, so a screen with no room for the hint still leaves.
#[test]
fn ui_09_too_small_keeps_one_ctrl_d() {
    let mut state = shell(30, 7);
    let effects = press(&mut state, Key::Ctrl('d'));
    assert_eq!(effects, vec![Effect::Quit { code: 0 }]);
    assert!(
        state.exit_hint.is_none(),
        "the too-small screen drew a hint"
    );
}

/// A row too narrow for the long hint takes the short form, which still names the key and the draft.
#[test]
fn ui_09_the_short_form_fits_a_narrow_row() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "is the release ready".to_string();
    press(&mut state, Key::Ctrl('d'));

    assert_eq!(
        bots_tui::state::exit_hint_text(&state, 24),
        Some("Ctrl+D again drops draft".to_string())
    );
}

/// `j` and `k` step the Routines selection down and up as the arrows do, and line one names all four keys.
#[test]
fn ui_26_j_on_routines_moves_down_and_k_moves_up() {
    let mut state = State {
        active_tab: Tab::Routines,
        ..shell(80, 24)
    };
    let routines: Vec<Routine> = ["digest", "nightly", "weekly"]
        .iter()
        .map(|bot| Routine {
            bot_id: BotId(bot.to_string()),
            ..Routine::default()
        })
        .collect();
    on_fetched(
        &mut state,
        Surface::Routines,
        0,
        Ok(Read {
            payload: Payload::Routines(routines),
            warning: None,
        }),
    );
    assert_eq!(
        state.routines_view.selected,
        Some(BotId("digest".to_string())),
        "the landing read did not select the first routine"
    );

    let effects = press(&mut state, Key::Char('j'));
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(
        state.routines_view.selected,
        Some(BotId("nightly".to_string())),
        "j did not move the selection down one row"
    );

    press(&mut state, Key::Char('k'));
    assert_eq!(
        state.routines_view.selected,
        Some(BotId("digest".to_string())),
        "k did not move the selection up one row"
    );

    let drawn = draw(&state, 80, 24);
    // The bar names the arrows, and the help list names the letters beside them.
    assert!(
        drawn[23].contains("↑↓ select"),
        "the status bar does not name the list keys: {:?}",
        drawn[23]
    );
}

/// `j` typed in an open command menu is filter text, so the menu narrows and the list behind it stays put.
#[test]
fn ui_26_j_in_an_open_menu_is_text() {
    let mut state = shell(80, 24);
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![
            ActivityRow {
                bot_id: "digest".to_string(),
                state: RunState::Done,
                run_id: Some("r1".to_string()),
                ..ActivityRow::default()
            },
            ActivityRow {
                bot_id: "nightly".to_string(),
                state: RunState::Done,
                run_id: Some("r2".to_string()),
                ..ActivityRow::default()
            },
        ],
    };
    on_fetched(
        &mut state,
        Surface::Activity,
        0,
        Ok(Read {
            payload: Payload::Activity(vec![group]),
            warning: None,
        }),
    );
    let before = state.activity_view.selected.clone();
    assert!(
        before.is_some(),
        "the landing read selected no activity row to hold"
    );

    press(&mut state, Key::Ctrl('p'));
    let effects = press(&mut state, Key::Char('j'));
    assert!(effects.is_empty(), "{effects:?}");
    let palette = state.palette.as_ref().expect("the menu stays open");
    assert_eq!(palette.filter, "j", "j is not filter text in the menu");
    assert_eq!(
        state.activity_view.selected, before,
        "j moved the activity selection behind the menu"
    );
}

/// `j` typed in a chat draft is text, so it lands in the draft and the pane stays in typing mode.
#[test]
fn ui_26_j_in_a_chat_draft_is_text() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "hi ".to_string();
    state.chat_view.caret = state.chat_view.draft.chars().count();

    let effects = press(&mut state, Key::Char('j'));
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(
        state.chat_view.draft, "hi j",
        "j did not append to the chat draft"
    );
    assert_eq!(state.chat_view.mode, ChatMode::Typing);
}

/// Asserts one Ctrl+L asks for exactly one redraw and leaves every field of the state as it was.
fn ctrl_l_redraws_and_holds(state: &mut State) {
    let before = state.clone();
    let effects = press(state, Key::Ctrl('l'));
    assert_eq!(
        effects,
        vec![Effect::Redraw],
        "Ctrl+L did not ask for exactly one redraw"
    );
    assert_eq!(*state, before, "Ctrl+L moved the state");
}

/// Ctrl+L in a chat draft, in the open command menu and behind the help panel redraws and moves nothing.
#[test]
fn ui_27_ctrl_l_in_a_draft_changes_no_state() {
    let mut chat = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    chat.chat_view.bot = Some(BotId("hello".to_string()));
    chat.chat_view.mode = ChatMode::Typing;
    chat.chat_view.draft = "abc".to_string();
    ctrl_l_redraws_and_holds(&mut chat);

    let mut menu = shell(80, 24);
    press(&mut menu, Key::Ctrl('p'));
    assert!(menu.palette.is_some(), "the command menu did not open");
    ctrl_l_redraws_and_holds(&mut menu);

    let mut help = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    press(&mut help, Key::Char('?'));
    assert!(help.help.is_some(), "the help panel did not open");
    ctrl_l_redraws_and_holds(&mut help);
}

/// The too-small screen binds no Ctrl+L, so the key asks for no redraw there.
#[test]
fn ui_27_too_small_binds_no_ctrl_l() {
    let mut state = shell(30, 7);
    assert!(state.too_small(), "the 30x7 state is not the too-small one");
    let effects = press(&mut state, Key::Ctrl('l'));
    assert!(effects.is_empty(), "{effects:?}");
}

/// Ctrl+Z in a chat draft asks for exactly one suspend and moves nothing, and the too-small
/// screen binds no Ctrl+Z.
#[test]
fn ui_32_ctrl_z_changes_no_state() {
    let mut chat = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    chat.chat_view.bot = Some(BotId("hello".to_string()));
    chat.chat_view.mode = ChatMode::Typing;
    chat.chat_view.draft = "abc".to_string();
    let before = chat.clone();
    let effects = press(&mut chat, Key::Ctrl('z'));
    assert_eq!(
        effects,
        vec![Effect::Suspend],
        "Ctrl+Z did not ask for exactly one suspend"
    );
    assert_eq!(chat, before, "Ctrl+Z moved the state");

    let mut small = shell(30, 7);
    assert!(small.too_small(), "the 30x7 state is not the too-small one");
    let effects = press(&mut small, Key::Ctrl('z'));
    assert!(effects.is_empty(), "{effects:?}");
}

/// An activity state at a size with two done runs of `digest` and `audit`, the second selected,
/// whose actor and schedule only the detail page draws.
fn activity_two_rows(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    state.active_tab = Tab::Activity;
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![
            ActivityRow {
                bot_id: "digest".to_string(),
                state: RunState::Done,
                at: "2026-11-25T21:00:00.000Z".to_string(),
                run_id: Some("r1".to_string()),
                ..ActivityRow::default()
            },
            ActivityRow {
                bot_id: "audit".to_string(),
                state: RunState::Done,
                at: "2026-11-25T21:10:00.000Z".to_string(),
                actor: Some("night-shift".to_string()),
                run_id: Some("r2".to_string()),
                ..ActivityRow::default()
            },
        ],
    };
    let key = bots_tui::state::activity_key(&group, &group.rows[1]);
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);
    state.activity_view.selected = Some(key);
    state
}

/// Marks the selected `audit` row of `activity_two_rows` as failed with a reason, and adds the
/// status row that makes `audit` a chat bot whose last run failed.
fn with_failed_audit(mut state: State) -> State {
    let row = &mut state.activity.rows[0].rows[1];
    row.state = RunState::Failed;
    row.reason = Some("timeout".to_string());
    row.detail = Some("budget".to_string());
    state.status.rows.rows.push(StatusRow {
        kind: "bot".to_string(),
        bot_id: "audit".to_string(),
        last_run: Some(StatusLastRun {
            run_id: Some("r2".to_string()),
            dispatched_at: Some("2026-11-25T21:10:00.000Z".to_string()),
            exit_reason: Some("timeout".to_string()),
            exit_class: Some("budget".to_string()),
        }),
        ..StatusRow::default()
    });
    state
}

/// At 80 by 24 on Activity, d opens the selected row's detail over the body with its footer line,
/// and Esc returns to the list with the same row selected.
#[test]
fn tx_03_d_opens_the_detail_at_80_and_esc_returns_to_the_same_row() {
    let mut state = activity_two_rows(80, 24);
    let selected = state.activity_view.selected.clone();
    let before = draw(&state, 80, 24).join("\n");
    assert!(!before.contains("by night-shift"), "{before}");

    assert!(press(&mut state, Key::Char('d')).is_empty());
    assert_eq!(
        bots_tui::state::context_stack(&state),
        vec![Context::Detail]
    );
    let open = draw(&state, 80, 24);
    let joined = open.join("\n");
    assert!(joined.contains("audit"), "{joined}");
    assert!(joined.contains("by night-shift"), "{joined}");
    assert!(
        !open[2..21].iter().any(|row| row.contains("digest")),
        "the list still draws under the detail:\n{joined}"
    );
    assert!(open[23].contains("d/Esc close"), "{joined}");
    assert!(open[23].contains("Ctrl+D exit"), "{joined}");

    // Inside the detail the list keys do not bind, so the selection holds.
    press(&mut state, Key::Char('k'));
    assert_eq!(state.activity_view.selected, selected);

    press(&mut state, Key::Esc);
    assert_eq!(
        bots_tui::state::context_stack(&state),
        vec![Context::Main, Context::List]
    );
    assert_eq!(state.activity_view.selected, selected);
    assert_eq!(draw(&state, 80, 24).join("\n"), before);
}

/// A second d closes the detail as Esc does.
#[test]
fn tx_03_a_second_d_closes_the_detail() {
    let mut state = activity_two_rows(80, 24);
    press(&mut state, Key::Char('d'));
    assert_eq!(
        bots_tui::state::context_stack(&state),
        vec![Context::Detail]
    );
    press(&mut state, Key::Char('d'));
    assert_eq!(
        bots_tui::state::context_stack(&state),
        vec![Context::Main, Context::List]
    );
}

/// Where the body already draws the detail column, d does nothing, and just below that width it
/// opens the detail.
#[test]
fn tx_03_d_does_nothing_where_the_column_already_draws() {
    for (cols, rows) in [(120, 40), (100, 30)] {
        let mut state = activity_two_rows(cols, rows);
        let before = state.clone();
        assert!(press(&mut state, Key::Char('d')).is_empty());
        assert_eq!(state, before, "d moved the state at {cols}x{rows}");
    }
    let mut state = activity_two_rows(99, 30);
    press(&mut state, Key::Char('d'));
    assert_eq!(
        bots_tui::state::context_stack(&state),
        vec![Context::Detail]
    );
}

/// A tall narrow body that docks four detail lines still opens the whole page over the body.
#[test]
fn tx_03_d_opens_the_whole_page_over_a_docked_body() {
    let mut state = activity_two_rows(80, 40);
    press(&mut state, Key::Char('d'));
    let open = draw(&state, 80, 40).join("\n");
    assert!(open.contains("by night-shift"), "{open}");
    assert!(!open.contains("digest"), "{open}");
}

/// d opens the detail on the Inbox and Routines tabs too, and with no row selected it does
/// nothing.
#[test]
fn tx_03_d_opens_on_inbox_and_routines_and_needs_a_selected_row() {
    let mut inbox = inbox_with_item();
    inbox.inbox_view.selected = Some(ItemId("i1".to_string()));
    press(&mut inbox, Key::Char('d'));
    assert_eq!(
        bots_tui::state::context_stack(&inbox),
        vec![Context::Detail]
    );
    // The list row draws the question too, so the page is read by what only it draws.
    let page = draw(&inbox, 80, 24).join("\n");
    assert!(page.contains("Wants your approval"), "{page}");
    assert!(page.contains("Enter answers it."), "{page}");
    assert!(
        !page.contains("needs you"),
        "the list draws under the page:\n{page}"
    );
    press(&mut inbox, Key::Esc);
    assert_eq!(
        bots_tui::state::context_stack(&inbox),
        vec![Context::Inbox, Context::List]
    );

    let mut routines = routines_state();
    press(&mut routines, Key::Char('d'));
    assert_eq!(
        bots_tui::state::context_stack(&routines),
        vec![Context::Detail]
    );
    // The page names the routine's bot on its rule.
    let page = draw(&routines, 80, 24);
    assert!(page[1].contains(" digest "), "{page:#?}");
    assert!(
        !page.join("\n").contains("1 routine"),
        "the list draws under the page:\n{page:#?}"
    );

    let mut empty = shell(80, 24);
    let before = empty.clone();
    press(&mut empty, Key::Char('d'));
    assert_eq!(empty, before);
}

/// A read that leaves no selected row under an open detail hands the keys back to the list: the
/// list or its empty state is what draws, so the footer and the tab keys follow it.
#[test]
fn tx_03_the_detail_closes_its_context_when_its_row_is_gone() {
    let mut state = activity_two_rows(80, 24);
    press(&mut state, Key::Char('d'));
    assert_eq!(
        bots_tui::state::context_stack(&state),
        vec![Context::Detail]
    );
    let generation = state.activity.generation;
    on_fetched(
        &mut state,
        Surface::Activity,
        generation,
        Ok(Read {
            payload: Payload::Activity(Vec::new()),
            warning: None,
        }),
    );
    assert_eq!(state.activity_view.selected, None);
    assert!(!state.detail, "the detail stays open with no row under it");
    assert_eq!(
        bots_tui::state::context_stack(&state),
        vec![Context::Main, Context::List]
    );
    let drawn = draw(&state, 80, 24).join("\n");
    assert!(!drawn.contains("d/Esc close"), "{drawn}");
    // A selected row on another tab must not bring back a page nobody opened there.
    let generation = state.inbox.generation;
    on_fetched(
        &mut state,
        Surface::Inbox,
        generation,
        Ok(Read {
            payload: Payload::Inbox(vec![InboxItem {
                id: ItemId("i1".to_string()),
                bot_id: "digest".to_string(),
                question: "Ship the release?".to_string(),
                state: ItemState::Open,
                ..InboxItem::default()
            }]),
            warning: None,
        }),
    );
    press(&mut state, Key::Alt('2'));
    assert_eq!(state.active_tab, Tab::Inbox);
    assert_eq!(
        bots_tui::state::context_stack(&state),
        vec![Context::Inbox, Context::List]
    );
}

/// Help lists d detail on a narrow list and not where the column already draws.
#[test]
fn tx_03_help_lists_the_detail_key_only_below_the_column() {
    let narrow = activity_two_rows(80, 24);
    assert!(bots_tui::state::help_groups(&narrow)[0]
        .1
        .contains(&"d detail"));
    let wide = activity_two_rows(120, 40);
    assert!(!bots_tui::state::help_groups(&wide)[0]
        .1
        .contains(&"d detail"));
}

/// Every key row carries a description for the help panel.
#[test]
fn tx_09_every_key_row_has_a_description() {
    for row in keys::rows() {
        assert!(
            !row.description.trim().is_empty(),
            "the {:?} row {:?} has no description",
            row.context,
            row.label
        );
    }
}

/// Help on the Chat tab draws the Ctrl+J row with words saying it adds a new line to the draft,
/// one key per row with its description beside it.
#[test]
fn tx_09_help_on_chat_describes_ctrl_j() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(100, 60)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    press(&mut state, Key::Char('?'));
    let drawn = draw(&state, 100, 60);
    let row = drawn
        .iter()
        .find(|row| row.contains("Ctrl+J new line"))
        .unwrap_or_else(|| panic!("no Ctrl+J row:\n{}", drawn.join("\n")));
    assert!(row.contains("Add a new line to the draft"), "{row}");
    assert!(!row.contains("Ctrl+K"), "two keys share a row: {row}");
}

/// Each help row holds one key, still grouped under the headings, and a narrow panel wraps the
/// description under its key rather than cutting it.
#[test]
fn tx_09_one_row_per_key_grouped_and_wrapped_when_narrow() {
    use bots_tui::layout::palette::{help_rows, HelpRow};
    let mut state = shell(80, 24);
    state.active_tab = Tab::Chat;
    state.chat_view.bot = Some(BotId("hello".to_string()));
    let rows = help_rows(&state, 78);
    assert!(rows.contains(&HelpRow::Section("Typing a message".to_string())));
    for (_, labels) in bots_tui::state::help_groups(&state) {
        for label in labels {
            let description = keys::description_of(label);
            let at = rows
                .iter()
                .position(|row| matches!(row, HelpRow::Keys(text) if text.starts_with(label)))
                .unwrap_or_else(|| panic!("no row holds {label:?}: {rows:#?}"));
            // The description starts beside the key and wraps under its own column.
            let mut words = match &rows[at] {
                HelpRow::Keys(text) => text[label.len()..].trim().to_string(),
                _ => String::new(),
            };
            for row in &rows[at + 1..] {
                match row {
                    HelpRow::Keys(text) if text.starts_with(&" ".repeat(24)) => {
                        words.push(' ');
                        words.push_str(text.trim());
                    }
                    _ => break,
                }
            }
            assert_eq!(words, description, "{label:?}");
        }
    }
    let narrow = help_rows(&state, 30);
    let at = narrow
        .iter()
        .position(
            |row| matches!(row, HelpRow::Keys(text) if text.trim_start() == "Ctrl+J new line"),
        )
        .unwrap_or_else(|| panic!("{narrow:#?}"));
    let rest: String = narrow[at + 1..]
        .iter()
        .take_while(|row| matches!(row, HelpRow::Keys(text) if text.starts_with("  ")))
        .map(|row| match row {
            HelpRow::Keys(text) => text.trim().to_string(),
            _ => String::new(),
        })
        .collect::<Vec<String>>()
        .join(" ");
    assert_eq!(rest, keys::description_of("Ctrl+J new line"));
}

/// The help panel still scrolls with the same keys, to the last row and back.
#[test]
fn tx_09_help_still_scrolls_to_its_last_row() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    press(&mut state, Key::Char('?'));
    for _ in 0..200 {
        press(&mut state, Key::Down);
    }
    let bottom = draw(&state, 80, 24).join("\n");
    assert!(bottom.contains("Esc close"), "{bottom}");
    press(&mut state, Key::PageUp);
    for _ in 0..200 {
        press(&mut state, Key::Up);
    }
    assert_eq!(state.help.as_ref().map(|help| help.scroll), Some(0));
}

/// At 80 columns the help scroll stops on the panel's own last page, so the first Up after
/// the end moves the rows at once.
#[test]
fn tx_09_the_help_scroll_ends_on_the_drawn_last_page() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    press(&mut state, Key::Char('?'));
    for _ in 0..200 {
        press(&mut state, Key::Down);
    }
    let end = draw(&state, 80, 24);
    press(&mut state, Key::Up);
    assert_ne!(
        draw(&state, 80, 24),
        end,
        "the first Up after the end moved nothing"
    );
}

/// The names the open menu lists, in order.
fn menu_names(state: &State) -> Vec<String> {
    bots_tui::state::palette_listed(state)
        .iter()
        .map(|entry| entry.command.name().to_string())
        .collect()
}

/// Types a filter into the open menu.
fn type_filter(state: &mut State, text: &str) {
    for c in text.chars() {
        press(state, Key::Char(c));
    }
}

/// Ctrl+P on the Inbox lists Enter open and r refresh beside the six verbs and no approve or deny
/// entry, and Enter on Enter open opens the selected item's prompt.
#[test]
fn tx_14_ctrl_p_on_inbox_lists_the_inbox_keys_and_enter_open_opens_the_prompt() {
    let mut state = inbox_with_item();
    state.inbox_view.selected = Some(ItemId("i1".to_string()));
    press(&mut state, Key::Ctrl('p'));
    let names = menu_names(&state);
    for name in [
        "run",
        "pause",
        "resume",
        "enable",
        "disable",
        "Enter open",
        "r refresh",
    ] {
        assert!(
            names.iter().any(|listed| listed == name),
            "{name:?} missing: {names:?}"
        );
    }
    for word in ["approve", "deny", "pick"] {
        assert!(
            !names.iter().any(|listed| listed.contains(word)),
            "the menu lists a prompt row: {names:?}"
        );
    }
    let drawn = draw(&state, 80, 24).join("\n");
    assert!(drawn.contains("r refresh"), "{drawn}");

    type_filter(&mut state, "enter");
    assert_eq!(menu_names(&state)[0], "Enter open");
    press(&mut state, Key::Enter);
    assert!(state.palette.is_none(), "the menu stayed open");
    assert_eq!(
        state.overlay.as_ref().map(|open| open.item_id.clone()),
        Some(ItemId("i1".to_string()))
    );
}

/// Enter on r refresh does what r does.
#[test]
fn tx_14_r_refresh_from_the_menu_runs_as_the_key_does() {
    let mut by_key = inbox_with_item();
    let mut by_menu = by_key.clone();
    let key_effects = press(&mut by_key, Key::Char('r'));
    press(&mut by_menu, Key::Ctrl('p'));
    type_filter(&mut by_menu, "refresh");
    let menu_effects = press(&mut by_menu, Key::Enter);
    assert_eq!(menu_effects, key_effects);
    assert_eq!(by_menu, by_key);
}

/// From Routines, Enter open drills to the run as the key does, and a verb still waits on the
/// confirm line.
#[test]
fn tx_14_routines_enter_open_drills_and_a_verb_still_confirms() {
    let mut state = routines_state();
    state.routines.rows[0].last_run = Some(LastRun {
        run_id: "r1".to_string(),
        ..LastRun::default()
    });
    let mut by_key = state.clone();
    press(&mut by_key, Key::Enter);
    press(&mut state, Key::Ctrl('p'));
    type_filter(&mut state, "enter");
    press(&mut state, Key::Enter);
    assert_eq!(state.active_tab, Tab::Activity);
    assert_eq!(state.active_tab, by_key.active_tab);

    let mut verb = routines_state();
    press(&mut verb, Key::Ctrl('p'));
    type_filter(&mut verb, "pause");
    assert!(press(&mut verb, Key::Enter).is_empty());
    assert_eq!(
        verb.palette
            .as_ref()
            .and_then(|palette| palette.confirm.clone()),
        Some((Verb::Pause, BotId("digest".to_string())))
    );
}

/// A label that names several keys, and the keys that open the menu itself, are not entries,
/// because one Enter cannot press several keys.
#[test]
fn tx_14_multi_key_labels_and_the_menu_keys_are_not_listed() {
    let mut state = activity_two_rows(80, 24);
    press(&mut state, Key::Ctrl('p'));
    let names = menu_names(&state);
    for name in [
        "Alt+1..4 tabs",
        "[ ] cycle",
        "↑↓ jk select",
        "PgUp/PgDn page",
        "/ commands",
        "Ctrl+P commands",
    ] {
        assert!(
            !names.iter().any(|listed| listed == name),
            "{name:?} listed: {names:?}"
        );
    }
    for name in ["Enter open", "r refresh", "? help", "d detail"] {
        assert!(
            names.iter().any(|listed| listed == name),
            "{name:?} missing: {names:?}"
        );
    }
}

/// On the Chat tab the menu lists the six verbs, then `print` as the seventh entry, then the main
/// rows of that tab, and Enter type starts a draft.
#[test]
fn tx_14_chat_lists_its_main_rows_and_enter_type_starts_a_draft() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    press(&mut state, Key::Ctrl('p'));
    let names = menu_names(&state);
    assert_eq!(
        names[..7],
        ["run", "stop", "pause", "resume", "enable", "disable", "print"],
        "{names:?}"
    );
    assert!(names.iter().any(|name| name == "b bot"), "{names:?}");
    type_filter(&mut state, "type");
    assert_eq!(menu_names(&state)[0], "Enter type");
    press(&mut state, Key::Enter);
    assert_eq!(state.chat_view.mode, ChatMode::Typing);
}

/// The cells of the drawn row holding `word` from the column where `word` starts, at a look.
fn word_cells(state: &State, options: &Options, word: &str) -> Vec<(String, bool)> {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, options))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer().clone();
    for y in 0..24u16 {
        let line: String = (0..80u16).map(|x| buffer[(x, y)].symbol()).collect();
        if let Some(at) = line.find(&format!(" {word} ")) {
            let start = line[..at + 1].chars().count() as u16;
            return (0..word.chars().count() as u16)
                .map(|dx| {
                    let cell = &buffer[(start + dx, y)];
                    (
                        cell.symbol().to_string(),
                        cell.modifier.contains(Modifier::BOLD),
                    )
                })
                .collect();
        }
    }
    panic!("no row draws {word:?}");
}

/// The filter pa draws the p and a of pause in bold, and the rest of the name plain, in color,
/// mono and ascii.
#[test]
fn tx_20_the_filter_pa_bolds_the_p_and_a_of_pause() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    type_filter(&mut state, "pa");
    for options in [
        Options::default(),
        Options {
            mono: true,
            ..Options::default()
        },
        Options {
            ascii: true,
            ..Options::default()
        },
    ] {
        let cells = word_cells(&state, &options, "pause");
        let bold: Vec<bool> = cells.iter().map(|(_, bold)| *bold).collect();
        assert_eq!(
            bold,
            [true, true, false, false, false],
            "{options:?}: {cells:?}"
        );
    }
}

/// A match inside a word bolds the letters where it lands, and an empty filter bolds nothing.
#[test]
fn tx_20_an_inside_match_bolds_its_letters_and_no_filter_bolds_none() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    type_filter(&mut state, "sum");
    let cells = word_cells(&state, &Options::default(), "resume");
    let bold: Vec<bool> = cells.iter().map(|(_, bold)| *bold).collect();
    assert_eq!(bold, [false, false, true, true, true, false], "{cells:?}");

    let mut open = routines_state();
    press(&mut open, Key::Ctrl('p'));
    for word in ["pause", "resume"] {
        let cells = word_cells(&open, &Options::default(), word);
        assert!(cells.iter().all(|(_, bold)| !bold), "{word}: {cells:?}");
    }
}

/// A key entry bolds the letters of the label word the filter starts.
#[test]
fn tx_20_a_key_label_bolds_the_word_the_filter_starts() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    type_filter(&mut state, "ref");
    let cells = word_cells(&state, &Options::default(), "refresh");
    let bold: Vec<bool> = cells.iter().map(|(_, bold)| *bold).collect();
    assert_eq!(
        bold,
        [true, true, true, false, false, false, false],
        "{cells:?}"
    );
}

/// A routines state with two routines, the second selected, whose last run is a row on Activity.
fn routines_with_runs(cols: u16, rows: u16) -> State {
    let mut state = State {
        active_tab: Tab::Routines,
        ..shell(cols, rows)
    };
    state.routines.rows = ["digest", "audit"]
        .iter()
        .enumerate()
        .map(|(n, bot)| Routine {
            bot_id: BotId((*bot).to_string()),
            last_run: Some(LastRun {
                run_id: format!("r{n}"),
                ..LastRun::default()
            }),
            ..Routine::default()
        })
        .collect();
    state.routines.last_ok_at = Some(state.now);
    state.routines_view.selected = Some(BotId("audit".to_string()));
    state.routines_view.anchor = 1;
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: ["digest", "audit"]
            .iter()
            .enumerate()
            .map(|(n, bot)| ActivityRow {
                bot_id: (*bot).to_string(),
                state: RunState::Done,
                run_id: Some(format!("r{n}")),
                ..ActivityRow::default()
            })
            .collect(),
    };
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);
    state
}

/// Enter on a Routines row opens Activity with the origin as a crumb and Esc back on the footer,
/// and Esc returns to Routines with the same row selected.
#[test]
fn tx_24_enter_on_routines_opens_activity_and_esc_returns_to_the_same_row() {
    let mut state = routines_with_runs(80, 24);
    press(&mut state, Key::Enter);
    assert_eq!(state.active_tab, Tab::Activity);
    let drawn = draw(&state, 80, 24);
    assert!(drawn[0].contains("from Routines"), "{:?}", drawn[0]);
    assert!(drawn[23].contains("Esc back"), "{:?}", drawn[23]);

    press(&mut state, Key::Esc);
    assert_eq!(state.active_tab, Tab::Routines);
    assert_eq!(
        state.routines_view.selected,
        Some(BotId("audit".to_string()))
    );
    let drawn = draw(&state, 80, 24);
    assert!(!drawn[0].contains("from"), "{:?}", drawn[0]);
    assert!(!drawn[23].contains("Esc back"), "{:?}", drawn[23]);
    // With the drill spent, a second Esc asks for nothing and moves neither the tab nor the row.
    assert!(press(&mut state, Key::Esc).is_empty());
    assert_eq!(state.active_tab, Tab::Routines);
    assert_eq!(
        state.routines_view.selected,
        Some(BotId("audit".to_string()))
    );
}

/// The drill from a needs-you Activity row opens its prompt on the Inbox. The first Esc closes the
/// prompt and keeps the origin, and the next returns to Activity on the same row.
#[test]
fn tx_24_a_drill_to_the_inbox_returns_after_the_prompt_closes() {
    let mut state = shell(80, 24);
    let group = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![ActivityRow {
            bot_id: "digest".to_string(),
            state: RunState::NeedsYou,
            ..ActivityRow::default()
        }],
    };
    let key = bots_tui::state::activity_key(&group, &group.rows[0]);
    state.activity.rows = vec![group];
    state.activity.last_ok_at = Some(state.now);
    state.activity_view.selected = Some(key.clone());
    state.inbox.rows = vec![InboxItem {
        id: ItemId("i1".to_string()),
        bot_id: "digest".to_string(),
        state: ItemState::Open,
        ..InboxItem::default()
    }];
    press(&mut state, Key::Enter);
    assert_eq!(state.active_tab, Tab::Inbox);
    assert!(state.overlay.is_some());

    press(&mut state, Key::Esc);
    assert!(state.overlay.is_none());
    assert_eq!(state.active_tab, Tab::Inbox);
    assert!(draw(&state, 80, 24)[0].contains("from Activity"));

    press(&mut state, Key::Esc);
    assert_eq!(state.active_tab, Tab::Activity);
    assert_eq!(state.activity_view.selected, Some(key));
}

/// With no drill pending Esc does nothing on Activity, Routines and Inbox.
#[test]
fn tx_24_esc_with_no_drill_does_nothing() {
    for mut state in [
        activity_two_rows(80, 24),
        routines_with_runs(80, 24),
        inbox_with_item(),
    ] {
        let before = state.clone();
        assert!(press(&mut state, Key::Esc).is_empty());
        assert_eq!(state, before);
    }
}

/// A tab key after a drill drops the origin, so a later Esc goes nowhere.
#[test]
fn tx_24_a_tab_key_after_the_drill_drops_the_origin() {
    for key in [Key::Alt('2'), Key::Char(']'), Key::Char('[')] {
        let mut state = routines_with_runs(80, 24);
        press(&mut state, Key::Enter);
        press(&mut state, key);
        let tab = state.active_tab;
        press(&mut state, Key::Esc);
        assert_eq!(state.active_tab, tab, "{key:?}");
        assert!(!draw(&state, 80, 24)[0].contains("from"), "{key:?}");
    }
}

/// Esc after a drill selects the row the drill left, even where the origin tab's selection moved
/// since.
#[test]
fn tx_24_esc_selects_the_row_the_drill_left() {
    let mut state = routines_with_runs(80, 24);
    press(&mut state, Key::Enter);
    assert_eq!(state.active_tab, Tab::Activity);
    state.routines_view.selected = Some(BotId("digest".to_string()));
    press(&mut state, Key::Esc);
    assert_eq!(state.active_tab, Tab::Routines);
    assert_eq!(
        state.routines_view.selected,
        Some(BotId("audit".to_string()))
    );
}

/// The menu's bot command leaves for the Chat tab as a tab key does, so it drops the way back.
#[test]
fn tx_24_the_bot_command_after_a_drill_drops_the_origin() {
    let mut state = routines_with_runs(80, 24);
    // The drill lands on audit's run, and the bot command reads the status row of that bot.
    state.status.rows.rows.push(StatusRow {
        kind: "bot".to_string(),
        bot_id: "audit".to_string(),
        ..StatusRow::default()
    });
    press(&mut state, Key::Enter);
    assert!(state.drill_origin.is_some());
    press(&mut state, Key::Ctrl('p'));
    // The verbs' words name the bot too, so the arrow walks to the bot command itself.
    let at = menu_names(&state)
        .iter()
        .position(|name| name == "bot")
        .expect("the menu lists the bot command");
    for _ in 0..at {
        press(&mut state, Key::Down);
    }
    press(&mut state, Key::Enter);
    assert_eq!(state.active_tab, Tab::Chat);
    assert_eq!(state.drill_origin, None);
    let drawn = draw(&state, 80, 24);
    assert!(!drawn[0].contains("from"), "{:?}", drawn[0]);
}

/// The detail opened after a drill closes first on Esc, and the next Esc returns to the origin.
#[test]
fn tx_24_the_detail_closes_before_the_drill_returns() {
    let mut state = routines_with_runs(80, 24);
    press(&mut state, Key::Enter);
    press(&mut state, Key::Char('d'));
    assert_eq!(
        bots_tui::state::context_stack(&state),
        vec![Context::Detail]
    );
    press(&mut state, Key::Esc);
    assert_eq!(state.active_tab, Tab::Activity);
    press(&mut state, Key::Esc);
    assert_eq!(state.active_tab, Tab::Routines);
}

/// The crumb draws at a wide terminal and at 80 columns, where the full bar still fits it, and the
/// bar still names the tabs.
#[test]
fn tx_24_the_crumb_draws_wide_and_narrow() {
    for (cols, rows) in [(120, 40), (80, 24)] {
        let mut state = routines_with_runs(cols, rows);
        press(&mut state, Key::Enter);
        let drawn = draw(&state, cols, rows);
        assert!(drawn[0].contains("from Routines"), "{cols}: {:?}", drawn[0]);
        assert!(drawn[0].contains("Activity"), "{cols}: {:?}", drawn[0]);
    }
}

/// On a narrow bar the crumb gives way: the header's right-hand text and the tab labels the bar
/// drew before the drill stay, since the right-hand text is where stale and listener marks draw.
#[test]
fn tx_24_the_crumb_never_costs_the_bar_its_labels_or_right_hand_text() {
    for (cols, rows) in [(40, 24), (60, 24)] {
        let mut state = routines_with_runs(cols, rows);
        let before = draw(&state, cols, rows)[0].clone();
        if cols == 40 {
            assert!(before.contains("read 0s ago"), "{cols}: {before:?}");
        }
        press(&mut state, Key::Enter);
        assert!(state.drill_origin.is_some(), "{cols}: no drill");
        let after = draw(&state, cols, rows)[0].clone();
        let right = before.trim_end().rsplit("   ").next().unwrap_or("").trim();
        assert!(
            after.trim_end().ends_with(right),
            "{cols}: right-hand text {right:?} lost: {after:?}"
        );
        if cols == 60 {
            for label in ["Activity", "Inbox", "Routines", "Chat"] {
                assert!(after.contains(label), "{cols}: {label} lost: {after:?}");
            }
        }
    }
}

/// A wheel step under the flag, as the event source maps it.
fn wheel(state: &mut State, up: bool) -> Vec<Effect> {
    state.mouse = true;
    update(state, Msg::Wheel { up })
}

/// The wheel moves a list's selection one step, and over an open help panel it scrolls the panel.
#[test]
fn tx_26_the_wheel_moves_the_list_and_scrolls_help() {
    let mut state = activity_two_rows(80, 24);
    let second = state.activity_view.selected.clone();
    wheel(&mut state, true);
    assert_ne!(state.activity_view.selected, second);
    wheel(&mut state, false);
    assert_eq!(state.activity_view.selected, second);

    press(&mut state, Key::Char('?'));
    let selected = state.activity_view.selected.clone();
    wheel(&mut state, false);
    assert_eq!(state.help.as_ref().map(|help| help.scroll), Some(1));
    assert_eq!(
        state.activity_view.selected, selected,
        "the list moved under help"
    );
}

/// The wheel walks the menu's entries, and the confirm line holds it still.
#[test]
fn tx_26_the_wheel_walks_the_menu_and_stops_at_the_confirm_line() {
    let mut state = routines_state();
    press(&mut state, Key::Ctrl('p'));
    wheel(&mut state, false);
    assert_eq!(
        state.palette.as_ref().map(|palette| palette.selected),
        Some(1)
    );
    press(&mut state, Key::Enter);
    assert!(state
        .palette
        .as_ref()
        .is_some_and(|palette| palette.confirm.is_some()));
    let before = state.palette.clone();
    wheel(&mut state, false);
    assert_eq!(state.palette, before);
}

/// A click on a tab's label or digit selects that tab, and a click elsewhere or under an open
/// panel does nothing.
#[test]
fn tx_26_a_click_on_the_tab_bar_selects_the_tab() {
    let mut state = shell(80, 24);
    state.mouse = true;
    let bar = draw(&state, 80, 24)[0].clone();
    let at = bar.find("Routines").expect("the bar names Routines") as u16;
    update(
        &mut state,
        Msg::Click {
            column: at + 2,
            row: 0,
        },
    );
    assert_eq!(state.active_tab, Tab::Routines);
    let digit = bar.find("2 Inbox").expect("the bar names Inbox") as u16;
    update(
        &mut state,
        Msg::Click {
            column: digit,
            row: 0,
        },
    );
    assert_eq!(state.active_tab, Tab::Inbox);

    // The brand and a body row are no tab.
    update(&mut state, Msg::Click { column: 1, row: 0 });
    update(&mut state, Msg::Click { column: at, row: 5 });
    assert_eq!(state.active_tab, Tab::Inbox);

    press(&mut state, Key::Char('?'));
    update(&mut state, Msg::Click { column: at, row: 0 });
    assert_eq!(
        state.active_tab,
        Tab::Inbox,
        "a click went through the help panel"
    );
}

/// A wheel step under an open detail moves nothing: the page has nothing to scroll and the list
/// under it keeps its row.
#[test]
fn tx_26_the_wheel_rests_under_an_open_detail() {
    let mut state = activity_two_rows(80, 24);
    press(&mut state, Key::Char('d'));
    let before = state.clone();
    wheel(&mut state, true);
    wheel(&mut state, false);
    state.mouse = before.mouse;
    assert_eq!(state, before);
}

/// Under an open prompt the wheel moves the prompt, never the inbox list behind it.
#[test]
fn tx_26_the_wheel_under_a_prompt_leaves_the_list_alone() {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    let item = |id: &str| InboxItem {
        id: ItemId(id.to_string()),
        bot_id: "digest".to_string(),
        question: format!("Ship {id}?"),
        state: ItemState::Open,
        options: vec!["yes".to_string(), "no".to_string()],
        ..InboxItem::default()
    };
    on_fetched(
        &mut state,
        Surface::Inbox,
        0,
        Ok(Read {
            payload: Payload::Inbox(vec![item("i1"), item("i2")]),
            warning: None,
        }),
    );
    let selected = state.inbox_view.selected.clone();
    assert!(selected.is_some());
    press(&mut state, Key::Enter);
    assert!(state.overlay.is_some(), "the prompt did not open");
    wheel(&mut state, false);
    wheel(&mut state, false);
    assert_eq!(
        state.inbox_view.selected, selected,
        "the list moved under the prompt"
    );
    assert!(state.overlay.is_some());
}

/// Without the flag a mouse report that still reaches the screen moves nothing: a terminal left in
/// mouse mode by another program must not switch tabs or move the selection.
#[test]
fn tx_26_the_wheel_and_the_click_do_nothing_without_the_flag() {
    let mut state = activity_two_rows(80, 24);
    let bar = draw(&state, 80, 24)[0].clone();
    let at = bar.find("Routines").expect("the bar names Routines") as u16;
    let selected = state.activity_view.selected.clone();
    assert!(!state.mouse);
    update(&mut state, Msg::Wheel { up: true });
    update(&mut state, Msg::Click { column: at, row: 0 });
    assert_eq!(
        state.activity_view.selected, selected,
        "the wheel moved the list"
    );
    assert_eq!(state.active_tab, Tab::Activity, "the click selected a tab");

    state.mouse = true;
    update(&mut state, Msg::Wheel { up: true });
    assert_ne!(state.activity_view.selected, selected);
    update(&mut state, Msg::Click { column: at, row: 0 });
    assert_eq!(state.active_tab, Tab::Routines);
}

/// Help names the wheel and the click only while the flag is on.
#[test]
fn tx_26_help_names_the_mouse_only_under_the_flag() {
    let mut state = shell(80, 60);
    press(&mut state, Key::Char('?'));
    assert!(!draw(&state, 80, 60).join("\n").contains("wheel scroll"));
    state.mouse = true;
    let drawn = draw(&state, 80, 60).join("\n");
    assert!(drawn.contains("wheel scroll"), "{drawn}");
    assert!(drawn.contains("click select"), "{drawn}");
    // The key that selects text past the capture is the terminal's own.
    assert!(drawn.contains("Shift-drag native select"), "{drawn}");
    state.select = bots_tui::keys::SelectKey::Fn;
    let drawn = draw(&state, 80, 60).join("\n");
    assert!(drawn.contains("Fn-drag native select"), "{drawn}");
}

/// A left click at one cell under the flag, as the event source maps it.
fn click(state: &mut State, column: u16, row: u16) -> Vec<Effect> {
    state.mouse = true;
    update(state, Msg::Click { column, row })
}

/// The first frame row from `from` down whose text holds the words, with the column they start at.
fn cell_of(frame: &[String], from: usize, words: &str) -> (u16, u16) {
    for (row, line) in frame.iter().enumerate().skip(from) {
        if let Some(at) = line.find(words) {
            let column = line[..at].chars().count();
            return (column as u16, row as u16);
        }
    }
    panic!("no row from {from} holds {words:?}:\n{}", frame.join("\n"));
}

/// Whether a frame row is blank from one column on, so a sidebar to its left is not read.
fn blank_from(line: &str, column: u16) -> bool {
    line.chars()
        .skip(usize::from(column))
        .all(|c| c.is_whitespace() || c == '\u{2502}')
}

/// An Activity list with two groups, so a blank row stands between them, and `digest` selected.
fn activity_two_groups(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    state.active_tab = Tab::Activity;
    let row = |bot: &str, run: &str| ActivityRow {
        bot_id: bot.to_string(),
        state: RunState::Done,
        at: "2026-11-25T21:00:00.000Z".to_string(),
        run_id: Some(run.to_string()),
        ..ActivityRow::default()
    };
    let today = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![row("digest", "r1")],
    };
    let earlier = ActivityGroup {
        id: "earlier".to_string(),
        title: "Earlier".to_string(),
        rows: vec![row("audit", "r2")],
    };
    let key = bots_tui::state::activity_key(&today, &today.rows[0]);
    state.activity.rows = vec![today, earlier];
    state.activity.last_ok_at = Some(state.now);
    state.activity_view.selected = Some(key);
    state
}

/// A click on an Activity row selects that row, and a click on the caption, on the blank row
/// between two groups, below the last row or on the detail column beside the list selects nothing.
#[test]
fn tx_26_a_click_on_an_activity_row_selects_it_and_nothing_else_does() {
    let mut state = activity_two_groups(80, 24);
    let digest = state.activity_view.selected.clone();
    let frame = draw(&state, 80, 24);
    let (_, heading) = cell_of(&frame, 2, "Earlier");
    let (column, audit) = cell_of(&frame, 2, "audit");
    // The caption heads the body, and the gap and the row under the list are blank.
    assert!(
        !blank_in_pane(&frame[2]),
        "no caption:\n{}",
        frame.join("\n")
    );
    let gap = usize::from(heading) - 1;
    assert!(blank_in_pane(&frame[gap]), "no gap:\n{}", frame.join("\n"));
    let below = usize::from(audit) + 1;
    assert!(
        blank_in_pane(&frame[below]),
        "no blank row:\n{}",
        frame.join("\n")
    );
    for (what, row) in [
        ("the caption", 2u16),
        ("the gap", gap as u16),
        ("the heading", heading),
        ("the row below the list", below as u16),
    ] {
        click(&mut state, column, row);
        assert_eq!(
            state.activity_view.selected, digest,
            "{what} selected a row"
        );
    }

    // Without the flag a click on a row moves nothing.
    state.mouse = false;
    update(&mut state, Msg::Click { column, row: audit });
    assert_eq!(
        state.activity_view.selected, digest,
        "a click without the flag selected a row"
    );

    click(&mut state, column, audit);
    let selected = state.activity_view.selected.clone();
    assert_ne!(selected, digest, "the click on audit selected nothing");
    let drawn = draw(&state, 80, 24);
    assert_eq!(
        cell_of(&drawn, 2, "audit").1,
        audit,
        "the selection moved the row it clicked"
    );

    // Beside the detail column only the list's own cells are rows.
    let mut wide = activity_two_groups(120, 30);
    let digest = wide.activity_view.selected.clone();
    let frame = draw(&wide, 120, 30);
    let (_, audit) = cell_of(&frame, 2, "audit");
    click(&mut wide, 110, audit);
    assert_eq!(
        wide.activity_view.selected, digest,
        "the detail column selected a row"
    );
}

/// A click on either line of an Inbox item selects that item, and a click on the caption, on the
/// blank row before the expired group or below the last item selects nothing.
#[test]
fn tx_26_a_click_on_an_inbox_row_selects_it_and_nothing_else_does() {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    let item = |id: &str, question: &str, item_state: ItemState| InboxItem {
        id: ItemId(id.to_string()),
        bot_id: format!("bot-{id}"),
        question: question.to_string(),
        state: item_state,
        ..InboxItem::default()
    };
    on_fetched(
        &mut state,
        Surface::Inbox,
        0,
        Ok(Read {
            payload: Payload::Inbox(vec![
                item("i1", "Ship the release?", ItemState::Open),
                item("i2", "Rotate the key?", ItemState::Expired),
            ]),
            warning: None,
        }),
    );
    let first = Some(ItemId("i1".to_string()));
    assert_eq!(state.inbox_view.selected, first);
    let frame = draw(&state, 80, 24);
    let (_, expired) = cell_of(&frame, 2, "Expired");
    let (column, question) = cell_of(&frame, 2, "Rotate the key?");
    let gap = usize::from(expired) - 1;
    assert!(blank_in_pane(&frame[gap]), "no gap:\n{}", frame.join("\n"));
    let below = usize::from(question) + 2;
    assert!(
        blank_in_pane(&frame[below]),
        "no blank row:\n{}",
        frame.join("\n")
    );
    for (what, row) in [
        ("the caption", 2u16),
        ("the gap", gap as u16),
        ("the row below the list", below as u16),
    ] {
        click(&mut state, column, row);
        assert_eq!(state.inbox_view.selected, first, "{what} selected an item");
    }

    click(&mut state, column, question);
    assert_eq!(state.inbox_view.selected, Some(ItemId("i2".to_string())));
    let (column, bot_line) = cell_of(&frame, 2, "bot-i1");
    click(&mut state, column, bot_line);
    assert_eq!(
        state.inbox_view.selected, first,
        "the bot line selected nothing"
    );
}

/// A click on a routine selects it, also beside the bots sidebar, and a click on the caption, on
/// the blank row between two routines or below the last one selects nothing.
///
/// The click on `digest` comes first, so a blank row read as the `audit` block beside it would
/// move the selection and fail.
#[test]
fn tx_26_a_click_on_a_routine_selects_it_and_nothing_else_does() {
    for (cols, rows) in [(80, 24), (140, 30)] {
        let mut state = routines_with_runs(cols, rows);
        let frame = draw(&state, cols, rows);
        let (column, digest_row) = cell_of(&frame, 2, "digest");
        let (_, audit_row) = cell_of(&frame, usize::from(digest_row) + 1, "audit");
        let gap = usize::from(audit_row) - 1;
        assert!(
            blank_from(&frame[gap], column),
            "{cols}: no gap:\n{}",
            frame.join("\n")
        );
        click(&mut state, column, digest_row);
        let digest = Some(BotId("digest".to_string()));
        assert_eq!(
            state.routines_view.selected, digest,
            "{cols}: the click on digest selected nothing"
        );

        let caption = cell_of(&frame, 1, "2 routines").1;
        // The row under the last routine's block, whose own blank row belongs to the routine.
        let below = usize::from(cell_of(&frame, usize::from(audit_row), "last run").1) + 1;
        assert!(
            blank_from(&frame[below], column),
            "{cols}: no blank row under the list:\n{}",
            frame.join("\n")
        );
        for (what, row) in [
            ("the caption", caption),
            ("the gap", gap as u16),
            ("the row below the list", below as u16),
        ] {
            click(&mut state, column, row);
            assert_eq!(
                state.routines_view.selected, digest,
                "{cols}: {what} selected a routine"
            );
        }

        click(&mut state, column, audit_row);
        let audit = Some(BotId("audit".to_string()));
        assert_eq!(
            state.routines_view.selected, audit,
            "{cols}: the click on audit selected nothing"
        );
        // With the routine under the gap selected, the gap still names neither neighbour, so a
        // gap read as the `digest` block above it would move the selection and fail here.
        click(&mut state, column, gap as u16);
        assert_eq!(
            state.routines_view.selected, audit,
            "{cols}: the gap selected a routine with audit selected"
        );
    }
}

/// On the Chat tab `d` docks the chat fields under the transcript at every width, `d` or `Esc`
/// closes them and the frame is the one before, and while a message is typed `d` is a letter.
#[test]
fn tx_03_d_on_the_chat_tab_docks_the_chat_fields_and_d_or_esc_closes_them() {
    for (cols, rows) in [(80, 24), (140, 40)] {
        let mut state = State {
            active_tab: Tab::Chat,
            ..shell(cols, rows)
        };
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state.chat.last_ok_at = Some(state.now);
        let before = draw(&state, cols, rows).join("\n");
        assert!(!before.contains("default bot"), "{cols}: {before}");
        for close in [Key::Char('d'), Key::Esc] {
            assert!(press(&mut state, Key::Char('d')).is_empty());
            assert_eq!(
                bots_tui::state::context_stack(&state),
                vec![Context::Detail],
                "{cols}: d did not open the fields"
            );
            let open = draw(&state, cols, rows);
            let joined = open.join("\n");
            for field in [
                "Detail",
                "conversation  hello",
                "default bot   hello",
                "messages",
            ] {
                assert!(joined.contains(field), "{cols}: no {field:?}:\n{joined}");
            }
            // The fields dock above the status row, under the transcript.
            let at = open
                .iter()
                .position(|line| line.contains("default bot"))
                .expect("the fields draw");
            assert!(
                at > rows as usize / 2,
                "{cols}: the fields are not docked:\n{joined}"
            );
            assert!(
                open[rows as usize - 1].contains("d/Esc close"),
                "{cols}:\n{joined}"
            );
            // The transcript and the composer keep the rows above the open panel.
            let title = open
                .iter()
                .position(|line| line.contains("Detail"))
                .unwrap_or_else(|| panic!("{cols}: no panel title:\n{joined}"));
            let input = open
                .iter()
                .position(|line| line.contains("Enter to type"))
                .unwrap_or_else(|| panic!("{cols}: the composer is covered:\n{joined}"));
            assert!(
                input < title,
                "{cols}: the composer is not above the panel:\n{joined}"
            );
            assert!(press(&mut state, close).is_empty());
            assert_eq!(
                bots_tui::state::context_stack(&state),
                vec![Context::Main],
                "{cols}: {close:?} did not close the fields"
            );
            assert_eq!(draw(&state, cols, rows).join("\n"), before, "{cols}");
        }
    }

    // With no bot chosen the fields have no conversation to describe, so `d` opens nothing.
    let mut none = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    press(&mut none, Key::Char('d'));
    assert_eq!(
        bots_tui::state::context_stack(&none),
        vec![Context::Main],
        "d opened the fields with no bot chosen"
    );

    let mut typing = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    typing.chat_view.bot = Some(BotId("hello".to_string()));
    typing.chat_view.mode = ChatMode::Typing;
    press(&mut typing, Key::Char('d'));
    assert_eq!(typing.chat_view.draft, "d");
    assert_ne!(
        bots_tui::state::context_stack(&typing),
        vec![Context::Detail]
    );
}

/// A list of three hundred rows named `zq000` to `zq299` on one tab, the first one selected.
fn long_list(tab: Tab, cols: u16, rows: u16) -> State {
    let mut state = State {
        active_tab: tab,
        ..shell(cols, rows)
    };
    let names: Vec<String> = (0..300).map(|n| format!("zq{n:03}")).collect();
    match tab {
        Tab::Activity => {
            let group = ActivityGroup {
                id: "today".to_string(),
                title: "Today".to_string(),
                rows: names
                    .iter()
                    .map(|name| ActivityRow {
                        bot_id: name.clone(),
                        state: RunState::Done,
                        at: "2026-11-25T21:00:00.000Z".to_string(),
                        run_id: Some(format!("r{name}")),
                        ..ActivityRow::default()
                    })
                    .collect(),
            };
            let key = bots_tui::state::activity_key(&group, &group.rows[0]);
            state.activity.rows = vec![group];
            state.activity.last_ok_at = Some(state.now);
            state.activity_view.selected = Some(key);
        }
        Tab::Inbox => {
            let items = names
                .iter()
                .map(|name| InboxItem {
                    id: ItemId(format!("i{name}")),
                    bot_id: name.clone(),
                    question: format!("Question {name}?"),
                    state: ItemState::Open,
                    ..InboxItem::default()
                })
                .collect();
            on_fetched(
                &mut state,
                Surface::Inbox,
                0,
                Ok(Read {
                    payload: Payload::Inbox(items),
                    warning: None,
                }),
            );
        }
        Tab::Routines => {
            state.routines.rows = names
                .iter()
                .map(|name| Routine {
                    bot_id: BotId(name.clone()),
                    last_run: Some(LastRun {
                        run_id: format!("r{name}"),
                        ..LastRun::default()
                    }),
                    ..Routine::default()
                })
                .collect();
            state.routines.last_ok_at = Some(state.now);
            state.routines_view.selected = Some(BotId(names[0].clone()));
        }
        Tab::Chat => {}
    }
    state
}

/// The `zqNNN` name a body row draws first and the column it starts at.
fn long_name(line: &str) -> Option<(u16, String)> {
    let at = line.find("zq")?;
    let name: String = line[at..].chars().take(5).collect();
    if name.len() == 5 && name[2..].chars().all(|c| c.is_ascii_digit()) {
        Some((line[..at].chars().count() as u16, name))
    } else {
        None
    }
}

/// Whether the tab's selection names the `zqNNN` row.
fn long_selected(state: &State, name: &str) -> bool {
    match state.active_tab {
        Tab::Activity => format!("{:?}", state.activity_view.selected).contains(name),
        Tab::Inbox => state.inbox_view.selected == Some(ItemId(format!("i{name}"))),
        Tab::Routines => state.routines_view.selected == Some(BotId(name.to_string())),
        Tab::Chat => false,
    }
}

/// In a list longer than a page and scrolled past its first, a click selects the row under it
/// and the list keeps its window, so the row stays under the pointer and a second click on the
/// same cell selects the same row.
#[test]
fn tx_26_a_click_keeps_the_drawn_window_so_a_second_click_selects_the_same_row() {
    for tab in [Tab::Activity, Tab::Inbox, Tab::Routines] {
        for (cols, rows) in [(80u16, 24u16), (100, 30), (120, 40), (140, 40)] {
            let scrolled = || {
                let mut state = long_list(tab, cols, rows);
                for _ in 0..60 {
                    press(&mut state, Key::Down);
                }
                state
            };
            let frame = draw(&scrolled(), cols, rows);
            let targets: Vec<(u16, u16, String)> = frame
                .iter()
                .enumerate()
                .take(usize::from(rows) - 3)
                .skip(3)
                .filter_map(|(row, line)| {
                    long_name(line).map(|(column, name)| (column, row as u16, name))
                })
                .collect();
            assert!(
                targets.len() > 3,
                "{tab:?} {cols}x{rows}: too few rows drawn:\n{}",
                frame.join("\n")
            );
            for (column, row, name) in targets {
                let mut state = scrolled();
                click(&mut state, column, row);
                assert!(
                    long_selected(&state, &name),
                    "{tab:?} {cols}x{rows}: the click on {name} selected another row"
                );
                let after = draw(&state, cols, rows);
                assert_eq!(
                    long_name(&after[usize::from(row)]).map(|(_, drawn)| drawn),
                    Some(name.clone()),
                    "{tab:?} {cols}x{rows}: {name} left the pointer:\n{}",
                    after.join("\n")
                );
                click(&mut state, column, row);
                assert!(
                    long_selected(&state, &name),
                    "{tab:?} {cols}x{rows}: a second click on {name} selected another row"
                );
            }
        }
    }
}

/// The cell a `zqNNN` row draws its name on in a frame of the state, read before a panel opens.
fn long_cell(state: &State, cols: u16, rows: u16, name: &str) -> (u16, u16) {
    cell_of(&draw(state, cols, rows), 2, name)
}

/// A row click does nothing while the command menu, the answer prompt, the open detail or the
/// theme list holds the keys, and the panel stays open.
#[test]
fn tx_26_a_row_click_does_nothing_under_a_menu_prompt_detail_or_theme_list() {
    for tab in [Tab::Activity, Tab::Inbox, Tab::Routines] {
        let mut opens: Vec<(&str, Key)> =
            vec![("the menu", Key::Char('/')), ("the detail", Key::Char('d'))];
        // The theme key binds on Activity and Routines, and Enter on Inbox opens the prompt.
        if tab == Tab::Inbox {
            opens.push(("the prompt", Key::Enter));
        } else {
            opens.push(("the theme list", Key::Alt('t')));
        }
        for (what, key) in opens {
            let mut state = long_list(tab, 80, 24);
            // A row above the docked menu, so the click lands on the list and not on a menu entry.
            let (column, row) = long_cell(&state, 80, 24, "zq001");
            let before = context_stack_of(&state);
            press(&mut state, key);
            let open = context_stack_of(&state);
            assert_ne!(open, before, "{tab:?}: {what} did not open");
            click(&mut state, column, row);
            assert!(
                long_selected(&state, "zq000"),
                "{tab:?}: a click under {what} selected a row"
            );
            assert_eq!(
                context_stack_of(&state),
                open,
                "{tab:?}: a click under {what} closed it"
            );
        }
    }
}

/// The context stack the keys resolve against.
fn context_stack_of(state: &State) -> Vec<Context> {
    bots_tui::state::context_stack(state)
}

/// Under a row filter a click selects the row the filtered list draws on that line, never the row
/// the unfiltered list would hold there.
#[test]
fn tx_26_a_row_click_under_a_filter_selects_the_drawn_row() {
    for tab in [Tab::Activity, Tab::Inbox, Tab::Routines] {
        let mut state = long_list(tab, 80, 24);
        match tab {
            Tab::Activity => state.filters.activity = "zq01".to_string(),
            Tab::Inbox => state.filters.inbox = "zq01".to_string(),
            Tab::Routines => state.filters.routines = "zq01".to_string(),
            Tab::Chat => {}
        }
        for name in ["zq010", "zq012"] {
            let (column, row) = long_cell(&state, 80, 24, name);
            click(&mut state, column, row);
            assert!(
                long_selected(&state, name),
                "{tab:?}: the click on the filtered {name} selected another row"
            );
        }
    }
}

/// A click writes the row it selects as the anchor, so a read that drops that row selects the
/// row that took its place, and a first run, whose body draws no list, selects nothing.
#[test]
fn tx_26_a_click_sets_the_anchor_and_a_first_run_selects_nothing() {
    let mut state = long_list(Tab::Inbox, 80, 24);
    let (column, row) = long_cell(&state, 80, 24, "zq005");
    click(&mut state, column, row);
    assert!(long_selected(&state, "zq005"));
    let kept: Vec<InboxItem> = state
        .inbox
        .rows
        .iter()
        .filter(|item| item.bot_id != "zq005")
        .cloned()
        .collect();
    let generation = state.inbox.generation;
    on_fetched(
        &mut state,
        Surface::Inbox,
        generation,
        Ok(Read {
            payload: Payload::Inbox(kept),
            warning: None,
        }),
    );
    assert!(
        long_selected(&state, "zq006"),
        "the read fell back to another row than the clicked one's place: {:?}",
        state.inbox_view.selected
    );

    let mut first = long_list(Tab::Activity, 80, 24);
    let (column, _) = long_cell(&first, 80, 24, "zq003");
    first.status.rows = bots(0);
    for row in 2..21u16 {
        click(&mut first, column, row);
        assert!(
            long_selected(&first, "zq000"),
            "a click on row {row} of a first run selected a row"
        );
    }
}

/// On a narrow tall body the selected row's facts dock under the list, and a click on the dock
/// selects nothing, also where the dock names a row.
#[test]
fn tx_26_a_click_on_the_docked_detail_selects_nothing() {
    let (cols, rows) = (60u16, 44u16);
    let mut state = long_list(Tab::Activity, cols, rows);
    let frame = draw(&state, cols, rows);
    let rule = frame
        .iter()
        .enumerate()
        .skip(3)
        .rfind(|(_, line)| {
            let inside = line.trim_start().trim_start_matches('\u{2502}');
            inside.trim_start().starts_with('─')
        })
        .map(|(row, _)| row)
        .unwrap_or_else(|| panic!("no dock rule:\n{}", frame.join("\n")));
    for row in rule..usize::from(rows) - 2 {
        for column in [2u16, 10, 30] {
            click(&mut state, column, row as u16);
            assert!(
                long_selected(&state, "zq000"),
                "a click on the dock at {column},{row} selected a row:\n{}",
                frame.join("\n")
            );
        }
    }
}

/// On a short body the fields panel, the command menu and help dock above the chat input and take
/// only the rows left, so the input is never covered and nothing of it stands beside the panel.
#[test]
fn tx_03_on_a_short_body_a_panel_docks_above_the_chat_input() {
    for (cols, rows) in [(92u16, 12u16), (80, 10), (140, 8), (160, 8), (80, 24)] {
        for (panel, key, mark) in [
            ("fields", Key::Char('d'), "Detail"),
            ("menu", Key::Char('/'), "Commands"),
            ("help", Key::Char('?'), "Alt+1..4"),
        ] {
            let mut state = State {
                active_tab: Tab::Chat,
                ..shell(cols, rows)
            };
            state.chat_view.bot = Some(BotId("hello".to_string()));
            state.chat.last_ok_at = Some(state.now);
            press(&mut state, key);
            assert_ne!(
                bots_tui::state::context_stack(&state),
                vec![Context::Main],
                "{panel} at {cols}x{rows} did not open"
            );
            let frame = draw(&state, cols, rows);
            let joined = frame.join("\n");
            let status = usize::from(rows) - 1;
            let input = frame[..status]
                .iter()
                .rposition(|line| line.contains("\u{276f} Enter to type"))
                .unwrap_or_else(|| {
                    panic!("the {panel} at {cols}x{rows} covered the input:\n{joined}")
                });
            assert!(input >= 2, "{panel} at {cols}x{rows}:\n{joined}");
            // On a short body the panel's first line stands above the input wherever it shows.
            if rows > 12 {
                continue;
            }
            if let Some(top) = frame.iter().position(|line| line.contains(mark)) {
                assert!(
                    top < input,
                    "the {panel} at {cols}x{rows} is under the input:\n{joined}"
                );
            } else {
                assert!(
                    rows <= 10,
                    "the {panel} at {cols}x{rows} drew no title:\n{joined}"
                );
            }
            assert!(
                !frame.iter().any(|line| line.contains("\u{276f}Detail")),
                "a stray prompt beside the {panel} at {cols}x{rows}:\n{joined}"
            );
        }
    }
}

/// A status read that names the checkout keeps the screen to this repository: another
/// repository's bot draws nowhere, Activity is empty, Chat shows the no-bot state and no
/// transcript read is issued.
#[test]
fn tx_26_only_this_checkouts_bots_draw_and_chat() {
    let mut state = State {
        checkout: Some("/r/mine".to_string()),
        active_tab: Tab::Chat,
        ..shell(140, 30)
    };
    state.status = Default::default();
    state.activity.generation = 1;
    let foreign_run = ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![ActivityRow {
            bot_id: "hello".to_string(),
            identity: "skilled-scratch/bots-live-consumer".to_string(),
            state: RunState::Done,
            run_id: Some("f1".to_string()),
            at: "2026-11-25T21:00:00.000Z".to_string(),
            ..ActivityRow::default()
        }],
    };
    update(
        &mut state,
        Msg::Fetched {
            surface: Surface::Activity,
            generation: 1,
            outcome: Ok(Read {
                payload: Payload::Activity(vec![foreign_run]),
                warning: None,
            }),
        },
    );
    let payload: StatusPayload = serde_json::from_str(
        r#"{
            "version": 1,
            "updatedAt": "2026-11-25T21:13:52.000Z",
            "rows": [{"kind": "bot", "identity": "skilled-scratch/bots-live-consumer",
                      "botId": "hello", "path": "/gone/bots-live-consumer"}],
            "checkout": {"identity": "own/mine", "bots": []}
        }"#,
    )
    .expect("the status payload parses");
    state.status.generation = 1;
    let effects = update(
        &mut state,
        Msg::Fetched {
            surface: Surface::Status,
            generation: 1,
            outcome: Ok(Read {
                payload: Payload::Status(payload),
                warning: None,
            }),
        },
    );
    assert!(
        !effects.iter().any(|effect| matches!(
            effect,
            Effect::Fetch {
                surface: Surface::Chat,
                ..
            }
        )),
        "a transcript read was issued: {effects:?}"
    );
    assert_eq!(state.chat_view.bot, None);
    assert!(bots_tui::state::chat_bots(&state).is_empty());
    let chat = draw(&state, 140, 30).join("\n");
    assert!(chat.contains("No bots in this repository yet."), "{chat}");
    assert!(
        !chat.contains("hello"),
        "another repository's bot drew:\n{chat}"
    );
    state.active_tab = Tab::Activity;
    let activity = draw(&state, 140, 30).join("\n");
    assert!(
        !activity.contains("hello"),
        "another repository's run drew:\n{activity}"
    );
}

/// The status bar's row of a frame of this height, named twice where a case once read two key
/// lines, since every key now stands on the one bar.
fn footer_rows(rows: u16) -> (usize, usize) {
    (usize::from(rows) - 1, usize::from(rows) - 1)
}

/// The first and the last column a footer label takes on its row.
fn label_cells(frame: &[String], row: usize, label: &str) -> (u16, u16) {
    let line = &frame[row];
    let at = line
        .find(label)
        .unwrap_or_else(|| panic!("no {label:?} on row {row}:\n{}", frame.join("\n")));
    let first = line[..at].chars().count() as u16;
    (first, first + label.chars().count() as u16 - 1)
}

/// A click on a footer key hint runs that key in the current context, on its first and its last
/// cell, at four widths, and a click on the blank before it, on a hint that names several keys
/// or on the band past the last hint runs nothing.
#[test]
fn tx_26_a_click_on_a_footer_hint_runs_its_key() {
    for cols in [80u16, 100, 120, 140] {
        let rows = 24u16;
        for edge in [0usize, 1] {
            let mut state = shell(cols, rows);
            state.mouse = true;
            let frame = draw(&state, cols, rows);
            let (_, two) = footer_rows(rows);
            let (first, last) = label_cells(&frame, two, "? help");
            let column = if edge == 0 { first } else { last };
            click(&mut state, column, two as u16);
            assert!(
                state.help.is_some(),
                "{cols}: the ? help hint did not open help"
            );
            // Help's own footer names its close key, and a click on it closes help as the key does.
            let open = draw(&state, cols, rows);
            let (one, _) = footer_rows(rows);
            let (close, _) = label_cells(&open, one, "Esc/? close");
            click(&mut state, close, one as u16);
            assert!(
                state.help.is_none(),
                "{cols}: the close hint left help open"
            );
        }
        let mut state = shell(cols, rows);
        let frame = draw(&state, cols, rows);
        let (one, two) = footer_rows(rows);
        let (first, _) = label_cells(&frame, two, "? help");
        let before = state.clone();
        // The blank in front of the label, the hint that names four tabs and the band's far end.
        click(&mut state, first - 1, two as u16);
        let (tabs, _) = label_cells(&frame, one, "Alt+1..4 tabs");
        click(&mut state, tabs, one as u16);
        click(&mut state, cols - 1, one as u16);
        state.mouse = before.mouse;
        assert_eq!(state.help, None, "{cols}");
        assert_eq!(state.palette, None, "{cols}");
        assert_eq!(state.active_tab, before.active_tab, "{cols}");
        // The menu hint opens the menu.
        let (menu, _) = label_cells(&frame, two, "/ commands");
        click(&mut state, menu, two as u16);
        assert!(
            state.palette.is_some(),
            "{cols}: the / commands hint did not open the menu"
        );
    }
}

/// While a message is typed the footer is one line of four keys, and `?` opens help on an empty
/// draft and is a letter once the draft holds text.
#[test]
fn tx_26_the_typing_footer_is_one_line_and_question_mark_opens_help_on_an_empty_draft() {
    for cols in [80u16, 140] {
        let mut state = State {
            active_tab: Tab::Chat,
            ..shell(cols, 24)
        };
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state.chat.last_ok_at = Some(state.now);
        press(&mut state, Key::Enter);
        let frame = draw(&state, cols, 24);
        for label in ["Enter send", "Ctrl+J new line", "Esc leave", "? every key"] {
            assert!(
                frame[23].contains(label),
                "{cols} {label}:\n{}",
                frame.join("\n")
            );
        }
        press(&mut state, Key::Char('?'));
        assert!(
            state.help.is_some(),
            "{cols}: ? on an empty draft did not open help"
        );
        press(&mut state, Key::Esc);
        assert!(state.help.is_none());
        press(&mut state, Key::Char('a'));
        press(&mut state, Key::Char('?'));
        assert_eq!(state.chat_view.draft, "a?", "{cols}");
        assert!(state.help.is_none(), "{cols}: ? with text opened help");
    }
}

/// A held composer takes no typing, so its footer offers no `Enter type`.
#[test]
fn tx_26_the_held_composer_footer_offers_no_enter_type() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    let rest = draw(&state, 80, 24);
    assert!(rest[23].contains("Enter type"), "{}", rest.join("\n"));
    state.chat.error = Some(
        "bots: chat --transcript --json exited 4: {\"version\":1,\"reason\":\"bot-unknown\",\"class\":null,\"detail\":\"hello\"}"
            .to_string(),
    );
    let held = draw(&state, 80, 24).join("\n");
    assert!(!held.contains("Enter type"), "{held}");
}

/// A click on a command menu entry runs it as `Enter` on it would, through its confirm line where
/// the entry has one, and a click on the menu's head or on the body above it runs nothing.
#[test]
fn tx_26_a_click_on_a_menu_entry_runs_it_through_its_confirm_line() {
    for cols in [80u16, 100, 120, 140] {
        let mut state = routines_state();
        state.size = Size { cols, rows: 30 };
        state.mouse = true;
        press(&mut state, Key::Char('/'));
        let frame = draw(&state, cols, 30);
        let (column, head) = cell_of(&frame, 2, "Commands");
        click(&mut state, column + 2, head);
        assert!(state.palette.is_some(), "{cols}: the head closed the menu");
        let (column, top) = cell_of(&frame, 2, "\u{2500}\u{2500}\u{2500}");
        click(&mut state, column, top.saturating_sub(1));
        assert!(
            state.palette.is_some(),
            "{cols}: the body above closed the menu"
        );
        let (column, pause) = cell_of(&frame, usize::from(head), "pause");
        let effects = click(&mut state, column, pause);
        let confirm = state
            .palette
            .as_ref()
            .and_then(|palette| palette.confirm.clone());
        assert!(
            matches!(confirm, Some((Verb::Pause, _))),
            "{cols}: the pause entry did not stop on its confirm line: {confirm:?}"
        );
        assert!(
            !effects
                .iter()
                .any(|effect| matches!(effect, Effect::Verb { .. })),
            "{cols}: the click sent the verb past its confirm line"
        );
        // An entry click waits while the confirm line is drawn, as the arrows do.
        click(&mut state, column, pause + 1);
        assert!(matches!(
            state
                .palette
                .as_ref()
                .and_then(|palette| palette.confirm.clone()),
            Some((Verb::Pause, _))
        ));
    }
}

/// A click on a theme list row keeps that theme, as walking to it and `Enter` would, and a click
/// on the list's title or on the body above it keeps the list open.
#[test]
fn tx_26_a_click_on_a_theme_row_keeps_it() {
    for cols in [80u16, 100, 120, 140] {
        let mut state = shell(cols, 30);
        state.mouse = true;
        press(&mut state, Key::Alt('t'));
        let frame = draw(&state, cols, 30);
        let (column, title) = cell_of(&frame, 2, "Theme");
        click(&mut state, column, title);
        click(&mut state, column, 3);
        assert!(
            state.themes.is_some(),
            "{cols}: the title or the body closed the list"
        );
        let (column, light) = cell_of(&frame, usize::from(title), "Light");
        click(&mut state, column, light);
        assert!(state.themes.is_none(), "{cols}: the click kept no theme");
        assert_eq!(
            state.theme,
            Some(bots_tui::style::look::ThemeName::Light),
            "{cols}"
        );
    }
}

/// A click on a bot picker row picks that bot as `Enter` on it would, and a click on the note
/// under the rows picks nothing.
#[test]
fn tx_26_a_click_on_a_picker_row_picks_that_bot() {
    for cols in [80u16, 100, 120, 140] {
        let mut state = State {
            active_tab: Tab::Chat,
            ..shell(cols, 24)
        };
        state.mouse = true;
        state.status.rows.rows = ["alpha", "beta", "gamma"]
            .iter()
            .map(|bot| StatusRow {
                kind: "bot".to_string(),
                bot_id: (*bot).to_string(),
                ..StatusRow::default()
            })
            .collect();
        press(&mut state, Key::Char('b'));
        assert_eq!(state.chat_view.mode, ChatMode::Picking, "{cols}");
        let frame = draw(&state, cols, 24);
        let below = frame
            .iter()
            .rposition(|line| line.contains("gamma"))
            .expect("the picker draws gamma");
        click(&mut state, 4, below as u16 + 2);
        assert_eq!(
            state.chat_view.mode,
            ChatMode::Picking,
            "{cols}: the note picked"
        );
        let (column, beta) = cell_of(&frame, 2, "beta");
        click(&mut state, column, beta);
        assert_eq!(
            state.chat_view.bot,
            Some(BotId("beta".to_string())),
            "{cols}: the click picked another bot"
        );
        assert_ne!(state.chat_view.mode, ChatMode::Picking, "{cols}");
    }
}

/// The screen opens on the Chat tab with the composer focused: the first status read chooses the
/// bot last chatted with while it is still defined, else the only bot, else the first, and starts a
/// message to it, so typing and Enter talk to it at once. Every character typed is text, a digit
/// included; `Alt+1` to `Alt+4` switch tabs (a terminal sends `Esc` then the digit as that key).
#[test]
fn tx_26_the_screen_starts_on_chat_with_the_composer_focused() {
    let cases: [(Vec<&str>, Option<&str>, &str); 4] = [
        (vec!["solo"], None, "solo"),
        (vec!["beta", "alpha"], None, "alpha"),
        (vec!["beta", "alpha"], Some("beta"), "beta"),
        (vec!["beta", "alpha"], Some("gone"), "alpha"),
    ];
    for (names, last, first) in cases {
        let mut state = bots_tui::state::start_state(Some("/r/mine".to_string()));
        state.size = Size { cols: 80, rows: 24 };
        assert_eq!(state.active_tab, Tab::Chat);
        let last_json = last.map_or("null".to_string(), |bot| format!("{bot:?}"));
        let payload = StatusPayload {
            rows: names
                .iter()
                .map(|bot| StatusRow {
                    kind: "bot".to_string(),
                    bot_id: (*bot).to_string(),
                    ..StatusRow::default()
                })
                .collect(),
            checkout: serde_json::from_str(&format!(
                r#"{{"identity": null, "bots": {names:?}, "lastBot": {last_json}}}"#
            ))
            .expect("the scope parses"),
            ..StatusPayload::default()
        };
        state.status.generation = 1;
        let effects = update(
            &mut state,
            Msg::Fetched {
                surface: Surface::Status,
                generation: 1,
                outcome: Ok(Read {
                    payload: Payload::Status(payload),
                    warning: None,
                }),
            },
        );
        assert_eq!(
            state.chat_view.bot,
            Some(BotId(first.to_string())),
            "{names:?} {last:?}"
        );
        assert_eq!(state.chat_view.mode, ChatMode::Typing, "{names:?}");
        assert!(
            effects.iter().any(|effect| matches!(
                effect,
                Effect::Fetch {
                    surface: Surface::Chat,
                    ..
                }
            )),
            "{names:?}: no transcript read"
        );
        press(&mut state, Key::Char('2'));
        assert_eq!(state.active_tab, Tab::Chat, "{names:?}: 2 switched tabs");
        assert_eq!(state.chat_view.draft, "2", "{names:?}: 2 was not typed");
        press(&mut state, Key::Alt('1'));
        assert_eq!(state.active_tab, Tab::Activity, "{names:?}: Alt+1 typed");
        assert_eq!(state.chat_view.draft, "2", "{names:?}");
        press(&mut state, Key::Alt('4'));
        assert_eq!(state.active_tab, Tab::Chat);
        assert_eq!(
            state.chat_view.mode,
            ChatMode::Typing,
            "the composer lost its focus"
        );
    }
}

/// Keys typed before the first status read are kept and land as the draft once the read focuses
/// the composer, so the first characters typed as the screen appears are not lost.
#[test]
fn tx_26_keys_typed_before_the_first_read_land_in_the_draft() {
    let mut state = bots_tui::state::start_state(Some("/r/mine".to_string()));
    state.size = Size { cols: 80, rows: 24 };
    for c in ['2', 'h', 'i', '?'] {
        press(&mut state, Key::Char(c));
    }
    assert!(state.help.is_none(), "? after text is a letter");
    press(&mut state, Key::Backspace);
    assert_eq!(
        state.active_tab,
        Tab::Chat,
        "2 switched tabs before the read"
    );
    let payload = StatusPayload {
        rows: vec![StatusRow {
            kind: "bot".to_string(),
            bot_id: "solo".to_string(),
            ..StatusRow::default()
        }],
        ..StatusPayload::default()
    };
    state.status.generation = 1;
    update(
        &mut state,
        Msg::Fetched {
            surface: Surface::Status,
            generation: 1,
            outcome: Ok(Read {
                payload: Payload::Status(payload),
                warning: None,
            }),
        },
    );
    assert_eq!(state.chat_view.mode, ChatMode::Typing);
    assert_eq!(state.chat_view.draft, "2hi");
    assert_eq!(state.chat_view.caret, 3);
}

/// Before the first status read lands, `?` and `/` as the first key still open help and the menu,
/// so the start-up typing window takes no key the screen names on its footer.
#[test]
fn tx_26_question_mark_and_slash_first_open_help_and_the_menu_before_the_read() {
    let fresh = || {
        let mut state = bots_tui::state::start_state(Some("/r/mine".to_string()));
        state.size = Size { cols: 80, rows: 24 };
        state
    };
    let mut state = fresh();
    press(&mut state, Key::Char('?'));
    assert!(state.help.is_some(), "? opened no help");
    assert_eq!(state.chat_view.draft, "");
    let mut state = fresh();
    press(&mut state, Key::Char('/'));
    assert!(state.palette.is_some(), "/ opened no menu");
    assert_eq!(state.chat_view.draft, "");
}

/// A Chat state on `hello`, its transcript read landed with no turn, the composer focused.
fn welcome_state(cols: u16, rows: u16) -> State {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(cols, rows)
    };
    state.status.rows.rows = vec![StatusRow {
        kind: "bot".to_string(),
        bot_id: "hello".to_string(),
        ..StatusRow::default()
    }];
    state.chat_view.bot = Some(BotId("hello".to_string()));
    state.chat_view.mode = ChatMode::Typing;
    state.chat.last_ok_at = Some(state.now);
    state.mouse = true;
    state
}

/// While the conversation holds no turn the transcript's space centres the welcome block in plain
/// text with no fill, one form per empty state: ready, loading, refused and no bot. The focused
/// composer's placeholder names the bot. A short body folds the block, and a turn removes it.
#[test]
fn tx_26_the_welcome_block_draws_each_form() {
    for (cols, rows) in [(80u16, 24u16), (100, 24), (120, 24), (140, 24), (92, 12)] {
        let tall = rows >= 24;
        let ready = welcome_state(cols, rows);
        let frame = draw(&ready, cols, rows);
        let text = frame.join("\n");
        assert!(text.contains("Message hello"), "{cols}x{rows}:\n{text}");
        if tall {
            for words in [
                "hello · 1 bot ready",
                "No run yet",
                "send to hello",
                "every key",
            ] {
                assert!(text.contains(words), "{cols}x{rows} {words}:\n{text}");
            }
            // The block is centred: its heading stands clear of the pane's left edge.
            let (column, row) = cell_of(&frame, 2, "hello · 1 bot ready");
            assert!(column > 10, "{cols}: the heading is not centred");
            let buffer = drawn_buffer(&ready, cols, rows);
            let blank = buffer[(column - 2, row)].bg;
            assert_eq!(
                buffer[(column, row)].bg,
                blank,
                "{cols}: the block has a fill"
            );
        } else {
            assert!(
                text.contains("? help") || text.contains("hello · 1 bot ready"),
                "{cols}x{rows}:\n{text}"
            );
        }

        let mut loading = welcome_state(cols, rows);
        loading.chat.last_ok_at = None;
        let text = draw(&loading, cols, rows).join("\n");
        assert!(
            text.contains("Message hello"),
            "{cols}x{rows} loading:\n{text}"
        );
        if tall {
            assert!(
                text.contains("Loading the conversation."),
                "{cols}:\n{text}"
            );
        }

        let mut refused = welcome_state(cols, rows);
        refused.chat.last_ok_at = None;
        refused.chat.error = Some("bots-ui: index locked".to_string());
        let text = draw(&refused, cols, rows).join("\n");
        if tall {
            assert!(text.contains("The last read failed."), "{cols}:\n{text}");
            assert!(
                !text.contains("send to hello"),
                "{cols}: a refused read offers a send"
            );
        }

        let mut none = welcome_state(cols, rows);
        none.status.rows.rows.clear();
        none.chat_view.bot = None;
        none.chat_view.mode = ChatMode::Main;
        let text = draw(&none, cols, rows).join("\n");
        assert!(
            text.contains("No bots in this repository yet.") || text.contains("? help"),
            "{cols}x{rows} no bot:\n{text}"
        );
        if tall {
            assert!(
                text.contains("Create one with /bots:create."),
                "{cols}:\n{text}"
            );
        }

        let mut spoken = welcome_state(cols, rows);
        spoken.chat.rows.messages.push(bots_tui::model::Message {
            role: bots_tui::model::Role::Bot,
            bot_id: "hello".to_string(),
            text: "hi".to_string(),
            ..bots_tui::model::Message::default()
        });
        let text = draw(&spoken, cols, rows).join("\n");
        assert!(
            !text.contains("send to hello"),
            "{cols}x{rows}: the block covers a turn"
        );
    }
}

/// Each welcome key line takes a click as its key: a tab word picks that tab, `every key` opens
/// help and `command menu` opens the menu. The blank row above the keys, the cell past a line's
/// end and a line under open help select nothing, and without the mouse the click line is gone.
#[test]
fn tx_26_a_click_on_a_welcome_key_line_runs_its_key() {
    for cols in [80u16, 100, 120, 140] {
        let state = welcome_state(cols, 24);
        let frame = draw(&state, cols, 24);
        assert!(frame.iter().any(|row| row.contains("any tab, row, button")));

        let mut tab = state.clone();
        let (column, row) = cell_of(&frame, 2, "Inbox Routines");
        click(&mut tab, column, row);
        assert_eq!(tab.active_tab, Tab::Inbox, "{cols}: the Inbox word");

        let mut help = state.clone();
        let (column, row) = cell_of(&frame, 2, "every key");
        click(&mut help, column + 2, row);
        assert!(help.help.is_some(), "{cols}: every key opened no help");
        // Help covers the block, so a click on a tab word under it picks nothing.
        let (column, row) = cell_of(&frame, 2, "Inbox Routines");
        click(&mut help, column, row);
        assert_eq!(
            help.active_tab,
            Tab::Chat,
            "{cols}: a click went under help"
        );

        let mut menu = state.clone();
        let (column, row) = cell_of(&frame, 2, "command menu");
        click(&mut menu, column, row);
        assert!(
            menu.palette.is_some(),
            "{cols}: command menu opened nothing"
        );

        let mut gap = state.clone();
        let (_, keys_row) = cell_of(&frame, 2, "type + Enter");
        click(&mut gap, column, keys_row - 1);
        let (column, row) = cell_of(&frame, 2, "Routines");
        click(&mut gap, column + 9, row);
        assert_eq!(gap.active_tab, Tab::Chat, "{cols}: a gap picked a tab");
        assert!(
            gap.help.is_none() && gap.palette.is_none(),
            "{cols}: a gap acted"
        );

        let mut quiet = state.clone();
        quiet.mouse = false;
        let text = draw(&quiet, cols, 24).join("\n");
        assert!(
            !text.contains("any tab, row, button"),
            "{cols}: the click line under --no-mouse"
        );
    }
}

/// The frame row directly above the composer's top rule, the one the rule names the bot on.
fn above_composer(frame: &[String]) -> usize {
    let rule = frame
        .iter()
        .rposition(|row| row.contains(" hello ─"))
        .unwrap_or_else(|| panic!("no composer rule:\n{}", frame.join("\n")));
    rule - 1
}

/// A chat failure draws on its own notice row directly above the composer's top rule: its mark,
/// its sentence and the key that acts on it, and the status row leaves it out. A click on the key
/// runs it, a click on the sentence does nothing, and a short body folds the notice into the
/// status row.
#[test]
fn tx_26_a_chat_failure_draws_on_the_notice_row() {
    for cols in [80u16, 100, 120, 140] {
        let mut read = welcome_state(cols, 24);
        read.last_error = Some(StatusLine {
            source: Source::Read(Surface::Chat),
            text: "bots-ui: index locked".to_string(),
        });
        let frame = draw(&read, cols, 24);
        let notice = above_composer(&frame);
        assert!(
            frame[notice].contains("bots-ui: index locked")
                && frame[notice].contains("Esc r retry"),
            "{cols}:\n{}",
            frame.join("\n")
        );
        let status: Vec<&String> = frame[notice + 4..].iter().collect();
        assert!(
            status.iter().all(|row| !row.contains("index locked")),
            "{cols}: the status row repeats the failure"
        );
        let (column, row) = cell_of(&frame, notice, "index locked");
        let mut quiet = read.clone();
        assert!(
            click(&mut quiet, column, row).is_empty(),
            "{cols}: the sentence acted"
        );
        let (column, row) = cell_of(&frame, notice, "r retry");
        let effects = click(&mut read, column + 1, row);
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::Fetch { .. })),
            "{cols}: retry read nothing: {effects:?}"
        );

        let mut send = welcome_state(cols, 24);
        send.chat_view.draft = "hi".to_string();
        send.chat_view.caret = 2;
        send.last_error = Some(StatusLine {
            source: Source::ChatSend,
            text: "bots-ui: chat refused".to_string(),
        });
        send.chat_view.notice_target = Some((BotId("hello".to_string()), None));
        let frame = draw(&send, cols, 24);
        let notice = above_composer(&frame);
        assert!(frame[notice].contains("Enter sends it again"), "{cols}");
        let (column, row) = cell_of(&frame, notice, "Enter sends it again");
        click(&mut send, column, row);
        assert!(
            send.chat_view.sending.is_some(),
            "{cols}: the click sent nothing"
        );
    }
    let mut short = welcome_state(92, 12);
    short.last_error = Some(StatusLine {
        source: Source::Read(Surface::Chat),
        text: "bots-ui: index locked".to_string(),
    });
    // The short body keeps the notice row above its composer, so the failure is said there once.
    let frame = draw(&short, 92, 12);
    let said = frame
        .iter()
        .filter(|row| row.contains("index locked"))
        .count();
    assert_eq!(
        said,
        1,
        "92x12: the failure is said {said} times:\n{}",
        frame.join("\n")
    );
}

/// A click in the composer focuses it and puts the caret on the clicked cell, wide characters and
/// wrapped rows included; a click on its rule moves nothing.
#[test]
fn tx_26_a_composer_click_places_the_caret() {
    for cols in [80u16, 100, 120, 140] {
        let mut state = welcome_state(cols, 24);
        state.chat_view.mode = ChatMode::Main;
        let words = "ab 世界 cd ".repeat(20);
        state.chat_view.draft = words.trim_end().to_string();
        state.chat_view.caret = 0;
        let frame = draw(&state, cols, 24);
        let (column, row) = cell_of(&frame, 2, "❯ Enter to type");
        click(&mut state, column + 4, row);
        assert_eq!(
            state.chat_view.mode,
            ChatMode::Typing,
            "{cols}: the click left it at rest"
        );
        assert_eq!(
            state.chat_view.caret, 0,
            "{cols}: a click at rest moved the caret"
        );
        let frame = draw(&state, cols, 24);
        let (column, row) = cell_of(&frame, 2, "❯ ab 世 界");
        // The cell of 界: the prompt, its space, `ab `, then the two cells of 世.
        click(&mut state, column + 7, row);
        assert_eq!(state.chat_view.caret, 4, "{cols}: not on 界");

        let frame = draw(&state, cols, 24);
        let (column, first) = cell_of(&frame, 2, "❯ ab 世 界");
        let second = &frame[usize::from(first) + 1];
        assert!(
            second.contains("ab 世 界"),
            "{cols}: the draft did not wrap"
        );
        click(&mut state, column + 2, first + 1);
        let width = bots_tui::layout::chat::chat_draft_width(&state);
        let rows = bots_tui::text::draft::wrap_draft(&state.chat_view.draft, width);
        let start = rows[0].chars().count() + 1;
        assert_eq!(
            state.chat_view.caret, start,
            "{cols}: not the second row's start"
        );

        let caret = state.chat_view.caret;
        click(&mut state, column + 2, first - 1);
        assert_eq!(
            state.chat_view.caret, caret,
            "{cols}: the rule moved the caret"
        );
    }
}

/// The docked chat fields panel draws no control of its own: its keys are the footer's, and a
/// click on the footer's close hint closes it as `Esc` would, while a click on a blank row of the
/// body leaves it open.
#[test]
fn tx_26_the_fields_panel_closes_from_its_footer_hint() {
    for cols in [80u16, 100, 120, 140] {
        let mut state = welcome_state(cols, 24);
        state.chat_view.mode = ChatMode::Main;
        press(&mut state, Key::Char('d'));
        assert!(
            bots_tui::state::chat_fields_open(&state),
            "{cols}: d opened no fields"
        );
        let frame = draw(&state, cols, 24);
        // The blank row under the panel's heading, in the panel's own columns.
        let (column, heading) = cell_of(&frame, 1, "Detail");
        let row = heading + 1;
        click(&mut state, column, row);
        assert!(
            bots_tui::state::chat_fields_open(&state),
            "{cols}: a blank row closed it"
        );
        let (column, row) = cell_of(&frame, 20, "close");
        click(&mut state, column, row);
        assert!(
            !bots_tui::state::chat_fields_open(&state),
            "{cols}: the close hint did nothing"
        );
    }
}

/// An Inbox state at a width with one open decision item that carries a grant, its panel open.
fn ask_open(cols: u16) -> State {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(cols, 24)
    };
    on_fetched(
        &mut state,
        Surface::Inbox,
        0,
        Ok(Read {
            payload: Payload::Inbox(vec![InboxItem {
                id: ItemId("i1".to_string()),
                bot_id: "digest".to_string(),
                question: "Ship the release?".to_string(),
                state: ItemState::Open,
                grants: Some(bots_tui::model::Grant {
                    kind: "write".to_string(),
                    rung: "repo".to_string(),
                }),
                ..InboxItem::default()
            }]),
            warning: None,
        }),
    );
    press(&mut state, Key::Enter);
    assert!(state.overlay.is_some(), "{cols}: the ask did not open");
    state
}

/// Whether the effects hold an answer write.
fn answers(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|effect| matches!(effect, Effect::Answer { .. }))
}

/// Each choice of an open ask takes a click through the key's own path: deny answers as `n`
/// does, the grant row opens its confirm line and writes nothing, a click on any row while that
/// line is open does nothing, and only `Enter` confirms. A click on the question, past the panel
/// or under it on the list picks nothing.
#[test]
fn tx_26_a_click_on_an_ask_choice_takes_the_key_path() {
    for cols in [80u16, 100, 120, 140] {
        let state = ask_open(cols);
        let frame = draw(&state, cols, 24);

        let mut deny = state.clone();
        let (column, row) = cell_of(&frame, 2, "Deny");
        assert!(
            answers(&click(&mut deny, column, row)),
            "{cols}: deny wrote nothing"
        );

        let mut question = state.clone();
        let panel = frame
            .iter()
            .position(|line| line.contains("Permission needed  "))
            .expect("the panel title");
        let (column, row) = cell_of(&frame, panel + 1, "Ship the release?");
        assert!(
            click(&mut question, column, row).is_empty(),
            "{cols}: the question acted"
        );
        assert!(question.overlay.is_some(), "{cols}");

        let mut grant = state.clone();
        let (column, row) = cell_of(&frame, 2, "stop asking");
        let effects = click(&mut grant, column, row);
        assert!(
            !answers(&effects),
            "{cols}: the grant row skipped its confirm line"
        );
        assert!(
            grant.overlay_view.confirm,
            "{cols}: the grant row opened no confirm line"
        );
        let (column, row) = cell_of(&frame, 2, "Deny");
        assert!(
            !answers(&click(&mut grant, column, row)),
            "{cols}: a click went past the line"
        );
        assert!(
            answers(&press(&mut grant, Key::Enter)),
            "{cols}: Enter did not confirm"
        );

        let mut under = state.clone();
        assert!(
            click(&mut under, 4, 3).is_empty(),
            "{cols}: a click under the panel acted"
        );
        assert!(
            under.overlay.is_some(),
            "{cols}: a click under the panel closed it"
        );
    }
}

/// The status read a fresh start-up state takes first: a listing of no bot, or a failure.
fn first_status_read(state: &mut State, outcome: Result<Read, ReadError>) {
    state.status.generation = 1;
    update(
        state,
        Msg::Fetched {
            surface: Surface::Status,
            generation: 1,
            outcome,
        },
    );
}

/// A first status read that lists no bot, or fails, ends the start-up typing window, so `r`
/// reads again, `b` opens the picker and `?` opens help instead of landing in a hidden draft.
#[test]
fn tx_26_a_first_read_with_no_bot_or_a_failure_ends_the_early_typing() {
    let outcomes: [(&str, Result<Read, ReadError>); 2] = [
        (
            "no bot",
            Ok(Read {
                payload: Payload::Status(StatusPayload::default()),
                warning: None,
            }),
        ),
        (
            "failed",
            Err(ReadError {
                kind: FailKind::Spawn,
                line: "bots: not found".to_string(),
            }),
        ),
    ];
    for (name, outcome) in outcomes {
        let mut state = bots_tui::state::start_state(Some("/r/mine".to_string()));
        state.size = Size { cols: 80, rows: 24 };
        first_status_read(&mut state, outcome);
        let effects = press(&mut state, Key::Char('r'));
        assert!(
            effects.iter().any(|effect| matches!(
                effect,
                Effect::Fetch {
                    surface: Surface::Status,
                    ..
                }
            )),
            "{name}: r asked for no status read: {effects:?}"
        );
        assert_eq!(state.chat_view.draft, "", "{name}: r was typed");
        press(&mut state, Key::Char('b'));
        assert_eq!(
            state.chat_view.mode,
            ChatMode::Picking,
            "{name}: b opened no picker"
        );
        press(&mut state, Key::Esc);
        press(&mut state, Key::Char('?'));
        assert!(state.help.is_some(), "{name}: ? opened no help");
        assert_eq!(state.chat_view.draft, "", "{name}: a key was typed");
    }
}

/// One message of the given role and text, for the `print` cases.
fn print_message(role: bots_tui::model::Role, text: &str) -> bots_tui::model::Message {
    bots_tui::model::Message {
        role,
        text: text.to_string(),
        ..Default::default()
    }
}

/// `print` is listed on the Chat tab only, closes the menu when run and arms the exit write. The
/// text it arms holds each operator line after `> `, each reply as written and no control
/// character, and an empty conversation arms an empty text, which the binary reports on stderr.
#[test]
fn tx_25_print_is_a_chat_menu_command_that_arms_plain_text() {
    let activity = with_bot_row(routines_state());
    let mut opened = activity;
    press(&mut opened, Key::Ctrl('p'));
    assert!(!menu_names(&opened).iter().any(|name| name == "print"));

    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    assert_eq!(bots_tui::state::print_text(&state), None);
    run_print(&mut state);
    assert!(state.palette.is_none(), "the menu stayed open");
    assert_eq!(bots_tui::state::print_text(&state).as_deref(), Some(""));

    state.chat.rows.messages = vec![
        print_message(bots_tui::model::Role::Human, "two\nlines 中文"),
        print_message(bots_tui::model::Role::Bot, "a \x1b[31mred\x1b[0m reply 🙂"),
    ];
    assert_eq!(
        bots_tui::state::print_text(&state).as_deref(),
        Some("> two\n> lines 中文\n\na ?[31mred?[0m reply 🙂\n")
    );

    let (mut out, mut err) = (Vec::new(), Vec::new());
    bots_tui::print_conversation("", &mut out, &mut err);
    assert!(out.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&err),
        "bots-ui: print: the conversation holds no message\n"
    );
}

/// `print` keeps a tab, so a code block indented by tabs reads in the shell as it was sent, while
/// every other control character still prints as `?`.
#[test]
fn tx_25_print_keeps_a_tab_and_masks_other_controls() {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    run_print(&mut state);
    state.chat.rows.messages = vec![print_message(
        bots_tui::model::Role::Bot,
        "func main() {\n\tfmt.Println(\"hi\")\n}\x1b\u{9b}",
    )];
    assert_eq!(
        bots_tui::state::print_text(&state).as_deref(),
        Some("func main() {\n\tfmt.Println(\"hi\")\n}??\n")
    );
}

/// Opens the menu, types `print` and runs it.
fn run_print(state: &mut State) {
    press(state, Key::Ctrl('p'));
    type_filter(state, "print");
    press(state, Key::Enter);
}

/// A needle that spells the first letters of a key's words lists that key after every entry that
/// holds the needle in one run, and a needle that matches neither way lists nothing.
#[test]
fn the_menu_ranks_an_initials_hit_after_every_run_of_letters() {
    let mut state = shell(80, 24);
    // One bot's shown name opens with the needle and one question holds it inside a word, so each
    // run tier has a row; the inside one is older, so it would lead on waiting order alone. Only a
    // bot's name counts as a word start for an answer, so the needle opens no question word here.
    state.inbox.rows = vec![
        InboxItem {
            id: ItemId("old".to_string()),
            bot_id: "digest".to_string(),
            question: "Can you unwrap it?".to_string(),
            state: ItemState::Open,
            at: "2026-11-25T21:00:00.000Z".to_string(),
            ..InboxItem::default()
        },
        InboxItem {
            id: ItemId("new".to_string()),
            bot_id: "nwdesk".to_string(),
            question: "Is it pinned?".to_string(),
            state: ItemState::Open,
            at: "2026-11-25T21:05:00.000Z".to_string(),
            ..InboxItem::default()
        },
    ];
    press(&mut state, Key::Ctrl('p'));
    type_filter(&mut state, "nw");
    let listed: Vec<(String, String)> = bots_tui::state::palette_listed(&state)
        .iter()
        .map(|entry| (entry.command.name().to_string(), entry.detail.clone()))
        .collect();
    assert_eq!(
        listed
            .iter()
            .map(|(name, detail)| match name.as_str() {
                "answer" => detail.as_str(),
                _ => name.as_str(),
            })
            .collect::<Vec<_>>(),
        vec![
            "nwdesk: Is it pinned?",
            "digest: Can you unwrap it?",
            "Alt+N next waiting"
        ],
        "{listed:?}"
    );
    // A run of letters the name holds is never ranked as an initials hit.
    assert!(bots_tui::state::initials_at("Alt+N next waiting", "nw").is_some());
    assert_eq!(
        bots_tui::state::initials_at("Alt+N next waiting", "nx"),
        None
    );

    let mut nothing = shell(80, 24);
    press(&mut nothing, Key::Ctrl('p'));
    type_filter(&mut nothing, "qz");
    assert!(bots_tui::state::palette_listed(&nothing).is_empty());
}

/// An initials hit alone arms no row, so Enter runs nothing until an arrow arms the row, as for
/// every match that does not start a word.
#[test]
fn an_initials_hit_waits_for_an_arrow_before_enter_runs_it() {
    let mut state = shell(80, 24);
    press(&mut state, Key::Ctrl('p'));
    type_filter(&mut state, "nw");
    let listed = bots_tui::state::palette_listed(&state);
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert!(!bots_tui::state::palette_armed(&state));
    assert!(press(&mut state, Key::Enter).is_empty());
    assert!(state.palette.is_some(), "Enter ran an initials hit");
    press(&mut state, Key::Down);
    assert!(bots_tui::state::palette_armed(&state));
}

/// A selected failed row of a chat bot offers `a ask` in the status bar, the help panel and the
/// command menu, and a done row offers it nowhere.
#[test]
fn a_failed_row_offers_the_ask_key_and_a_done_row_does_not() {
    let failed = with_failed_audit(activity_two_rows(120, 30));
    let drawn = draw(&failed, 120, 30).join("\n");
    assert!(drawn.contains("a ask"), "{drawn}");
    assert!(bots_tui::state::help_groups(&failed)
        .iter()
        .any(|(_, labels)| labels.contains(&"a ask")));
    let mut menu = failed.clone();
    press(&mut menu, Key::Ctrl('p'));
    assert!(bots_tui::state::palette_listed(&menu)
        .iter()
        .any(|entry| entry.command == Command::Key("a ask")));

    // The first row is done, so with it selected nothing offers the key and the key does nothing.
    let mut done = failed.clone();
    let group = done.activity.rows[0].clone();
    done.activity_view.selected = Some(bots_tui::state::activity_key(&group, &group.rows[0]));
    let drawn = draw(&done, 120, 30).join("\n");
    assert!(!drawn.contains("a ask"), "{drawn}");
    assert!(!bots_tui::state::help_groups(&done)
        .iter()
        .any(|(_, labels)| labels.contains(&"a ask")));
    assert!(press(&mut done, Key::Char('a')).is_empty());
    assert_eq!(done.active_tab, Tab::Activity);
    assert!(done.chat_view.draft.is_empty());
}

/// Alt+S opens the health page on the Activity and the Inbox tab, the page draws its title, its
/// calm line and its own way out on the footer, and Esc, Alt+S and Ctrl+C each close it. Nothing
/// on the way returns an effect.
#[test]
fn health_alt_s_opens_the_page_and_three_keys_close_it() {
    for tab in [Tab::Activity, Tab::Inbox] {
        for close in [Key::Esc, Key::Alt('s'), Key::Ctrl('c')] {
            let mut state = State {
                active_tab: tab,
                ..shell(80, 24)
            };
            assert!(press(&mut state, Key::Alt('s')).is_empty());
            assert!(state.health.is_some(), "{tab:?}: Alt+S opened no page");
            let drawn = draw(&state, 80, 24).join("\n");
            assert!(drawn.contains(" Health"), "{drawn}");
            assert!(drawn.contains("Nothing needs a look."), "{drawn}");
            assert!(drawn.contains("Esc/Alt+S close"), "{drawn}");
            assert!(press(&mut state, close).is_empty());
            assert!(
                state.health.is_none(),
                "{tab:?}: {close:?} left the page open"
            );
            assert!(
                state.exit_hint.is_none(),
                "{tab:?}: {close:?} armed the exit"
            );
        }
    }
}

/// The command menu lists `Alt+S health` among its keys, and choosing it opens the page and
/// closes the menu.
#[test]
fn health_the_menu_entry_opens_the_page() {
    let mut state = State {
        active_tab: Tab::Activity,
        ..shell(80, 24)
    };
    press(&mut state, Key::Ctrl('p'));
    for c in "health".chars() {
        press(&mut state, Key::Char(c));
    }
    let listed = bots_tui::state::palette_listed(&state);
    assert_eq!(
        listed.first().map(|entry| entry.command.clone()),
        Some(Command::Key("Alt+S health")),
        "{listed:?}"
    );
    assert!(press(&mut state, Key::Enter).is_empty());
    assert!(state.palette.is_none(), "the menu stayed open");
    assert!(state.health.is_some(), "the entry opened no page");
}

/// A page longer than the pane scrolls one row with the arrows and one page with the Page keys,
/// stops at its first row and at its last page, and the wheel moves it as the arrows do.
#[test]
fn health_the_arrows_and_page_keys_scroll_a_long_page() {
    let mut state = State {
        active_tab: Tab::Activity,
        mouse: true,
        ..shell(80, 24)
    };
    state.status.rows.rows = (0..12)
        .map(|at| StatusRow {
            kind: "bot".to_string(),
            bot_id: format!("bot{at:02}"),
            state: "needs-reinstall".to_string(),
            fix: Some(format!("bots schedule install bot{at:02}")),
            ..StatusRow::default()
        })
        .collect();
    press(&mut state, Key::Alt('s'));
    let scroll = |state: &State| state.health.as_ref().map_or(usize::MAX, |page| page.scroll);
    let main =
        bots_tui::layout::palette::panels_main(&state, bots_tui::layout::frame::body_rect(&state));
    let placed = bots_tui::layout::palette::health(&state, main);
    let last = placed.rows.len() - placed.room;
    assert!(last > 2, "the page fits the pane: {placed:?}");
    press(&mut state, Key::Up);
    assert_eq!(scroll(&state), 0);
    press(&mut state, Key::Down);
    assert_eq!(scroll(&state), 1);
    update(&mut state, Msg::Wheel { up: false });
    assert_eq!(scroll(&state), 2);
    for _ in 0..10 {
        press(&mut state, Key::PageDown);
    }
    assert_eq!(scroll(&state), last);
    let drawn = draw(&state, 80, 24).join("\n");
    assert!(drawn.contains("bots schedule install bot11"), "{drawn}");
    press(&mut state, Key::PageUp);
    assert!(scroll(&state) < last);
}
