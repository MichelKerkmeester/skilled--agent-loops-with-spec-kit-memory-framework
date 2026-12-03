// ───────────────────────────────────────────────────────────────────
// MODULE: Loading Body
// ───────────────────────────────────────────────────────────────────

//! The body a pane draws before its first read lands.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Span;

use crate::components::clip_spans;
use crate::components::empty_state::{page_body, title_weight};
use crate::components::pane_frame::{Body, Pane};
use crate::layout::pane::{geometry, PaneKind};
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The body a pane draws before its first read lands.
///
/// The wait is one line where the first row of the list will stand: what is loading on the page's
/// own weight, and the command that fills the pane in the quiet ink after it, so a reader can run
/// the same read rather than wait on a word.
pub fn loading_body(look: &Look, area: Rect, pane: &Pane) -> Body {
    let g = geometry(area, PaneKind::Page);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let verb = pane.verb;
    let line = clip_spans(
        vec![
            Span::styled(format!("Loading {verb}{ellipsis}"), title_weight(look)),
            Span::styled(
                format!("  bots {verb} --json"),
                look.role(|roles| roles.row_meta),
            ),
        ],
        g.width,
        ellipsis,
    );
    page_body(vec![line])
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The wait is the first row of the page, naming the tab that is loading in the page's own
    /// weight and the command that fills it in the quiet one, with no glyph of its own.
    #[test]
    fn the_loading_page_names_the_tab_and_the_command_that_fills_it() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let pane = Pane {
            name: "Activity",
            verb: "activity",
        };
        let body = loading_body(&look, Rect::new(0, 0, 80, 20), &pane);
        assert!(body.title.spans.is_empty(), "the page carries no title row");
        assert_eq!(body.lines.len(), 1);
        let line = &body.lines[0];
        assert_eq!(line.spans[0].content.as_ref(), "Loading activity\u{2026}");
        assert_eq!(line.spans[0].style, title_weight(&look));
        assert_eq!(line.spans[1].content.as_ref(), "  bots activity --json");
        assert_eq!(line.spans[1].style, look.role(|roles| roles.row_meta));
        assert!(body.detail.is_empty(), "a page draws no detail column");
        assert_eq!(body.kind, PaneKind::Page);
    }
}
