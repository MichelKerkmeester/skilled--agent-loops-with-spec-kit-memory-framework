// ───────────────────────────────────────────────────────────────────
// MODULE: Footer Band
// ───────────────────────────────────────────────────────────────────

//! The footer band: the two key lines and the status row.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::keys::{FooterLine, Row};
use crate::model::RunState;
use crate::state::State;
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The text between two footer labels, so one label never runs into the next.
pub const SEPARATOR: &str = " \u{b7} ";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The rows one footer line draws, in table order so the shell's keys lead the list keys.
fn label_rows(state: &State, line: FooterLine) -> Vec<&'static Row> {
    let stack = crate::state::context_stack(state);
    let facts = crate::state::cond(state);
    let mut found: Vec<&'static Row> = Vec::new();
    for row in crate::keys::rows() {
        if !stack.contains(&row.context) {
            continue;
        }
        if row.line != line {
            continue;
        }
        if !crate::keys::row_holds(row, &facts) {
            continue;
        }
        if found.iter().any(|kept| kept.label == row.label) {
            continue;
        }
        found.push(row);
    }
    found
}

/// The labels one footer line draws, in table order so the shell's keys lead the list keys.
pub fn labels(state: &State, line: FooterLine) -> Vec<&'static str> {
    label_rows(state, line)
        .into_iter()
        .map(|row| row.label)
        .collect()
}

/// The width a set of labels takes when drawn in the line's order.
fn drawn_width(rows: &[&'static Row], kept: &[&'static str]) -> usize {
    let text = rows
        .iter()
        .map(|row| row.label)
        .filter(|label| kept.contains(label))
        .collect::<Vec<&'static str>>()
        .join(SEPARATOR);
    UnicodeWidthStr::width(text.as_str())
}

/// One footer line, holding the whole labels that fit, kept by priority and drawn in the line's order.
pub fn key_line(state: &State, line: FooterLine, width: usize) -> String {
    let rows = label_rows(state, line);
    let mut kept: Vec<&'static str> = Vec::new();
    for priority in 1..=4u8 {
        for row in &rows {
            if crate::keys::label_priority(row) != priority {
                continue;
            }
            let mut candidate = kept.clone();
            candidate.push(row.label);
            if drawn_width(&rows, &candidate) <= width {
                kept = candidate;
            }
        }
    }
    rows.iter()
        .map(|row| row.label)
        .filter(|label| kept.contains(label))
        .collect::<Vec<&'static str>>()
        .join(SEPARATOR)
}

/// The rows in state working across every group of the last good Activity read.
fn working_count(state: &State) -> usize {
    state
        .activity
        .rows
        .iter()
        .flat_map(|group| group.rows.iter())
        .filter(|row| row.state == RunState::Working)
        .count()
}

/// The status row's text, the first of the failure line and the working count that applies.
///
/// The row draws only the first line, so a runtime message cannot move the cursor.
pub fn status_text(state: &State) -> String {
    if let Some(line) = &state.last_error {
        return crate::theme::printable(line.text.lines().next().unwrap_or(""));
    }
    match state.activity.last_ok_at {
        None => String::new(),
        Some(at) => format!(
            "{} working{SEPARATOR}read {}",
            working_count(state),
            crate::view::header::age_label(state.now, at)
        ),
    }
}

/// The status row's colour, the error colour for a failure and the text colour otherwise.
///
/// A send's removal notice is not a failure, so it draws in the text colour.
fn status_color(state: &State, theme: &Theme) -> Color {
    match &state.last_error {
        Some(line) if crate::state::is_notice(line) => theme.colors().text,
        Some(_) => theme.colors().error,
        None => theme.colors().text,
    }
}

/// The one-row band a footer line draws in, empty when the area has no such row.
fn row(area: Rect, index: u16) -> Rect {
    Rect {
        x: area.x,
        y: area.y.saturating_add(index),
        width: area.width,
        height: area.height.saturating_sub(index).min(1),
    }
}

