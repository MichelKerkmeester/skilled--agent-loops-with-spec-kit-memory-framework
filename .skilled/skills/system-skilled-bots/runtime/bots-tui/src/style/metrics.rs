// ───────────────────────────────────────────────────────────────────
// MODULE: Frame Metrics
// ───────────────────────────────────────────────────────────────────

//! The sizes a frame is drawn at, held once so the frame and the key logic cannot drift apart.

// ───────────────────────────────────────────────────────────────────
// 1. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The narrowest frame the shell draws, read by the key logic so no key acts on the resize line.
pub const MIN_COLS: u16 = 24;

/// The shortest frame the shell draws, read beside `MIN_COLS` by the frame and the key logic.
pub const MIN_ROWS: u16 = 8;

/// The rows the two bands around the body take, the tab strip and the status bar, read by the key
/// logic to work out the body rows.
pub const CHROME_ROWS: u16 = 2;

/// The page columns at each side of the body, so a pane's rule never sits on the terminal's own
/// first or last cell, read by the frame and by the key logic that measures the main region.
pub const BODY_MARGIN: u16 = 1;

/// The width from which the frame draws the bots sidebar beside the pane, read by the key logic so
/// a key measures the pane the sidebar leaves rather than the whole terminal.
pub const SIDEBAR_FROM: u16 = 132;

/// The columns the bots column's pane takes at the body's left edge, its rule included, read by
/// the body split so the column of bots and the panes beside it stay aligned.
pub const SIDEBAR_WIDTH: u16 = 30;

/// The width from which the frame draws the bots column in its one-line compact form, below the
/// full column's width: the main region it leaves is still wide enough for the detail pane, so
/// the column never costs the reader the selected row's details.
pub const COMPACT_COLUMN_FROM: u16 = 107;

/// The columns the compact bots column takes, its rule included: each bot's tile and its state
/// glyph between the two sides.
pub const COMPACT_COLUMN_WIDTH: u16 = 6;

/// The columns a list keeps beside the sidebar, so its rows stay one width as the frame widens
/// rather than growing with every column the terminal gains.
pub const SIDEBAR_LIST: u16 = 48;

/// The main region's width from which a list tab draws its detail in a pane beside the list,
/// which is a 100-column terminal less the body's two margin columns, so a narrower region
/// draws the list alone.
pub const DETAIL_FROM: u16 = 98;

/// The width from which the detail column shows, read by the key logic so a key knows it is drawn.
pub const WIDE: u16 = 120;

/// The columns the detail column and its rule take, read by the key logic to size the transcript.
pub const DETAIL_BAND: u16 = 48;

/// The columns a detail line is cut to, which is the band less the rule column in front of it.
pub const DETAIL_WIDTH: usize = 47;

/// The text rows inside a pane's rules from which a list tab too narrow for the detail pane docks
/// four lines of it under a rule at the pane's foot, read by the geometry so a phone keeps the
/// selected row's facts on screen where the keyboard hides the top of the frame.
pub const DOCK_FROM_ROWS: u16 = 28;

/// The rows a docked detail takes at the pane's bottom: the rule row, the four lines under it and
/// the blank row that keeps the status row off the last of them.
pub const DOCK_ROWS: u16 = 6;

/// The detail lines a docked detail holds, so a row with nothing left to say keeps its blank line
/// and every dock is the same height as the next.
pub const DOCK_LINES: u16 = 4;

/// A panel's widest width, read by the key logic to measure the help panel's inner width.
pub const PANEL_MAX_COLS: u16 = 100;

/// The columns a panel gives up to the body, read by the key logic for that same inner width.
pub const PANEL_MARGIN: u16 = 2;

/// The columns of padding inside a panel border, read by the key logic to fit each help label.
pub const PANEL_PADDING: u16 = 1;

/// The rows a prompt covers at its tallest, read by the key logic through the layout it pages.
pub const PROMPT_MAX_ROWS: u16 = 17;

/// The columns a prompt field's key takes, so the typed line wraps at the width the key logic pages.
pub const PROMPT_LABEL: usize = 9;

/// The display lines one routine takes, read by the key logic to find where a routine starts.
pub const ROUTINE_LINES: usize = 4;

/// The text rows from which the composer draws its rules, read by the key logic to size the view.
///
/// A landscape phone's pane holds eight text rows, and the three a framed composer takes would cut
/// a two-turn conversation, so the rules start one row higher.
pub const COMPOSER_FRAMED_ROWS: usize = 9;

/// The body rows from which the chat pane folds its bot's open ask above the composer, read by the
/// key logic through the transcript's rows and by the pane through the row it takes.
pub const CHAT_ASK_ROWS: usize = 28;

/// The rows the composer grows to at most, read by the key logic to size the transcript window.
pub const COMPOSER_MAX_ROWS: usize = 6;

/// The columns one help label holds, read by the key logic to fit the labels into a row.
pub const HELP_CELL: usize = 24;

/// The fewest columns a key's description keeps beside its cell, below which it moves under the
/// key instead.
pub const HELP_DESCRIPTION_MIN: usize = 16;
