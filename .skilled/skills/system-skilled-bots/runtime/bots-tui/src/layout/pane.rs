// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Geometry
// ───────────────────────────────────────────────────────────────────

//! Where a pane's title, list window and detail column sit inside the body band.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::style::metrics::{DETAIL_FROM, DOCK_FROM_ROWS, DOCK_ROWS, SIDEBAR_LIST};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The blank columns between a list and its detail text beside the bots sidebar, so the two read
/// as one page rather than as two panes.
const SIDEBAR_GAP: u16 = 3;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// What a body holds, which decides how much room its list keeps and whether a detail column
/// stands beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneKind {
    /// The rows body of the chat tab, which holds one column at every width: the caption, the
    /// transcript, the ask and the composer share one margin, so the body keeps a column at each
    /// side and draws no detail column and no rule.
    Chat,
    /// A body that holds no rows, such as the empty, loading, error, filter-miss and first-run
    /// pages, so it keeps a column at each side and draws no detail column.
    Page,
    /// The rows body of a list tab, which draws its detail text beside the list once the body is
    /// wide enough and the list alone below that width.
    List,
    /// The rows body of a list tab beside the bots sidebar, which keeps the fixed list width and
    /// hands the room the sidebar leaves to its detail text.
    SidebarList,
    /// A body that holds no rows beside the bots sidebar, which starts at the pane's own first
    /// column because the divider in front of it is margin enough.
    SidebarPage,
}

