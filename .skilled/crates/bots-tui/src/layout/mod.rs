// ───────────────────────────────────────────────────────────────────
// MODULE: Layout
// ───────────────────────────────────────────────────────────────────

//! Where things go on the screen: rectangles, windows and measured rows. Nothing here draws.

/// The bands of the frame and the body.
pub mod frame;
/// The answer panel's lines, rows, mark and view.
pub mod overlay;
/// The list and detail geometry of a pane.
pub mod pane;
