// ───────────────────────────────────────────────────────────────────
// MODULE: Key Table
// ───────────────────────────────────────────────────────────────────

//! The key table, its contexts and the label each row draws.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::state::Tab;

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

/// The shell's rows: the tab, palette and quit keys of the main, inbox, palette and too-small contexts.
pub const SHELL_ROWS: &[Row] = &[
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Alt('1')),
        when: &[],
        action: Action::SelectTab(Tab::Activity),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Alt('2')),
        when: &[],
        action: Action::SelectTab(Tab::Inbox),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Alt('3')),
        when: &[],
        action: Action::SelectTab(Tab::Routines),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Alt('4')),
        when: &[],
        action: Action::SelectTab(Tab::Chat),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('[')),
        when: &[],
        action: Action::PrevTab,
        label: "[ ] cycle",
        description: "Go to the previous or the next tab",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char(']')),
        when: &[],
        action: Action::NextTab,
        label: "[ ] cycle",
        description: "Go to the previous or the next tab",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Esc),
        when: &[When::DrillPending],
        action: Action::DrillBack,
        label: "Esc back",
        description: "Return to the tab and row the last Enter drilled from",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('/')),
        when: &[],
        action: Action::OpenPalette,
        label: "/ commands",
        description: "Open the command menu for the tab you are on",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Ctrl('p')),
        when: &[],
        action: Action::OpenPalette,
        label: "Ctrl+P commands",
        description: "Open the command menu for the tab you are on",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('?')),
        when: &[],
        action: Action::OpenHelp,
        label: "? help",
        description: "Open this list of keys for the tab you are on",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('r')),
        when: &[],
        action: Action::Refresh,
        label: "r refresh",
        description: "Read the tab's data again now",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Ctrl('c')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlC),
        label: "Ctrl+C exit",
        description: "Press twice to leave the screen",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Ctrl('l')),
        when: &[],
        action: Action::Redraw,
        label: "Ctrl+L redraw",
        description: "Clear the terminal and draw the whole screen again",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Alt('t')),
        when: &[],
        action: Action::OpenThemes,
        label: "Alt+T theme",
        description: "Pick a theme from a list that previews each one",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Alt('h')),
        when: &[When::ChatTab],
        action: Action::ToggleHighlight,
        label: "Alt+H highlight",
        description: "Turn code colouring in replies off or back on",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('d')),
        when: &[When::ChatTab],
        action: Action::OpenDetail,
        label: "d detail",
        description: "Open the conversation's fields in a panel under the transcript",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Ctrl('z')),
        when: &[],
        action: Action::Suspend,
        label: "Ctrl+Z suspend",
        description: "Suspend the screen to the shell, fg brings it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlD),
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Alt('1')),
        when: &[],
        action: Action::SelectTab(Tab::Activity),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat",
        line: FooterLine::One,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Alt('2')),
        when: &[],
        action: Action::SelectTab(Tab::Inbox),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat",
        line: FooterLine::One,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Alt('3')),
        when: &[],
        action: Action::SelectTab(Tab::Routines),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat",
        line: FooterLine::One,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Alt('4')),
        when: &[],
        action: Action::SelectTab(Tab::Chat),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat",
        line: FooterLine::One,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Char('[')),
        when: &[],
        action: Action::PrevTab,
        label: "[ ] cycle",
        description: "Go to the previous or the next tab",
        line: FooterLine::One,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Char(']')),
        when: &[],
        action: Action::NextTab,
        label: "[ ] cycle",
        description: "Go to the previous or the next tab",
        line: FooterLine::One,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Esc),
        when: &[When::DrillPending],
        action: Action::DrillBack,
        label: "Esc back",
        description: "Return to the tab and row the last Enter drilled from",
        line: FooterLine::One,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Char('/')),
        when: &[],
        action: Action::OpenPalette,
        label: "/ commands",
        description: "Open the command menu for the tab you are on",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Ctrl('p')),
        when: &[],
        action: Action::OpenPalette,
        label: "Ctrl+P commands",
        description: "Open the command menu for the tab you are on",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Char('?')),
        when: &[],
        action: Action::OpenHelp,
        label: "? help",
        description: "Open this list of keys for the tab you are on",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Char('r')),
        when: &[],
        action: Action::Refresh,
        label: "r refresh",
        description: "Read the tab's data again now",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Ctrl('c')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlC),
        label: "Ctrl+C exit",
        description: "Press twice to leave the screen",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Ctrl('l')),
        when: &[],
        action: Action::Redraw,
        label: "Ctrl+L redraw",
        description: "Clear the terminal and draw the whole screen again",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Ctrl('z')),
        when: &[],
        action: Action::Suspend,
        label: "Ctrl+Z suspend",
        description: "Suspend the screen to the shell, fg brings it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Inbox,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlD),
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Up),
        when: &[When::NotConfirming],
        action: Action::PaletteUp,
        label: "↑↓ select",
        description: "Select the entry above or below in the menu",
        line: FooterLine::One,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Down),
        when: &[When::NotConfirming],
        action: Action::PaletteDown,
        label: "↑↓ select",
        description: "Select the entry above or below in the menu",
        line: FooterLine::One,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Printable,
        when: &[When::NotConfirming],
        action: Action::PaletteType(' '),
        label: "type to filter",
        description: "Type to narrow the menu to matching commands",
        line: FooterLine::One,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Backspace),
        when: &[When::NotConfirming],
        action: Action::PaletteDelete,
        label: "Bksp delete",
        description: "Delete the character before the caret",
        line: FooterLine::One,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::NotConfirming],
        action: Action::PaletteRun,
        label: "Enter select",
        description: "Run the highlighted command",
        line: FooterLine::One,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Esc),
        when: &[When::NotConfirming],
        action: Action::Close,
        label: "Esc close",
        description: "Close the open panel or prompt",
        line: FooterLine::One,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::Confirming],
        action: Action::PaletteConfirm,
        label: "Enter confirm",
        description: "Run the command the confirm line names",
        line: FooterLine::One,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Esc),
        when: &[When::Confirming],
        action: Action::PaletteBack,
        label: "Esc back",
        description: "Go back one step",
        line: FooterLine::One,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Char('y')),
        when: &[When::Confirming],
        action: Action::PaletteConfirm,
        label: "y run",
        description: "Run the command the confirm line names",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Ctrl('c')),
        when: &[],
        action: Action::Close,
        label: "Ctrl+C close",
        description: "Close the open panel or prompt",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Ctrl('l')),
        when: &[],
        action: Action::Redraw,
        label: "Ctrl+L redraw",
        description: "Clear the terminal and draw the whole screen again",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Ctrl('z')),
        when: &[],
        action: Action::Suspend,
        label: "Ctrl+Z suspend",
        description: "Suspend the screen to the shell, fg brings it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Palette,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlD),
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::Up),
        when: &[],
        action: Action::HelpUp,
        label: "↑↓ scroll",
        description: "Scroll the text one row up or down",
        line: FooterLine::One,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::Down),
        when: &[],
        action: Action::HelpDown,
        label: "↑↓ scroll",
        description: "Scroll the text one row up or down",
        line: FooterLine::One,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::PageUp),
        when: &[],
        action: Action::HelpPageUp,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::One,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::PageDown),
        when: &[],
        action: Action::HelpPageDown,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::One,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::Char('?')),
        when: &[],
        action: Action::Close,
        label: "Esc/? close",
        description: "Close this list of keys",
        line: FooterLine::One,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::Esc),
        when: &[],
        action: Action::Close,
        label: "Esc/? close",
        description: "Close this list of keys",
        line: FooterLine::One,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::Ctrl('c')),
        when: &[],
        action: Action::Close,
        label: "Ctrl+C close",
        description: "Close the open panel or prompt",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::Ctrl('l')),
        when: &[],
        action: Action::Redraw,
        label: "Ctrl+L redraw",
        description: "Clear the terminal and draw the whole screen again",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::Ctrl('z')),
        when: &[],
        action: Action::Suspend,
        label: "Ctrl+Z suspend",
        description: "Suspend the screen to the shell, fg brings it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Help,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlD),
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
    Row {
        context: Context::TooSmall,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Quit,
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
];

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

