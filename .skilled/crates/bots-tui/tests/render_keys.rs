// ───────────────────────────────────────────────────────────────────
// MODULE: Shell Render Tests
// ───────────────────────────────────────────────────────────────────

//! Proves the shell draws every bound key and holds its bands at both sizes.
//! The body rows are skipped, because the panes own them.

use ratatui::backend::TestBackend;
use ratatui::Terminal;

use bots_tui::keys::{self, Action, Cond, Context, FooterLine, Key, KeyMatch, Row, When};
use bots_tui::model::{
    parse_utc, ActivityGroup, ActivityRow, InboxItem, ItemState, ListenerRow, RunState,
    StatusPayload, StatusRow,
};
use bots_tui::state::{
    on_fetched, update, BotId, ChatMode, ChatSending, Effect, FailKind, ItemId, Msg, Overlay,
    Palette, Payload, Phase, Read, ReadError, Remote, Size, Source, State, StatusLine, Surface,
    Tab,
};
use bots_tui::theme::Theme;
use bots_tui::view;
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
        ..State::default()
    }
}

/// Draws one frame at the given size and returns each row's text.
fn draw(state: &State, cols: u16, rows: u16) -> Vec<String> {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| view::draw(frame, state, &Options::default()))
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
        .draw(|frame| view::draw(frame, state, &Options::default()))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// Reduces one key press and returns the effects it asks for.
fn press(state: &mut State, key: Key) -> Vec<Effect> {
    update(state, Msg::Key(key))
}

/// The shell bands at 80x24, the rows the panes do not own.
const SHELL_80X24: [(usize, &str); 7] = [
    (0, "bots · 4 bots · index 12s ago"),
    (1, "  1 Activity   2 Inbox   3 Routines  [4 Chat]"),
    (
        2,
        "────────────────────────────────────────────────────────────────────────────────",
    ),
    (20, ""),
    (21, ""),
    (
        22,
        "Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type",
    ),
    (23, "Ctrl+P/? commands · b bot · Ctrl+C exit · Ctrl+D exit"),
];

/// The shell bands at 120x40, the same rows at the taller size.
const SHELL_120X40: [(usize, &str); 7] = [
    (0, "bots · 4 bots · index 12s ago"),
    (1, "  1 Activity   2 Inbox   3 Routines  [4 Chat]"),
    (2, "────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────"),
    (36, ""),
    (37, ""),
    (38, "Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type"),
    (39, "Ctrl+P/? commands · b bot · Ctrl+C exit · Ctrl+D exit"),
];

