// ───────────────────────────────────────────────────────────────────
// MODULE: Empty States
// ───────────────────────────────────────────────────────────────────

//! The empty pane lines, the filter miss note and the detail columns' own note.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;

use crate::components::pane_frame::Body;
use crate::layout::pane::{geometry, PaneKind};
use crate::state::wrap;
use crate::style::look::Look;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The widest a page's sentence runs, so a wide pane keeps a sentence in one pass of the eye
/// rather than one line across the whole screen.
const SENTENCE_COLUMNS: usize = 59;

/// The activity page's title: what the pane holds while no bot has taken anything on.
pub const ACTIVITY_EMPTY_TITLE: &str = "No items yet";

/// The sentence under the activity page's title, saying what lands in the pane.
pub const ACTIVITY_EMPTY_SENTENCE: &str = "When a bot takes on something for you, it shows up here with what it is doing and what it needs from you.";

/// The inbox page's title: what the pane holds while nothing waits on the reader.
pub const INBOX_EMPTY_TITLE: &str = "Nothing needs you";

/// The sentence under the inbox page's title, saying what lands in the pane.
pub const INBOX_EMPTY_SENTENCE: &str = "A bot that needs an answer appears here.";

/// The routines page's title: what the pane holds while no bot repeats a block.
pub const ROUTINES_EMPTY_TITLE: &str = "No routine yet";

/// The sentence under the routines page's title, in Orca's words, naming the four parts of a
/// routine so an empty pane still says what it would list.
pub const ROUTINES_EMPTY_SENTENCE: &str = "A routine is the four-part block in a BOT.md: what it does, when it starts, whether it acts or tells, and when it is done.";

/// The line a pane draws under a failed read, so the reader knows why the list is empty.
pub const ERROR_NOTE: &str = "No rows yet. The last read failed.";

/// The detail line the activity pane draws when no row is selected.
pub const NO_ROW_SELECTED: &str = "No row selected.";

/// The line the chat pane draws under a failed read, so the reader knows why the list is empty.
pub const CHAT_ERROR_NOTE: &str = "  No messages yet. The last read failed.";

/// The line the chat pane draws when the status read lists no bot.
pub const CHAT_NO_BOTS: &str = "  No bots installed.";

/// The line the chat pane draws when a bot is installed and none is chosen.
pub const CHAT_NO_BOT: &str = "  No bot chosen. Press b to choose one.";

/// The line the chat pane draws when the conversation holds no message.
pub const CHAT_EMPTY_NOTE: &str = "  No messages yet.";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The weight a page's own name takes: the row's ink with the weight the sheet gives the row a
/// reader stands on, so the page opens on its name and the quiet words under it stay quiet.
pub fn title_weight(look: &Look) -> Style {
    look.role(|roles| roles.row)
        .patch(look.role(|roles| roles.row_selected))
}

/// A page's first line: its title, bold, on the row the first row of a list would take. The title
/// never wraps, so the one row it has is cut at the pane's edge.
pub fn title_line(look: &Look, title: &str, width: usize) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    Line::styled(clip(title, width, ellipsis), title_weight(look))
}

/// The quiet words under a page's title, wrapped at a word so a sentence reads whole rather than
/// cut at the pane's edge, and cut only where a single word is wider than the pane.
pub fn muted_lines(look: &Look, words: &str, width: usize) -> Vec<Line<'static>> {
    if words.is_empty() {
        return Vec::new();
    }
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let note = look.role(|roles| roles.row_meta);
    wrap(words, width.min(SENTENCE_COLUMNS))
        .iter()
        .map(|line| Line::styled(clip(line, width, ellipsis), note))
        .collect()
}

/// A page body: it names itself on its own first line, so no title stands above the list, and it
/// holds no rows, so it draws no detail column.
pub fn page_body(lines: Vec<Line<'static>>) -> Body {
    Body {
        title: Line::default(),
        lines,
        detail: Vec::new(),
        kind: PaneKind::Page,
    }
}

/// One page: its title where the first row of the list would stand, then the sentence that says
/// what the pane holds.
fn empty_page(look: &Look, area: Rect, title: &str, sentence: &str) -> Body {
    let g = geometry(area, PaneKind::Page);
    let mut lines = vec![title_line(look, title, g.width)];
    lines.extend(muted_lines(look, sentence, g.width));
    page_body(lines)
}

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
///
/// The pane's own name stays out of the page, because the tab bar already names the pane.
pub fn filter_miss_body(look: &Look, area: Rect, _title: &str, filter: &str) -> Body {
    let g = geometry(area, PaneKind::Page);
    let title = format!("Nothing matches {}.", printable(filter));
    page_body(vec![title_line(look, &title, g.width)])
}

