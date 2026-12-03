// ───────────────────────────────────────────────────────────────────
// MODULE: Frame Bands
// ───────────────────────────────────────────────────────────────────

//! The five bands the frame splits into, and the body they leave.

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
}
