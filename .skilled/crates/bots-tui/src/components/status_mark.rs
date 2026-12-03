// ───────────────────────────────────────────────────────────────────
// MODULE: Status Mark
// ───────────────────────────────────────────────────────────────────

//! The marker glyph a run state draws and the colour it draws in.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Color;

use crate::model::RunState;
use crate::theme::{Colors, GLYPHS};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The one place a row state becomes a character.
pub fn marker(state: &RunState, ascii: bool) -> &'static str {
    let row = match state {
        RunState::Working => GLYPHS[0],
        RunState::Done => GLYPHS[1],
        RunState::Failed => GLYPHS[2],
        RunState::NeedsYou => GLYPHS[3],
        RunState::Stopped => GLYPHS[4],
        RunState::Scheduled => GLYPHS[5],
        RunState::Recurring => GLYPHS[6],
        RunState::Unknown(_) => GLYPHS[7],
    };
    if ascii {
        row.ascii
    } else {
        row.unicode
    }
}

/// The colour a row state draws in.
pub fn state_color(colors: &Colors, state: &RunState) -> Color {
    match state {
        RunState::NeedsYou => colors.needs_you,
        RunState::Working => colors.working,
        RunState::Scheduled => colors.scheduled,
        RunState::Done => colors.done,
        RunState::Stopped => colors.stopped,
        RunState::Failed => colors.failed,
        RunState::Recurring => colors.recurring,
        RunState::Unknown(_) => colors.unknown,
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row state the screen can draw, so a sweep covers the whole table.
    fn every_state() -> [RunState; 8] {
        [
            RunState::NeedsYou,
            RunState::Working,
            RunState::Scheduled,
            RunState::Done,
            RunState::Stopped,
            RunState::Failed,
            RunState::Recurring,
            RunState::Unknown("some-new-state".to_string()),
        ]
    }

    /// Each state draws exactly one glyph, and the pair is the one the table names.
    #[test]
    fn marker_draws_one_glyph_per_state() {
        for state in every_state() {
            assert_eq!(marker(&state, false).chars().count(), 1);
            assert_eq!(marker(&state, true).chars().count(), 1);
            assert!(marker(&state, true).is_ascii());
        }
        assert_eq!(marker(&RunState::Working, false), "\u{b7}");
        assert_eq!(marker(&RunState::Working, true), "*");
        assert_eq!(marker(&RunState::Done, false), "\u{2713}");
        assert_eq!(marker(&RunState::Done, true), "+");
        assert_eq!(marker(&RunState::Failed, false), "\u{2717}");
        assert_eq!(marker(&RunState::Failed, true), "x");
        assert_eq!(marker(&RunState::NeedsYou, false), "!");
        assert_eq!(marker(&RunState::NeedsYou, true), "!");
        assert_eq!(marker(&RunState::Stopped, false), "\u{2013}");
        assert_eq!(marker(&RunState::Stopped, true), "-");
        assert_eq!(marker(&RunState::Scheduled, false), "\u{25cb}");
        assert_eq!(marker(&RunState::Scheduled, true), "o");
        assert_eq!(marker(&RunState::Recurring, false), "\u{21bb}");
        assert_eq!(marker(&RunState::Recurring, true), "r");
        assert_eq!(
            marker(&RunState::Unknown("some-new-state".to_string()), false),
            "?"
        );
        assert_eq!(
            marker(&RunState::Unknown("some-new-state".to_string()), true),
            "?"
        );
    }
}
