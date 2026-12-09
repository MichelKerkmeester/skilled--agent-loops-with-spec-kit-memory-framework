// ───────────────────────────────────────────────────────────────────
// MODULE: Health Page
// ───────────────────────────────────────────────────────────────────

//! The health page: the rule it docks under, its title, and a block for each bot that needs a look,
//! a line for each listener that is down or its calm line, paged through the state's own scroll.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;

use crate::components::panel;
use crate::layout::overlay::rule_rows;
use crate::layout::palette::health;
use crate::state::{HealthRow, State};
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The page's title, drawn above its rows and kept while they scroll.
pub const TITLE: &str = "Health";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One page row as a line in its role: a bot's name and state word in the panel's one bold, a
/// listener that is down in the failure role, a calm or waiting line in the hint role, and every
/// detail and fix command in the row role.
pub fn row_line(row: &HealthRow, look: &Look) -> Line<'static> {
    let plain = look.role(|roles| roles.row);
    match row {
        HealthRow::Gap => Line::default(),
        HealthRow::Bot { name, state } if state.is_empty() => Line::styled(
            name.clone(),
            plain.patch(look.role(|roles| roles.row_selected)),
        ),
        HealthRow::Bot { name, state } => {
            let separator = look.glyph(|glyphs| glyphs.separator);
            Line::styled(
                format!("{name} {separator} {state}"),
                plain.patch(look.role(|roles| roles.row_selected)),
            )
        }
        HealthRow::Detail(text) | HealthRow::Fix(text) => Line::styled(text.clone(), plain),
        HealthRow::Listener(text) => {
            Line::styled(text.clone(), look.role(|roles| roles.flag_failed))
        }
        HealthRow::Note(text) => Line::styled(text.clone(), look.role(|roles| roles.hint)),
    }
}

/// Draws the health page at the bottom of the main pane, as tall as its title and rows.
pub fn draw_health(frame: &mut Frame, body: Rect, state: &State, look: &Look) {
    let placed = health(state, body);
    let rect = placed.panel;
    if rect.width == 0 || rect.height == 0 {
        return;
    }
    let scroll = state.health.as_ref().map_or(0, |open| open.scroll);
    let start = scroll.min(placed.rows.len().saturating_sub(placed.room));
    let end = start.saturating_add(placed.room).min(placed.rows.len());
    // The page covers the pane rows it took, so nothing the pane drew shows through a blank row.
    frame.render_widget(Clear, rect);
    // The page reads as a sheet raised over the page under it, its rule the edge it lifts from.
    let rule = rule_rows(body);
    let (rows, raised) = panel::raise(frame, rect, rule, look);
    if rule > 0 {
        let edge = Rect::new(rect.x, rect.y, rect.width, 1);
        frame.render_widget(Paragraph::new(panel::rule_line(look, rect.width)), edge);
    }
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(end - start + 1);
    lines.push(Line::styled(TITLE, raised.role(|roles| roles.pane_title)));
    lines.extend(
        placed.rows[start..end]
            .iter()
            .map(|row| row_line(row, &raised)),
    );
    frame.render_widget(Paragraph::new(lines), rows);
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::{StatusPayload, StatusRow};
    use crate::state::{Health, Remote, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    /// A state at one size with the page open at one scroll, and a status read of `count` bots
    /// that each need a reinstall, so the page holds a block per bot.
    fn state_at(width: u16, height: u16, count: usize, scroll: usize) -> State {
        let rows = (0..count)
            .map(|at| StatusRow {
                kind: "bot".to_string(),
                bot_id: format!("bot{at}"),
                state: "needs-reinstall".to_string(),
                fix: Some(format!("bots schedule install bot{at}")),
                ..StatusRow::default()
            })
            .collect();
        State {
            size: Size {
                cols: width,
                rows: height,
            },
            health: Some(Health { scroll }),
            status: Remote {
                rows: StatusPayload {
                    rows,
                    ..StatusPayload::default()
                },
                last_ok_at: Some(1),
                ..Remote::default()
            },
            ..State::default()
        }
    }

    /// Draws the page into a body of the given size and returns each row's text.
    fn drawn(state: &State, width: u16, height: u16) -> Vec<String> {
        let mut terminal =
            Terminal::new(TestBackend::new(width, height)).expect("the test terminal opens");
        let look = Look::new(&SHEET, Tier::C16, false, false);
        terminal
            .draw(|frame| draw_health(frame, frame.area(), state, &look))
            .expect("the page draws");
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    /// The page docks under one rule with its title on the row under it, a bot's heading names it
    /// and its state word, and its fix command stands on a row of its own, deeper than the detail
    /// that introduces it.
    #[test]
    fn health_page_docks_under_its_rule_with_its_title_and_blocks() {
        let state = state_at(80, 24, 1, 0);
        let rows = drawn(&state, 80, 24);
        let placed = health(&state, Rect::new(0, 0, 80, 24));
        let at = usize::from(placed.panel.y);
        assert_eq!(rows[at].trim_end(), format!(" {}", "\u{2500}".repeat(78)));
        assert_eq!(rows[at + 1].trim(), TITLE);
        assert_eq!(rows[at + 2].trim(), "bot0 \u{b7} needs-reinstall");
        assert_eq!(rows[at + 3].trim_end(), "   to fix it, run:");
        assert_eq!(rows[at + 4].trim_end(), "     bots schedule install bot0");
    }

    /// A page the pane cannot hold keeps its title and pages its rows through the state's own
    /// scroll, so the rows it draws start where the scroll left off and stop at the last page.
    #[test]
    fn health_page_pages_its_rows_and_keeps_its_title() {
        let first = state_at(80, 8, 4, 0);
        let placed = health(&first, Rect::new(0, 0, 80, 8));
        assert!(placed.room < placed.rows.len(), "{placed:?}");
        let at = usize::from(placed.panel.y);
        let top = drawn(&first, 80, 8);
        assert_eq!(top[at + 2].trim(), "bot0 \u{b7} needs-reinstall");
        let scrolled = drawn(&state_at(80, 8, 4, 1), 80, 8);
        assert_eq!(scrolled[at + 1].trim(), TITLE);
        assert_ne!(scrolled[at + 2], top[at + 2]);
        let last = placed.rows.len() - placed.room;
        assert_eq!(
            drawn(&state_at(80, 8, 4, last + 5), 80, 8),
            drawn(&state_at(80, 8, 4, last), 80, 8),
            "a scroll past the last page drew past it"
        );
    }
}
