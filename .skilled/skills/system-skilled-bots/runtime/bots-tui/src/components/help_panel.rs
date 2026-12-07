// ───────────────────────────────────────────────────────────────────
// MODULE: Help Panel
// ───────────────────────────────────────────────────────────────────

//! The help panel: the bold rule it docks under, the sections of keys it lists and the rows it
//! pages through the state's own help scroll.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use crate::components::panel;
use crate::layout::overlay::rule_rows;
use crate::layout::palette::{help, HelpRow};
use crate::state::State;
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the help panel at the bottom of the main pane, as tall as its own key list.
pub fn draw_help(frame: &mut Frame, body: Rect, state: &State, look: &Look) {
    let placed = help(state, body);
    let rect = placed.panel;
    if rect.width == 0 || rect.height == 0 || placed.room == 0 {
        return;
    }
    let scroll = state.help.as_ref().map_or(0, |open| open.scroll);
    let start = scroll.min(placed.rows.len().saturating_sub(placed.room));
    let end = start.saturating_add(placed.room).min(placed.rows.len());
    // The panel covers the pane rows it took, so nothing the pane drew under it shows through the
    // blank row a section leaves above it.
    frame.render_widget(Clear, rect);
    // The panel reads as a sheet raised over the page, with its rule as the edge, so the rule keeps
    // the page look and every row under it is raised.
    let rule = rule_rows(body);
    let (rows, raised) = panel::raise(frame, rect, rule, look);
    if rule > 0 {
        let edge = Rect::new(rect.x, rect.y, rect.width, 1);
        frame.render_widget(Paragraph::new(panel::rule_line(look, rect.width)), edge);
    }
    let row = raised.role(|roles| roles.row);
    // A section's name heads the keys under it, so it carries the panel's one bold.
    let strong = row.patch(raised.role(|roles| roles.row_selected));
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(usize::from(rows.height));
    for one in &placed.rows[start..end] {
        lines.push(match one {
            HelpRow::Section(name) => Line::styled(name.clone(), strong),
            HelpRow::Keys(text) => Line::styled(text.clone(), row),
            HelpRow::Gap => Line::default(),
        });
    }
    frame.render_widget(Paragraph::new(lines), rows);
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::state::{Help as HelpState, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    /// Draws the whole list into a body of the given size and returns each row's text.
    fn drawn(state: &State, width: u16, height: u16) -> Vec<String> {
        let mut terminal =
            Terminal::new(TestBackend::new(width, height)).expect("the test terminal opens");
        let look = Look::new(&SHEET, Tier::C16, false, false);
        terminal
            .draw(|frame| draw_help(frame, frame.area(), state, &look))
            .expect("the panel draws");
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    /// A state that has seen one resize with the help panel open at its first row.
    fn state_at(width: u16, height: u16) -> State {
        State {
            size: Size {
                cols: width,
                rows: height,
            },
            help: Some(HelpState::default()),
            ..State::default()
        }
    }

    /// The help panel docks under one rule, its keys stand at the panel's first column and no box
    /// cell is drawn anywhere.
    #[test]
    fn help_docks_under_one_rule_with_no_box() {
        let state = state_at(80, 24);
        let rows = drawn(&state, 80, 24);
        let placed = help(&state, Rect::new(0, 0, 80, 24));
        let at = usize::from(placed.panel.y);
        assert_eq!(rows[at].trim_end(), format!(" {}", "\u{2500}".repeat(78)));
        for row in &rows[at + 1..] {
            for corner in ['\u{250c}', '\u{2510}', '\u{2502}', '\u{2514}', '\u{2518}'] {
                assert!(!row.contains(corner), "{row:?}");
            }
        }
        // The first row under the rule is a name or a key row, and either one stands one column in
        // from the panel's edge with no padding column in front of it.
        assert!(rows[at + 1].starts_with(' '), "{:?}", rows[at + 1]);
        assert!(
            !rows[at + 1].trim_end().starts_with("  "),
            "{:?}",
            rows[at + 1]
        );
    }

    /// A section's name stands on a row of its own above its keys, and one blank row leaves it
    /// apart from the section above.
    #[test]
    fn help_names_each_section_above_its_keys() {
        // One key per row makes the list longer than a short pane, so the pane is tall enough to
        // hold it whole.
        let state = state_at(80, 60);
        let placed = help(&state, Rect::new(0, 0, 80, 60));
        let start = placed.rows.len().saturating_sub(placed.room);
        let at = placed
            .rows
            .iter()
            .position(|row| matches!(row, HelpRow::Section(name) if name == "Command menu"))
            .expect("the list names the command menu");
        assert_eq!(placed.rows.get(at - 1), Some(&HelpRow::Gap));
        let first = at.saturating_sub(start);
        assert!(matches!(placed.rows.get(at + 1), Some(HelpRow::Keys(_))));
        let drawn = drawn(&state, 80, 60);
        let at_row = usize::from(placed.panel.y) + 1 + first;
        assert_eq!(drawn[at_row].trim_end(), " Command menu");
        assert!(
            drawn[at_row + 1].starts_with(' '),
            "{:?}",
            drawn[at_row + 1]
        );
    }

    /// A list the pane cannot hold pages through the state's own help scroll, so the rows it draws
    /// start where the scroll left off.
    #[test]
    fn help_pages_through_its_own_scroll() {
        let mut state = state_at(80, 8);
        let placed = help(&state, Rect::new(0, 0, 80, 8));
        let rows = drawn(&state, 80, 8);
        let at = usize::from(placed.panel.y);
        assert!(placed.room < placed.rows.len(), "{:?}", placed.room);
        let first = match placed.rows.first() {
            Some(HelpRow::Keys(text)) => text.clone(),
            other => panic!("the list opens with keys, not {other:?}"),
        };
        assert_eq!(rows[at + 1].trim_end(), format!(" {}", first.trim_end()));
        state.help = Some(HelpState { scroll: 1 });
        let scrolled = drawn(&state, 80, 8);
        assert_ne!(scrolled[at + 1], rows[at + 1]);
    }
}
