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

/// The heading line a group draws above its own rows: its name in the heading's weight, then how
/// many rows it holds in the quiet ink, so the name is what the eye lands on.
pub fn line(title: &str, count: usize, width: usize, look: &Look) -> Line<'static> {
    clip_spans(
        vec![
            Span::styled(printable(title), look.role(|roles| roles.group_heading)),
            Span::styled(format!(" {count}"), look.role(|roles| roles.row_meta)),
        ],
        width,
        look.glyph(|glyphs| glyphs.ellipsis),
    )
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The name takes the heading's weight and the count after it the quiet ink.
    #[test]
    fn the_heading_names_the_count_of_its_rows() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let drawn = line("Needs you", 2, 24, &look);
        assert_eq!(drawn.spans.len(), 2);
        assert_eq!(drawn.spans[0].content, "Needs you");
        assert_eq!(drawn.spans[0].style, look.role(|roles| roles.group_heading));
        assert_eq!(drawn.spans[1].content, " 2");
        assert_eq!(drawn.spans[1].style, look.role(|roles| roles.row_meta));
    }
}
