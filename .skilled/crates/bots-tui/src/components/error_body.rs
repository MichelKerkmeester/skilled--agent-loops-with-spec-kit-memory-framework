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
use crate::layout::pane::geometry;
use crate::text::{clip, printable};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The body a pane draws when its first read failed, with the failure's first line.
pub fn error_body(theme: &Theme, area: Rect, pane: &Pane, error: Option<&str>) -> Body {
    let g = geometry(area);
    let first = error
        .and_then(|line| line.lines().next())
        .unwrap_or_default();
    // The two spaces that indent the line come out of the list width, so the line still fits.
    let text = clip(&printable(first), g.width.saturating_sub(2), theme.ascii);
    Body {
        title: Line::from(clip(pane.name, g.width, theme.ascii)),
        lines: vec![
            Line::from(format!("  {text}")),
            Line::from(""),
            Line::from(clip(ERROR_NOTE, g.width, theme.ascii)),
        ],
        detail: Vec::new(),
    }
}