/// The prompt's rows: the list keys, the typed line, the paging keys and the ways out.
pub const OVERLAY_ROWS: &[Row] = &[
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Up),
        when: &[
            When::NotTyping,
            When::NotGone,
            When::NotSending,
            When::NotConfirming,
        ],
        action: Action::MoveUp,
        label: "↑↓ move",
        description: "Move the highlight to the row above or below",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Down),
        when: &[
            When::NotTyping,
            When::NotGone,
            When::NotSending,
            When::NotConfirming,
        ],
        action: Action::MoveDown,
        label: "↑↓ move",
        description: "Move the highlight to the row above or below",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Digit,
        when: &[
            When::NotTyping,
            When::NotGone,
            When::NotSending,
            When::NotConfirming,
        ],
        action: Action::Pick(0),
        label: "1-9 pick",
        description: "Pick the reply with that number",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Char('t')),
        when: &[
            When::NotTyping,
            When::NotGone,
            When::NotSending,
            When::NotConfirming,
        ],
        action: Action::EnterText,
        label: "t type",
        description: "Type your own answer instead of a listed reply",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Char('n')),
        when: &[
            When::NotTyping,
            When::NotGone,
            When::NotSending,
            When::NotConfirming,
        ],
        action: Action::Deny,
        label: "n deny",
        description: "Deny the request",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Char('y')),
        when: &[
            When::NoOptions,
            When::NotTyping,
            When::NotGone,
            When::NotSending,
            When::NotConfirming,
        ],
        action: Action::ApproveOnce,
        label: "y approve once",
        description: "Approve this one request",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::Confirming],
        action: Action::GrantConfirm,
        label: "Enter confirm",
        description: "Run the command the confirm line names",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Esc),
        when: &[When::Confirming],
        action: Action::GrantBack,
        label: "Esc back",
        description: "Go back one step",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Printable,
        when: &[When::Typing],
        action: Action::TypeChar(' '),
        label: "type answer",
        description: "Type the answer, Enter sends it",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::Typing],
        action: Action::SendText,
        label: "Enter send",
        description: "Send the draft to the bot",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Backspace),
        when: &[When::Typing],
        action: Action::DeleteChar,
        label: "Bksp delete",
        description: "Delete the character before the caret",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Esc),
        when: &[When::NotConfirming],
        action: Action::Close,
        label: "Esc close",
        description: "Close the open panel or prompt",
        line: FooterLine::One,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Left),
        when: &[When::Typing],
        action: Action::CaretLeft,
        label: "←→ Home End move",
        description: "Move the caret by a character, or to the start or end of the line",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Right),
        when: &[When::Typing],
        action: Action::CaretRight,
        label: "←→ Home End move",
        description: "Move the caret by a character, or to the start or end of the line",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Home),
        when: &[When::Typing],
        action: Action::CaretHome,
        label: "←→ Home End move",
        description: "Move the caret by a character, or to the start or end of the line",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::End),
        when: &[When::Typing],
        action: Action::CaretEnd,
        label: "←→ Home End move",
        description: "Move the caret by a character, or to the start or end of the line",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Ctrl('a')),
        when: &[When::Typing],
        action: Action::CaretHome,
        label: "Ctrl+A/E line ends",
        description: "Move the caret to the start or the end of its line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Ctrl('e')),
        when: &[When::Typing],
        action: Action::CaretEnd,
        label: "Ctrl+A/E line ends",
        description: "Move the caret to the start or the end of its line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Ctrl('w')),
        when: &[When::Typing],
        action: Action::DeleteWordBefore,
        label: "Ctrl+W delete word",
        description: "Delete the word before the caret",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Ctrl('k')),
        when: &[When::Typing],
        action: Action::DeleteToEnd,
        label: "Ctrl+K delete to end",
        description: "Delete from the caret to the end of the line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Ctrl('y')),
        when: &[When::Typing],
        action: Action::PutBack,
        label: "Ctrl+Y put back",
        description: "Put back the text the last Ctrl+K or Ctrl+W removed",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Alt('b')),
        when: &[When::Typing],
        action: Action::WordLeft,
        label: "Alt+B/F word",
        description: "Move the caret one word back or forward",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Alt('f')),
        when: &[When::Typing],
        action: Action::WordRight,
        label: "Alt+B/F word",
        description: "Move the caret one word back or forward",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Alt('d')),
        when: &[When::Typing],
        action: Action::DeleteWordAfter,
        label: "Alt+D delete next word",
        description: "Delete the word after the caret",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Enter),
        when: &[
            When::NotTyping,
            When::NotGone,
            When::NotSending,
            When::NotConfirming,
        ],
        action: Action::PickRow,
        label: "Enter pick",
        description: "Pick the highlighted reply",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::PageUp),
        when: &[],
        action: Action::PageUp,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::PageDown),
        when: &[],
        action: Action::PageDown,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Ctrl('c')),
        when: &[],
        action: Action::Close,
        label: "Ctrl+C close",
        description: "Close the open panel or prompt",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Ctrl('l')),
        when: &[],
        action: Action::Redraw,
        label: "Ctrl+L redraw",
        description: "Clear the terminal and draw the whole screen again",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Ctrl('z')),
        when: &[],
        action: Action::Suspend,
        label: "Ctrl+Z suspend",
        description: "Suspend the screen to the shell, fg brings it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Overlay,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlD),
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
];