/// Where one pane's title, list window and detail column sit inside the body band.
pub struct Geometry {
    /// The rectangle the list lines draw into.
    pub list: Rect,
    /// The column the vertical rule draws in, if the body splits its band with one. No pane splits
    /// it today, so no geometry sets it.
    pub rule: Option<u16>,
    /// The rectangle the detail lines draw into, present where the body has a detail column: a list
    /// body wide enough to put its detail text beside the list.
    pub detail: Option<Rect>,
    /// The rectangle a docked detail draws into, present where the body has no room for a column
    /// and the rows to spare for the dock: one rule row, the detail lines and a blank row.
    pub dock: Option<Rect>,
    /// How many list lines fit below the title and its blank row.
    pub visible: usize,
    /// The display width the list lines are cut to.
    pub width: usize,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Splits the body band into the title row, the list window and the detail column.
///
/// A page, a transcript and a list keep one column free at each side of their band, so a focus mark
/// at the start of a row, a band behind a turn and an age at the end of a line never sit against
/// the pane's edge or against the detail text. A list body hands the right-hand half to its detail
/// text once the body reaches `DETAIL_FROM`, and a transcript never splits, because it reads as one
/// column of turns at every width. A body beside the bots sidebar keeps none of that inset, because
/// the blank column and the divider in front of the pane already hold a row off the screen's own
/// edge. A list body too narrow for that column and tall enough to spare the bottom rows docks four
/// lines of the same detail there instead.
pub fn geometry(area: Rect, kind: PaneKind) -> Geometry {
    if kind == PaneKind::SidebarList {
        return beside_the_sidebar_list(area);
    }
    if kind == PaneKind::SidebarPage {
        return beside_the_sidebar_page(area);
    }
    if kind == PaneKind::List && area.width >= DETAIL_FROM {
        return beside_the_list(area);
    }
    // A list body too narrow for the detail column and tall enough to spare the bottom rows docks
    // its detail there instead, because a reader whose keyboard covers the top of the frame cannot
    // page to a column the body never had.
    let docked = kind == PaneKind::List && area.height >= DOCK_FROM_ROWS;
    let list_width = area.width.saturating_sub(2);
    let dock = if docked { DOCK_ROWS } else { 0 };
    Geometry {
        list: Rect::new(
            area.x.saturating_add(1),
            area.y.saturating_add(2),
            list_width,
            area.height.saturating_sub(2).saturating_sub(dock),
        ),
        rule: None,
        detail: None,
        dock: docked.then(|| {
            Rect::new(
                area.x.saturating_add(1),
                area.y.saturating_add(area.height).saturating_sub(DOCK_ROWS),
                list_width,
                DOCK_ROWS,
            )
        }),
        visible: usize::from(area.height.saturating_sub(2).saturating_sub(dock)),
        width: usize::from(list_width),
    }
}

impl Geometry {
    /// The rows of the body a dock takes, which the list window gives up so the selected row can
    /// never scroll under the rule it draws.
    pub fn docked_rows(&self) -> usize {
        self.dock.map_or(0, |dock| usize::from(dock.height))
    }
}

/// The list and its detail text side by side, which a list body takes from `DETAIL_FROM` up.
///
/// The list keeps the left half of the body from one column in, the detail text starts three
/// blank columns past the list and stops two columns before the area's edge, and no rule stands
/// between them, so the two read as one page rather than as two panes.
fn beside_the_list(area: Rect) -> Geometry {
    let list_width = area.width.saturating_sub(2) / 2;
    let detail_width = area.width.saturating_sub(list_width).saturating_sub(6);
    let list = Rect::new(
        area.x.saturating_add(1),
        area.y.saturating_add(2),
        list_width,
        area.height.saturating_sub(2),
    );
    let detail = Rect::new(
        area.x.saturating_add(list_width).saturating_add(4),
        area.y,
        detail_width,
        area.height,
    );
    Geometry {
        list,
        rule: None,
        detail: Some(detail),
        dock: None,
        visible: usize::from(area.height.saturating_sub(2)),
        width: usize::from(list_width),
    }
}

/// The list and its detail text inside the pane the bots sidebar leaves.
///
/// The list starts at the pane's own first column, because the blank column and the divider before
/// it are the margin the other splits keep, and it holds one width as the frame widens. Three
/// blank columns stand between the list and the detail text, which runs to the pane's right edge,
/// and no rule stands between them.
fn beside_the_sidebar_list(area: Rect) -> Geometry {
    let band = SIDEBAR_LIST.saturating_add(SIDEBAR_GAP);
    let list = Rect::new(
        area.x,
        area.y.saturating_add(2),
        SIDEBAR_LIST,
        area.height.saturating_sub(2),
    );
    let detail = Rect::new(
        area.x.saturating_add(band),
        area.y,
        area.width.saturating_sub(band),
        area.height,
    );
    Geometry {
        list,
        rule: None,
        detail: Some(detail),
        dock: None,
        visible: usize::from(area.height.saturating_sub(2)),
        width: usize::from(SIDEBAR_LIST),
    }
}

/// A body that holds no rows beside the bots sidebar.
///
/// It starts at the pane's own first column and keeps the pane's whole width, because the blank
/// column and the divider in front of it are the margin a page keeps in a full-width body.
fn beside_the_sidebar_page(area: Rect) -> Geometry {
    Geometry {
        list: Rect::new(
            area.x,
            area.y.saturating_add(2),
            area.width,
            area.height.saturating_sub(2),
        ),
        rule: None,
        detail: None,
        dock: None,
        visible: usize::from(area.height.saturating_sub(2)),
        width: usize::from(area.width),
    }
}

/// The blank rows to put after each block, one entry per block and none after the last.
///
/// Blank rows between groups stay as far as they fit, from the top, with one left under the list.
/// A list that does not fit with all of its blank rows draws none of them, nor the one under it,
/// because a row of content is worth more than the air between two blocks.
pub fn rhythm(heights: &[usize], rows: usize) -> Vec<usize> {
    let mut gaps = vec![0; heights.len()];
    let total = heights.iter().sum::<usize>();
    // One blank row is kept under the list, so a list with no room for it draws no blank at all.
    let Some(mut spare) = rows.checked_sub(total.saturating_add(1)) else {
        return gaps;
    };
    for gap in gaps.iter_mut().take(heights.len().saturating_sub(1)) {
        if spare == 0 {
            break;
        }
        *gap = 1;
        spare -= 1;
    }
    gaps
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// The eight-block fixture every blank-row case reads, so one case is comparable with the next.
    const HEIGHTS: [usize; 8] = [1, 5, 2, 3, 2, 2, 2, 3];

    /// A page keeps a column at each side of its band, so a line never sits against the pane's
    /// edge, and the width a line is cut to is the width it draws in.
    #[test]
    fn geometry_keeps_a_column_at_each_side_of_a_page() {
        let g = geometry(Rect::new(0, 0, 80, 10), PaneKind::Page);
        assert_eq!(g.list, Rect::new(1, 2, 78, 8));
        assert_eq!(g.width, 78);
        assert_eq!(g.visible, 8);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, None);
    }

