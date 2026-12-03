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
use crate::layout::pane::geometry;
use crate::text::clip;
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The body a pane draws before its first read lands.
pub fn loading_body(theme: &Theme, area: Rect, pane: &Pane) -> Body {
    let g = geometry(area);
    let ellipsis = if theme.ascii { "..." } else { "\u{2026}" };
    let verb = pane.verb;
    let line = format!("  Loading{ellipsis}  bots {verb} --json");
    Body {
        title: Line::from(clip(pane.name, g.width, theme.ascii)),
        lines: vec![Line::from(clip(&line, g.width, theme.ascii))],
        detail: Vec::new(),
    }
}
