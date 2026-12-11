// ───────────────────────────────────────────────────────────────────
// MODULE: Key Table Tests
// ───────────────────────────────────────────────────────────────────

//! The key table's tests: precedence, conditions, labels and the palette.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use super::*;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

const STACK_ROWS: &[Row] = &[
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('q')),
        when: &[],
        action: Action::Quit,
        label: "q quit",
        description: "Test row",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Down),
        when: &[],
        action: Action::MoveDown,
        label: "down move",
        description: "Test row",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Down),
        when: &[],
        action: Action::NextTab,
        label: "down next",
        description: "Test row",
        line: FooterLine::One,
    },
];

const DIGIT_ROWS: &[Row] = &[Row {
    context: Context::Overlay,
    key: KeyMatch::Digit,
    when: &[When::Options],
    action: Action::Pick(0),
    label: "1-9 pick",
    description: "Pick the reply with that number",
    line: FooterLine::Two,
}];

const PRINTABLE_ROWS: &[Row] = &[Row {
    context: Context::Palette,
    key: KeyMatch::Printable,
    when: &[],
    action: Action::PaletteType(' '),
    label: "type filter",
    description: "Test row",
    line: FooterLine::One,
}];

const GATED_ROWS: &[Row] = &[Row {
    context: Context::Overlay,
    key: KeyMatch::Exact(Key::Char('y')),
    when: &[
        When::NoOptions,
        When::NotTyping,
        When::NotGone,
        When::NotSending,
    ],
    action: Action::ApproveOnce,
    label: "y approve once",
    description: "Approve this one request",
    line: FooterLine::Two,
}];

const PALETTE_ROWS: &[Row] = &[
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('x')),
        when: &[],
        action: Action::Quit,
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('q')),
        when: &[],
        action: Action::Quit,
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Up),
        when: &[],
        action: Action::MoveUp,
        label: "↑↓ select",
        description: "Select the entry above or below in the menu",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Esc),
        when: &[],
        action: Action::Close,
        label: "Esc close",
        description: "Close the open panel or prompt",
        line: FooterLine::One,
    },
];

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[test]
fn resolve_walks_the_context_stack() {
    let cond = Cond::default();
    assert_eq!(
        resolve_in(
            STACK_ROWS.iter(),
            &[Context::Inbox, Context::List],
            &Key::Down,
            &cond
        ),
        Some(Action::MoveDown)
    );
    assert_eq!(
        resolve_in(
            STACK_ROWS.iter(),
            &[Context::Main, Context::List],
            &Key::Down,
            &cond
        ),
        Some(Action::NextTab)
    );
    assert_eq!(
        resolve_in(STACK_ROWS.iter(), &[Context::Inbox], &Key::Down, &cond),
        None
    );
    assert_eq!(
        resolve_in(STACK_ROWS.iter(), &[Context::Main], &Key::Char('x'), &cond),
        None
    );
}

#[test]
fn digit_row_returns_the_pressed_digit() {
    let open = Cond {
        has_options: true,
        ..Cond::default()
    };
    let closed = Cond::default();
    let stack = [Context::Overlay];
    assert_eq!(
        resolve_in(DIGIT_ROWS.iter(), &stack, &Key::Char('3'), &open),
        Some(Action::Pick(3))
    );
    assert_eq!(
        resolve_in(DIGIT_ROWS.iter(), &stack, &Key::Char('9'), &open),
        Some(Action::Pick(9))
    );
    assert_eq!(
        resolve_in(DIGIT_ROWS.iter(), &stack, &Key::Char('0'), &open),
        None
    );
    assert_eq!(
        resolve_in(DIGIT_ROWS.iter(), &stack, &Key::Char('3'), &closed),
        None
    );
}

#[test]
fn printable_row_returns_the_pressed_char() {
    let cond = Cond::default();
    let stack = [Context::Palette];
    assert_eq!(
        resolve_in(PRINTABLE_ROWS.iter(), &stack, &Key::Char('k'), &cond),
        Some(Action::PaletteType('k'))
    );
    assert_eq!(
        resolve_in(PRINTABLE_ROWS.iter(), &stack, &Key::Char('\u{7}'), &cond),
        None
    );
}

