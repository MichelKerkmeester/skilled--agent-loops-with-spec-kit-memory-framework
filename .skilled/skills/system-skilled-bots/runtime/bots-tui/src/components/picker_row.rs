// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Picker Row
// ───────────────────────────────────────────────────────────────────

//! The chat picker's rows and the note under them.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::components::empty_state::CHAT_NO_BOTS;
use crate::ids::BotId;
use crate::layout::palette::window_start;
use crate::state::{
    bot_name_with_id, conversation_title, picker_highlighted_row, picker_rows, PickerRow, State,
};
use crate::style::look::{Look, Surface};
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The line the picker draws under its bots, so the reader knows what a pick does.
const PICKER_NOTE: &str = "  The bot you pick is the default bot of its own conversation.";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The row's own ink, with the selection's weight over it when the row is marked.
///
/// The band role carries no ink, so a marked row keeps the ink of the row it lies over and
/// reads without colour.
fn row_style(look: &Look, marked: bool) -> Style {
    let row = look.role(|roles| roles.row);
    if marked {
        row.patch(look.role(|roles| roles.row_band))
    } else {
        row
    }
}

/// One picker row: the focus mark and the bot's name when it is the highlighted bot, two spaces and
/// the name otherwise. A bot with an alias reads `alias (id)`, so the id stays in reach here.
fn chat_picker_row(
    state: &State,
    look: &Look,
    bot: &BotId,
    marked: bool,
    width: usize,
) -> Line<'static> {
    let banded = look.on(Surface::Selection);
    // The highlighted bot is built on the selection surface, so its inks are the ones chosen
    // against the band, and the list paints the band under it.
    let look = if marked { &banded } else { look };
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let name = printable(&bot_name_with_id(state, &bot.0));
    let style = row_style(look, marked);
    if marked {
        return clip_spans(
            vec![Span::styled(
                format!("{} {name}", look.glyph(|glyphs| glyphs.focus_mark)),
                style,
            )],
            width,
            ellipsis,
        );
    }
    Line::styled(clip(&format!("  {name}"), width, ellipsis), style)
}

/// The cells a conversation row stands in from the pane's edge, its mark included.
const CONVERSATION_INDENT: usize = 4;

/// One conversation row of the picker: the conversation indented under its bot, by its title with
/// its id after it, or by its id alone when it has no title, with the focus mark and the marking a
/// marked bot row uses when the row is the highlighted one.
fn chat_picker_conversation_row(
    state: &State,
    look: &Look,
    bot: &BotId,
    conversation: &str,
    marked: bool,
    width: usize,
) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let id = printable(conversation);
    // The id is what `--conversation` takes, so a long title is cut first and the id stays whole.
    let name = match conversation_title(state, bot, conversation) {
        Some(title) => {
            let tail = format!(" ({id})");
            let room = width
                .saturating_sub(CONVERSATION_INDENT)
                .saturating_sub(UnicodeWidthStr::width(tail.as_str()));
            format!("{}{tail}", clip(&title, room, ellipsis))
        }
        None => id,
    };
    let style = row_style(look, marked);
    if marked {
        // The same mark and weight as a bot row, so a row reads the same whichever kind it is.
        return clip_spans(
            vec![Span::styled(
                format!("  {} {name}", look.glyph(|glyphs| glyphs.focus_mark)),
                style,
            )],
            width,
            ellipsis,
        );
    }
    Line::styled(clip(&format!("    {name}"), width, ellipsis), style)
}

/// One row of the picker, drawn as its kind and marked when it is the highlighted row.
fn chat_picker_line(
    state: &State,
    look: &Look,
    row: &PickerRow,
    marked: bool,
    width: usize,
) -> Line<'static> {
    match row {
        PickerRow::Bot(bot) => chat_picker_row(state, look, bot, marked, width),
        PickerRow::Conversation(bot, conversation) => {
            chat_picker_conversation_row(state, look, bot, conversation, marked, width)
        }
    }
}

/// The row a body of one row gives the picker: the highlighted row, so the conversation Enter picks
/// is the conversation on screen.
pub fn chat_picker_row_title(state: &State, look: &Look, width: usize) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let rows = picker_rows(state);
    let Some(first) = rows.first() else {
        return Line::styled(clip(CHAT_NO_BOTS, width, ellipsis), row_style(look, false));
    };
    let row = picker_highlighted_row(state)
        .filter(|highlighted| rows.contains(highlighted))
        .unwrap_or_else(|| first.clone());
    chat_picker_line(state, look, &row, true, width)
}

/// The picker's highlighted row and the first and past-the-last rows its window draws, so the
/// lines and a click read one window.
pub fn picker_window(state: &State, list_rows: usize) -> (usize, usize, usize) {
    let rows = picker_rows(state);
    let visible = if list_rows >= 3 {
        list_rows - 2
    } else {
        list_rows
    };
    let selected = picker_highlighted_row(state)
        .and_then(|highlighted| rows.iter().position(|row| row == &highlighted))
        .unwrap_or(0);
    let start = window_start(selected, 0, visible);
    (
        selected,
        start,
        start.saturating_add(visible).min(rows.len()),
    )
}

/// The picker's rows and the note under them, with the highlighted row marked.
///
/// Only the window that holds the highlighted row is built, so a list longer than the body keeps
/// the highlight on screen and costs the same as a short one.
pub fn chat_picker_lines(
    state: &State,
    look: &Look,
    width: usize,
    list_rows: usize,
) -> Vec<Line<'static>> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let rows = picker_rows(state);
    if rows.is_empty() {
        return vec![Line::styled(
            clip(CHAT_NO_BOTS, width, ellipsis),
            row_style(look, false),
        )];
    }
    // The blank row and the note take two rows, so a body that short draws the rows alone.
    let note = list_rows >= 3;
    let (selected, start, end) = picker_window(state, list_rows);
    let mut lines: Vec<Line<'static>> = Vec::new();
    for (position, row) in rows.iter().enumerate().take(end).skip(start) {
        lines.push(chat_picker_line(
            state,
            look,
            row,
            position == selected,
            width,
        ));
    }
    if note {
        lines.push(Line::from(""));
        lines.push(Line::styled(
            clip(PICKER_NOTE, width, ellipsis),
            row_style(look, false),
        ));
    }
    lines
}
