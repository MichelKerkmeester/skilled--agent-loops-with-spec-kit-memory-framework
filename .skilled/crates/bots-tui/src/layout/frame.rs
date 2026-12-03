// ───────────────────────────────────────────────────────────────────
// MODULE: Frame Bands
// ───────────────────────────────────────────────────────────────────

//! The five bands the frame splits into, and the body they leave.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::state::State;
use crate::style::metrics::{CHROME_ROWS, SIDEBAR_WIDTH};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The one line the shell draws when the terminal is below the floor.
///
/// The separator stays inside the sentence because the frame's tests compare the drawn row against
/// this text, and the frame's ASCII pass draws the stand-in of a terminal that cannot take the
/// glyph.
pub const TOO_SMALL: &str = "Too small · Ctrl+D exit";

/// The columns between the bots sidebar and the main pane: the blank column, the divider and the
/// blank column after it, so neither side of the line touches a word.
const DIVIDER_BAND: u16 = 3;

/// The columns the main pane gives up at the frame's right edge, so its last content column never
/// sits against the terminal's own last cell.
const MAIN_MARGIN: u16 = 2;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The five bands the shell splits the frame into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bands {
    /// The top bar row: the brand, the tabs and the warning or the bot count at its right edge.
    pub top: Rect,
    /// The rule under the top bar, heavy under the tab the frame is showing.
    pub rule: Rect,
    /// The rows the panes draw into.
    pub body: Rect,
    /// The status row: the working count beside the needs-you notice.
    pub status: Rect,
    /// The two key lines.
    pub footer: Rect,
}

/// The body split by the bots sidebar: the column of bots, the divider under it and the pane
/// beside them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodySplit {
    /// The column of bots, present while the sidebar is drawn.
    pub sidebar: Option<Rect>,
    /// The column the divider draws in, present beside the sidebar and absent without it.
    pub divider: Option<u16>,
    /// The rectangle the pane and every panel draw into, which is the whole body without the
    /// sidebar and absent its divider.
    pub main: Rect,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Splits the frame into the five bands, with the body taking the rows the other four leave.
pub fn bands(area: Rect) -> Bands {
    let h = area.height;
    Bands {
        top: Rect::new(area.x, area.y, area.width, 1),
        rule: Rect::new(area.x, area.y.saturating_add(1), area.width, 1),
        body: Rect::new(
            area.x,
            area.y.saturating_add(2),
            area.width,
            h.saturating_sub(CHROME_ROWS),
        ),
        status: Rect::new(
            area.x,
            area.y.saturating_add(h.saturating_sub(3)),
            area.width,
            1,
        ),
        footer: Rect::new(
            area.x,
            area.y.saturating_add(h.saturating_sub(2)),
            area.width,
            h.min(2),
        ),
    }
}

/// The body split into the bots sidebar, the divider that separates it from the pane and the pane
/// itself.
///
/// A body with no sidebar is the main rectangle whole, so a frame too narrow for the column or one
/// that has read no bot draws exactly as it did. Beside the sidebar the pane stops two columns
/// short of the body's right edge, which keeps a row's own age off the terminal's last cell.
pub fn split_body(body: Rect, sidebar: bool) -> BodySplit {
    if !sidebar {
        return BodySplit {
            sidebar: None,
            divider: None,
            main: body,
        };
    }
    let divider = body.x.saturating_add(SIDEBAR_WIDTH).saturating_add(1);
    BodySplit {
        sidebar: Some(Rect::new(body.x, body.y, SIDEBAR_WIDTH, body.height)),
        divider: Some(divider),
        main: Rect::new(
            body.x
                .saturating_add(SIDEBAR_WIDTH)
                .saturating_add(DIVIDER_BAND),
            body.y,
            body.width
                .saturating_sub(SIDEBAR_WIDTH + DIVIDER_BAND + MAIN_MARGIN),
            body.height,
        ),
    }
}

/// The body rectangle a frame of the state's size draws its pane into.
///
/// It goes through `bands` and `split_body`, so the state, the frame and the key logic never
/// disagree about where the pane sits or how wide a line in it is.
pub fn body_rect(state: &State) -> Rect {
    let body = bands(Rect::new(0, 0, state.size.cols, state.size.rows)).body;
    split_body(body, state.sidebar()).main
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// The five bands sit on the rows the shell names, and the body takes what is left.
    #[test]
    fn bands_split_the_five_bands() {
        let b = bands(Rect::new(0, 0, 80, 24));
        assert_eq!(b.top, Rect::new(0, 0, 80, 1));
        assert_eq!(b.rule, Rect::new(0, 1, 80, 1));
        assert_eq!(b.body, Rect::new(0, 2, 80, 19));
        assert_eq!(b.status, Rect::new(0, 21, 80, 1));
        assert_eq!(b.footer, Rect::new(0, 22, 80, 2));

        let b = bands(Rect::new(0, 0, 120, 40));
        assert_eq!(b.body, Rect::new(0, 2, 120, 35));
        assert_eq!(b.status, Rect::new(0, 37, 120, 1));
        assert_eq!(b.footer, Rect::new(0, 38, 120, 2));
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

    /// A body with no sidebar is the main rectangle whole and holds neither a column nor a divider,
    /// so a frame that has read no bot draws exactly the body it drew before.
    #[test]
    fn split_body_keeps_the_body_whole_without_the_sidebar() {
        let body = Rect::new(0, 2, 140, 35);
        let split = split_body(body, false);
        assert_eq!(split.sidebar, None);
        assert_eq!(split.divider, None);
        assert_eq!(split.main, body);
    }

    /// Beside the sidebar the body holds the column of bots, the divider one blank column past it
    /// and the pane two blank columns after the divider.
    #[test]
    fn split_body_seats_the_sidebar_the_divider_and_the_pane() {
        let split = split_body(Rect::new(0, 2, 140, 35), true);
        assert_eq!(split.sidebar, Some(Rect::new(0, 2, 29, 35)));
        assert_eq!(split.divider, Some(30));
        assert_eq!(split.main, Rect::new(32, 2, 106, 35));

        let split = split_body(Rect::new(0, 2, 132, 35), true);
        assert_eq!(split.main, Rect::new(32, 2, 98, 35));
    }

    /// The split reads its columns from the body, so a body that starts away from the frame's corner
    /// keeps the same three parts in the same order.
    #[test]
    fn split_body_reads_its_columns_from_the_body() {
        let split = split_body(Rect::new(3, 1, 140, 20), true);
        assert_eq!(split.sidebar, Some(Rect::new(3, 1, 29, 20)));
        assert_eq!(split.divider, Some(33));
        assert_eq!(split.main, Rect::new(35, 1, 106, 20));
    }

    /// The pane covers the whole body one column below the width the sidebar arrives at, so a
    /// terminal that is one column narrow never gives up its columns to a column of bots.
    #[test]
    fn body_rect_takes_the_pane_from_the_sidebar_width_up() {
        assert_eq!(body_rect(&state(140, 1)), Rect::new(32, 2, 106, 35));
        assert_eq!(body_rect(&state(132, 1)), Rect::new(32, 2, 98, 35));
        assert_eq!(body_rect(&state(131, 1)), Rect::new(0, 2, 131, 35));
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