#[test]
fn when_conditions_gate_a_row() {
    let stack = [Context::Overlay];
    let key = Key::Char('y');
    assert_eq!(
        resolve_in(GATED_ROWS.iter(), &stack, &key, &Cond::default()),
        Some(Action::ApproveOnce)
    );
    let blocked = [
        Cond {
            has_options: true,
            ..Cond::default()
        },
        Cond {
            typing: true,
            ..Cond::default()
        },
        Cond {
            gone: true,
            ..Cond::default()
        },
        Cond {
            sending: true,
            ..Cond::default()
        },
    ];
    for cond in blocked {
        assert_eq!(resolve_in(GATED_ROWS.iter(), &stack, &key, &cond), None);
    }
}

#[test]
fn palette_lists_one_row_per_label() {
    let entries = palette_entries_in(PALETTE_ROWS.iter());
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].label, "Ctrl+D exit");
    assert_eq!(entries[1].label, "↑↓ select");
}

/// The palette filter keeps the matching labels in table order and ignores case.
#[test]
fn palette_filter_keeps_matching_labels() {
    let labels = |filter: &str| -> Vec<&'static str> {
        palette_filtered(filter)
            .into_iter()
            .map(|row| row.label)
            .collect()
    };
    assert_eq!(
        labels("ex"),
        ["Ctrl+C exit", "Ctrl+D exit", "Alt+N next waiting"]
    );
    assert_eq!(
        labels("EX"),
        ["Ctrl+C exit", "Ctrl+D exit", "Alt+N next waiting"]
    );
    assert_eq!(palette_filtered("").len(), palette_entries().len());
    assert_eq!(labels("tabs"), ["Alt+1..4 tabs"]);
    assert!(palette_filtered("zzz").is_empty());
}

/// Enter runs the first row in table order that is bound where the palette was opened.
#[test]
fn palette_action_takes_the_first_bound_row() {
    let cond = Cond::default();
    assert_eq!(
        palette_action("Alt+1..4 tabs", &[Context::Inbox, Context::List], &cond),
        Some(Action::SelectTab(Tab::Activity))
    );
    assert_eq!(
        palette_action("Alt+1..4 tabs", &[Context::Main], &cond),
        Some(Action::SelectTab(Tab::Activity))
    );
    const LIST_ONLY: &[Row] = &[Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Down),
        when: &[],
        action: Action::MoveDown,
        label: "down move",
        description: "Test row",
        line: FooterLine::One,
    }];
    assert_eq!(
        palette_action_in(LIST_ONLY.iter(), "down move", &[Context::Main], &cond),
        None
    );
    assert_eq!(
        palette_action_in(
            LIST_ONLY.iter(),
            "down move",
            &[Context::Main, Context::List],
            &cond
        ),
        Some(Action::MoveDown)
    );
}

/// A row holds only when every condition it carries holds, and a row with none always holds.
#[test]
fn row_holds_reads_the_conditions() {
    let gated = Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('i')),
        when: &[When::InboxTab],
        action: Action::OpenItem,
        label: "i open",
        description: "Test row",
        line: FooterLine::One,
    };
    assert!(row_holds(
        &gated,
        &Cond {
            inbox_tab: true,
            ..Cond::default()
        }
    ));
    assert!(!row_holds(&gated, &Cond::default()));
    let open = Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('i')),
        when: &[],
        action: Action::OpenItem,
        label: "i open",
        description: "Test row",
        line: FooterLine::One,
    };
    assert!(row_holds(&open, &Cond::default()));
}

/// Every row carries a label, and the shell's rows stay inside the five shell contexts.
#[test]
fn every_row_has_a_label() {
    for row in rows() {
        let key = row.key;
        assert!(!row.label.is_empty(), "row {key:?} has no label");
    }
    for row in SHELL_ROWS {
        let context = row.context;
        let key = row.key;
        assert!(
            matches!(
                context,
                Context::Main
                    | Context::Inbox
                    | Context::Palette
                    | Context::TooSmall
                    | Context::Help
            ),
            "shell row {key:?} sits in {context:?}"
        );
    }
    assert_eq!(SHELL_ROWS.len(), 68);
}

