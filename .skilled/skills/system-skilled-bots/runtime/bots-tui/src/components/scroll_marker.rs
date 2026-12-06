// ───────────────────────────────────────────────────────────────────
// MODULE: Scroll Marker
// ───────────────────────────────────────────────────────────────────

//! The markers a transcript draws: the count hidden above a scrolled window, the earlier lines
//! above it where no whole message is, the count hidden below it, and the lines of a turn too tall
//! for the window left below its last row, each naming the key that reaches what it hides.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::style::look::Look;
use crate::text::{clip, count, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The marker for the messages below a scrolled window, shortened to the longest form that fits.
///
/// The full form names the count and the key that returns to the bottom. A frame too narrow for it
/// drops the noun and then the key, so the marker never wraps and never ends mid-word.
pub fn newer_marker(n: usize, width: usize, look: &Look) -> String {
    let down = look.glyph(|glyphs| glyphs.arrow_down);
    let separator = look.glyph(|glyphs| glyphs.separator);
    // The marker is the button that jumps to the bottom, so it says so, and a scroll inside the
    // newest message's own lines, with no message below, still offers the jump.
    let forms = if n == 0 {
        vec![
            format!("  {down} Jump to bottom {separator} End"),
            format!("  {down} Jump to bottom"),
        ]
    } else {
        vec![
            format!(
                "  {down} {} {separator} Jump to bottom {separator} End",
                count(n, "newer message", "newer messages")
            ),
            format!("  {down} {n} newer {separator} Jump to bottom"),
            format!("  {down} Jump to bottom"),
        ]
    };
    forms
        .into_iter()
        .find(|form| UnicodeWidthStr::width(form.as_str()) <= width)
        .unwrap_or_else(|| format!("  {down}"))
}

/// The line naming the messages above the scrolled window, with the key that returns to them.
pub fn earlier_line(n: usize, width: usize, look: &Look) -> Line<'static> {
    earlier_line_naming(n, None, width, look)
}

/// The earlier marker naming the newest operator line above the window after the count, in the
/// muted ink of a row's facts, so a scrolled reader knows which question the turns below answer.
/// The line is clipped to the row and drawn on its first line only.
pub fn earlier_line_naming(
    n: usize,
    above: Option<&str>,
    width: usize,
    look: &Look,
) -> Line<'static> {
    let up = look.glyph(|glyphs| glyphs.arrow_up);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let text = format!(
        "  {up} {} {separator} PgUp",
        count(n, "earlier message", "earlier messages")
    );
    let Some(above) = above else {
        return Line::styled(clip(&text, width, ellipsis), look.role(|roles| roles.note));
    };
    let first = printable(above.lines().next().unwrap_or_default());
    crate::components::clip_spans(
        vec![
            Span::styled(text, look.role(|roles| roles.note)),
            Span::styled(format!(" {separator} "), look.role(|roles| roles.note)),
            Span::styled(first, look.role(|roles| roles.row_meta)),
        ],
        width,
        ellipsis,
    )
}

/// The line naming the earlier lines above a scrolled window that holds no whole message, with the
/// key that pages up to them and no count, shortened to the longest form that fits.
///
/// Only part of the first message stands above such a window, so it names the lines rather than a
/// count, and it names no operator line because none of them is wholly above. A frame too narrow
/// for the full form drops the key and then the noun, so the marker never wraps and never ends
/// mid-word.
pub fn earlier_lines_line(width: usize, look: &Look) -> Line<'static> {
    let up = look.glyph(|glyphs| glyphs.arrow_up);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let forms = [
        format!("  {up} Earlier lines {separator} PgUp"),
        format!("  {up} Earlier lines"),
        format!("  {up} Earlier"),
    ];
    let text = forms
        .into_iter()
        .find(|form| UnicodeWidthStr::width(form.as_str()) <= width)
        .unwrap_or_else(|| format!("  {up}"));
    Line::styled(text, look.role(|roles| roles.note))
}

/// The line naming the messages below the scrolled window, drawn from the marker itself.
pub fn newer_line(n: usize, width: usize, look: &Look) -> Line<'static> {
    Line::styled(newer_marker(n, width, look), look.role(|roles| roles.note))
}

/// The quiet line under a turn too tall for the window: how many of its lines are below and the
/// key that reads the transcript whole, shortened to the longest form that fits.
pub fn below_line(n: usize, width: usize, look: &Look) -> Line<'static> {
    let down = look.glyph(|glyphs| glyphs.arrow_down);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let forms = [
        format!(
            "  {down} {} {separator} Ctrl+O read all",
            count(n, "more line", "more lines")
        ),
        format!(
            "  {down} {} {separator} Ctrl+O",
            count(n, "more line", "more lines")
        ),
        format!("  {down} {n} more"),
    ];
    let text = forms
        .into_iter()
        .find(|form| UnicodeWidthStr::width(form.as_str()) <= width)
        .unwrap_or_else(|| format!("  {down}"));
    Line::styled(text, look.role(|roles| roles.note))
}
