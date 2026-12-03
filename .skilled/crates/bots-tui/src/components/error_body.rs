// ───────────────────────────────────────────────────────────────────
// MODULE: Error Body
// ───────────────────────────────────────────────────────────────────

//! The body a pane draws when its first read failed.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::components::empty_state::ERROR_NOTE;
use crate::components::pane_frame::{Body, Pane};
use crate::layout::pane::{geometry, PaneKind};
use crate::style::look::Look;
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The body a pane draws when its first read failed, with the failure's first line.
pub fn error_body(look: &Look, area: Rect, pane: &Pane, error: Option<&str>) -> Body {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let g = geometry(area, PaneKind::Page);
    let note = look.role(|roles| roles.note);
    let first = error
        .and_then(|line| line.lines().next())
        .unwrap_or_default();
    // The two spaces that indent the line come out of the list width, so the line still fits.
    let text = clip(&printable(first), g.width.saturating_sub(2), ellipsis);
    Body {
        title: Line::from(clip(pane.name, g.width, ellipsis)),
        lines: vec![
            Line::styled(format!("  {text}"), note),
            Line::from(""),
            Line::styled(clip(ERROR_NOTE, g.width, ellipsis), note),
        ],
        detail: Vec::new(),
        kind: PaneKind::Page,
    }
}