/// Alt plus a digit selects the tab that digit numbers, on the main and the inbox stacks.
#[test]
fn alt_2_selects_inbox() {
    let cond = Cond::default();
    let stacks: [&[Context]; 2] = [
        &[Context::Main, Context::List],
        &[Context::Inbox, Context::List],
    ];
    for stack in stacks {
        assert_eq!(
            resolve(stack, &Key::Alt('2'), &cond),
            Some(Action::SelectTab(Tab::Inbox))
        );
        assert_eq!(
            resolve(stack, &Key::Alt('1'), &cond),
            Some(Action::SelectTab(Tab::Activity))
        );
        assert_eq!(
            resolve(stack, &Key::Alt('3'), &cond),
            Some(Action::SelectTab(Tab::Routines))
        );
        assert_eq!(
            resolve(stack, &Key::Alt('4'), &cond),
            Some(Action::SelectTab(Tab::Chat))
        );
    }
}

/// The right bracket moves to the next tab on the main and the inbox stacks.
#[test]
fn bracket_right_cycles_forward() {
    let cond = Cond::default();
    assert_eq!(
        resolve(&[Context::Main, Context::List], &Key::Char(']'), &cond),
        Some(Action::NextTab)
    );
    assert_eq!(
        resolve(&[Context::Inbox, Context::List], &Key::Char(']'), &cond),
        Some(Action::NextTab)
    );
}

/// The left bracket moves to the previous tab on the main and the inbox stacks.
#[test]
fn bracket_left_cycles_back() {
    let cond = Cond::default();
    assert_eq!(
        resolve(&[Context::Main, Context::List], &Key::Char('['), &cond),
        Some(Action::PrevTab)
    );
    assert_eq!(
        resolve(&[Context::Inbox, Context::List], &Key::Char('['), &cond),
        Some(Action::PrevTab)
    );
}

/// Ctrl+P opens the palette from the main, the inbox and the chat stacks, and the question mark opens help there.
#[test]
fn ctrl_p_opens_palette_and_question_mark_opens_help() {
    let cond = Cond::default();
    let stacks: [&[Context]; 3] = [
        &[Context::Main, Context::List],
        &[Context::Inbox, Context::List],
        &[Context::Main],
    ];
    for stack in stacks {
        assert_eq!(
            resolve(stack, &Key::Ctrl('p'), &cond),
            Some(Action::OpenPalette)
        );
        assert_eq!(
            resolve(stack, &Key::Char('?'), &cond),
            Some(Action::OpenHelp)
        );
    }
}

/// Ctrl+D asks to leave from every context the shell binds, and only the too-small screen leaves on one press.
#[test]
fn ctrl_d_quits() {
    let cond = Cond::default();
    let stacks: [&[Context]; 4] = [
        &[Context::Main],
        &[Context::Main, Context::List],
        &[Context::Inbox, Context::List],
        &[Context::Palette],
    ];
    for stack in stacks {
        assert_eq!(
            resolve(stack, &Key::Ctrl('d'), &cond),
            Some(Action::Exit(ExitKey::CtrlD))
        );
    }
    assert_eq!(
        resolve(&[Context::TooSmall], &Key::Ctrl('d'), &cond),
        Some(Action::Quit)
    );
}

/// Ctrl+C asks to leave outside the palette, closes the palette, and is unbound on the too-small screen.
#[test]
fn ctrl_c_quits_and_emits_no_answer() {
    let cond = Cond::default();
    assert_eq!(
        resolve(&[Context::Main, Context::List], &Key::Ctrl('c'), &cond),
        Some(Action::Exit(ExitKey::CtrlC))
    );
    assert_eq!(
        resolve(&[Context::Inbox, Context::List], &Key::Ctrl('c'), &cond),
        Some(Action::Exit(ExitKey::CtrlC))
    );
    assert_eq!(
        resolve(&[Context::Palette], &Key::Ctrl('c'), &cond),
        Some(Action::Close)
    );
    assert_eq!(resolve(&[Context::TooSmall], &Key::Ctrl('c'), &cond), None);

    // A 0x0 size is the too-small context, where Ctrl+C is unbound, so the size is set here.
    let mut state = crate::state::State {
        size: crate::state::Size { cols: 80, rows: 24 },
        ..crate::state::State::default()
    };
    let effects = crate::update::update(&mut state, crate::state::Msg::Key(Key::Ctrl('c')));
    assert!(effects.is_empty());
    let effects = crate::update::update(&mut state, crate::state::Msg::Key(Key::Ctrl('c')));
    assert_eq!(effects, vec![crate::state::Effect::Quit { code: 0 }]);
    assert!(!effects
        .iter()
        .any(|effect| matches!(effect, crate::state::Effect::Answer { .. })));
}

