// ───────────────────────────────────────────────────────────────────
// MODULE: Layout
// ───────────────────────────────────────────────────────────────────

//! Where things go on the screen: rectangles, windows and measured rows. Nothing here draws.

/// The chat pane's measured lines, rows and windows, and the viewer's sizes.
pub mod chat;
/// The bands of the frame and the body.
pub mod frame;
/// The answer panel's lines, rows, mark and view.
pub mod overlay;
/// The palette's rectangle, its window and the confirm line fit, shared by help.
pub mod palette;
/// The list and detail geometry of a pane.
pub mod pane;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────