/// The chat pane's rows: the main context's scroll, type and picker keys, and the chat context's typing and picking keys.
pub const CHAT_ROWS: &[Row] = &[
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Up),
        when: &[When::ChatTab],
        action: Action::MoveUp,
        label: "↑↓ scroll",
        description: "Scroll the text one row up or down",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Down),
        when: &[When::ChatTab],
        action: Action::MoveDown,
        label: "↑↓ scroll",
        description: "Scroll the text one row up or down",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::PageUp),
        when: &[When::ChatTab],
        action: Action::PageUp,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::PageDown),
        when: &[When::ChatTab],
        action: Action::PageDown,
        label: "PgUp/PgDn page",
        description: "Move up or down one page",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Ctrl('f')),
        when: &[When::ChatTab],
        action: Action::TranscriptSearch,
        label: "Ctrl+F search",
        description: "Search the transcript, then n and N to step",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Ctrl('o')),
        when: &[When::ChatTab],
        action: Action::OpenViewer,
        label: "Ctrl+O transcript",
        description: "Read the whole transcript full screen",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Home),
        when: &[When::ChatTab],
        action: Action::JumpToTop,
        label: "Home End jump",
        description: "Jump to the first or the newest message",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::End),
        when: &[When::ChatTab],
        action: Action::JumpToBottom,
        label: "Home End jump",
        description: "Jump to the first or the newest message",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::ChatTab, When::NotHeld],
        action: Action::EnterText,
        label: "Enter type",
        description: "Start typing a message to the bot",
        line: FooterLine::One,
    },
    Row {
        context: Context::Main,
        key: KeyMatch::Exact(Key::Char('b')),
        when: &[When::ChatTab],
        action: Action::ChatPick,
        label: "b bot",
        description: "Choose which bot the chat talks to",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::Typing, When::AfterBackslash],
        action: Action::BackslashNewLine,
        label: "\\ Enter new line",
        description: "A backslash before Enter adds a new line to the draft instead of sending",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::Typing, When::NotSending],
        action: Action::SendText,
        label: "Enter send",
        description: "Send the draft to the bot",
        line: FooterLine::One,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::Typing, When::Sending, When::NotQueued],
        action: Action::QueueText,
        label: "Enter queue",
        description: "Hold the draft and send it when the reply to the last line is in",
        line: FooterLine::One,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('j')),
        when: &[When::Typing],
        action: Action::TypeChar('\n'),
        label: "Ctrl+J new line",
        description: "Add a new line to the draft without sending it",
        line: FooterLine::One,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Esc),
        when: &[When::Typing],
        action: Action::Close,
        label: "Esc leave",
        description: "Stop typing and keep the draft",
        line: FooterLine::One,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Alt('1')),
        when: &[When::Typing],
        action: Action::SelectTab(Tab::Activity),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat, keeping the message",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Alt('2')),
        when: &[When::Typing],
        action: Action::SelectTab(Tab::Inbox),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat, keeping the message",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Alt('3')),
        when: &[When::Typing],
        action: Action::SelectTab(Tab::Routines),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat, keeping the message",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Alt('4')),
        when: &[When::Typing],
        action: Action::SelectTab(Tab::Chat),
        label: "Alt+1..4 tabs",
        description: "Go straight to Activity, Inbox, Routines or Chat, keeping the message",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('f')),
        when: &[When::Typing],
        action: Action::TranscriptSearch,
        label: "Ctrl+F search",
        description: "Search the transcript, then n and N to step",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('r')),
        when: &[When::Typing],
        action: Action::HistorySearch,
        label: "Ctrl+R search history",
        description: "Search the lines sent before, newest first",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('o')),
        when: &[When::Typing],
        action: Action::OpenViewer,
        label: "Ctrl+O transcript",
        description: "Read the whole transcript full screen",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Char('?')),
        when: &[When::Typing, When::EmptyDraft],
        action: Action::OpenHelp,
        label: "? every key",
        description:
            "Open the list of keys while the message is empty; with text typed, ? is a letter",
        line: FooterLine::One,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Char('@')),
        when: &[When::Typing, When::WordStart],
        action: Action::OpenFileList,
        label: "@ file",
        description:
            "At a word start, open a list of the folder's files and insert the chosen path",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Printable,
        when: &[When::Typing],
        action: Action::TypeChar(' '),
        label: "type message",
        description: "Type the message to the bot",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Up),
        when: &[When::Typing],
        action: Action::ChatHistoryUp,
        label: "↑↓ history",
        description: "Recall an older or newer sent line into the draft",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Down),
        when: &[When::Typing],
        action: Action::ChatHistoryDown,
        label: "↑↓ history",
        description: "Recall an older or newer sent line into the draft",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Backspace),
        when: &[When::Typing],
        action: Action::DeleteChar,
        label: "Bksp delete",
        description: "Delete the character before the caret",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('u')),
        when: &[When::Typing],
        action: Action::ChatClear,
        label: "Ctrl+U clear",
        description: "Clear the whole draft and keep it in the history",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('s')),
        when: &[When::Typing],
        action: Action::ChatStash,
        label: "Ctrl+S stash",
        description: "Set the draft aside, and press again to bring it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('g')),
        when: &[When::Typing],
        action: Action::OpenEditor,
        label: "Ctrl+G editor",
        description: "Edit the draft in VISUAL or EDITOR and bring it back when the editor exits",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::ShiftEnter),
        when: &[When::Typing],
        action: Action::TypeChar('\n'),
        label: "Shift+Enter new line",
        description: "Add a new line to the draft without sending it",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::AltEnter),
        when: &[When::Typing],
        action: Action::TypeChar('\n'),
        label: "Alt+Enter new line",
        description: "Add a new line to the draft without sending it",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Left),
        when: &[When::Typing],
        action: Action::CaretLeft,
        label: "←→ Home End move",
        description: "Move the caret by a character, or to the start or end of the line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Right),
        when: &[When::Typing],
        action: Action::CaretRight,
        label: "←→ Home End move",
        description: "Move the caret by a character, or to the start or end of the line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Home),
        when: &[When::Typing],
        action: Action::CaretHome,
        label: "←→ Home End move",
        description: "Move the caret by a character, or to the start or end of the line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::End),
        when: &[When::Typing],
        action: Action::CaretEnd,
        label: "←→ Home End move",
        description: "Move the caret by a character, or to the start or end of the line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('a')),
        when: &[When::Typing],
        action: Action::CaretHome,
        label: "Ctrl+A/E line ends",
        description: "Move the caret to the start or the end of its line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('e')),
        when: &[When::Typing],
        action: Action::CaretEnd,
        label: "Ctrl+A/E line ends",
        description: "Move the caret to the start or the end of its line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('w')),
        when: &[When::Typing],
        action: Action::DeleteWordBefore,
        label: "Ctrl+W delete word",
        description: "Delete the word before the caret",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('k')),
        when: &[When::Typing],
        action: Action::DeleteToEnd,
        label: "Ctrl+K delete to end",
        description: "Delete from the caret to the end of the line",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('y')),
        when: &[When::Typing],
        action: Action::PutBack,
        label: "Ctrl+Y put back",
        description: "Put back the text the last Ctrl+K or Ctrl+W removed",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Alt('b')),
        when: &[When::Typing],
        action: Action::WordLeft,
        label: "Alt+B/F word",
        description: "Move the caret one word back or forward",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Alt('f')),
        when: &[When::Typing],
        action: Action::WordRight,
        label: "Alt+B/F word",
        description: "Move the caret one word back or forward",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Alt('d')),
        when: &[When::Typing],
        action: Action::DeleteWordAfter,
        label: "Alt+D delete next word",
        description: "Delete the word after the caret",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('c')),
        when: &[When::Typing],
        action: Action::Close,
        label: "Ctrl+C leave",
        description: "Stop typing and keep the draft",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Up),
        when: &[When::Picking],
        action: Action::MoveUp,
        label: "↑↓ select",
        description: "Select the entry above or below in the menu",
        line: FooterLine::One,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Down),
        when: &[When::Picking],
        action: Action::MoveDown,
        label: "↑↓ select",
        description: "Select the entry above or below in the menu",
        line: FooterLine::One,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Enter),
        when: &[When::Picking],
        action: Action::ChatChoose,
        label: "Enter choose",
        description: "Talk to the highlighted bot",
        line: FooterLine::One,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Esc),
        when: &[When::Picking],
        action: Action::Close,
        label: "Esc close",
        description: "Close the open panel or prompt",
        line: FooterLine::One,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('c')),
        when: &[When::Picking],
        action: Action::Close,
        label: "Ctrl+C close",
        description: "Close the open panel or prompt",
        line: FooterLine::Two,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('l')),
        when: &[],
        action: Action::Redraw,
        label: "Ctrl+L redraw",
        description: "Clear the terminal and draw the whole screen again",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('z')),
        when: &[],
        action: Action::Suspend,
        label: "Ctrl+Z suspend",
        description: "Suspend the screen to the shell, fg brings it back",
        line: FooterLine::Help,
    },
    Row {
        context: Context::Chat,
        key: KeyMatch::Exact(Key::Ctrl('d')),
        when: &[],
        action: Action::Exit(ExitKey::CtrlD),
        label: "Ctrl+D exit",
        description: "Press twice to leave the screen, the second press quits",
        line: FooterLine::Two,
    },
];

