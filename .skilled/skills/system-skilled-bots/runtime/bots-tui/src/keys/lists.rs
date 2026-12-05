// ───────────────────────────────────────────────────────────────────
// MODULE: List Rows
// ───────────────────────────────────────────────────────────────────

//! The bindings of the list panes.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use super::{Action, Context, ExitKey, FooterLine, Key, KeyMatch, Row, When};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The panes' rows: the list moves on every data pane, Enter opens an item on the inbox only, and the
/// detail of a list row opens over the body and closes again.
pub const LIST_ROWS: &[Row] = &[
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Up),
        when: &[],
        action: Action::MoveUp,
        label: "↑↓ jk select",
        description: "Select the row above or below in the list",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Down),
        when: &[],
        action: Action::MoveDown,
        label: "↑↓ jk select",
        description: "Select the row above or below in the list",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Char('k')),
        when: &[],
        action: Action::MoveUp,
        label: "↑↓ jk select",
        description: "Select the row above or below in the list",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Char('j')),
        when: &[],
        action: Action::MoveDown,
        label: "↑↓ jk select",
        description: "Select the row above or below in the list",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::PageUp),
        when: &[],
        action: Action::PageUp,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::PageDown),
        when: &[],
        action: Action::PageDown,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::InboxTab],
        action: Action::OpenItem,
        label: "Enter open",
        description: "Open the selected row",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::NeedsYouRow],
        action: Action::Drill,
        label: "Enter answer",
        description: "Open the question the selected row waits on",
        line: FooterLine::One,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Enter),
        when: &[],
        action: Action::Drill,
        label: "Enter open",
        description: "Open the selected row",
        line: FooterLine::Help,
    },
    Row {
        context: Context::List,
        key: KeyMatch::Exact(Key::Char('d')),
        when: &[When::NoDetailColumn],
        action: Action::OpenDetail,
        label: "d detail",
        description: "Open the selected row's detail over the list",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Detail,
        key: KeyMatch::Exact(Key::Char('d')),
        when: &[],
        action: Action::CloseDetail,
        label: "d/Esc close",
        description: "Close the detail and return to the list",
        line: FooterLine::One,
    },
    Row {
        context: Context::Detail,
        key: KeyMatch::Exact(Key::Esc),
        when: &[],
        action: Action::CloseDetail,
        label: "d/Esc close",
        description: "Close the detail and return to the list",
        line: FooterLine::One,
    },
    Row {
        context: Context::Detail,
        key: KeyMatch::Exact(Key::Ctrl('l')),
        when: &[],
        action: Action::Redraw,
        label: "Ctrl+L redraw",
        description: "Clear the terminal and draw the whole screen again",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Detail,
        key: KeyMatch::Exact(Key::Ctrl('z')),
        when: &[],
        action: Action::Suspend,
        label: "Ctrl+Z suspend",
        description: "Suspend the screen to the shell, fg brings it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Detail,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlD),
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
];