    /// A page draws no detail column even on a wide body, because a body with no rows has nothing
    /// to put beside them and a rule between the two would frame the empty half as a pane.
    #[test]
    fn geometry_gives_a_wide_page_no_detail_column() {
        let g = geometry(Rect::new(0, 0, 120, 10), PaneKind::Page);
        assert_eq!(g.list, Rect::new(1, 2, 118, 8));
        assert_eq!(g.width, 118);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, None);
    }

    /// A transcript keeps a column free at each side of its band like a page, so a turn's mark and
    /// the facts under a turn never sit against the pane's edge.
    #[test]
    fn geometry_chat_keeps_a_column_at_each_side() {
        let g = geometry(Rect::new(0, 0, 80, 10), PaneKind::Chat);
        assert_eq!(g.list, Rect::new(1, 2, 78, 8));
        assert_eq!(g.width, 78);
        assert_eq!(g.visible, 8);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, None);
    }

    /// A transcript holds one column at every width, so no split, no rule and no detail column ever
    /// stands beside a turn on a wide body.
    #[test]
    fn geometry_chat_holds_one_column_at_every_width() {
        for width in [100, 120, 140] {
            let g = geometry(Rect::new(0, 0, width, 10), PaneKind::Chat);
            assert_eq!(g.list, Rect::new(1, 2, width - 2, 8), "at {width} columns");
            assert_eq!(g.width, usize::from(width - 2), "at {width} columns");
            assert_eq!(g.rule, None, "at {width} columns");
            assert_eq!(g.detail, None, "at {width} columns");
        }
    }

    /// The margin is read from the area and not from the frame's corner, so a transcript that
    /// starts away from it keeps the same column at each side.
    #[test]
    fn geometry_chat_reads_its_margin_from_the_area() {
        let g = geometry(Rect::new(5, 3, 80, 10), PaneKind::Chat);
        assert_eq!(g.list, Rect::new(6, 5, 78, 8));
    }

    /// A list body below the split width draws the list alone, so a body one column short of the
    /// split reads as the page it is rather than as a list squeezed into half of it.
    #[test]
    fn geometry_list_below_the_split_draws_the_list_alone() {
        let g = geometry(Rect::new(0, 0, 99, 10), PaneKind::List);
        assert_eq!(g.list, Rect::new(1, 2, 97, 8));
        assert_eq!(g.width, 97);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, None);
    }

    /// A list body too narrow for the column and tall enough to spare the bottom rows docks its
    /// detail there: the list keeps the rows above the rule and the dock takes the six under it, so
    /// a phone shows the selected row's facts where its keyboard leaves the room.
    #[test]
    fn geometry_list_docks_its_detail_on_a_phone() {
        let g = geometry(Rect::new(0, 0, 46, 36), PaneKind::List);
        assert_eq!(g.list, Rect::new(1, 2, 44, 28));
        assert_eq!(g.width, 44);
        assert_eq!(g.visible, 28);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, None);
        assert_eq!(g.dock, Some(Rect::new(1, 30, 44, 6)));
        assert_eq!(g.docked_rows(), 6);
    }

    /// One row short of the dock height, a list body draws the list alone, because the rows a dock
    /// would take are worth more to a list that is still short of the room to hold it.
    #[test]
    fn geometry_list_below_the_dock_height_draws_the_list_alone() {
        let g = geometry(Rect::new(0, 0, 46, 27), PaneKind::List);
        assert_eq!(g.list, Rect::new(1, 2, 44, 25));
        assert_eq!(g.dock, None);
        assert_eq!(g.docked_rows(), 0);

        let g = geometry(Rect::new(0, 0, 46, 28), PaneKind::List);
        assert_eq!(g.dock, Some(Rect::new(1, 22, 44, 6)));
    }

    /// A body from the split width up never docks, because the column beside the list already
    /// holds the same detail and a rule across the bottom would frame a second copy of it.
    #[test]
    fn geometry_list_from_the_split_width_draws_the_column_alone() {
        let g = geometry(Rect::new(0, 0, 100, 36), PaneKind::List);
        assert_eq!(g.dock, None);
        assert_eq!(g.docked_rows(), 0);
        assert_eq!(g.detail, Some(Rect::new(53, 0, 45, 36)));
    }

    /// A page and a transcript hold no rows to dock a detail for, so neither takes the bottom rows
    /// of the body however narrow and tall it is.
    #[test]
    fn geometry_page_and_chat_never_dock() {
        for kind in [PaneKind::Page, PaneKind::Chat] {
            let g = geometry(Rect::new(0, 0, 46, 36), kind);
            assert_eq!(g.dock, None, "a {kind:?} body docks a detail");
            assert_eq!(
                g.docked_rows(),
                0,
                "a {kind:?} body gives up rows to a dock"
            );
        }
    }

    /// A list body at the split width gives its right-hand half to the detail text, three blank
    /// columns past the list and two columns short of the area's edge, with no rule between them.
    #[test]
    fn geometry_list_splits_at_a_hundred_columns() {
        let g = geometry(Rect::new(0, 0, 100, 10), PaneKind::List);
        assert_eq!(g.list, Rect::new(1, 2, 49, 8));
        assert_eq!(g.width, 49);
        assert_eq!(g.visible, 8);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, Some(Rect::new(53, 0, 45, 10)));
    }

    /// The split widens with the body, so the detail text keeps the larger half at 120 columns and
    /// the list keeps one column of air on each side of it.
    #[test]
    fn geometry_list_splits_at_a_hundred_and_twenty_columns() {
        let g = geometry(Rect::new(0, 0, 120, 10), PaneKind::List);
        assert_eq!(g.list, Rect::new(1, 2, 59, 8));
        assert_eq!(g.width, 59);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, Some(Rect::new(63, 0, 55, 10)));
    }

    /// A band narrower than its two insets holds no list column rather than a width below zero,
    /// so a tiny pane draws an empty list and never a wrapped one.
    #[test]
    fn geometry_never_draws_a_negative_list() {
        let g = geometry(Rect::new(0, 0, 1, 6), PaneKind::Page);
        assert_eq!(g.list, Rect::new(1, 2, 0, 4));
        assert_eq!(g.width, 0);
    }

    /// A list beside the bots sidebar starts at the pane's own first column and keeps the fixed
    /// list width, with three blank columns and then the detail text to the pane's right edge.
    #[test]
    fn geometry_sidebar_list_keeps_the_fixed_list_and_the_detail_beside_it() {
        let g = geometry(Rect::new(32, 2, 106, 35), PaneKind::SidebarList);
        assert_eq!(g.list, Rect::new(32, 4, 48, 33));
        assert_eq!(g.width, 48);
        assert_eq!(g.visible, 33);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, Some(Rect::new(83, 2, 55, 35)));

        let g = geometry(Rect::new(32, 2, 98, 35), PaneKind::SidebarList);
        assert_eq!(g.list, Rect::new(32, 4, 48, 33));
        assert_eq!(g.detail, Some(Rect::new(83, 2, 47, 35)));
    }

    /// A page beside the bots sidebar starts at the pane's own first column and keeps the pane's
    /// whole width, so the divider in front of it stands in for the inset a page keeps.
    #[test]
    fn geometry_sidebar_page_starts_at_the_pane_edge() {
        let g = geometry(Rect::new(32, 2, 106, 35), PaneKind::SidebarPage);
        assert_eq!(g.list, Rect::new(32, 4, 106, 33));
        assert_eq!(g.width, 106);
        assert_eq!(g.visible, 33);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, None);

        let g = geometry(Rect::new(32, 2, 98, 35), PaneKind::SidebarPage);
        assert_eq!(g.list, Rect::new(32, 4, 98, 33));
        assert_eq!(g.width, 98);
    }

    /// Blank rows go between the blocks in order while the spare rows last, and the row left
    /// under the list is kept for the list, so a short pane loses the air before it loses a row.
    #[test]
    fn rhythm_keeps_the_blanks_that_fit_from_the_top() {
        assert_eq!(rhythm(&HEIGHTS, 25), vec![1, 1, 1, 1, 0, 0, 0, 0]);
        assert_eq!(rhythm(&HEIGHTS, 40), vec![1, 1, 1, 1, 1, 1, 1, 0]);
        assert_eq!(rhythm(&HEIGHTS, 22), vec![1, 0, 0, 0, 0, 0, 0, 0]);
    }

    /// A list that does not fit with its blanks draws none of them, nor the one under it, because
    /// a blank row taken from a list that overflows hides a row the reader came to see.
    #[test]
    fn rhythm_drops_every_blank_row_when_the_content_does_not_fit() {
        assert_eq!(rhythm(&HEIGHTS, 20), vec![0; 8]);
        assert_eq!(rhythm(&HEIGHTS, 21), vec![0; 8]);
    }
}
