// ───────────────────────────────────────────────────────────────────
// MODULE: Group Heading
// ───────────────────────────────────────────────────────────────────

//! The heading line a group of activity rows draws above its own rows.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::style::look::Look;
use crate::text::printable;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The heading line a group of activity rows draws above its own rows.
pub fn line(title: &str, width: usize, look: &Look) -> Line<'static> {
    clip_spans(
        vec![Span::styled(
            printable(title),
            look.role(|roles| roles.group_heading),
        )],
        width,
        look.glyph(|glyphs| glyphs.ellipsis),
    )
}
