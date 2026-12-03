// ───────────────────────────────────────────────────────────────────
// MODULE: Tab Bar
// ───────────────────────────────────────────────────────────────────

//! The tab bar: the four tabs in the order it draws them, with the active one bracketed.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::state::{State, Tab};
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The four tabs in the order the bar draws them, each with the label it shows.
pub const TABS: [(Tab, &str); 4] = [
    (Tab::Activity, "1 Activity"),
    (Tab::Inbox, "2 Inbox"),
    (Tab::Routines, "3 Routines"),
    (Tab::Chat, "4 Chat"),
];

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One segment per tab, bracketed on the active one.
///
/// The brackets carry the mark on their own, so the active tab still reads with colour and
/// reverse video both off.
pub fn segments(active: Tab, look: &Look) -> Vec<String> {
    let open = look.glyph(|glyphs| glyphs.tab_open);
    let close = look.glyph(|glyphs| glyphs.tab_close);
    TABS.iter()
        .map(|(tab, label)| {
            if *tab == active {
                format!("{open}{label}{close}")
            } else {
                format!(" {label} ")
            }
        })
        .collect()
}

/// The whole bar as one line of text, with a leading space so it clears the edge.
pub fn tab_line(active: Tab, look: &Look) -> String {
    format!(" {}", segments(active, look).join(" "))
}

/// Draws the tab bar into one row.
///
/// The band draws the four tabs only. The chat tab's body belongs to the panes.
pub fn draw(frame: &mut Frame, area: Rect, state: &State, look: &Look) {
    let text = look.role(|roles| roles.tab);
    let marked = look.role(|roles| roles.tab_active);
    let active = state.active_tab;
    let mut spans = vec![Span::styled(" ", text)];
    for (index, (segment, (tab, _))) in segments(active, look).into_iter().zip(TABS).enumerate() {
        if index > 0 {
            spans.push(Span::styled(" ", text));
        }
        let style = if tab == active { marked } else { text };
        spans.push(Span::styled(segment, style));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// Draws the tab bar, shortened from the left when the whole line is wider than the row.
///
/// The active tab is the one part the bar cannot lose, so the segments before it give way until
/// its bracketed label ends inside the row.
pub fn draw_tabs(frame: &mut Frame, area: Rect, state: &State, look: &Look) {
    let active = state.active_tab;
    let line = tab_line(active, look);
    let width = usize::from(area.width);
    if UnicodeWidthStr::width(line.as_str()) <= width {
        draw(frame, area, state, look);
        return;
    }
    let segments = segments(active, look);
    let active_index = TABS.iter().position(|(tab, _)| *tab == active).unwrap_or(0);
    let start = (0..=active_index)
        .find(|start| shortened_width(&segments, *start, active_index) <= width)
        .unwrap_or(active_index);
    let text = look.role(|roles| roles.tab);
    let marked = look.role(|roles| roles.tab_active);
    let mut spans = vec![Span::styled(" ", text)];
    for (index, segment) in segments.iter().enumerate().skip(start) {
        if index > start {
            spans.push(Span::styled(" ", text));
        }
        let style = if index == active_index { marked } else { text };
        spans.push(Span::styled(segment.clone(), style));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// The display width of a shortened bar: the leading space, the kept segments and their joins.
fn shortened_width(segments: &[String], start: usize, active: usize) -> usize {
    let kept: usize = segments[start..=active]
        .iter()
        .map(|segment| UnicodeWidthStr::width(segment.as_str()))
        .sum();
    1 + kept + active.saturating_sub(start)
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::style::Modifier;
    use ratatui::Terminal;

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The bar reads no colour, so one look draws every case of this module.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C16, false, false)
    }

    /// The row the bar draws for each tab, so a case reads as the cells it expects.
    fn expected(active: Tab) -> &'static str {
        match active {
            Tab::Activity => " [1 Activity]  2 Inbox   3 Routines   4 Chat",
            Tab::Inbox => "  1 Activity  [2 Inbox]  3 Routines   4 Chat",
            Tab::Routines => "  1 Activity   2 Inbox  [3 Routines]  4 Chat",
            Tab::Chat => "  1 Activity   2 Inbox   3 Routines  [4 Chat]",
        }
    }

    /// The brackets alone mark the active tab, so the row reads with colour off.
    #[test]
    fn tab_line_marks_the_active_tab() {
        for active in [Tab::Activity, Tab::Inbox, Tab::Routines, Tab::Chat] {
            assert_eq!(tab_line(active, &look()).trim_end(), expected(active));
        }
    }

    /// Only the active tab's segment is reversed, and the row is the one the text names.
    #[test]
    fn draw_reverses_only_the_active_tab() {
        let state = State {
            active_tab: Tab::Chat,
            ..State::default()
        };
        let mut terminal = Terminal::new(TestBackend::new(80, 1)).expect("the test terminal opens");
        terminal
            .draw(|frame| draw(frame, frame.area(), &state, &look()))
            .expect("the frame draws");

        let buffer = terminal.backend().buffer();
        let row: String = (0..80).map(|x| buffer[(x, 0)].symbol()).collect();
        assert_eq!(row.trim_end(), expected(Tab::Chat));

        let marked = expected(Tab::Chat)
            .find('[')
            .expect("the chat tab is marked");
        assert!(buffer[(marked as u16, 0)]
            .modifier
            .contains(Modifier::REVERSED));

        let plain = expected(Tab::Chat)
            .find('1')
            .expect("the activity tab is labelled");
        assert!(!buffer[(plain as u16, 0)]
            .modifier
            .contains(Modifier::REVERSED));
    }
}