/// Builds the activity pane's empty page, below the bots list the pane draws under it.
///
/// The pane's own name stays out of the page, because the tab bar already names the pane.
pub fn activity_empty_body(look: &Look, area: Rect, _title: &str) -> Body {
    empty_page(look, area, ACTIVITY_EMPTY_TITLE, ACTIVITY_EMPTY_SENTENCE)
}

/// Builds the inbox pane's empty page, which says what lands in it.
///
/// The pane's own name stays out of the page, because the tab bar already names the pane.
pub fn inbox_empty_body(look: &Look, area: Rect, _title: &str) -> Body {
    empty_page(look, area, INBOX_EMPTY_TITLE, INBOX_EMPTY_SENTENCE)
}

/// Builds the routines pane's empty page, which says what a routine is made of.
///
/// The pane's own name stays out of the page, because the tab bar already names the pane.
pub fn routines_empty_body(look: &Look, area: Rect, _title: &str) -> Body {
    empty_page(look, area, ROUTINES_EMPTY_TITLE, ROUTINES_EMPTY_SENTENCE)
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// A look over the sheet at the colour tier a terminal with colour draws at.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C256, false, false)
    }

    /// The words of one line, as the pane draws them.
    fn words(line: &Line<'static>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// A page opens on its title in the row's bold weight and carries its sentence under it in the
    /// quiet weight, so the words start the page rather than sit under a title bar of their own.
    #[test]
    fn an_empty_page_opens_on_its_title_and_its_sentence() {
        let look = look();
        let area = Rect::new(0, 0, 100, 25);
        let body = activity_empty_body(&look, area, "Activity");
        assert_eq!(words(&body.lines[0]), "No items yet");
        assert_eq!(body.lines[0].style, title_weight(&look));
        assert_eq!(
            words(&body.lines[1]),
            "When a bot takes on something for you, it shows up here"
        );
        assert_eq!(
            words(&body.lines[2]),
            "with what it is doing and what it needs from you."
        );
        assert_eq!(body.lines[1].style, look.role(|roles| roles.row_meta));
        assert_eq!(body.lines.len(), 3);
        assert!(body.title.spans.is_empty(), "the page carries no title row");
        assert!(body.detail.is_empty(), "a page draws no detail column");
        assert_eq!(body.kind, PaneKind::Page);
    }

    /// A narrow pane wraps the same sentence in the columns it has, so a phone reads it a word at
    /// a time rather than losing its end.
    #[test]
    fn a_narrow_page_wraps_its_sentence_in_the_columns_it_has() {
        let body = activity_empty_body(&look(), Rect::new(0, 0, 46, 20), "Activity");
        let drawn: Vec<String> = body.lines.iter().map(words).collect();
        assert_eq!(
            drawn,
            vec![
                "No items yet".to_string(),
                "When a bot takes on something for you, it".to_string(),
                "shows up here with what it is doing and".to_string(),
                "what it needs from you.".to_string(),
            ]
        );
    }

    /// Every empty page names what its tab holds, and the words under it are the sentence the
    /// design gives that tab.
    #[test]
    fn each_empty_page_names_its_own_tab() {
        let look = look();
        let area = Rect::new(0, 0, 140, 30);
        let inbox = inbox_empty_body(&look, area, "Inbox");
        assert_eq!(words(&inbox.lines[0]), "Nothing needs you");
        assert_eq!(
            words(&inbox.lines[1]),
            "A bot that needs an answer appears here."
        );
        let routines = routines_empty_body(&look, area, "Routines");
        assert_eq!(words(&routines.lines[0]), "No routine yet");
        assert_eq!(
            words(&routines.lines[1]),
            "A routine is the four-part block in a BOT.md: what it"
        );
        assert_eq!(
            words(&routines.lines[2]),
            "does, when it starts, whether it acts or tells, and when"
        );
        assert_eq!(words(&routines.lines[3]), "it is done.");
    }

    /// A filter that keeps no row says what it matched in the bold title and stops there, because
    /// there is no list under it to explain.
    #[test]
    fn a_filter_miss_says_what_matched_nothing_and_stops() {
        let look = look();
        let body = filter_miss_body(&look, Rect::new(0, 0, 80, 20), "Activity", "hello");
        assert_eq!(body.lines.len(), 1);
        assert_eq!(words(&body.lines[0]), "Nothing matches hello.");
        assert_eq!(body.lines[0].style, title_weight(&look));
        assert!(body.detail.is_empty(), "a page draws no detail column");
    }
}