/// Typing in the palette filters the list, so a key that binds outside it never fires while the filter is open.
#[test]
fn palette_filter_pauses_shortcuts() {
    // A 0x0 size is the too-small context, where only Ctrl+D is bound, so the size is set here.
    let mut state = crate::state::State {
        size: crate::state::Size { cols: 80, rows: 24 },
        ..crate::state::State::default()
    };
    crate::update::update(&mut state, crate::state::Msg::Key(Key::Ctrl('p')));
    for c in ['e', 'x', ']', '[', '?'] {
        crate::update::update(&mut state, crate::state::Msg::Key(Key::Char(c)));
    }
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(palette.filter, "ex][?");
    assert_eq!(state.active_tab, Tab::Activity);
    assert_eq!(
        resolve(&[Context::Palette], &Key::Char(']'), &Cond::default()),
        Some(Action::PaletteType(']'))
    );

    crate::update::update(&mut state, crate::state::Msg::Key(Key::Backspace));
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(palette.filter, "ex][");
}

/// The palette's arrows move the selection, stop at both ends and keep the selection inside the drawn window.
#[test]
fn palette_up_and_down_move_the_selection() {
    // A 0x0 size is the too-small context, where only Ctrl+D is bound, so the size is set here.
    let mut state = crate::state::State {
        size: crate::state::Size { cols: 80, rows: 24 },
        active_tab: Tab::Routines,
        ..crate::state::State::default()
    };
    // A landed routine names the bot its six verbs act on, so the menu holds more than two entries.
    state.routines.rows = vec![crate::model::Routine {
        bot_id: crate::ids::BotId("digest".to_string()),
        ..crate::model::Routine::default()
    }];
    state.routines_view.selected = Some(crate::ids::BotId("digest".to_string()));
    crate::update::update(&mut state, crate::state::Msg::Key(Key::Ctrl('p')));
    // The six verbs, the filter command, the six keys of the Routines list, the theme key, the
    // next-waiting key and the health key.
    let count = crate::state::palette_listed(&state).len();
    assert_eq!(count, 16);

    crate::update::update(&mut state, crate::state::Msg::Key(Key::Down));
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(palette.selected, 1);

    for _ in 0..20 {
        crate::update::update(&mut state, crate::state::Msg::Key(Key::Down));
    }
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(palette.selected, count - 1);
    assert!(palette.scroll <= palette.selected);
    assert!(palette.selected < palette.scroll + crate::layout::palette::palette_visible(&state));

    crate::update::update(&mut state, crate::state::Msg::Key(Key::Up));
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(palette.selected, count - 2);

    for _ in 0..20 {
        crate::update::update(&mut state, crate::state::Msg::Key(Key::Up));
    }
    let palette = state.palette.as_ref().expect("the palette is open");
    assert_eq!(palette.selected, 0);
    assert_eq!(palette.scroll, 0);
}

