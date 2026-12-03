// ───────────────────────────────────────────────────────────────────
// MODULE: Empty States
// ───────────────────────────────────────────────────────────────────

//! The empty pane lines, the filter miss note and the detail columns' own note.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::components::pane_frame::Body;
use crate::layout::pane::{geometry, PaneKind};
use crate::style::look::Look;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The three lines the routines pane draws when the payload holds no routine.
pub const ROUTINE_EMPTY_LINES: [&str; 3] = [
    "  No routine yet.",
    "  A routine is the four-part block in a BOT.md: what it does,",
    "  when it starts, whether it acts or tells, and when it is done.",
];

/// The line the chat pane draws under a failed read, so the reader knows why the list is empty.
pub const CHAT_ERROR_NOTE: &str = "  No messages yet. The last read failed.";

/// The line the chat pane draws when the status read lists no bot.
pub const CHAT_NO_BOTS: &str = "  No bots installed.";

/// The line the chat pane draws when a bot is installed and none is chosen.
pub const CHAT_NO_BOT: &str = "  No bot chosen. Press b to choose one.";

/// The line the chat pane draws when the conversation holds no message.
pub const CHAT_EMPTY_NOTE: &str = "  No messages yet.";

/// The two lines the activity pane draws when it holds no row.
pub const ACTIVITY_EMPTY_LINES: [&str; 2] = [
    "  No activity yet.",
    "  A run appears here once a bot has run.",
];

/// The two lines the inbox pane draws when it holds no item.
pub const INBOX_EMPTY_LINES: [&str; 2] = [
    "  No open or expired items.",
    "  A bot that needs an answer appears here.",
];

/// The line a pane draws under a failed read, so the reader knows why the list is empty.
pub const ERROR_NOTE: &str = "  No rows yet. The last read failed.";

/// The detail line the activity pane draws when no row is selected.
pub const NO_ROW_SELECTED: &str = "No row selected.";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One note line, cut to the width it draws in and drawn in the note role, so every pane that says
/// a note says it the way the sheet asks.
pub fn note_line(look: &Look, text: &str, width: usize) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    Line::styled(clip(text, width, ellipsis), look.role(|roles| roles.note))
}

/// The two lines the chat pane draws when the conversation holds no message: what the pane holds
/// and how to send the first line.
pub fn chat_empty_lines(look: &Look, bot: &str, width: usize) -> Vec<Line<'static>> {
    let send = format!(
        "  Press Enter, type a line and press Enter to send it to {}.",
        printable(bot)
    );
    vec![
        note_line(look, CHAT_EMPTY_NOTE, width),
        note_line(look, &send, width),
    ]
}

/// The detail column an empty list draws: the column's label, a blank row and the sentence that no
/// row is selected. It carries no role of its own, because the pane styles the whole column.
pub fn no_row_detail(look: &Look) -> Vec<Line<'static>> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    vec![
        Line::from(clip("Detail", DETAIL_WIDTH, ellipsis)),
        Line::from(""),
        Line::from(clip(NO_ROW_SELECTED, DETAIL_WIDTH, ellipsis)),
    ]
}

/// The body a pane draws when its tab's filter hides every row of a payload that landed.
pub fn filter_miss_body(look: &Look, area: Rect, title: &str, filter: &str) -> Body {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let g = geometry(area, PaneKind::Page);
    let note = look.role(|roles| roles.note);
    let line = format!("  Nothing matches {}.", printable(filter));
    // The detail column is the one an empty list draws, so the widened body keeps its shape.
    let detail = no_row_detail(look);
    Body {
        title: Line::from(clip(title, g.width, ellipsis)),
        lines: vec![Line::styled(clip(&line, g.width, ellipsis), note)],
        detail,
        kind: PaneKind::Page,
    }
}

/// Builds the activity pane's empty lines and the detail column's own note.
pub fn activity_empty_body(look: &Look, area: Rect, title: &str) -> Body {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let g = geometry(area, PaneKind::Page);
    let note = look.role(|roles| roles.note);
    let lines = ACTIVITY_EMPTY_LINES
        .iter()
        .map(|line| Line::styled(clip(line, g.width, ellipsis), note))
        .collect();
    let detail = no_row_detail(look);
    Body {
        title: Line::from(clip(title, g.width, ellipsis)),
        lines,
        detail,
        kind: PaneKind::Page,
    }
}

/// Builds the inbox pane's empty lines, which say what lands in it.
pub fn inbox_empty_body(look: &Look, area: Rect, title: &str) -> Body {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let g = geometry(area, PaneKind::Page);
    let note = look.role(|roles| roles.note);
    let lines = INBOX_EMPTY_LINES
        .iter()
        .map(|line| Line::styled(clip(line, g.width, ellipsis), note))
        .collect();
    Body {
        title: Line::from(clip(title, g.width, ellipsis)),
        lines,
        detail: Vec::new(),
        kind: PaneKind::Page,
    }
}

/// Builds the routines pane's empty lines, which say what a routine is.
pub fn routines_empty_body(look: &Look, area: Rect, title: &str) -> Body {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let g = geometry(area, PaneKind::Page);
    let note = look.role(|roles| roles.note);
    let lines = ROUTINE_EMPTY_LINES
        .iter()
        .map(|line| Line::styled(clip(line, g.width, ellipsis), note))
        .collect();
    Body {
        title: Line::from(clip(title, g.width, ellipsis)),
        lines,
        detail: Vec::new(),
        kind: PaneKind::Page,
    }
}
