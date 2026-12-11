// ───────────────────────────────────────────────────────────────────
// MODULE: Key Table
// ───────────────────────────────────────────────────────────────────

//! The key table, its contexts and the label each row draws.

/// The chat pane's rows.
mod chat;
/// The health page's rows.
mod health;
/// The panes' rows.
mod lists;
/// The prompt's rows.
mod overlay;
/// The shell's rows.
mod shell;
/// The theme list's rows.
mod theme;

pub use chat::CHAT_ROWS;
pub use health::HEALTH_ROWS;
pub use lists::LIST_ROWS;
pub use overlay::OVERLAY_ROWS;
pub use shell::SHELL_ROWS;
pub use theme::THEME_ROWS;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::Tab;
use shell::SHELL_SPLIT;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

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
    /// The health page, open.
    Health,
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
    /// The selected Activity row waits on an answer.
    NeedsYouRow,
    /// A failed run of a chat bot is in reach: the selected Activity row, or the shown bot's last
    /// run on another tab.
    FailedRun,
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
    /// Open the next item that waits on an answer, on the Inbox tab, from any tab.
    NextNeedsYou,
    /// Open the Chat tab on the failed run's bot with an unsent line asking what went wrong.
    AskFailed,
    /// Show the next bot in the bots column's order.
    NextBot,
    /// Show the previous bot in the bots column's order.
    PrevBot,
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
    /// Open the health page.
    OpenHealth,
    /// Scroll the open help panel or health page up one row.
    HelpUp,
    /// Scroll the open help panel or health page down one row.
    HelpDown,
    /// Scroll the open help panel or health page up one page.
    HelpPageUp,
    /// Scroll the open help panel or health page down one page.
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
    /// Stop the chat send that is out, ending its run.
    StopSend,
    /// Open the chat draft in the operator's editor.
    OpenEditor,
    /// Type `@` and open the file list that narrows as the operator types.
    OpenFileList,
    /// Open the chat pane's bot picker.
    ChatPick,
    /// Open the prompt that renames the conversation on screen.
    RenameConversation,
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
    /// The selected Activity row waits on an answer.
    pub needs_you_row: bool,
    /// A failed run of a chat bot is in reach.
    pub failed_run: bool,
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
        .chain(HEALTH_ROWS)
}

/// The label of the key bound to the inbox tab, read from the key table so it is never typed twice.
pub fn inbox_key() -> String {
    for row in rows() {
        if row.context != Context::Main || row.action != Action::SelectTab(Tab::Inbox) {
            continue;
        }
        return match row.key {
            KeyMatch::Exact(Key::Alt(c)) => format!("Alt+{c}"),
            KeyMatch::Exact(Key::Ctrl(c)) => format!("Ctrl+{}", c.to_uppercase()),
            KeyMatch::Exact(Key::Char(c)) => format!("{c}"),
            _ => "?".to_string(),
        };
    }
    "?".to_string()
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

/// Whether a row is the selected list row's own action, which a footer line draws first.
pub fn leads(row: &Row) -> bool {
    row.context == Context::List && row.key == KeyMatch::Exact(Key::Enter)
}

/// The order a footer line keeps a label in: the exit key first, the help key and the selected
/// row's own action next, the other ways out, then the rest.
pub fn label_priority(row: &Row) -> u8 {
    if leads(row) {
        return 2;
    }
    match row.label {
        "Ctrl+D exit" => 1,
        "? help" => 2,
        _ => match row.action {
            Action::OpenHelp | Action::SendText => 2,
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
        When::NeedsYouRow => cond.needs_you_row,
        When::FailedRun => cond.failed_run,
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
mod tests;
