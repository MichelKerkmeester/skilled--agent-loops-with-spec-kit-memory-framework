// ───────────────────────────────────────────────────────────────────
// MODULE: Body Band
// ───────────────────────────────────────────────────────────────────

//! Picks the pane of the active tab and draws it into the body band.
//! A state with no bot has no list to draw, so the three list panes show what is missing.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::Frame;

use crate::components::first_run::first_run_body;
use crate::components::pane_frame::{paint, paint_open};
use crate::ids::Tab;
use crate::screens::activity::activity_pane;
use crate::screens::chat::chat_pane;
use crate::screens::inbox::inbox_pane;
use crate::screens::routines::routines_pane;
use crate::state::{first_run, ChatMode, State};
use crate::style::look::Look;
use crate::style::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the active tab's pane into the body and returns the list lines it built.
pub fn draw(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) -> usize {
    let look: &Look = &theme.look();
    // The three list panes draw the filtered lists, so a row the filter hides never draws beside a
    // selection that walked past it.
    let shown = crate::state::filtered_view(state);
    // A repository with no bot has no list to draw, so the three list panes show what is missing.
    let check = first_run(state);
    let (body, composer) = match state.active_tab {
        Tab::Activity if check => (first_run_body(state, look, area), None),
        Tab::Activity => (activity_pane(&shown, look, area), None),
        Tab::Inbox if check => (first_run_body(state, look, area), None),
        Tab::Inbox => (inbox_pane(&shown, look, area), None),
        Tab::Routines if check => (first_run_body(state, look, area), None),
        Tab::Routines => (routines_pane(&shown, look, area), None),
        Tab::Chat => chat_pane(state, look, area),
    };
    // The caret marks where typing lands, so an open overlay or palette keeps it hidden.
    let caret = composer.is_some()
        && state.chat_view.mode == ChatMode::Typing
        && state.overlay.is_none()
        && state.palette.is_none();
    // The pane that holds the keys draws its rule in the accent, so while a prompt, the command
    // menu, the help panel, the health page or the theme list takes the keys the pane's rule
    // goes quiet.
    let focused = state.overlay.is_none()
        && state.palette.is_none()
        && state.help.is_none()
        && state.health.is_none()
        && state.themes.is_none();
    // The chat reads as one open page of turns, so its pane draws no box, while the list tabs keep
    // the rule that sets their rows apart.
    if state.active_tab == Tab::Chat {
        paint_open(frame, area, look, body, composer, caret, focused)
    } else {
        paint(frame, area, look, body, composer, caret, focused)
    }
}