/// The list keys move each pane's selection by its row key, and the footer names them where they bind.
#[test]
fn list_keys_move_the_selection() {
    use crate::ids::{ItemId, Surface};
    use crate::model::InboxItem;
    use crate::state::{Msg, Payload, Read, Size, State};
    use crate::update::reads::on_fetched;
    use crate::update::update;

    let mut state = State {
        size: Size { cols: 80, rows: 24 },
        active_tab: Tab::Inbox,
        ..State::default()
    };
    state.inbox.generation = 1;
    let items: Vec<InboxItem> = (0..40)
        .map(|n| InboxItem {
            id: ItemId(format!("i{n}")),
            ..InboxItem::default()
        })
        .collect();
    on_fetched(
        &mut state,
        Surface::Inbox,
        1,
        Ok(Read {
            payload: Payload::Inbox(items),
            warning: None,
        }),
    );
    assert_eq!(state.inbox_view.selected, Some(ItemId("i0".to_string())));
    assert_eq!(state.inbox_view.anchor, 0);

    update(&mut state, Msg::Key(Key::Down));
    assert_eq!(state.inbox_view.selected, Some(ItemId("i1".to_string())));
    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(state.inbox_view.selected, Some(ItemId("i0".to_string())));
    update(&mut state, Msg::Key(Key::Up));
    assert_eq!(state.inbox_view.selected, Some(ItemId("i0".to_string())));

    update(&mut state, Msg::Key(Key::PageDown));
    assert_eq!(state.inbox_view.selected, Some(ItemId("i20".to_string())));
    // The scroll is the first display line the pane draws: a heading and two lines an item, with
    // the caption on the pane's rule, so `i20` and the bot line under it end the window.
    assert_eq!(state.inbox_view.scroll, 23);
    update(&mut state, Msg::Key(Key::PageDown));
    assert_eq!(state.inbox_view.selected, Some(ItemId("i39".to_string())));
    update(&mut state, Msg::Key(Key::PageUp));
    assert_eq!(state.inbox_view.selected, Some(ItemId("i19".to_string())));

    assert_eq!(
        resolve(
            &[Context::Inbox, Context::List],
            &Key::Enter,
            &Cond {
                inbox_tab: true,
                ..Cond::default()
            }
        ),
        Some(Action::OpenItem)
    );
    assert_eq!(
        resolve(
            &[Context::Main, Context::List],
            &Key::Enter,
            &Cond::default()
        ),
        Some(Action::Drill)
    );

    assert_eq!(
        crate::components::footer_keys::labels(&state, FooterLine::One),
        ["Enter open", "Alt+1..4 tabs", "↑↓ select"]
    );

    state.active_tab = Tab::Activity;
    assert_eq!(
        crate::components::footer_keys::labels(&state, FooterLine::One),
        ["Alt+1..4 tabs", "↑↓ select"]
    );

    state.active_tab = Tab::Routines;
    assert_eq!(
        crate::components::footer_keys::labels(&state, FooterLine::One),
        ["Alt+1..4 tabs", "↑↓ select"]
    );

    state.active_tab = Tab::Chat;
    assert_eq!(
        crate::components::footer_keys::labels(&state, FooterLine::One),
        ["Alt+1..4 tabs", "↑↓ scroll", "Enter type"]
    );

    let before = (
        state.activity_view.clone(),
        state.inbox_view.clone(),
        state.routines_view.clone(),
    );
    update(&mut state, Msg::Key(Key::Down));
    assert_eq!(
        (
            state.activity_view.clone(),
            state.inbox_view.clone(),
            state.routines_view.clone()
        ),
        before
    );
}

/// Every overlay row binds in the overlay context and carries a label the footer can draw.
#[test]
fn overlay_bindings_carry_labels() {
    assert_eq!(OVERLAY_ROWS.len(), 32);
    for row in OVERLAY_ROWS {
        let key = row.key;
        assert_eq!(row.context, Context::Overlay, "row {key:?}");
        assert!(!row.label.is_empty(), "row {key:?} has no label");
    }
}

/// The prompt's confirm line binds Enter and Esc alone, so no letter key reaches the standing grant.
#[test]
fn ui_30_the_prompt_confirm_line_binds_only_enter_and_esc() {
    let stack = [Context::Overlay];
    let cond = Cond {
        confirming: true,
        ..Cond::default()
    };
    assert_eq!(
        resolve(&stack, &Key::Enter, &cond),
        Some(Action::GrantConfirm)
    );
    assert_eq!(resolve(&stack, &Key::Esc, &cond), Some(Action::GrantBack));
    assert_eq!(resolve(&stack, &Key::Up, &cond), None);
    assert_eq!(resolve(&stack, &Key::Down, &cond), None);
    for c in ('a'..='z').chain('A'..='Z').chain('1'..='9') {
        assert_eq!(resolve(&stack, &Key::Char(c), &cond), None, "key {c}");
    }
    assert_eq!(
        resolve(&stack, &Key::PageDown, &cond),
        Some(Action::PageDown)
    );
    assert_eq!(resolve(&stack, &Key::Ctrl('c'), &cond), Some(Action::Close));
}

