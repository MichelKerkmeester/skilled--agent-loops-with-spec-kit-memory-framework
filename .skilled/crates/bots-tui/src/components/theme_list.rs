// ───────────────────────────────────────────────────────────────────
// MODULE: Theme List
// ───────────────────────────────────────────────────────────────────

//! The theme list: the rule it docks under, its title and one row per theme it offers, the row
//! under the cursor marked.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use crate::components::panel;
use crate::layout::overlay::rule_rows;
use crate::layout::palette::themes;
use crate::state::{theme_choices, State};
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The lines of the list: its title, then each theme, the one under the cursor behind the mark.
pub fn theme_lines(state: &State, look: &Look) -> Vec<Line<'static>> {
    let Some(list) = state.themes else {
        return Vec::new();
    };
    let mark = look.glyph(|glyphs| glyphs.focus_mark);
    let row = look.role(|roles| roles.row);
    let selected = row.patch(look.role(|roles| roles.row_selected));
    let mut lines = vec![Line::styled("Theme", look.role(|roles| roles.pane_title))];
    for (at, name) in theme_choices(state).iter().enumerate() {
        lines.push(if at == list.selected {
            Line::styled(format!("{mark} {}", name.label()), selected)
        } else {
            Line::styled(format!("  {}", name.label()), row)
        });
    }
    lines
}

/// Draws the theme list at the bottom of the main pane, as tall as the themes it offers.
pub fn draw_themes(frame: &mut Frame, body: Rect, state: &State, look: &Look) {
    let rect = themes(state, body);
    if rect.width == 0 || rect.height == 0 {
        return;
    }
    // The list covers the pane rows it took, so nothing the pane drew shows through it.
    frame.render_widget(Clear, rect);
    let mut lines: Vec<Line<'static>> = Vec::new();
    if rule_rows(body) > 0 {
        lines.push(panel::rule_line(look, rect.width));
    }
    lines.extend(theme_lines(state, look));
    frame.render_widget(Paragraph::new(lines), rect);
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::state::ThemeList;
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The list names the four themes and marks the one under the cursor, and while colour is off
    /// whatever the theme it names Mono alone.
    #[test]
    fn tx_17_the_list_marks_its_cursor_and_offers_mono_alone_without_colour() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let mut state = State {
            themes: Some(ThemeList {
                selected: 2,
                opened_with: None,
            }),
            ..State::default()
        };
        let words = |state: &State| -> Vec<String> {
            theme_lines(state, &look)
                .iter()
                .map(|line| {
                    line.spans
                        .iter()
                        .map(|span| span.content.as_ref())
                        .collect()
                })
                .collect()
        };
        assert_eq!(
            words(&state),
            ["Theme", "  System", "  Dark", "\u{276f} Light", "  Mono"]
        );
        state.colour_off = true;
        state.themes = Some(ThemeList {
            selected: 0,
            opened_with: None,
        });
        assert_eq!(words(&state), ["Theme", "\u{276f} Mono"]);
    }
}
