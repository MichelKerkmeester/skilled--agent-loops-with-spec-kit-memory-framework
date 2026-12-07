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
    // The panel reads as a sheet raised over the page, its rule the edge it lifts from.
    let rule = rule_rows(body);
    let (rows, raised) = panel::raise(frame, rect, rule, look);
    if rule > 0 {
        let edge = Rect { height: 1, ..rect };
        frame.render_widget(Paragraph::new(panel::rule_line(look, rect.width)), edge);
    }
    let listed = theme_lines(state, &raised);
    let lines = window(
        listed,
        state.themes.map_or(0, |list| list.selected),
        usize::from(rows.height),
    );
    frame.render_widget(Paragraph::new(lines), rows);
}

/// The title and the theme rows that fit in `room` rows, always holding the cursor's row.
///
/// A body too short for every theme keeps a window of rows around the cursor, and a body with no
/// room for the title beside it drops the title, so the theme an arrow previews is always drawn.
fn window(listed: Vec<Line<'static>>, selected: usize, room: usize) -> Vec<Line<'static>> {
    if listed.len() <= room {
        return listed;
    }
    let mut lines = listed;
    let title = lines.remove(0);
    if room <= 1 {
        return lines.into_iter().skip(selected).take(room).collect();
    }
    let rows = room - 1;
    let start = selected.saturating_sub(rows - 1).min(lines.len() - rows);
    let mut out = vec![title];
    out.extend(lines.into_iter().skip(start).take(rows));
    out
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

    /// On a body too short for every theme the list draws a window that holds the cursor's row.
    #[test]
    fn tx_17_a_short_body_still_draws_the_cursor_row() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        for selected in 0..4 {
            let state = State {
                themes: Some(ThemeList {
                    selected,
                    opened_with: None,
                }),
                ..State::default()
            };
            for height in 1..=5u16 {
                let body = Rect::new(0, 0, 40, height);
                let mut terminal =
                    ratatui::Terminal::new(ratatui::backend::TestBackend::new(40, height))
                        .expect("the test terminal opens");
                terminal
                    .draw(|frame| draw_themes(frame, body, &state, &look))
                    .expect("the frame draws");
                let buffer = terminal.backend().buffer().clone();
                let rows: Vec<String> = (0..height)
                    .map(|y| (0..40).map(|x| buffer[(x, y)].symbol()).collect())
                    .collect();
                let label = crate::style::look::ThemeName::ALL[selected].label();
                let cursor = format!("\u{276f} {label}");
                assert!(
                    rows.iter().any(|row| row.trim() == cursor),
                    "cursor {selected} at height {height}: {rows:?}"
                );
            }
        }
    }
}
