// ───────────────────────────────────────────────────────────────────
// MODULE: Theme Rows
// ───────────────────────────────────────────────────────────────────

//! The bindings of the theme list.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use super::{Action, Context, ExitKey, FooterLine, Key, KeyMatch, Row};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The theme list's rows: the cursor that previews, the two ways out and the three keys every
/// context keeps.
pub const THEME_ROWS: &[Row] = &[
    Row {
        context: Context::Themes,
        key: KeyMatch::Exact(Key::Up),
        when: &[],
        action: Action::ThemeUp,
        label: "↑↓ preview",
        description: "Move the cursor and preview that theme",
        line: FooterLine::One,
    },
    Row {
        context: Context::Themes,
        key: KeyMatch::Exact(Key::Down),
        when: &[],
        action: Action::ThemeDown,
        label: "↑↓ preview",
        description: "Move the cursor and preview that theme",
        line: FooterLine::One,
    },
    Row {
        context: Context::Themes,
        key: KeyMatch::Exact(Key::Enter),
        when: &[],
        action: Action::ThemeKeep,
        label: "Enter keep",
        description: "Keep the previewed theme",
        line: FooterLine::One,
    },
    Row {
        context: Context::Themes,
        key: KeyMatch::Exact(Key::Esc),
        when: &[],
        action: Action::ThemeRestore,
        label: "Esc restore",
        description: "Put back the theme the list opened on",
        line: FooterLine::One,
    },
    Row {
        context: Context::Themes,
        key: KeyMatch::Exact(Key::Ctrl('l')),
        when: &[],
        action: Action::Redraw,
        label: "Ctrl+L redraw",
        description: "Clear the terminal and draw the whole screen again",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Themes,
        key: KeyMatch::Exact(Key::Ctrl('z')),
        when: &[],
        action: Action::Suspend,
        label: "Ctrl+Z suspend",
        description: "Suspend the screen to the shell, fg brings it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Themes,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlD),
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
];