/// The mouse's labels while the screen captures it, which help lists in a group of their own
/// after the label of the key that selects text past the capture.
pub const MOUSE_LABELS: [&str; 6] = [
    "wheel scroll",
    "click select",
    "drag select + copy",
    "double-click word",
    "triple-click line",
    "Ctrl+Shift+C copy",
];

/// The label of the click that opens a web link: Cmd-click on macOS, Ctrl-click elsewhere.
pub const OPEN_LINK_LABEL: &str = if cfg!(target_os = "macos") {
    "Cmd-click open link"
} else {
    "Ctrl-click open link"
};

/// The native selection's description: the terminal's own selection past the capture, and the
/// flag that gives the terminal back its copy-on-select.
const NATIVE_SELECT: &str =
    "Use the terminal's own selection while the screen holds the mouse; start with --no-mouse to get the terminal's copy-on-select back";

/// What the wheel, the clicks, the in-app selection and the selection keys do, written out for
/// the help panel.
const MOUSE_HELP: [(&str, &str); 11] = [
    (
        "wheel scroll",
        "Scroll the open panel, the list or the transcript one step",
    ),
    (
        "click select",
        "Select the tab or the row under the pointer",
    ),
    (
        "drag select + copy",
        "Select text in the transcript or a panel; it is copied when you let go",
    ),
    (
        "double-click word",
        "Select the word, file path or link under the pointer and copy it",
    ),
    ("triple-click line", "Select the whole line and copy it"),
    ("Ctrl+Shift+C copy", "Copy the current selection again"),
    (
        "Cmd-click open link",
        "Open the http or https link under the pointer in the browser",
    ),
    (
        "Ctrl-click open link",
        "Open the http or https link under the pointer in the browser",
    ),
    ("Fn-drag native select", NATIVE_SELECT),
    ("Option-drag native select", NATIVE_SELECT),
    ("Shift-drag native select", NATIVE_SELECT),
];