/// The standing grant answers to Enter and Esc alone, so no letter key reaches it under any fact set.
#[test]
fn ui_30_no_letter_key_reaches_the_standing_grant() {
    let mut confirms = 0;
    let mut backs = 0;
    for row in rows() {
        match row.action {
            Action::GrantConfirm => {
                confirms += 1;
                assert_eq!(row.key, KeyMatch::Exact(Key::Enter));
            }
            Action::GrantBack => {
                backs += 1;
                assert_eq!(row.key, KeyMatch::Exact(Key::Esc));
            }
            _ => {}
        }
    }
    assert_eq!(confirms, 1);
    assert_eq!(backs, 1);
    let stack = [Context::Overlay];
    let facts = [
        Cond::default(),
        Cond {
            has_options: true,
            ..Cond::default()
        },
        Cond {
            confirming: true,
            ..Cond::default()
        },
    ];
    for cond in facts {
        for c in ('a'..='z').chain('A'..='Z') {
            let action = resolve(&stack, &Key::Char(c), &cond);
            assert!(
                !matches!(action, Some(Action::GrantConfirm) | Some(Action::GrantBack)),
                "key {c} reached {action:?}"
            );
        }
    }
}

/// Text mode pauses every single-key row, so a typed line may begin with a shortcut letter.
#[test]
fn text_mode_pauses_every_single_key_row() {
    let cond = Cond {
        typing: true,
        ..Cond::default()
    };
    for row in OVERLAY_ROWS {
        if matches!(row.key, KeyMatch::Exact(Key::Char(_)) | KeyMatch::Digit) {
            let key = row.key;
            assert!(!row_holds(row, &cond), "row {key:?} holds while typing");
        }
    }
    let labels: Vec<&'static str> = OVERLAY_ROWS
        .iter()
        .filter(|row| matches!(row.key, KeyMatch::Exact(_)))
        .filter(|row| row_holds(row, &cond))
        .map(|row| row.label)
        .collect();
    assert_eq!(
        labels,
        [
            "Enter send",
            "Bksp delete",
            "Esc close",
            "←→ Home End move",
            "←→ Home End move",
            "←→ Home End move",
            "←→ Home End move",
            "Ctrl+A/E line ends",
            "Ctrl+A/E line ends",
            "Ctrl+W delete word",
            "Ctrl+K delete to end",
            "Ctrl+Y put back",
            "Alt+B/F word",
            "Alt+B/F word",
            "Alt+D delete next word",
            "PgUp/PgDn page",
            "PgUp/PgDn page",
            "Ctrl+C close",
            "Ctrl+L redraw",
            "Ctrl+Z suspend",
            "Ctrl+D exit",
            "Alt+N next waiting"
        ]
    );
    for c in ['t', 'y', 'n', '1'] {
        assert_eq!(
            resolve(&[Context::Overlay], &Key::Char(c), &cond),
            Some(Action::TypeChar(c))
        );
    }
}

