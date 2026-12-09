// ───────────────────────────────────────────────────────────────────
// MODULE: Component Library
// ───────────────────────────────────────────────────────────────────

//! The component library: one visual part of the screen per file.

/// One activity row: the focus mark, the state marker and the three columns.
pub mod activity_row;
/// The sentence counting the items waiting on an answer.
/// The status line under the chat input: the branch, the message count, the keys and what waits.
pub mod chat_status;
/// The draft box under the transcript: its frame, prompt, hint and caret.
pub mod composer;
/// The detail column every pane draws for its selected row.
pub mod detail_block;
/// The empty pane lines, the filter miss note and the detail columns' own note.
pub mod empty_state;
/// The body a pane draws when its first read failed.
pub mod error_body;
/// The body the list panes draw while the repository holds no bot.
pub mod first_run;
/// The two key lines under the body.
pub mod footer_keys;
/// The heading line a group of activity rows draws above its own rows.
pub mod group_heading;
/// The header row.
pub mod header;
/// The health page: what each bot and listener needs, from the status read.
pub mod health_page;
/// The help panel, its rows, the tab its border names and the count of rows it hides.
pub mod help_panel;
/// One highlighted line of a fenced block.
pub mod highlight;
/// One inbox row: the focus mark, the needs-you gutter and the four columns.
pub mod inbox_row;
/// The body a pane draws before its first read lands.
pub mod loading;
/// One rendered line of a reply's markdown.
pub mod markdown;
/// The answer panel: its frame, its scrolling view, the cursor mark and its status row.
pub mod overlay_panel;
/// The confirm line a panel cannot hold whole, drawn alone over the view it covers.
pub mod palette_confirm;
/// The command menu panel, its rows, the position its border names and its confirm text.
pub mod palette_panel;
/// One pane's frame: the title row, the list, the detail column and the composer's rows.
pub mod pane_frame;
/// The pane titles: the stale title, the filtered title and the chat title.
pub mod pane_title;
/// The bordered box a panel draws its rows inside, with its title and its hidden-row counts.
pub mod panel;
/// The chat picker's rows and the note under them.
pub mod picker_row;
/// One routine's four display lines, the first carrying the focus mark.
pub mod routine_row;
/// The rule under the tab bar.
pub mod rule;
/// The markers naming the messages a scrolled transcript hides above and below.
pub mod scroll_marker;
/// The mark an in-app text selection leaves on the cells it covers.
pub mod selection_mark;
/// The bots sidebar: its count, the tile, the name and the newest line of each bot.
pub mod sidebar;
/// The status row above the key lines.
pub mod status_line;
/// The marker glyph a run state draws and the colour it draws in.
pub mod status_mark;
/// The tab bar.
pub mod tab_bar;
/// The theme list docked under the pane.
pub mod theme_list;
/// The line drawn below the size floor.
pub mod too_small;
/// The transcript turn: its label line and its text line.
pub mod turn;
/// The block the Chat pane centres while its conversation holds no turn.
pub mod welcome;
/// The line a chat turn draws while the bot behind it works.
pub mod working_line;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Cuts a line of styled spans to a display width, keeping each span's own style.
///
/// A span that does not fit is cut with the same character walk `clip` uses, so a wide cell
/// is never split and every later span is dropped rather than drawn past the width.
pub fn clip_spans(spans: Vec<Span<'static>>, width: usize, ellipsis: &str) -> Line<'static> {
    let total: usize = spans
        .iter()
        .map(|span| UnicodeWidthStr::width(span.content.as_ref()))
        .sum();
    if total <= width {
        return Line::from(spans);
    }
    let ellipsis_width = UnicodeWidthStr::width(ellipsis);
    if width < ellipsis_width {
        return Line::from(ellipsis.chars().take(width).collect::<String>());
    }
    let budget = width - ellipsis_width;
    let mut kept: Vec<Span<'static>> = Vec::new();
    let mut used: usize = 0;
    for span in spans {
        let span_width = UnicodeWidthStr::width(span.content.as_ref());
        if used.saturating_add(span_width) <= budget {
            used += span_width;
            kept.push(span);
            continue;
        }
        let style = span.style;
        let mut drawn = String::new();
        let mut local: usize = 0;
        for c in span.content.chars() {
            let step = UnicodeWidthChar::width(c).unwrap_or(0);
            if used.saturating_add(local).saturating_add(step) > budget {
                break;
            }
            drawn.push(c);
            local += step;
        }
        drawn.push_str(ellipsis);
        kept.push(Span::styled(drawn, style));
        return Line::from(kept);
    }
    Line::from(kept)
}
