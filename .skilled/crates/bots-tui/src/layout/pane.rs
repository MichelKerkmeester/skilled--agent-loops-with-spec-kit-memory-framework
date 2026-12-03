// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Geometry
// ───────────────────────────────────────────────────────────────────

//! Where a pane's title, list window and detail column sit inside the body band.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::style::metrics::{DETAIL_BAND, WIDE};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// Where one pane's title, list window and detail column sit inside the body band.
pub struct Geometry {
    /// The rectangle the list lines draw into.
    pub list: Rect,
    /// The column the vertical rule draws in, present only when the body is wide.
    pub rule: Option<u16>,
    /// The rectangle the detail lines draw into, present only when the body is wide.
    pub detail: Option<Rect>,
    /// How many list lines fit below the title and its blank row.
    pub visible: usize,
    /// The display width the list lines are cut to.
    pub width: usize,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Splits the body band into the title row, the list window and the detail column.
pub fn geometry(area: Rect) -> Geometry {
    let wide = area.width >= WIDE;
    let list_width = if wide {
        area.width.saturating_sub(DETAIL_BAND)
    } else {
        area.width
    };
    let list = Rect::new(
        area.x,
        area.y.saturating_add(2),
        list_width,
        area.height.saturating_sub(2),
    );
    let (rule, detail) = if wide {
        let column = area.x.saturating_add(list_width);
        let width = area.width.saturating_sub(list_width).saturating_sub(1);
        (
            Some(column),
            Some(Rect::new(
                column.saturating_add(1),
                area.y,
                width,
                area.height,
            )),
        )
    } else {
        (None, None)
    };
    Geometry {
        list,
        rule,
        detail,
        visible: usize::from(area.height.saturating_sub(2)),
        width: usize::from(list_width),
    }
}
