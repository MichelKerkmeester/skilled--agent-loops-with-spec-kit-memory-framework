// ───────────────────────────────────────────────────────────────────
// MODULE: Palette Layout
// ───────────────────────────────────────────────────────────────────

//! The palette's rectangle, its window and the confirm line fit.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::layout::frame::body_rect;
use crate::state::{BotId, State, Verb};
use crate::style::metrics::{PANEL_MARGIN, PANEL_MAX_COLS, PANEL_PADDING};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// How much of the confirm line the frame can show whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmFit {
    /// The panel draws the line under its entries.
    Panel,
    /// The line takes the body and the two rows under it.
    Compact,
    /// No room shows the line whole, so the next key must not send.
    Hidden,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The panel's rectangle: the body's whole height, centred across it and never wider than the body allows.
pub fn palette_rect(body: Rect) -> Rect {
    let width = body.width.saturating_sub(PANEL_MARGIN).min(PANEL_MAX_COLS);
    let x = body.x.saturating_add(body.width.saturating_sub(width) / 2);
    Rect::new(x, body.y, width, body.height)
}

/// The panel's inner rectangle: the border and its one-column padding taken off.
///
/// The arithmetic stands in for the bordered block the panel draws, cell for cell, so measuring
/// the panel never needs the widget layer and a rect too small for the border still moves its
/// origin the way the block would.
pub fn palette_inner(rect: Rect) -> Rect {
    let left = rect
        .x
        .saturating_add(1)
        .min(rect.right())
        .saturating_add(PANEL_PADDING);
    let top = rect.y.saturating_add(1).min(rect.bottom());
    let width = rect
        .width
        .saturating_sub(2)
        .saturating_sub(PANEL_PADDING.saturating_mul(2));
    let height = rect.height.saturating_sub(2);
    Rect::new(left, top, width, height)
}

/// The entry rows the panel draws: the first one and the one past the last.
pub fn palette_window(
    selected: usize,
    scroll: usize,
    visible: usize,
    len: usize,
) -> (usize, usize) {
    let start = window_start(selected, scroll, visible);
    (start, start.saturating_add(visible).min(len))
}

/// The first entry the panel draws, moved only as far as keeps the selection in view.
pub fn window_start(selected: usize, scroll: usize, visible: usize) -> usize {
    if visible == 0 {
        return 0;
    }
    if selected < scroll {
        selected
    } else if selected >= scroll.saturating_add(visible) {
        selected.saturating_add(1).saturating_sub(visible)
    } else {
        scroll
    }
}

/// The confirm line's text, with the panel's label when the panel draws it.
pub fn confirm_text(verb: Verb, bot: &BotId, labelled: bool) -> String {
    let line = format!(
        "Send bots {} -- {}? Nothing is sent before Enter or y.",
        verb.word(),
        crate::text::printable(&bot.0)
    );
    if labelled {
        format!("confirm  {line}")
    } else {
        line
    }
}

/// The view the compact confirm line draws into: the body and the two rows under it.
pub fn confirm_view(body: Rect) -> Rect {
    Rect::new(body.x, body.y, body.width, body.height.saturating_add(2))
}

/// How the frame can show the confirm line whole, or `None` when no confirm is set.
///
/// The panel spends two rows on the filter line and the blank row under it, one row per entry it
/// draws, one blank row and then the confirm's own rows. A line that does not fit there falls back
/// to the compact view, and a line that does not fit that either is hidden.
pub fn confirm_fit(state: &State, body: Rect) -> Option<ConfirmFit> {
    let palette = state.palette.as_ref()?;
    let (verb, bot) = palette.confirm.clone()?;
    let inner = palette_inner(palette_rect(body));
    let entries = crate::state::palette_listed(state);
    let visible = usize::from(inner.height).saturating_sub(2);
    let (start, end) = palette_window(palette.selected, palette.scroll, visible, entries.len());
    let shown = end.saturating_sub(start);
    let full = confirm_text(verb, &bot, true);
    let rows = crate::state::wrap(&full, usize::from(inner.width)).len();
    if usize::from(inner.height) >= 2 + shown + 1 + rows {
        return Some(ConfirmFit::Panel);
    }
    let view = confirm_view(body);
    let compact = confirm_text(verb, &bot, false);
    if crate::state::wrap(&compact, usize::from(view.width)).len() <= usize::from(view.height) {
        return Some(ConfirmFit::Compact);
    }
    Some(ConfirmFit::Hidden)
}

/// Whether the frame shows the confirm line whole, so the next key may send the verb it names.
///
/// A line the operator cannot read whole must not send, so the key handler asks this first.
pub fn palette_confirm_shown(state: &State) -> bool {
    matches!(
        confirm_fit(state, body_rect(state)),
        Some(ConfirmFit::Panel | ConfirmFit::Compact)
    )
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::style::look::{Look, Tier};
    use crate::style::sheet::SHEET;

    /// The panel is centred across the body, as tall as the body and capped at a hundred columns.
    #[test]
    fn palette_rect_matches_the_frame() {
        assert_eq!(
            palette_rect(Rect::new(0, 3, 80, 17)),
            Rect::new(1, 3, 78, 17)
        );
        assert_eq!(
            palette_rect(Rect::new(0, 3, 120, 33)),
            Rect::new(10, 3, 100, 33)
        );
        assert_eq!(palette_rect(Rect::new(0, 3, 80, 3)).height, 3);
    }

    /// The window moves only when the selection would leave it.
    #[test]
    fn window_start_keeps_the_selection_visible() {
        assert_eq!(window_start(0, 0, 4), 0);
        assert_eq!(window_start(5, 0, 4), 2);
        assert_eq!(window_start(1, 3, 4), 1);
        assert_eq!(window_start(3, 0, 4), 0);
        assert_eq!(window_start(7, 1, 0), 0);
    }

    /// The plain arithmetic hands back the rectangle the panel's own box hands back, at every
    /// size, so a change to that box fails here rather than leaving the arithmetic behind.
    #[test]
    fn palette_inner_matches_the_bordered_block() {
        let block = Look::new(&SHEET, Tier::C16, false, false).panel_box();
        for (x, y) in [(0, 0), (3, 2)] {
            for width in 0..=120 {
                for height in 0..=40 {
                    let rect = Rect::new(x, y, width, height);
                    assert_eq!(
                        palette_inner(rect),
                        block.inner(rect),
                        "at {width}x{height} from ({x}, {y})"
                    );
                }
            }
        }
    }
}
