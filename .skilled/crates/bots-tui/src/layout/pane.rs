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
///
/// A margined list keeps one column free at each side of its band, so a focus mark at the start of
/// a row and an age at its end never sit against the pane's edge or against the rule. A list
/// without the margin takes the whole band, which is what a pane whose rows fill their cell wants.
pub fn geometry(area: Rect, margin: bool) -> Geometry {
    let wide = area.width >= WIDE;
    let band = if wide {
        area.width.saturating_sub(DETAIL_BAND)
    } else {
        area.width
    };
    let (x, list_width) = if margin {
        (area.x.saturating_add(1), band.saturating_sub(2))
    } else {
        (area.x, band)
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
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// The eight-block fixture every blank-row case reads, so one case is comparable with the next.
    const HEIGHTS: [usize; 8] = [1, 5, 2, 3, 2, 2, 2, 3];

    /// The list keeps a column at each side of its band, so a focus mark at the start of a row and
    /// an age at its end stay off the pane's edge, and the width a row is cut to is the width it
    /// draws in.
    #[test]
    fn geometry_keeps_a_column_at_each_side_of_the_list() {
        let g = geometry(Rect::new(0, 0, 80, 10), true);
        assert_eq!(g.list, Rect::new(1, 2, 78, 8));
        assert_eq!(g.width, 78);
        assert_eq!(g.visible, 8);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, None);
    }

    /// A list without the margin takes the whole band from the area's own first column, so a pane
    /// whose rows fill their cell draws no column of air at either side.
    #[test]
    fn geometry_without_the_margin_takes_the_whole_band() {
        let g = geometry(Rect::new(0, 0, 80, 10), false);
        assert_eq!(g.list, Rect::new(0, 2, 80, 8));
        assert_eq!(g.width, 80);
        assert_eq!(g.visible, 8);
        assert_eq!(g.rule, None);
        assert_eq!(g.detail, None);
    }

    /// The margin is read from the area and not from the frame's corner, so a pane that starts
    /// away from it keeps the same column at each side.
    #[test]
    fn geometry_reads_the_margin_from_the_area() {
        let g = geometry(Rect::new(5, 3, 80, 10), true);
        assert_eq!(g.list, Rect::new(6, 5, 78, 8));
    }

    /// A wide body keeps its rule and its detail column where they were, so the list's margin
    /// moves the list alone and the two panes still meet at the rule.
    #[test]
    fn geometry_keeps_the_rule_and_the_detail_of_a_wide_body() {
        let g = geometry(Rect::new(0, 0, 120, 10), true);
        assert_eq!(g.list, Rect::new(1, 2, 70, 8));
        assert_eq!(g.width, 70);
        assert_eq!(g.rule, Some(72));
        assert_eq!(g.detail, Some(Rect::new(73, 0, 47, 10)));
    }

    /// A wide body without the margin ends its list at the rule's own column, so the list and the
    /// detail still meet at the rule and the list takes every column the detail leaves it.
    #[test]
    fn geometry_without_the_margin_ends_the_list_at_the_rule() {
        let g = geometry(Rect::new(5, 3, 120, 10), false);
        assert_eq!(g.list, Rect::new(5, 5, 72, 8));
        assert_eq!(g.width, 72);
        assert_eq!(g.rule, Some(77));
        assert_eq!(g.detail, Some(Rect::new(78, 3, 47, 10)));
    }

    /// A band narrower than its two margins holds no list column rather than a width below zero,
    /// so a tiny pane draws an empty list and never a wrapped one.
    #[test]
    fn geometry_never_draws_a_negative_list() {
        let g = geometry(Rect::new(0, 0, 1, 6), true);
        assert_eq!(g.list, Rect::new(1, 2, 0, 4));
        assert_eq!(g.width, 0);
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
