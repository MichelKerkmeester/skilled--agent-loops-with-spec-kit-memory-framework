// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Geometry
// ───────────────────────────────────────────────────────────────────

//! Where a body's panes, list window and detail text sit inside the main region.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::layout::frame::PANE_GAP;
use crate::style::metrics::{DETAIL_FROM, DOCK_FROM_ROWS, DOCK_ROWS, SIDEBAR_LIST};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The columns a pane's rule and its padding take at each side of its text: the rule's own
/// column and one blank column inside it.
const INSET_COLUMNS: u16 = 2;

/// The rows a pane's rule takes above and below its text.
const INSET_ROWS: u16 = 1;

/// The pane height from which a pane draws its rule: both edges and one row of text between them.
pub const RULED_FROM_ROWS: u16 = 3;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// What a body holds, which decides how much room its list keeps and whether a detail pane
/// stands beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneKind {
    /// The rows body of the chat tab, which holds one pane at every width: the transcript, the
    /// ask and the composer share its text columns.
    Chat,
    /// A body that holds no rows, such as the empty, loading, error, filter-miss and first-run
    /// pages, so it holds one pane and no detail pane.
    Page,
    /// The rows body of a list tab, which puts its detail in a pane of its own beside the list once
    /// the region is wide enough and draws the list alone below that width.
    List,
    /// The rows body of a list tab beside the bots column, which keeps the fixed list width and
    /// hands the room the column leaves to its detail pane.
    SidebarList,
    /// A body that holds no rows beside the bots column.
    SidebarPage,
}

