// ───────────────────────────────────────────────────────────────────
// MODULE: Loading Body
// ───────────────────────────────────────────────────────────────────

//! The body a pane draws before its first read lands.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::components::pane_frame::{Body, Pane};
use crate::layout::pane::{geometry, PaneKind};
use crate::style::look::Look;
use crate::text::clip;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The body a pane draws before its first read lands.
pub fn loading_body(look: &Look, area: Rect, pane: &Pane) -> Body {
    let g = geometry(area, PaneKind::Page);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let verb = pane.verb;
    let line = format!("  Loading{ellipsis}  bots {verb} --json");
    Body {
        title: Line::from(clip(pane.name, g.width, ellipsis)),
        lines: vec![Line::styled(
            clip(&line, g.width, ellipsis),
            look.role(|roles| roles.note),
        )],
        detail: Vec::new(),
        kind: PaneKind::Page,
    }
}
