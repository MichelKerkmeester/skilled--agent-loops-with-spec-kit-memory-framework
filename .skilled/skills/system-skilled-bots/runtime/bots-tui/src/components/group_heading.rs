// ───────────────────────────────────────────────────────────────────
// MODULE: Group Heading
// ───────────────────────────────────────────────────────────────────

//! The heading line a group of activity rows draws above its own rows.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::style::look::{Look, Surface};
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

/// How a folding group's heading stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    /// Folded: the heading alone, its rows hidden.
    Closed,
    /// Open because the selection stands on one of its rows.
    Open,
    /// The selection stands on the heading itself, which opens the group.
    Selected,
}

/// The heading of a group that folds: a mark that says whether its rows show, then its name and
/// how many rows it holds. The selected heading takes the focus mark and stands on the selection
/// band, as a selected row does, so it still reads as chosen with no colour.
pub fn fold_line(
    title: &str,
    count: usize,
    fold: Fold,
    width: usize,
    look: &Look,
) -> Line<'static> {
    let banded = look.on(Surface::Selection);
    let look = if fold == Fold::Selected {
        &banded
    } else {
        look
    };
    let (mark, name) = match fold {
        Fold::Closed => (
            look.glyph(|glyphs| glyphs.fold_closed),
            look.role(|roles| roles.group_heading),
        ),
        Fold::Open => (
            look.glyph(|glyphs| glyphs.fold_open),
            look.role(|roles| roles.group_heading),
        ),
        Fold::Selected => (
            look.glyph(|glyphs| glyphs.focus_mark),
            look.role(|roles| roles.group_heading)
                .patch(look.role(|roles| roles.row_band)),
        ),
    };
    clip_spans(
        vec![
            Span::styled(format!("{mark} "), name),
            Span::styled(printable(title), name),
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

    /// A folding heading leads with a mark for each of its three states.
    #[test]
    fn a_folding_heading_marks_its_state() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let words = |fold| -> String {
            fold_line("Done", 4, fold, 24, &look)
                .spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect()
        };
        assert_eq!(words(Fold::Closed), "\u{25b8} Done 4");
        assert_eq!(words(Fold::Open), "\u{25be} Done 4");
        assert_eq!(words(Fold::Selected), "\u{276f} Done 4");
    }
}