/// The key a terminal takes to select text while a program captures the mouse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectKey {
    /// macOS Terminal: hold Fn while dragging.
    Fn,
    /// iTerm2: hold Option while dragging.
    Option,
    /// VS Code, Cursor and most other terminals: hold Shift while dragging.
    #[default]
    Shift,
}

impl SelectKey {
    /// The help label that names the key.
    pub fn label(self) -> &'static str {
        match self {
            SelectKey::Fn => "Fn-drag native select",
            SelectKey::Option => "Option-drag native select",
            SelectKey::Shift => "Shift-drag native select",
        }
    }
}

/// The SHELL_ROWS rows that come before the chat rows: the main context's tab and palette keys, ahead of its two quit keys.
const SHELL_SPLIT: usize = 11;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// Where a key row binds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Context {
    /// The main context, outside any list.
    Main,
    /// The inbox list.
    Inbox,
    /// A list on any tab.
    List,
    /// The decision or choice overlay.
    Overlay,
    /// The command menu.
    Palette,
    /// The too-small screen.
    TooSmall,
    /// The chat pane's text entry and bot picker, on the chat tab.
    Chat,
    /// The help panel, open.
    Help,
    /// The selected list row's detail, open over the body.
    Detail,
    /// The theme list, open over the body.
    Themes,
}

/// A key after the event source maps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// A plain character.
    Char(char),
    /// A character with Alt held.
    Alt(char),
    /// A character with Ctrl held.
    Ctrl(char),
    /// The Enter key.
    Enter,
    /// Enter with Shift held, which only a terminal that sends disambiguated keys reports.
    ShiftEnter,
    /// Enter with Alt held, which a terminal sends as Esc then a carriage return.
    AltEnter,
    /// The Esc key.
    Esc,
    /// The Backspace key.
    Backspace,
    /// The Up arrow.
    Up,
    /// The Down arrow.
    Down,
    /// The Left arrow.
    Left,
    /// The Right arrow.
    Right,
    /// The Home key.
    Home,
    /// The End key.
    End,
    /// The Page Up key.
    PageUp,
    /// The Page Down key.
    PageDown,
    /// Ctrl+Shift+C, which copies the in-app selection, on a terminal that tells it from Ctrl+C.
    CopySelection,
    /// Any key the screen does not bind.
    Other,
}

/// What a row matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyMatch {
    /// Exactly this key.
    Exact(Key),
    /// One of the digits 1 to 9.
    Digit,
    /// Any printable character.
    Printable,
}

/// One condition a row needs beyond its context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// The inbox tab is the active one.
    InboxTab,
    /// The open item offers no options.
    NoOptions,
    /// The open item offers options.
    Options,
    /// The overlay is not typing.
    NotTyping,
    /// The overlay is typing.
    Typing,
    /// The open item is not gone.
    NotGone,
    /// No answer is out.
    NotSending,
    /// The chat tab is the active one.
    ChatTab,
    /// The chat pane's bot picker is open.
    Picking,
    /// The character before the chat draft's caret is a backslash.
    AfterBackslash,
    /// The menu's or the prompt's confirm line is drawn.
    Confirming,
    /// No confirm line is drawn.
    NotConfirming,
    /// A drill left a tab and row that Esc returns to.
    DrillPending,
    /// The body draws no detail column beside its list.
    NoDetailColumn,
    /// The chat draft holds no text.
    EmptyDraft,
    /// The chat composer is not held by a refusal no typed line can fix.
    NotHeld,
    /// A chat send is out.
    Sending,
    /// No chat line is queued behind the send that is out.
    NotQueued,
    /// The chat draft's caret stands at a word start: the draft's start or after whitespace.
    WordStart,
}

/// The footer line a label lands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FooterLine {
    /// The first footer line.
    One,
    /// The second footer line.
    Two,
    /// Listed in help only, never drawn on a footer line.
    Help,
}

/// One row of the key map.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Where the row binds.
    pub context: Context,
    /// What it matches.
    pub key: KeyMatch,
    /// Every condition here must hold.
    pub when: &'static [When],
    /// What it does.
    pub action: Action,
    /// What the frame draws.
    pub label: &'static str,
    /// What the key does, written out for the help panel.
    pub description: &'static str,
    /// Where the footer draws it.
    pub line: FooterLine,
}

/// The two keys that leave the screen, the ones the exit hint names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitKey {
    /// Ctrl+C, the exit key of the main and inbox contexts.
    CtrlC,
    /// Ctrl+D, the exit key of every context but the too-small screen.
    CtrlD,
}

impl ExitKey {
    /// The key's name as the hint writes it.
    pub fn name(self) -> &'static str {
        match self {
            ExitKey::CtrlC => "Ctrl+C",
            ExitKey::CtrlD => "Ctrl+D",
        }
    }
}

