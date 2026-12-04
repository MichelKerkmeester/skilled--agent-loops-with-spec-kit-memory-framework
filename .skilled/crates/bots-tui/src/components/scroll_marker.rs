// ───────────────────────────────────────────────────────────────────
// MODULE: Scroll Marker
// ───────────────────────────────────────────────────────────────────

//! The two markers a scrolled transcript draws: the count hidden above it and the count hidden
//! below it, each naming the key that walks back to it.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::Line;
use unicode_width::UnicodeWidthStr;

use crate::style::look::Look;
use crate::text::{clip, count};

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
    let up = look.glyph(|glyphs| glyphs.arrow_up);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let text = format!(
        "  {up} {} {separator} PgUp",
        count(n, "earlier message", "earlier messages")
    );
    Line::styled(
        clip(&text, width, look.glyph(|glyphs| glyphs.ellipsis)),
        look.role(|roles| roles.note),
    )
}

/// The line naming the messages below the scrolled window, drawn from the marker itself.
pub fn newer_line(n: usize, width: usize, look: &Look) -> Line<'static> {
    Line::styled(newer_marker(n, width, look), look.role(|roles| roles.note))
}
