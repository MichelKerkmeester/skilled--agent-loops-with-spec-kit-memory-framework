// ───────────────────────────────────────────────────────────────────
// MODULE: Health Rows
// ───────────────────────────────────────────────────────────────────

//! The bindings of the health page.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use super::{Action, Context, ExitKey, FooterLine, Key, KeyMatch, Row};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The health page's rows: the scroll it shares with the help panel, its ways out, and the three
/// keys every context keeps. No key on the page writes, because the page only reads.
pub const HEALTH_ROWS: &[Row] = &[
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::Up),
        when: &[],
        action: Action::HelpUp,
        label: "↑↓ scroll",
        description: "Scroll the text one row up or down",
        line: FooterLine::One,
    },
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::Down),
        when: &[],
        action: Action::HelpDown,
        label: "↑↓ scroll",
        description: "Scroll the text one row up or down",
        line: FooterLine::One,
    },
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::PageUp),
        when: &[],
        action: Action::HelpPageUp,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::PageDown),
        when: &[],
        action: Action::HelpPageDown,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::Esc),
        when: &[],
        action: Action::Close,
        label: "Esc/Alt+S close",
        description: "Close the health page",
        line: FooterLine::One,
    },
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::Alt('s')),
        when: &[],
        action: Action::Close,
        label: "Esc/Alt+S close",
        description: "Close the health page",
        line: FooterLine::One,
    },
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::Ctrl('c')),
        when: &[],
        action: Action::Close,
        label: "Ctrl+C close",
        description: "Close the open panel or prompt",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::Ctrl('l')),
        when: &[],
        action: Action::Redraw,
        label: "Ctrl+L redraw",
        description: "Clear the terminal and draw the whole screen again",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::Ctrl('z')),
        when: &[],
        action: Action::Suspend,
        label: "Ctrl+Z suspend",
        description: "Suspend the screen to the shell, fg brings it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Health,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlD),
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
];