/// What a key row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Switch to this tab.
    SelectTab(Tab),
    /// Move to the tab on the left.
    PrevTab,
    /// Move to the tab on the right.
    NextTab,
    /// Move the selection up one row.
    MoveUp,
    /// Move the selection down one row.
    MoveDown,
    /// Move the selection up one page.
    PageUp,
    /// Move the selection down one page.
    PageDown,
    /// Open the selected inbox item.
    OpenItem,
    /// Read the visible tab again now.
    Refresh,
    /// Clear the terminal and draw the whole frame again, changing no state.
    Redraw,
    /// Turn the colouring of a reply's code blocks off or back on.
    ToggleHighlight,
    /// Open the theme list.
    OpenThemes,
    /// Move the theme list's cursor up and preview that theme.
    ThemeUp,
    /// Move the theme list's cursor down and preview that theme.
    ThemeDown,
    /// Keep the previewed theme and close the list.
    ThemeKeep,
    /// Put back the theme the list opened on and close it.
    ThemeRestore,
    /// Suspend the screen to the shell.
    Suspend,
    /// Drill into the selected Activity or Routines row.
    Drill,
    /// Return to the tab and row the last drill left.
    DrillBack,
    /// Open the selected list row's detail over the body.
    OpenDetail,
    /// Close the detail and return to the list.
    CloseDetail,
    /// Open the command menu.
    OpenPalette,
    /// Open the help panel.
    OpenHelp,
    /// Scroll the help panel up one row.
    HelpUp,
    /// Scroll the help panel down one row.
    HelpDown,
    /// Scroll the help panel up one page.
    HelpPageUp,
    /// Scroll the help panel down one page.
    HelpPageDown,
    /// Move the palette selection up one entry.
    PaletteUp,
    /// Move the palette selection down one entry.
    PaletteDown,
    /// Append a character to the palette filter.
    PaletteType(char),
    /// Delete the last character of the palette filter.
    PaletteDelete,
    /// Run the selected palette entry.
    PaletteRun,
    /// Send the command the menu's confirm line names.
    PaletteConfirm,
    /// Leave the menu's confirm line for the list, sending nothing.
    PaletteBack,
    /// Close the overlay or the palette.
    Close,
    /// Start typing a line in the overlay.
    EnterText,
    /// Deny the open item.
    Deny,
    /// Approve the open item once.
    ApproveOnce,
    /// Pick the option at this position.
    Pick(u8),
    /// Pick the prompt row under the cursor.
    PickRow,
    /// Send the standing approval the prompt's confirm line names.
    GrantConfirm,
    /// Leave the prompt's confirm line for the list, sending nothing.
    GrantBack,
    /// Append a character to the typed line.
    TypeChar(char),
    /// Delete the last character of the typed line.
    DeleteChar,
    /// Move the typing caret one character left.
    CaretLeft,
    /// Move the typing caret one character right.
    CaretRight,
    /// Move the typing caret to the start of its line.
    CaretHome,
    /// Move the typing caret to the end of its line.
    CaretEnd,
    /// Jump the transcript to its newest line, which follows new messages again.
    JumpToBottom,
    /// Jump the transcript to its first message.
    JumpToTop,
    /// Open the whole transcript full screen, read-only.
    OpenViewer,
    /// Open the reverse search over the chat history.
    HistorySearch,
    /// Open the search over the Chat transcript.
    TranscriptSearch,
    /// Set the chat draft aside, bring the set-aside draft back, or swap the two.
    ChatStash,
    /// Replace the backslash before the chat caret with a line feed.
    BackslashNewLine,
    /// Move the typing caret to the start of the word before it.
    WordLeft,
    /// Move the typing caret to the end of the word after it.
    WordRight,
    /// Delete the word before the typing caret and keep it for the put back.
    DeleteWordBefore,
    /// Delete the word after the typing caret.
    DeleteWordAfter,
    /// Delete from the typing caret to the end of its line and keep it for the put back.
    DeleteToEnd,
    /// Insert the text the last kept delete removed at the typing caret.
    PutBack,
    /// Send the typed line.
    SendText,
    /// Hold the typed line until the send that is out returns, then send it.
    QueueText,
    /// Open the chat draft in the operator's editor.
    OpenEditor,
    /// Type `@` and open the file list that narrows as the operator types.
    OpenFileList,
    /// Open the chat pane's bot picker.
    ChatPick,
    /// Choose the selected bot and read its conversation.
    ChatChoose,
    /// Put the previous sent line in the chat draft.
    ChatHistoryUp,
    /// Put the next sent line, or the kept draft, in the chat draft.
    ChatHistoryDown,
    /// Empty the chat draft, keeping a non-blank one as the newest history line.
    ChatClear,
    /// Press an exit key: the first press draws the hint, a second one quits.
    Exit(ExitKey),
    /// Leave the screen.
    Quit,
}

/// The facts a row's conditions read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cond {
    /// The inbox tab is the active one.
    pub inbox_tab: bool,
    /// The open item offers options.
    pub has_options: bool,
    /// The overlay is typing.
    pub typing: bool,
    /// The open item is gone.
    pub gone: bool,
    /// An answer is out.
    pub sending: bool,
    /// The chat tab is the active one.
    pub chat_tab: bool,
    /// The chat pane's bot picker is open.
    pub picking: bool,
    /// The menu's or the prompt's confirm line is drawn.
    pub confirming: bool,
    /// The chat draft is being typed and the character before its caret is a backslash.
    pub after_backslash: bool,
    /// The body draws the detail column beside its list.
    pub detail_column: bool,
    /// A drill left a tab and row that Esc returns to.
    pub drill_pending: bool,
    /// The chat draft holds no text.
    pub empty_draft: bool,
    /// The chat composer is held by a refusal no typed line can fix.
    pub held: bool,
    /// A chat line is queued behind the send that is out.
    pub queued: bool,
    /// The chat draft's caret stands at a word start.
    pub word_start: bool,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Every row of the key map, in owner order.
pub fn rows() -> impl Iterator<Item = &'static Row> {
    SHELL_ROWS[..SHELL_SPLIT]
        .iter()
        .chain(CHAT_ROWS)
        .chain(SHELL_ROWS[SHELL_SPLIT..].iter())
        .chain(LIST_ROWS)
        .chain(OVERLAY_ROWS)
        .chain(THEME_ROWS)
}