/// The overlay's rows follow its `Phase`: shortcuts, options, sending and gone.
#[test]
fn overlay_rows_follow_the_phase() {
    let stack = [Context::Overlay];
    let shortcut = Cond::default();
    assert_eq!(
        resolve(&stack, &Key::Char('t'), &shortcut),
        Some(Action::EnterText)
    );
    assert_eq!(
        resolve(&stack, &Key::Char('n'), &shortcut),
        Some(Action::Deny)
    );
    assert_eq!(
        resolve(&stack, &Key::Char('y'), &shortcut),
        Some(Action::ApproveOnce)
    );
    assert_eq!(
        resolve(&stack, &Key::Char('1'), &shortcut),
        Some(Action::Pick(1))
    );
    assert_eq!(
        resolve(&stack, &Key::Enter, &shortcut),
        Some(Action::PickRow)
    );
    assert_eq!(resolve(&stack, &Key::Char('x'), &shortcut), None);
    assert_eq!(resolve(&stack, &Key::Esc, &shortcut), Some(Action::Close));
    assert_eq!(
        resolve(&stack, &Key::Ctrl('c'), &shortcut),
        Some(Action::Close)
    );
    assert_eq!(
        resolve(&stack, &Key::Ctrl('d'), &shortcut),
        Some(Action::Exit(ExitKey::CtrlD))
    );

    let options = Cond {
        has_options: true,
        ..Cond::default()
    };
    assert_eq!(
        resolve(&stack, &Key::Char('3'), &options),
        Some(Action::Pick(3))
    );
    assert_eq!(
        resolve(&stack, &Key::Char('n'), &options),
        Some(Action::Deny)
    );
    assert_eq!(resolve(&stack, &Key::Char('y'), &options), None);
    assert_eq!(
        resolve(&stack, &Key::Char('t'), &options),
        Some(Action::EnterText)
    );

    for cond in [
        Cond {
            sending: true,
            ..Cond::default()
        },
        Cond {
            gone: true,
            ..Cond::default()
        },
    ] {
        for c in ['t', 'n', 'y', '1'] {
            assert_eq!(resolve(&stack, &Key::Char(c), &cond), None);
        }
        assert_eq!(resolve(&stack, &Key::Esc, &cond), Some(Action::Close));
    }
}

/// The chat rows sit between the main context's palette keys and its two quit keys, so `b bot` lands second on line two.
#[test]
fn shell_split_sits_before_the_main_quit_keys() {
    assert_eq!(SHELL_ROWS[SHELL_SPLIT].context, Context::Main);
    assert_eq!(SHELL_ROWS[SHELL_SPLIT].key, KeyMatch::Exact(Key::Ctrl('c')));
    assert_eq!(SHELL_ROWS[SHELL_SPLIT - 1].context, Context::Main);
    assert_eq!(
        SHELL_ROWS[SHELL_SPLIT - 1].key,
        KeyMatch::Exact(Key::Char('r'))
    );
}

/// The chat rows add no palette entry, so the palette's frame is the same on every tab.
#[test]
fn chat_rows_keep_their_count() {
    assert_eq!(CHAT_ROWS.len(), 64);
    assert_eq!(
        CHAT_ROWS
            .iter()
            .filter(|row| row.context == Context::Main)
            .count(),
        11
    );
    assert_eq!(
        CHAT_ROWS
            .iter()
            .filter(|row| row.context == Context::Chat)
            .count(),
        53
    );
    let listed: Vec<&'static str> = palette_entries().iter().map(|row| row.label).collect();
    let shell: Vec<&'static str> = SHELL_ROWS
        .iter()
        .chain(LIST_ROWS)
        .chain(OVERLAY_ROWS)
        .map(|row| row.label)
        .collect();
    for row in CHAT_ROWS {
        if shell.contains(&row.label) {
            continue;
        }
        assert!(
            !listed.contains(&row.label),
            "{} reached the palette",
            row.label
        );
    }
}

/// The inbox key's label is the one the key table binds to the inbox tab.
#[test]
fn the_inbox_key_reads_the_key_table() {
    assert_eq!(super::inbox_key(), "Alt+2");
}

/// A composer that types resolves against its own context alone, so the theme, health and palette
/// pages stay one key away while a line is being written.
#[test]
fn the_composer_binds_theme_health_and_palette_keys() {
    // A 0x0 size is the too-small context, where only Ctrl+D is bound, so the size is set here.
    let mut state = crate::state::State {
        size: crate::state::Size { cols: 80, rows: 24 },
        active_tab: Tab::Chat,
        ..crate::state::State::default()
    };
    state.chat_view.mode = crate::state::ChatMode::Typing;
    let stack = crate::state::context_stack(&state);
    assert_eq!(stack, vec![Context::Chat]);
    let cond = crate::state::cond(&state);
    assert!(cond.typing, "the composer is not typing");
    assert_eq!(
        resolve(&stack, &Key::Alt('t'), &cond),
        Some(Action::OpenThemes)
    );
    assert_eq!(
        resolve(&stack, &Key::Alt('s'), &cond),
        Some(Action::OpenHealth)
    );
    assert_eq!(
        resolve(&stack, &Key::Ctrl('p'), &cond),
        Some(Action::OpenPalette)
    );
}
