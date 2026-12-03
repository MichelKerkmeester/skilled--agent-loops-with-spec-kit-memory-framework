// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Geometry
// ───────────────────────────────────────────────────────────────────

//! Where a pane's title, list window and detail column sit inside the body band.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::style::metrics::{DETAIL_BAND, DETAIL_FROM, SIDEBAR_LIST, WIDE};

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
    /// A chat transcript, whose rows fill their cell, so it runs edge to edge and keeps the
    /// detail column the chat pane was drawn with.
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
    /// The column the vertical rule draws in, present only on a wide chat body, which is the one
    /// split that separates its two halves with a rule.
    pub rule: Option<u16>,
    /// The rectangle the detail lines draw into, present where the body has a detail column: a
    /// wide chat body or a list body wide enough to put its detail text beside the list.
    pub detail: Option<Rect>,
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
/// A page and a list keep one column free at each side of their band, so a focus mark at the start
/// of a row and an age at its end never sit against the pane's edge or against the detail text. A
/// transcript takes the whole band, which is what a pane whose rows fill their cell wants. A list
/// body hands the right-hand half to its detail text once the body reaches `DETAIL_FROM`. A body
/// beside the bots sidebar keeps none of that inset, because the blank column and the divider in
/// front of the pane already hold a row off the screen's own edge.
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
    let wide = kind == PaneKind::Chat && area.width >= WIDE;
    let band = if wide {
        area.width.saturating_sub(DETAIL_BAND)
    } else {
        area.width
    };
    let (x, list_width) = if kind == PaneKind::Chat {
        (area.x, band)
    } else {
        (area.x.saturating_add(1), band.saturating_sub(2))
    };
    let list = Rect::new(
        x,
        area.y.saturating_add(2),
        list_width,
        area.height.saturating_sub(2),
    );
    let (rule, detail) = if wide {
        let column = area.x.saturating_add(band);
        let width = area.width.saturating_sub(band).saturating_sub(1);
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

    /// A transcript takes the whole band from the area's own first column, so a pane whose rows
    /// fill their cell draws no column of air at either side.
    #[test]
    fn geometry_chat_takes_the_whole_band() {
        let g = geometry(Rect::new(0, 0, 80, 10), PaneKind::Chat);
        assert_eq!(g.list, Rect::new(0, 2, 80, 8));
        assert_eq!(g.width, 80);
        assert_eq!(g.visible, 8);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, None);
    }

    /// The inset is read from the area and not from the frame's corner, so a pane that starts
    /// away from it keeps the same column at each side.
    #[test]
    fn geometry_reads_the_inset_from_the_area() {
        let g = geometry(Rect::new(5, 3, 80, 10), PaneKind::Page);
        assert_eq!(g.list, Rect::new(6, 5, 78, 8));
    }

    /// A transcript keeps its rule and its detail column where they were, so the chat pane reads
    /// as it did while the list tabs take their own split.
    #[test]
    fn geometry_chat_keeps_the_rule_and_the_detail_of_a_wide_body() {
        let g = geometry(Rect::new(0, 0, 120, 10), PaneKind::Chat);
        assert_eq!(g.list, Rect::new(0, 2, 72, 8));
        assert_eq!(g.width, 72);
        assert_eq!(g.rule, Some(72));
        assert_eq!(g.detail, Some(Rect::new(73, 0, 47, 10)));
    }

    /// A wide transcript ends its list at the rule's own column, so the list and the detail still
    /// meet at the rule and the list takes every column the detail leaves it.
    #[test]
    fn geometry_chat_ends_the_list_at_the_rule() {
        let g = geometry(Rect::new(5, 3, 120, 10), PaneKind::Chat);
        assert_eq!(g.list, Rect::new(5, 5, 72, 8));
        assert_eq!(g.width, 72);
        assert_eq!(g.rule, Some(77));
        assert_eq!(g.detail, Some(Rect::new(78, 3, 47, 10)));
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