/// The first row whose context, key and conditions match.
pub fn resolve_in<'a>(
    rows: impl Iterator<Item = &'a Row>,
    stack: &[Context],
    key: &Key,
    cond: &Cond,
) -> Option<Action> {
    let table: Vec<&Row> = rows.collect();
    for context in stack {
        for row in &table {
            if row.context != *context {
                continue;
            }
            if !key_matches(row.key, key) {
                continue;
            }
            if !row.when.iter().all(|when| when_holds(*when, cond)) {
                continue;
            }
            return Some(action_for(row, key));
        }
    }
    None
}

/// The first row of the whole table whose context, key and conditions match.
pub fn resolve(stack: &[Context], key: &Key, cond: &Cond) -> Option<Action> {
    resolve_in(rows(), stack, key, cond)
}

/// The rows the palette lists, one per distinct label.
pub fn palette_entries_in<'a>(rows: impl Iterator<Item = &'a Row>) -> Vec<&'a Row> {
    let mut labels: Vec<&'static str> = Vec::new();
    let mut entries: Vec<&'a Row> = Vec::new();
    for row in rows {
        if !matches!(row.context, Context::Main | Context::Inbox | Context::List) {
            continue;
        }
        if labels.contains(&row.label) {
            continue;
        }
        labels.push(row.label);
        entries.push(row);
    }
    entries
}

/// The palette's entries, one per distinct label.
pub fn palette_entries() -> Vec<&'static Row> {
    palette_entries_in(SHELL_ROWS.iter().chain(LIST_ROWS).chain(OVERLAY_ROWS))
}

/// Whether every condition a row carries holds, so the footer draws only the rows whose conditions hold.
pub fn row_holds(row: &Row, cond: &Cond) -> bool {
    row.when.iter().all(|when| when_holds(*when, cond))
}

/// The order a footer line keeps a label in: the exit key first, the help key next, the other ways out, then the rest.
pub fn label_priority(row: &Row) -> u8 {
    match row.label {
        "Ctrl+D exit" => 1,
        "? help" => 2,
        _ => match row.action {
            Action::PaletteBack
            | Action::DrillBack
            | Action::GrantBack
            | Action::Close
            | Action::Quit
            | Action::Exit(_) => 3,
            _ => 4,
        },
    }
}

/// The palette's entries whose label contains the filter, in table order so typing narrows the list without reordering it.
pub fn palette_filtered_in<'a>(rows: impl Iterator<Item = &'a Row>, filter: &str) -> Vec<&'a Row> {
    let needle = filter.to_lowercase();
    palette_entries_in(rows)
        .into_iter()
        .filter(|row| row.label.to_lowercase().contains(&needle))
        .collect()
}

/// The palette's entries whose label contains the filter, in table order.
pub fn palette_filtered(filter: &str) -> Vec<&'static Row> {
    palette_filtered_in(
        SHELL_ROWS.iter().chain(LIST_ROWS).chain(OVERLAY_ROWS),
        filter,
    )
}

/// The action of the first row with this label that is bound where the palette was opened, because one label can cover several rows.
pub fn palette_action_in<'a>(
    mut rows: impl Iterator<Item = &'a Row>,
    label: &str,
    stack: &[Context],
    cond: &Cond,
) -> Option<Action> {
    rows.find(|row| row.label == label && stack.contains(&row.context) && row_holds(row, cond))
        .map(|row| row.action)
}

/// The description of the first row with this label, which the help panel draws beside it. The
/// mouse labels hold no key row, so their descriptions are read from their own list.
pub fn description_of(label: &str) -> &'static str {
    description_with(label, None)
}

/// The description of a label as it binds in one stack: the first row with the label that is
/// bound there, else the first row with the label anywhere.
///
/// One label can name two keys that do different things where each binds, as `d detail` does in a
/// list and on the Chat tab, so a panel that lists the keys of one stack describes that stack's key.
pub fn description_in(label: &str, stack: &[Context], cond: &Cond) -> &'static str {
    description_with(label, Some((stack, cond)))
}

/// The description of a label, read from the first row bound in the stack when one is given.
fn description_with(label: &str, bound: Option<(&[Context], &Cond)>) -> &'static str {
    if let Some((stack, cond)) = bound {
        let here = rows()
            .find(|row| row.label == label && stack.contains(&row.context) && row_holds(row, cond));
        if let Some(row) = here {
            return row.description;
        }
    }
    rows()
        .find(|row| row.label == label)
        .map(|row| row.description)
        .or_else(|| {
            MOUSE_HELP
                .iter()
                .find(|(listed, _)| *listed == label)
                .map(|(_, description)| *description)
        })
        .unwrap_or("")
}

/// The action of the first row with this label that is bound where the palette was opened.
pub fn palette_action(label: &str, stack: &[Context], cond: &Cond) -> Option<Action> {
    palette_action_in(rows(), label, stack, cond)
}

/// Whether a row's match covers the pressed key.
fn key_matches(key_match: KeyMatch, key: &Key) -> bool {
    match key_match {
        KeyMatch::Exact(bound) => *key == bound,
        KeyMatch::Digit => matches!(key, Key::Char(c) if c.is_ascii_digit() && *c != '0'),
        KeyMatch::Printable => matches!(key, Key::Char(c) if !c.is_control()),
    }
}

/// Whether one condition holds for the given facts.
fn when_holds(when: When, cond: &Cond) -> bool {
    match when {
        When::InboxTab => cond.inbox_tab,
        When::NoOptions => !cond.has_options,
        When::Options => cond.has_options,
        When::NotTyping => !cond.typing,
        When::Typing => cond.typing,
        When::NotGone => !cond.gone,
        When::NotSending => !cond.sending,
        When::ChatTab => cond.chat_tab,
        When::Picking => cond.picking,
        When::AfterBackslash => cond.after_backslash,
        When::Confirming => cond.confirming,
        When::NotConfirming => !cond.confirming,
        When::NoDetailColumn => !cond.detail_column,
        When::DrillPending => cond.drill_pending,
        When::EmptyDraft => cond.empty_draft,
        When::NotHeld => !cond.held,
        When::Sending => cond.sending,
        When::NotQueued => !cond.queued,
        When::WordStart => cond.word_start,
    }
}

