// ───────────────────────────────────────────────────────────────────
// MODULE: Error Body
// ───────────────────────────────────────────────────────────────────

//! The body a pane draws when its first read failed.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::components::empty_state::{muted_lines, page_body, title_line, ERROR_NOTE};
use crate::components::pane_frame::{Body, Pane};
use crate::layout::pane::{geometry, PaneKind};
use crate::style::look::Look;
use crate::text::printable;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The body a pane draws when its first read failed.
///
/// The page says what it holds and why it is empty on its first row, and the failure's own first
/// line follows in the quiet ink, wrapped where the pane is narrow, so the reader sees the cause
/// rather than a page that names nothing.
pub fn error_body(look: &Look, area: Rect, _pane: &Pane, error: Option<&str>) -> Body {
    let g = geometry(area, PaneKind::Page);
    let mut lines = vec![title_line(look, ERROR_NOTE, g.width)];
    let first = error
        .and_then(|line| line.lines().next())
        .unwrap_or_default();
    lines.extend(muted_lines(look, &printable(first), g.width));
    page_body(lines)
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use ratatui::text::Line;

    use crate::components::empty_state::title_weight;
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

    /// A failed read says what the pane holds on its first row and puts the read's own error in
    /// the quiet ink under it, so the cause stands beside the empty list rather than behind it.
    #[test]
    fn the_error_page_puts_the_error_under_its_title() {
        let look = look();
        let pane = Pane {
            name: "Activity",
            verb: "activity",
        };
        let body = error_body(
            &look,
            Rect::new(0, 0, 80, 20),
            &pane,
            Some("bots: activity --json exited 1: index locked\na second line"),
        );
        assert_eq!(body.lines.len(), 2);
        assert_eq!(words(&body.lines[0]), "No rows yet. The last read failed.");
        assert_eq!(body.lines[0].style, title_weight(&look));
        assert_eq!(
            words(&body.lines[1]),
            "bots: activity --json exited 1: index locked"
        );
        assert_eq!(body.lines[1].style, look.role(|roles| roles.row_meta));
    }

    /// A read that failed with no line to name says what the pane holds and stops, so a failure
    /// with no word from the runtime never draws an empty row under the title.
    #[test]
    fn a_failure_with_no_line_draws_the_title_alone() {
        let pane = Pane {
            name: "Inbox",
            verb: "inbox",
        };
        let body = error_body(&look(), Rect::new(0, 0, 80, 20), &pane, None);
        assert_eq!(body.lines.len(), 1);
        assert_eq!(words(&body.lines[0]), "No rows yet. The last read failed.");
    }
}
