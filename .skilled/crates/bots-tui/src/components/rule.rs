// ───────────────────────────────────────────────────────────────────
// MODULE: Rule Band
// ───────────────────────────────────────────────────────────────────

//! The rule under the tab bar, drawn in the glyph the style sheet names and broken under the tab
//! the frame is showing.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::components::tab_bar;
use crate::state::State;
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the rule across its band, heavy under the active tab and light everywhere else.
///
/// The underline is the one mark of the active tab that survives a terminal with no colour, and it
/// is laid out by the tab row itself, so the mark sits under the label the bar drew.
pub fn draw(frame: &mut Frame, area: Rect, state: &State, look: &Look) {
    let width = usize::from(area.width);
    let (start, length) = tab_bar::underline_span(state, area.width);
    let rule = look.glyph(|glyphs| glyphs.rule);
    let underline = look.glyph(|glyphs| glyphs.tab_underline);
    let light = look.role(|roles| roles.rule);
    let heavy = look.role(|roles| roles.tab_underline);
    let spans = vec![
        Span::styled(rule.repeat(start.into()), light),
        Span::styled(underline.repeat(length.into()), heavy),
        Span::styled(
            rule.repeat(width - usize::from(start) - usize::from(length)),
            light,
        ),
    ];
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use crate::state::Tab;
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The row the rule draws at a width, so a case reads as the cells it expects.
    fn band(state: &State, width: u16) -> String {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let mut terminal =
            Terminal::new(TestBackend::new(width, 1)).expect("the test terminal opens");
        terminal
            .draw(|frame| draw(frame, frame.area(), state, &look))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        (0..width).map(|x| buffer[(x, 0)].symbol()).collect()
    }

    /// The first tab takes the underline from the row's first cell, so the bar and the rule agree
    /// even where the bar keeps a margin.
    #[test]
    fn rule_underlines_the_first_tab_from_the_edge() {
        let state = State {
            active_tab: Tab::Activity,
            ..State::default()
        };
        let drawn = band(&state, 46);
        assert_eq!(drawn.chars().filter(|c| *c == '━').count(), 12);
        assert_eq!(drawn.chars().take(12).collect::<String>(), "━".repeat(12));
        assert_eq!(drawn.chars().count(), 46);
    }

    /// The underline follows the label a compact tab found, so a count moves it with the label.
    #[test]
    fn rule_follows_the_active_tab_across_the_row() {
        let state = State {
            active_tab: Tab::Chat,
            ..State::default()
        };
        let drawn = band(&state, 24);
        assert_eq!(
            drawn,
            format!("{}{}{}", "─".repeat(9), "━".repeat(8), "─".repeat(7))
        );

        let state = State {
            active_tab: Tab::Activity,
            ..State::default()
        };
        assert_eq!(
            band(&state, 100),
            format!("{}{}{}", "─".repeat(7), "━".repeat(12), "─".repeat(81))
        );
    }

    /// Under `--ascii` the heavy stretch draws its stand-in, so the mark survives a plain terminal.
    #[test]
    fn rule_draws_the_stand_in_under_ascii() {
        let state = State {
            active_tab: Tab::Activity,
            ..State::default()
        };
        let look = Look::new(&SHEET, Tier::C16, false, true);
        let mut terminal = Terminal::new(TestBackend::new(24, 1)).expect("the test terminal opens");
        terminal
            .draw(|frame| draw(frame, frame.area(), &state, &look))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let row: String = (0..24).map(|x| buffer[(x, 0)].symbol()).collect();
        assert_eq!(row, format!("{}{}", "=".repeat(12), "-".repeat(12)));
    }
}
