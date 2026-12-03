// ───────────────────────────────────────────────────────────────────
// MODULE: Frame Bands
// ───────────────────────────────────────────────────────────────────

//! The seven bands the frame splits into, and the body they leave.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::state::State;
use crate::style::metrics::CHROME_ROWS;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The one line the shell draws when the terminal is below the floor.
///
/// The separator stays inside the sentence because the frame's tests compare the drawn row against
/// this text, and the frame's ASCII pass draws the stand-in of a terminal that cannot take the
/// glyph.
pub const TOO_SMALL: &str = "Too small · Ctrl+D exit";

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The seven rows the shell splits the frame into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bands {
    /// The title row.
    pub header: Rect,
    /// The tab bar row.
    pub tabs: Rect,
    /// The rule under the tab bar.
    pub rule: Rect,
    /// The rows the panes draw into.
    pub body: Rect,
    /// The row a banner draws into.
    pub banner: Rect,
    /// The status row.
    pub status: Rect,
    /// The two key lines.
    pub footer: Rect,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Splits the frame into the seven bands, with the body taking the rows the other six leave.
pub fn bands(area: Rect) -> Bands {
    let h = area.height;
    Bands {
        header: Rect::new(area.x, area.y, area.width, 1),
        tabs: Rect::new(area.x, area.y.saturating_add(1), area.width, 1),
        rule: Rect::new(area.x, area.y.saturating_add(2), area.width, 1),
        body: Rect::new(
            area.x,
            area.y.saturating_add(3),
            area.width,
            h.saturating_sub(CHROME_ROWS),
        ),
        banner: Rect::new(
            area.x,
            area.y.saturating_add(h.saturating_sub(4)),
            area.width,
            1,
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

/// The body rectangle a frame of the state's size draws into.
///
/// It goes through `bands`, so the state and the frame never disagree about where the body sits.
pub fn body_rect(state: &State) -> Rect {
    bands(Rect::new(0, 0, state.size.cols, state.size.rows)).body
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// The seven bands sit on the rows the shell names, and the body takes what is left.
    #[test]
    fn bands_split_the_seven_rows() {
        let b = bands(Rect::new(0, 0, 80, 24));
        assert_eq!(b.header, Rect::new(0, 0, 80, 1));
        assert_eq!(b.tabs, Rect::new(0, 1, 80, 1));
        assert_eq!(b.rule, Rect::new(0, 2, 80, 1));
        assert_eq!(b.body, Rect::new(0, 3, 80, 17));
        assert_eq!(b.banner, Rect::new(0, 20, 80, 1));
        assert_eq!(b.status, Rect::new(0, 21, 80, 1));
        assert_eq!(b.footer, Rect::new(0, 22, 80, 2));

        let b = bands(Rect::new(0, 0, 120, 40));
        assert_eq!(b.body, Rect::new(0, 3, 120, 33));
        assert_eq!(b.banner, Rect::new(0, 36, 120, 1));
        assert_eq!(b.status, Rect::new(0, 37, 120, 1));
        assert_eq!(b.footer, Rect::new(0, 38, 120, 2));
    }

    /// Every small frame splits without an underflow, down to a zero-sized one.
    #[test]
    fn bands_never_underflow() {
        for width in 0..=30 {
            for height in 0..=10 {
                let b = bands(Rect::new(0, 0, width, height));
                assert_eq!(b.header.width, width);
                assert_eq!(b.footer.width, width);
            }
        }
    }
}