/// The action a matched row yields, with the pressed key filled into its payload slot.
fn action_for(row: &Row, key: &Key) -> Action {
    let Key::Char(pressed) = *key else {
        return row.action;
    };
    match (row.key, row.action) {
        (KeyMatch::Digit, Action::Pick(_)) if pressed.is_ascii_digit() && pressed != '0' => {
            Action::Pick(pressed as u8 - b'0')
        }
        (KeyMatch::Printable, Action::PaletteType(_)) => Action::PaletteType(pressed),
        (KeyMatch::Printable, Action::TypeChar(_)) => Action::TypeChar(pressed),
        _ => row.action,
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(labels("ex"), ["Ctrl+C exit", "Ctrl+D exit"]);
        assert_eq!(labels("EX"), ["Ctrl+C exit", "Ctrl+D exit"]);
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
        assert_eq!(SHELL_ROWS.len(), 57);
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
        let effects = crate::state::update(&mut state, crate::state::Msg::Key(Key::Ctrl('c')));
        assert!(effects.is_empty());
        let effects = crate::state::update(&mut state, crate::state::Msg::Key(Key::Ctrl('c')));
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
        crate::state::update(&mut state, crate::state::Msg::Key(Key::Ctrl('p')));
        for c in ['e', 'x', ']', '[', '?'] {
            crate::state::update(&mut state, crate::state::Msg::Key(Key::Char(c)));
        }
        let palette = state.palette.as_ref().expect("the palette is open");
        assert_eq!(palette.filter, "ex][?");
        assert_eq!(state.active_tab, Tab::Activity);
        assert_eq!(
            resolve(&[Context::Palette], &Key::Char(']'), &Cond::default()),
            Some(Action::PaletteType(']'))
        );

        crate::state::update(&mut state, crate::state::Msg::Key(Key::Backspace));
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
        // A landed routine names the bot its five verbs act on, so the menu holds more than two entries.
        state.routines.rows = vec![crate::model::Routine {
            bot_id: crate::state::BotId("digest".to_string()),
            ..crate::model::Routine::default()
        }];
        state.routines_view.selected = Some(crate::state::BotId("digest".to_string()));
        crate::state::update(&mut state, crate::state::Msg::Key(Key::Ctrl('p')));
        // The five verbs, the filter command, the six keys of the Routines list and the theme key.
        let count = crate::state::palette_listed(&state).len();
        assert_eq!(count, 13);

        crate::state::update(&mut state, crate::state::Msg::Key(Key::Down));
        let palette = state.palette.as_ref().expect("the palette is open");
        assert_eq!(palette.selected, 1);

        for _ in 0..20 {
            crate::state::update(&mut state, crate::state::Msg::Key(Key::Down));
        }
        let palette = state.palette.as_ref().expect("the palette is open");
        assert_eq!(palette.selected, count - 1);
        assert!(palette.scroll <= palette.selected);
        assert!(palette.selected < palette.scroll + crate::state::palette_visible(&state));

        crate::state::update(&mut state, crate::state::Msg::Key(Key::Up));
        let palette = state.palette.as_ref().expect("the palette is open");
        assert_eq!(palette.selected, count - 2);

        for _ in 0..20 {
            crate::state::update(&mut state, crate::state::Msg::Key(Key::Up));
        }
        let palette = state.palette.as_ref().expect("the palette is open");
        assert_eq!(palette.selected, 0);
        assert_eq!(palette.scroll, 0);
    }

    /// The list keys move each pane's selection by its row key, and the footer names them where they bind.
    #[test]
    fn list_keys_move_the_selection() {
        use crate::model::InboxItem;
        use crate::state::{on_fetched, update, ItemId, Msg, Payload, Read, Size, State, Surface};

        let mut state = State {
            size: Size { cols: 80, rows: 24 },
            active_tab: Tab::Inbox,
            ..State::default()
        };
        state.inbox.generation = 1;
        let items: Vec<InboxItem> = (0..20)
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
        assert_eq!(state.inbox_view.selected, Some(ItemId("i17".to_string())));
        // The scroll is the first display line the pane draws: the caption, a heading and two
        // lines an item, so `i17` and the bot line under it end the window.
        assert_eq!(state.inbox_view.scroll, 19);
        update(&mut state, Msg::Key(Key::PageDown));
        assert_eq!(state.inbox_view.selected, Some(ItemId("i19".to_string())));
        update(&mut state, Msg::Key(Key::PageUp));
        assert_eq!(state.inbox_view.selected, Some(ItemId("i2".to_string())));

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
            [
                "Alt+1..4 tabs",
                "[ ] cycle",
                "↑↓ jk select",
                "PgUp/PgDn page",
                "Enter open"
            ]
        );

        state.active_tab = Tab::Activity;
        assert_eq!(
            crate::components::footer_keys::labels(&state, FooterLine::One),
            [
                "Alt+1..4 tabs",
                "[ ] cycle",
                "↑↓ jk select",
                "PgUp/PgDn page"
            ]
        );

        state.active_tab = Tab::Routines;
        assert_eq!(
            crate::components::footer_keys::labels(&state, FooterLine::One),
            [
                "Alt+1..4 tabs",
                "[ ] cycle",
                "↑↓ jk select",
                "PgUp/PgDn page"
            ]
        );

        state.active_tab = Tab::Chat;
        assert_eq!(
            crate::components::footer_keys::labels(&state, FooterLine::One),
            [
                "Alt+1..4 tabs",
                "[ ] cycle",
                "↑↓ scroll",
                "PgUp/PgDn page",
                "Enter type"
            ]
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
        assert_eq!(OVERLAY_ROWS.len(), 31);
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
                "Ctrl+D exit"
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
        assert_eq!(CHAT_ROWS.len(), 54);
        assert_eq!(
            CHAT_ROWS
                .iter()
                .filter(|row| row.context == Context::Main)
                .count(),
            10
        );
        assert_eq!(
            CHAT_ROWS
                .iter()
                .filter(|row| row.context == Context::Chat)
                .count(),
            44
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
}
