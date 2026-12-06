// ───────────────────────────────────────────────────────────────────
// MODULE: Frame Bands
// ───────────────────────────────────────────────────────────────────

//! The three bands the frame splits into, and the body they leave.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::state::State;
use crate::style::metrics::{BODY_MARGIN as MARGIN, CHROME_ROWS};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The one line the shell draws when the terminal is below the floor.
///
/// The separator stays inside the sentence because the frame's tests compare the drawn row against
/// this text, and the frame's ASCII pass draws the stand-in of a terminal that cannot take the
/// glyph.
pub const TOO_SMALL: &str = "Too small · Ctrl+D exit";

/// The page columns between two panes, so two rules never touch.
pub const PANE_GAP: u16 = 1;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The three bands the shell splits the frame into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bands {
    /// The tab strip: the brand, the tabs and the warning or the read age at its right edge.
    pub top: Rect,
    /// The rows the panes draw into.
    pub body: Rect,
    /// The status bar: the keys at its left and the status line at its right.
    pub footer: Rect,
}

/// The body split by the bots column: the column's pane and the region the main panes take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodySplit {
    /// The bots column's pane, rule included, present while the column is drawn.
    pub sidebar: Option<Rect>,
    /// The region the main panes and every panel draw into, rules included, which is the body
    /// less its margins and, beside the column, less the column and the gap after it.
    pub main: Rect,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Splits the frame into the three bands, with the body taking the rows the other two leave.
pub fn bands(area: Rect) -> Bands {
    let h = area.height;
    Bands {
        top: Rect::new(area.x, area.y, area.width, h.min(1)),
        body: Rect::new(
            area.x,
            area.y.saturating_add(1),
            area.width,
            h.saturating_sub(CHROME_ROWS),
        ),
        footer: Rect::new(
            area.x,
            area.y.saturating_add(h.saturating_sub(1)),
            area.width,
            h.min(1),
        ),
    }
}

/// The body split into the bots column's pane, `column` columns wide with its rule, and the region
/// the main panes take. A `column` of 0 draws no column.
///
/// The body keeps one page column at each side, and beside the column one more between the two
/// panes, so the rules stand apart as separate panes on the page.
pub fn split_body(body: Rect, column: u16) -> BodySplit {
    let inner = Rect::new(
        body.x.saturating_add(MARGIN),
        body.y,
        body.width.saturating_sub(MARGIN * 2),
        body.height,
    );
    if column == 0 {
        return BodySplit {
            sidebar: None,
            main: inner,
        };
    }
    let taken = column.saturating_add(PANE_GAP);
    BodySplit {
        sidebar: Some(Rect::new(inner.x, inner.y, column, inner.height)),
        main: Rect::new(
            inner.x.saturating_add(taken),
            inner.y,
            inner.width.saturating_sub(taken),
            inner.height,
        ),
    }
}

/// The region a frame of the state's size draws its main panes into, rules included.
///
/// It goes through `bands` and `split_body`, so the state, the frame and the key logic never
/// disagree about where the panes sit or how wide a line in them is.
pub fn body_rect(state: &State) -> Rect {
    let body = bands(Rect::new(0, 0, state.size.cols, state.size.rows)).body;
    split_body(body, state.column_width()).main
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// The three bands sit on the rows the shell names, and the body takes what is left.
    #[test]
    fn bands_split_the_three_bands() {
        let b = bands(Rect::new(0, 0, 80, 24));
        assert_eq!(b.top, Rect::new(0, 0, 80, 1));
        assert_eq!(b.body, Rect::new(0, 1, 80, 22));
        assert_eq!(b.footer, Rect::new(0, 23, 80, 1));

        let b = bands(Rect::new(0, 0, 120, 40));
        assert_eq!(b.body, Rect::new(0, 1, 120, 38));
        assert_eq!(b.footer, Rect::new(0, 39, 120, 1));
    }

    /// Every small frame splits without an underflow, down to a zero-sized one.
    #[test]
    fn bands_never_underflow() {
        for width in 0..=30 {
            for height in 0..=10 {
                let b = bands(Rect::new(0, 0, width, height));
                assert_eq!(b.top.width, width);
                assert_eq!(b.footer.width, width);
            }
        }
    }

    /// A body with no column keeps one page column at each side for the main panes.
    #[test]
    fn split_body_keeps_a_margin_without_the_sidebar() {
        let split = split_body(Rect::new(0, 1, 140, 35), 0);
        assert_eq!(split.sidebar, None);
        assert_eq!(split.main, Rect::new(1, 1, 138, 35));
    }

    /// Beside the column the body holds the column's pane, one page column and the main region.
    #[test]
    fn split_body_seats_the_sidebar_and_the_main_region() {
        let split = split_body(Rect::new(0, 1, 140, 35), 30);
        assert_eq!(split.sidebar, Some(Rect::new(1, 1, 30, 35)));
        assert_eq!(split.main, Rect::new(32, 1, 107, 35));

        let split = split_body(Rect::new(0, 1, 132, 35), 30);
        assert_eq!(split.main, Rect::new(32, 1, 99, 35));
    }

    /// The main region covers the whole body below the width the column arrives at, so a terminal
    /// one column narrow never gives up its columns to a column of bots.
    #[test]
    fn body_rect_takes_the_pane_from_the_sidebar_width_up() {
        assert_eq!(body_rect(&state(140, 1)), Rect::new(32, 1, 107, 38));
        assert_eq!(body_rect(&state(132, 1)), Rect::new(32, 1, 99, 38));
        // From 107 to 131 columns the compact column takes six columns and the gap after it.
        assert_eq!(body_rect(&state(131, 1)), Rect::new(8, 1, 122, 38));
        assert_eq!(body_rect(&state(107, 1)), Rect::new(8, 1, 98, 38));
        assert_eq!(body_rect(&state(106, 1)), Rect::new(1, 1, 104, 38));
    }

    /// A state at one size whose status read names this many bot rows.
    fn state(cols: u16, bots: usize) -> State {
        let rows = (0..bots)
            .map(|_| crate::model::StatusRow {
                kind: "bot".to_string(),
                ..crate::model::StatusRow::default()
            })
            .collect();
        State {
            size: crate::state::Size { cols, rows: 40 },
            status: crate::state::Remote {
                rows: crate::model::StatusPayload {
                    rows,
                    ..crate::model::StatusPayload::default()
                },
                ..crate::state::Remote::default()
            },
            ..State::default()
        }
    }
}
