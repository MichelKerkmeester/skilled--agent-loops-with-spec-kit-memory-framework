// ───────────────────────────────────────────────────────────────────
// MODULE: First Run Page
// ───────────────────────────────────────────────────────────────────

//! The body the list panes draw while the repository holds no bot.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::components::empty_state::NO_ROW_SELECTED;
use crate::components::pane_frame::Body;
use crate::layout::pane::geometry;
use crate::model::RunState;
use crate::state::State;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::clip;
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The title the three list panes draw while the repository holds no bot.
pub const FIRST_RUN_TITLE: &str = "First run \u{b7} no bot in this repository yet";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The body the three list panes draw while no bot is installed, naming the setup command, what
/// answered and what is still missing.
pub fn first_run_body(state: &State, theme: &Theme, area: Rect) -> Body {
    let g = geometry(area);
    let ok = theme.marker(&RunState::Done);
    let miss = theme.marker(&RunState::Failed);
    // A missing index is the one gap the reader can close before the first bot exists.
    let index = match state.status.rows.built_at {
        Some(_) => format!("  {ok} status index   built"),
        None => format!("  {miss} status index   not built yet: bots status --rebuild builds it"),
    };
    let text = [
        String::new(),
        format!("  {ok} bots CLI       answered the status read"),
        index,
        format!("  {miss} bot            none installed: /bots:create writes the first one"),
        String::new(),
        "  bots setup sets up this repository and its first bot.".to_string(),
        "  The tabs fill in once a bot is installed.".to_string(),
    ];
    let lines = text
        .iter()
        .map(|line| Line::from(clip(line, g.width, theme.ascii)))
        .collect();
    let detail = vec![
        Line::from(clip("Detail", DETAIL_WIDTH, theme.ascii)),
        Line::from(""),
        Line::from(clip(NO_ROW_SELECTED, DETAIL_WIDTH, theme.ascii)),
    ];
    Body {
        title: Line::from(clip(FIRST_RUN_TITLE, g.width, theme.ascii)),
        lines,
        detail,
    }
}