/// Draws the two key lines into the footer band.
pub fn draw(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) {
    let style = Style::default().fg(theme.colors().text);
    let width = area.width as usize;
    frame.render_widget(
        Paragraph::new(key_line(state, FooterLine::One, width)).style(style),
        row(area, 0),
    );
    if area.height >= 2 {
        frame.render_widget(
            Paragraph::new(key_line(state, FooterLine::Two, width)).style(style),
            row(area, 1),
        );
    }
}

/// Draws the status row, the newest failure or the working count with its read age.
pub fn draw_status(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) {
    frame.render_widget(
        Paragraph::new(status_text(state)).style(Style::default().fg(status_color(state, theme))),
        area,
    );
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Palette, Size, Source, StatusLine, Tab};

    /// A state at a size that is not the too-small context, on the given tab.
    fn state_on(tab: Tab) -> State {
        State {
            size: Size { cols: 80, rows: 24 },
            active_tab: tab,
            ..State::default()
        }
    }

    /// The footer follows the context stack, so each tab and the palette draw their own keys.
    #[test]
    fn key_line_follows_the_context() {
        let chat = state_on(Tab::Chat);
        assert_eq!(
            key_line(&chat, FooterLine::One, 80),
            "Alt+1..4 tabs \u{b7} [ ] cycle \u{b7} \u{2191}\u{2193} scroll \u{b7} PgUp/PgDn page \u{b7} Enter type"
        );

        let activity = state_on(Tab::Activity);
        assert_eq!(
            key_line(&activity, FooterLine::Two, 80),
            "Ctrl+P/? commands \u{b7} Ctrl+C exit \u{b7} Ctrl+D exit"
        );

        let inbox = state_on(Tab::Inbox);
        assert_eq!(
            key_line(&inbox, FooterLine::Two, 80),
            "Ctrl+P/? commands \u{b7} Ctrl+C exit \u{b7} Ctrl+D exit"
        );

        let palette = State {
            palette: Some(Palette::default()),
            ..state_on(Tab::Activity)
        };
        assert_eq!(
            key_line(&palette, FooterLine::One, 80),
            "\u{2191}\u{2193} select \u{b7} type to filter \u{b7} Bksp delete \u{b7} Enter select \u{b7} Esc close"
        );
        assert_eq!(
            key_line(&palette, FooterLine::Two, 80),
            "Ctrl+C close \u{b7} Ctrl+D exit"
        );
    }

    /// A label that does not fit is dropped whole, and a later label still takes the room it leaves.
    #[test]
    fn key_line_drops_whole_labels() {
        let state = state_on(Tab::Activity);
        let line = |width: usize| key_line(&state, FooterLine::Two, width);
        assert_eq!(line(10), "");
        assert_eq!(line(16), "Ctrl+D exit");
        assert_eq!(line(24), "Ctrl+D exit");
        assert_eq!(line(30), "Ctrl+C exit \u{b7} Ctrl+D exit");
        assert_eq!(line(31), "Ctrl+P/? commands \u{b7} Ctrl+D exit");
        assert_eq!(line(44), "Ctrl+P/? commands \u{b7} Ctrl+D exit");
        assert_eq!(
            line(45),
            "Ctrl+P/? commands \u{b7} Ctrl+C exit \u{b7} Ctrl+D exit"
        );
    }

    /// The status row draws the first stderr line only, with control characters made visible.
    #[test]
    fn status_text_takes_the_first_line() {
        let clean = state_on(Tab::Activity);
        assert_eq!(status_text(&clean), "");

        let failed = State {
            last_error: Some(StatusLine {
                source: Source::Shell,
                text: "bots: index locked\nsecond".to_string(),
            }),
            ..state_on(Tab::Activity)
        };
        assert_eq!(status_text(&failed), "bots: index locked");

        let escaped = State {
            last_error: Some(StatusLine {
                source: Source::Shell,
                text: "bots: bad\u{1b}[2Jvalue".to_string(),
            }),
            ..state_on(Tab::Activity)
        };
        assert_eq!(status_text(&escaped), "bots: bad?[2Jvalue");
    }
}
