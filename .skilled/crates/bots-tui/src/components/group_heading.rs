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

/// The heading line a group draws above its own rows, naming how many rows the group holds.
pub fn line(title: &str, count: usize, width: usize, look: &Look) -> Line<'static> {
    clip_spans(
        vec![Span::styled(
            format!("{} {count}", printable(title)),
            look.role(|roles| roles.group_heading),
        )],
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

    /// The count rides on the heading's own line in the heading's own role, so a group reads as
    /// one quiet line above its rows and never as a row of its own.
    #[test]
    fn the_heading_names_the_count_of_its_rows() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let drawn = line("Needs you", 2, 24, &look);
        assert_eq!(drawn.spans.len(), 1);
        assert_eq!(drawn.spans[0].content, "Needs you 2");
        assert_eq!(drawn.spans[0].style, look.role(|roles| roles.group_heading));
    }
}
