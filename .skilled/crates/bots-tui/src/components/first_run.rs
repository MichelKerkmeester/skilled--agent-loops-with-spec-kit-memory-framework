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
use crate::components::status_mark::marker;
use crate::layout::pane::{geometry, PaneKind};
use crate::model::RunState;
use crate::state::State;
use crate::style::look::Look;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::clip;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The title the three list panes draw while the repository holds no bot.
pub fn title(look: &Look) -> String {
    format!(
        "First run {} no bot in this repository yet",
        look.glyph(|glyphs| glyphs.separator)
    )
}

/// The body the three list panes draw while no bot is installed, naming the setup command, what
/// answered and what is still missing.
pub fn first_run_body(state: &State, look: &Look, area: Rect) -> Body {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let g = geometry(area, PaneKind::Page);
    let note = look.role(|roles| roles.note);
    let ok = marker(&RunState::Done, look);
    let miss = marker(&RunState::Failed, look);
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
        .map(|line| Line::styled(clip(line, g.width, ellipsis), note))
        .collect();
    let detail = vec![
        Line::from(clip("Detail", DETAIL_WIDTH, ellipsis)),
        Line::from(""),
        Line::from(clip(NO_ROW_SELECTED, DETAIL_WIDTH, ellipsis)),
    ];
    Body {
        title: Line::from(clip(&title(look), g.width, ellipsis)),
        lines,
        detail,
        kind: PaneKind::Page,
    }
}
