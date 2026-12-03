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

use crate::text::{clip, count};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The marker for the messages below a scrolled window, shortened to the longest form that fits.
///
/// The full form names the count and the key that returns to the bottom. A frame too narrow for it
/// drops the noun and then the key, so the marker never wraps and never ends mid-word.
pub fn newer_marker(n: usize, width: usize) -> String {
    let full = format!(
        "  \u{2193} {} \u{b7} PgDn",
        count(n, "newer message", "newer messages")
    );
    if UnicodeWidthStr::width(full.as_str()) <= width {
        return full;
    }
    let short = format!("  \u{2193} {n} newer \u{b7} PgDn");
    if UnicodeWidthStr::width(short.as_str()) <= width {
        return short;
    }
    format!("  \u{2193} {n}")
}

/// The line naming the messages above the scrolled window, with the key that returns to them.
pub fn earlier_line(n: usize, width: usize, ascii: bool) -> Line<'static> {
    Line::from(clip(
        &format!(
            "  \u{2191} {} \u{b7} PgUp",
            count(n, "earlier message", "earlier messages")
        ),
        width,
        ascii,
    ))
}

/// The line naming the messages below the scrolled window, drawn from the marker itself.
pub fn newer_line(n: usize, width: usize) -> Line<'static> {
    Line::from(newer_marker(n, width))
}