/// Every row of the key table draws its label in the context it binds.
#[test]
fn every_bound_label_is_drawn() {
    for row in keys::rows() {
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
                (80, 24)
            }
            Context::Palette => {
                state.active_tab = Tab::Activity;
                state.palette = Some(Palette::default());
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
                    rerun: None,
                });
                (80, 24)
            }
        };
        let drawn = draw(&state, cols, rows).join("\n");
        assert!(
            drawn.contains(row.label),
            "the {:?} row labelled {:?} is not drawn at {cols}x{rows}:\n{drawn}",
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

/// The footer names the tab keys and the two quit keys on every tab that binds them.
#[test]
fn footer_names_alt_1_4_brackets_ctrl_p_ctrl_d() {
    for tab in [Tab::Activity, Tab::Inbox, Tab::Chat] {
        let state = State {
            active_tab: tab,
            ..shell(80, 24)
        };
        let drawn = draw(&state, 80, 24);
        let footer = format!("{}\n{}", drawn[22], drawn[23]);
        for label in [
            "Alt+1..4 tabs",
            "[ ] cycle",
            "Ctrl+P/? commands",
            "Ctrl+C exit",
            "Ctrl+D exit",
        ] {
            assert!(
                footer.contains(label),
                "{tab:?} does not draw {label:?}:\n{footer}"
            );
        }
    }
}

/// The chat tab draws its own two footer lines in each of its four modes, inside the footer width.
#[test]
fn chat_footer_draws_the_four_lines() {
    let cases: [(ChatMode, Option<&str>, &str, &str); 4] = [
        (
            ChatMode::Main,
            None,
            "Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type",
            "Ctrl+P/? commands · b bot · Ctrl+C exit · Ctrl+D exit",
        ),
        (
            ChatMode::Typing,
            None,
            "type message · Enter send · ↑↓ history · Bksp delete · Esc leave",
            "Ctrl+C leave · Ctrl+D exit",
        ),
        (
            ChatMode::Typing,
            Some("hi"),
            "type message · ↑↓ history · Bksp delete · Esc leave",
            "Ctrl+C leave · Ctrl+D exit",
        ),
        (
            ChatMode::Picking,
            None,
            "↑↓ select · Enter choose · Esc close",
            "Ctrl+C close · Ctrl+D exit",
        ),
    ];
    for (mode, sending, one, two) in cases {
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
        assert_eq!(drawn[22], one, "{mode:?} line one");
        assert_eq!(drawn[23], two, "{mode:?} line two");
        // The labels are single width, so the character count is the display width.
        for line in [one, two] {
            assert!(
                line.chars().count() <= 67,
                "{mode:?} draws {line:?} wider than the footer"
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

    let narrow = bots_tui::view::footer::key_line(&state, FooterLine::Two, 30);
    assert!(narrow.contains("Ctrl+D exit"), "at 30 columns: {narrow:?}");
    assert_eq!(
        bots_tui::view::footer::key_line(&state, FooterLine::Two, 40),
        "Ctrl+P/? commands \u{b7} b bot \u{b7} Ctrl+D exit"
    );

    let drawn = draw(&state, 30, 24);
    assert!(
        drawn[23].contains("Ctrl+D exit"),
        "the 30x24 footer line two is {:?}",
        drawn[23]
    );
}

/// The chat tab carries the active mark and the activity tab does not.
#[test]
fn chat_tab_carries_the_active_mark() {
    let state = State {
        active_tab: Tab::Chat,
        ..shell(80, 24)
    };
    let drawn = draw(&state, 80, 24);
    assert!(drawn[1].contains("[4 Chat]"), "{}", drawn[1]);
    assert!(!drawn[1].contains("[1 Activity]"), "{}", drawn[1]);
}

/// Below the floor the shell draws the resize line and nothing else.
#[test]
fn too_small_draws_resize_line_only() {
    for (cols, rows) in [(23, 8), (24, 7)] {
        let mut state = shell(cols, rows);
        let drawn = draw(&state, cols, rows);
        assert_eq!(drawn[0], view::TOO_SMALL, "at {cols}x{rows}");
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
            let expected: String = view::TOO_SMALL.chars().take(usize::from(cols)).collect();
            assert_eq!(drawn[0], expected.trim_end(), "at {cols}x{rows}");
        }
    }
}

/// The header counts the bot rows and leaves the needs-you row out.
#[test]
fn header_draws_bot_count() {
    let mut state = shell(80, 24);
    state.status.rows = bots(3);
    let drawn = draw(&state, 80, 24);
    assert_eq!(drawn[0], "bots · 3 bots · index 12s ago");
}

/// A stale index draws its age and the stale flag beside it.
#[test]
fn header_draws_stale_age() {
    let mut state = shell(80, 24);
    state.status.rows = bots(3);
    state.status.rows.stale = true;
    state.now = at("2026-11-25T21:15:52.000Z");
    let drawn = draw(&state, 80, 24);
    assert!(
        drawn[0].starts_with("bots · 3 bots · index 2m ago"),
        "{}",
        drawn[0]
    );
    assert!(drawn[0].ends_with("stale 2m"), "{}", drawn[0]);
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
    let drawn = draw(&state, 80, 24);
    assert!(
        drawn[0].starts_with("bots · 4 bots · index 12s ago"),
        "{}",
        drawn[0]
    );
    assert!(
        drawn[0].ends_with("listener down: signal, slack, telegram"),
        "{}",
        drawn[0]
    );

    let buffer = drawn_buffer(&state, 80, 24);
    assert_eq!(
        buffer[(79, 0)].fg,
        Theme::new(&Options::default()).colors().error
    );

    for listener in &mut state.status.rows.listeners {
        listener.state = "up".to_string();
    }
    let drawn = draw(&state, 80, 24);
    assert_eq!(drawn[0], "bots · 4 bots · index 12s ago");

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

/// A failed status read keeps the last count and draws the failure line.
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
    assert!(drawn[0].contains("3 bots"), "{}", drawn[0]);
    assert!(drawn[0].ends_with("status failed"), "{}", drawn[0]);
    assert_eq!(drawn[21], "bots: index locked");
}

/// The status row draws the first stderr line only.
#[test]
fn status_row_draws_first_stderr_line() {
    let mut state = shell(80, 24);
    state.last_error = Some(StatusLine {
        source: Source::Read(Surface::Inbox),
        text: "bots: index locked\nsecond line".to_string(),
    });
    let drawn = draw(&state, 80, 24);
    assert_eq!(drawn[21], "bots: index locked");
}

/// The status row is blank while no failure is recorded.
#[test]
fn status_row_is_blank_without_error() {
    let drawn = draw(&shell(80, 24), 80, 24);
    assert_eq!(drawn[21], "");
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
    assert_eq!(drawn[21], "bots: bad?[2Jvalue");
    for row in &drawn {
        assert!(!row.contains('\u{1b}'), "{row:?}");
    }
}

/// The status row names the working count and the age of the read it came from.
#[test]
fn ui_29_the_status_row_names_the_working_count_and_the_read_age() {
    let read_at = at("2026-11-25T21:14:04.000Z");
    let mut state = shell(80, 24);
    state.now = read_at + 38_000;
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

    let buffer = drawn_buffer(&state, 80, 24);
    let row: String = (0..80).map(|x| buffer[(x, 21)].symbol()).collect();
    assert_eq!(row.trim(), "2 working \u{b7} read 38s ago");
    assert_eq!(buffer[(0, 21)].fg, theme.colors().text);

    state.last_error = Some(StatusLine {
        source: Source::Read(Surface::Activity),
        text: "bots: activity failed".to_string(),
    });
    let buffer = drawn_buffer(&state, 80, 24);
    let row: String = (0..80).map(|x| buffer[(x, 21)].symbol()).collect();
    assert_eq!(row.trim(), "bots: activity failed");
    assert_eq!(buffer[(0, 21)].fg, theme.colors().error);

    state.last_error = None;
    state.activity.last_ok_at = None;
    let drawn = draw(&state, 80, 24);
    assert_eq!(drawn[21], "");
}

/// The palette lists one row per bound label, and every entry scrolls into the panel.
#[test]
fn palette_lists_every_binding() {
    // The inbox is the one tab where every entry runs, so the whole table is listed there.
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    press(&mut state, Key::Ctrl('p'));
    let entries = keys::palette_entries();
    let mut labels: Vec<&str> = Vec::new();
    for entry in &entries {
        assert!(
            !labels.contains(&entry.label),
            "two rows share the label {:?}",
            entry.label
        );
        labels.push(entry.label);
    }
    assert_eq!(keys::palette_filtered("").len(), entries.len());
    for entry in &entries {
        let drawn = draw(&state, 80, 24);
        let panel = drawn[3..=19].join("\n");
        assert!(
            panel.contains(entry.label),
            "the palette does not draw {:?}:\n{panel}",
            entry.label
        );
        press(&mut state, Key::Down);
    }
}

/// Typing narrows the palette to the labels that match, and the footer names the palette keys.
#[test]
fn palette_filters_as_the_operator_types() {
    let mut state = shell(80, 24);
    press(&mut state, Key::Ctrl('p'));
    press(&mut state, Key::Char('e'));
    press(&mut state, Key::Char('x'));
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(palette.filter, "ex");
    assert_eq!(state.active_tab, Tab::Activity);

    let drawn = draw(&state, 80, 24);
    let panel = drawn[3..=19].join("\n");
    assert!(panel.contains("Ctrl+C exit"), "{panel}");
    assert!(panel.contains("Ctrl+D exit"), "{panel}");
    assert!(!panel.contains("[ ] cycle"), "{panel}");
    assert!(!panel.contains("Alt+1..4 tabs"), "{panel}");
    assert_eq!(
        drawn[22],
        "↑↓ select · type to filter · Bksp delete · Enter select · Esc close"
    );
    assert_eq!(drawn[23], "Ctrl+C close · Ctrl+D exit");

    press(&mut state, Key::Char(']'));
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(state.active_tab, Tab::Activity);
    assert_eq!(palette.filter, "ex]");
}

/// Enter runs the first row bound where the palette opened, and a row bound elsewhere runs nothing.
#[test]
fn palette_enter_runs_the_selected_action() {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    press(&mut state, Key::Ctrl('p'));
    for c in ['t', 'a', 'b', 's'] {
        press(&mut state, Key::Char(c));
    }
    press(&mut state, Key::Enter);
    assert!(state.palette.is_none());
    assert_eq!(state.active_tab, Tab::Activity);

    let mut state = shell(80, 24);
    press(&mut state, Key::Ctrl('p'));
    press(&mut state, Key::Char('e'));
    press(&mut state, Key::Char('x'));
    press(&mut state, Key::Down);
    let effects = press(&mut state, Key::Enter);
    assert_eq!(effects, vec![Effect::Quit { code: 0 }]);

    // A row bound in another context, so the palette finds nothing to run here.
    const ELSEWHERE: &[Row] = &[Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Down),
        when: &[],
        action: Action::MoveDown,
        label: "down move",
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

/// Esc closes the palette and leaves the context it opened from live.
#[test]
fn palette_esc_closes() {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    press(&mut state, Key::Ctrl('p'));
    let effects = press(&mut state, Key::Esc);
    assert!(effects.is_empty());
    assert!(state.palette.is_none());
    assert_eq!(state.active_tab, Tab::Inbox);
    press(&mut state, Key::Alt('1'));
    assert_eq!(state.active_tab, Tab::Activity);

    press(&mut state, Key::Char('?'));
    assert!(state.palette.is_some());
    let effects = press(&mut state, Key::Ctrl('c'));
    assert!(state.palette.is_none());
    assert!(!effects
        .iter()
        .any(|effect| matches!(effect, Effect::Quit { .. })));
}

/// The palette lists only the entries that run where it was opened, and names a filter that matches nothing.
#[test]
fn ui_08_the_palette_lists_what_runs_here_and_names_a_miss() {
    let mut state = shell(80, 24);
    press(&mut state, Key::Ctrl('p'));
    let listed = bots_tui::state::palette_listed(&state);
    assert!(
        !listed.iter().any(|row| row.label == "Enter open"),
        "the Activity palette lists a row that does not run there"
    );
    let drawn = draw(&state, 80, 24).join("\n");
    assert!(
        !drawn.contains("Enter open"),
        "the Activity palette draws a row that does not run there:\n{drawn}"
    );

    let mut inbox = State {
        active_tab: Tab::Inbox,
        ..shell(80, 24)
    };
    press(&mut inbox, Key::Ctrl('p'));
    let listed = bots_tui::state::palette_listed(&inbox);
    assert!(
        listed.iter().any(|row| row.label == "Enter open"),
        "the Inbox palette drops a row that runs there"
    );

    for c in ['z', 'z', 'z'] {
        press(&mut state, Key::Char(c));
    }
    let drawn = draw(&state, 80, 24).join("\n");
    assert!(
        drawn.contains("Nothing matches zzz."),
        "the palette does not name a filter that matches nothing:\n{drawn}"
    );
}

/// The palette fills the body, and its top border carries the armed position out of the matches.
#[test]
fn ui_23_the_palette_fills_the_body_and_counts_the_position() {
    // The tab whose palette lists the most entries, so the drawn window has to hold them all.
    let mut widest: Option<(Tab, usize)> = None;
    for tab in [Tab::Activity, Tab::Inbox, Tab::Routines, Tab::Chat] {
        let mut state = State {
            active_tab: tab,
            ..shell(80, 24)
        };
        press(&mut state, Key::Ctrl('p'));
        let count = bots_tui::state::palette_listed(&state).len();
        if widest.is_none_or(|(_, most)| count > most) {
            widest = Some((tab, count));
        }
    }
    let (tab, matches) = widest.expect("a tab lists the palette");
    assert_eq!(matches, 8, "the {tab:?} palette lists {matches} entries");

    let mut state = State {
        active_tab: tab,
        ..shell(80, 24)
    };
    press(&mut state, Key::Ctrl('p'));
    let listed: Vec<&str> = bots_tui::state::palette_listed(&state)
        .iter()
        .map(|row| row.label)
        .collect();
    let drawn = draw(&state, 80, 24);
    let top = drawn
        .iter()
        .position(|row| row.contains('\u{250c}'))
        .expect("the panel draws a top border");
    let bottom = drawn
        .iter()
        .position(|row| row.contains('\u{2514}'))
        .expect("the panel draws a bottom border");
    let position = format!(" 1 of {matches} ");
    assert!(
        drawn[top].contains(position.as_str()),
        "the top border does not carry the position: {}",
        drawn[top]
    );
    let entries = drawn[top + 1..bottom]
        .iter()
        .filter(|row| listed.iter().any(|label| row.contains(label)))
        .count();
    assert!(
        entries > 4,
        "the panel draws {entries} entry rows, not more than 4:\n{}",
        drawn[top..=bottom].join("\n")
    );

    for c in ['z', 'z', 'z'] {
        press(&mut state, Key::Char(c));
    }
    let drawn = draw(&state, 80, 24);
    let top = drawn
        .iter()
        .position(|row| row.contains('\u{250c}'))
        .expect("the panel draws a top border");
    assert!(
        drawn[top].contains(" 0 matches "),
        "the top border does not name the empty match: {}",
        drawn[top]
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