/// Where one body's panes, list window and detail text sit inside the main region.
pub struct Geometry {
    /// The list's pane, its rule included, which carries the body's title on its top rule.
    pub frame: Rect,
    /// The detail's pane, its rule included, present where a detail pane stands beside the list.
    pub detail_frame: Option<Rect>,
    /// The rectangle the list lines draw into.
    pub list: Rect,
    /// The column the vertical rule draws in, if the body splits its band with one. No pane splits
    /// it today, so no geometry sets it.
    pub rule: Option<u16>,
    /// The rectangle the detail lines draw into, inside the detail pane.
    pub detail: Option<Rect>,
    /// The rectangle a docked detail draws into, present where the body has no room for a detail
    /// pane and the rows to spare for the dock: one rule row, the detail lines and a blank row.
    pub dock: Option<Rect>,
    /// How many list lines fit in the list's pane.
    pub visible: usize,
    /// The display width the list lines are cut to.
    pub width: usize,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The text rectangle inside the compact bots column: one row in from its top and bottom rules and
/// only the side's own column in from each side, because the column is too narrow to spare a blank
/// beside a tile.
pub fn compact_inset(frame: Rect) -> Rect {
    Rect::new(
        frame.x.saturating_add(1),
        frame.y.saturating_add(INSET_ROWS),
        frame.width.saturating_sub(2),
        frame.height.saturating_sub(INSET_ROWS * 2),
    )
}

/// The text rectangle inside a pane: one row under its top rule and over its bottom rule, and the
/// rule's column and one blank column in from each side. A pane too short for both rules and a row
/// between them draws no rule, so it keeps every row and only the side columns.
pub fn inset(frame: Rect) -> Rect {
    if frame.height < RULED_FROM_ROWS {
        return Rect::new(
            frame.x.saturating_add(INSET_COLUMNS),
            frame.y,
            frame.width.saturating_sub(INSET_COLUMNS * 2),
            frame.height,
        );
    }
    Rect::new(
        frame.x.saturating_add(INSET_COLUMNS),
        frame.y.saturating_add(INSET_ROWS),
        frame.width.saturating_sub(INSET_COLUMNS * 2),
        frame.height.saturating_sub(INSET_ROWS * 2),
    )
}

/// Splits the main region into the list's pane, the detail's pane where one stands, and the text
/// rectangles inside them.
///
/// Every body is one pane with its title on the top rule. A list body puts its detail in a second
/// pane one page column to the right once the region reaches `DETAIL_FROM`, the two halves of the
/// region, and beside the bots column the list keeps its fixed width and the detail takes the rest.
/// A list body too narrow for the detail pane and tall enough to spare the bottom rows docks four
/// lines of the same detail inside its own pane instead.
pub fn geometry(area: Rect, kind: PaneKind) -> Geometry {
    let split = match kind {
        PaneKind::SidebarList => Some(SIDEBAR_LIST.saturating_add(INSET_COLUMNS * 2)),
        PaneKind::List if area.width >= DETAIL_FROM => {
            Some(area.width.saturating_sub(PANE_GAP) / 2)
        }
        _ => None,
    };
    if let Some(list_width) = split {
        let frame = Rect::new(area.x, area.y, list_width.min(area.width), area.height);
        let taken = frame.width.saturating_add(PANE_GAP);
        let detail_frame = Rect::new(
            area.x.saturating_add(taken),
            area.y,
            area.width.saturating_sub(taken),
            area.height,
        );
        let list = inset(frame);
        return Geometry {
            frame,
            detail_frame: Some(detail_frame),
            list,
            rule: None,
            detail: Some(inset(detail_frame)),
            dock: None,
            visible: usize::from(list.height),
            width: usize::from(list.width),
        };
    }
    // A list body too narrow for the detail pane and tall enough to spare the bottom rows docks
    // its detail there instead, because a reader whose keyboard covers the top of the frame cannot
    // page to a pane the body never had. The rows are counted inside the pane's rules, as every
    // other row threshold of the frame is.
    let inner = inset(area);
    let docked = kind == PaneKind::List && inner.height >= DOCK_FROM_ROWS;
    let dock = if docked { DOCK_ROWS } else { 0 };
    let list = Rect::new(
        inner.x,
        inner.y,
        inner.width,
        inner.height.saturating_sub(dock),
    );
    Geometry {
        frame: area,
        detail_frame: None,
        list,
        rule: None,
        detail: None,
        dock: docked.then(|| {
            Rect::new(
                inner.x,
                inner
                    .y
                    .saturating_add(inner.height)
                    .saturating_sub(DOCK_ROWS),
                inner.width,
                DOCK_ROWS,
            )
        }),
        visible: usize::from(list.height),
        width: usize::from(list.width),
    }
}

impl Geometry {
    /// The rows of the body a dock takes, which the list window gives up so the selected row can
    /// never scroll under the rule it draws.
    pub fn docked_rows(&self) -> usize {
        self.dock.map_or(0, |dock| usize::from(dock.height))
    }
}

/// The blank rows to put after each block, one entry per block and none after the last.
///
/// Every block after the first stands one blank row below the one before it, so each group
/// heading reads as the start of a section whatever the pane's height.
pub fn rhythm(heights: &[usize], _rows: usize) -> Vec<usize> {
    let mut gaps = vec![1; heights.len()];
    if let Some(last) = gaps.last_mut() {
        *last = 0;
    }
    gaps
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-pane body keeps its text one row inside its rules and two columns inside its sides.
    #[test]
    fn geometry_keeps_the_text_inside_the_rule() {
        for kind in [PaneKind::Chat, PaneKind::Page, PaneKind::SidebarPage] {
            let g = geometry(Rect::new(1, 1, 78, 22), kind);
            assert_eq!(g.frame, Rect::new(1, 1, 78, 22));
            assert_eq!(g.list, Rect::new(3, 2, 74, 20));
            assert_eq!(g.width, 74);
            assert_eq!(g.visible, 20);
            assert_eq!(g.detail, None);
            assert_eq!(g.detail_frame, None);
            assert_eq!(g.dock, None);
        }
    }

    /// A list below the split draws alone, and one tall enough docks its detail inside its pane.
    #[test]
    fn geometry_list_below_the_split_draws_alone_or_docks() {
        let g = geometry(Rect::new(1, 1, 97, 22), PaneKind::List);
        assert_eq!(g.detail, None);
        assert_eq!(g.dock, None);
        let g = geometry(Rect::new(1, 1, 44, 34), PaneKind::List);
        assert_eq!(g.dock, Some(Rect::new(3, 28, 40, DOCK_ROWS)));
        assert_eq!(g.list, Rect::new(3, 2, 40, 26));
        assert_eq!(g.visible, 26);
    }

    /// From the split width the list and its detail stand in two panes one page column apart.
    #[test]
    fn geometry_list_splits_into_two_panes() {
        let g = geometry(Rect::new(1, 1, 98, 28), PaneKind::List);
        assert_eq!(g.frame, Rect::new(1, 1, 48, 28));
        assert_eq!(g.detail_frame, Some(Rect::new(50, 1, 49, 28)));
        assert_eq!(g.list, Rect::new(3, 2, 44, 26));
        assert_eq!(g.detail, Some(Rect::new(52, 2, 45, 26)));
    }

    /// Beside the bots column the list keeps its fixed width and the detail takes the rest.
    #[test]
    fn geometry_sidebar_list_keeps_the_fixed_list() {
        let g = geometry(Rect::new(32, 1, 99, 28), PaneKind::SidebarList);
        assert_eq!(g.frame, Rect::new(32, 1, 52, 28));
        assert_eq!(g.list.width, SIDEBAR_LIST);
        assert_eq!(g.detail_frame, Some(Rect::new(85, 1, 46, 28)));
    }

    /// A region too small for its own rules draws no negative list.
    #[test]
    fn geometry_never_draws_a_negative_list() {
        let g = geometry(Rect::new(0, 0, 1, 1), PaneKind::Page);
        assert_eq!(g.list.width, 0);
        assert_eq!(g.list.area(), 0);
        let g = geometry(Rect::new(0, 0, 10, 2), PaneKind::Page);
        assert_eq!(
            g.list,
            Rect::new(2, 0, 6, 2),
            "a pane too short for its rule keeps its rows"
        );
    }

    /// Every block after the first stands one blank row below the one before it.
    #[test]
    fn rhythm_puts_a_blank_row_between_every_two_blocks() {
        assert_eq!(rhythm(&[1, 5, 2], 3), vec![1, 1, 0]);
        assert_eq!(rhythm(&[4], 40), vec![0]);
        assert!(rhythm(&[], 10).is_empty());
    }
}
