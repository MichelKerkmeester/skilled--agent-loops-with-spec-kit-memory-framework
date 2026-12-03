// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Picker Row
// ───────────────────────────────────────────────────────────────────

//! The chat picker's rows and the note under them.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::components::empty_state::CHAT_NO_BOTS;
use crate::layout::palette::window_start;
use crate::state::{picker_highlighted_row, picker_rows, BotId, PickerRow, State};
use crate::text::{clip, printable};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The line the picker draws under its bots, so the reader knows what a pick does.
const PICKER_NOTE: &str = "  The bot you pick is the default bot of its own conversation.";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One picker row: the focus mark and the bot id when it is the highlighted bot, two spaces and
/// the id otherwise.
fn chat_picker_row(theme: &Theme, bot: &BotId, marked: bool, width: usize) -> Line<'static> {
    let name = printable(&bot.0);
    if marked {
        // The reverse video marks the selected row, so the picker reads without colour.
        return clip_spans(
            vec![Span::styled(
                format!("{} {name}", theme.focus_mark()),
                Style::default().add_modifier(Modifier::REVERSED),
            )],
            width,
            theme.ascii,
        );
    }
    Line::from(clip(&format!("  {name}"), width, theme.ascii))
}

/// One conversation row of the picker: the name indented under its bot, with the focus mark and
/// the reverse video a marked bot row uses when the row is the highlighted one.
fn chat_picker_conversation_row(
    theme: &Theme,
    conversation: &str,
    marked: bool,
    width: usize,
) -> Line<'static> {
    let name = printable(conversation);
    if marked {
        // The same mark and reverse video as a bot row, so a row reads the same whichever kind it is.
        return clip_spans(
            vec![Span::styled(
                format!("  {} {name}", theme.focus_mark()),
                Style::default().add_modifier(Modifier::REVERSED),
            )],
            width,
            theme.ascii,
        );
    }
    Line::from(clip(&format!("    {name}"), width, theme.ascii))
}

/// One row of the picker, drawn as its kind and marked when it is the highlighted row.
fn chat_picker_line(theme: &Theme, row: &PickerRow, marked: bool, width: usize) -> Line<'static> {
    match row {
        PickerRow::Bot(bot) => chat_picker_row(theme, bot, marked, width),
        PickerRow::Conversation(_, conversation) => {
            chat_picker_conversation_row(theme, conversation, marked, width)
        }
    }
}

/// The row a body of one row gives the picker: the highlighted row, so the conversation Enter picks
/// is the conversation on screen.
pub fn chat_picker_row_title(state: &State, theme: &Theme, width: usize) -> Line<'static> {
    let rows = picker_rows(state);
    let Some(first) = rows.first() else {
        return Line::from(clip(CHAT_NO_BOTS, width, theme.ascii));
    };
    let row = picker_highlighted_row(state)
        .filter(|highlighted| rows.contains(highlighted))
        .unwrap_or_else(|| first.clone());
    chat_picker_line(theme, &row, true, width)
}

/// The picker's rows and the note under them, with the highlighted row marked.
///
/// Only the window that holds the highlighted row is built, so a list longer than the body keeps
/// the highlight on screen and costs the same as a short one.
pub fn chat_picker_lines(
    state: &State,
    theme: &Theme,
    width: usize,
    list_rows: usize,
) -> Vec<Line<'static>> {
    let ascii = theme.ascii;
    let rows = picker_rows(state);
    if rows.is_empty() {
        return vec![Line::from(clip(CHAT_NO_BOTS, width, ascii))];
    }
    // The blank row and the note take two rows, so a body that short draws the rows alone.
    let (visible, note) = if list_rows >= 3 {
        (list_rows - 2, true)
    } else {
        (list_rows, false)
    };
    let selected = picker_highlighted_row(state)
        .and_then(|highlighted| rows.iter().position(|row| row == &highlighted))
        .unwrap_or(0);
    let start = window_start(selected, 0, visible);
    let end = start.saturating_add(visible).min(rows.len());
    let mut lines: Vec<Line<'static>> = Vec::new();
    for (position, row) in rows.iter().enumerate().take(end).skip(start) {
        lines.push(chat_picker_line(theme, row, position == selected, width));
    }
    if note {
        lines.push(Line::from(""));
        lines.push(Line::from(clip(PICKER_NOTE, width, ascii)));
    }
    lines
}
