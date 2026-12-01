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
use crate::state::{Source, State};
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

/// The command that re-runs the write the status row reports, when the failure left one.
///
/// The overlay keeps the command, so the row names it only while the panel that explains the
/// failure is open, and only for a line the answer wrote.
fn rerun_of(state: &State) -> Option<&str> {
    let line = state.last_error.as_ref()?;
    if line.source != Source::Answer {
        return None;
    }
    state.overlay.as_ref()?.rerun.as_deref()
}

/// The status row's text at a row width: the exit hint first, then the failure line with the
/// re-run command only when the whole line fits.
///
/// A clipped command is worse than none, so the row draws the failure line alone when the two
/// together are wider than the row.
pub fn status_row(state: &State, width: usize) -> String {
    // The hint asks for the press that leaves, so it outranks every other line the row can hold.
    if let Some(hint) = crate::state::exit_hint_text(state, width) {
        return hint;
    }
    let line = status_text(state);
    let Some(rerun) = rerun_of(state) else {
        return line;
    };
    let whole = format!("{line} Re-run: {rerun}");
    if UnicodeWidthStr::width(whole.as_str()) <= width {
        whole
    } else {
        line
    }
}

/// The status row's colour, the error colour for a failure and the text colour otherwise.
///
/// A send's removal notice is not a failure, so it draws in the text colour, and neither is the
/// exit hint.
fn status_color(state: &State, theme: &Theme) -> Color {
    if state.exit_hint.is_some() {
        return theme.colors().text;
    }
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

/// Draws the status row: the exit hint, the newest failure or the working count with its read age.
pub fn draw_status(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) {
    let text = status_row(state, usize::from(area.width));
    frame.render_widget(
        Paragraph::new(text).style(Style::default().fg(status_color(state, theme))),
        area,
    );
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::InboxItem;
    use crate::state::{ItemId, Overlay, Palette, Phase, Size, Source, StatusLine, Tab};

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
            "/ commands \u{b7} ? help \u{b7} Ctrl+C exit \u{b7} Ctrl+D exit"
        );

        let inbox = state_on(Tab::Inbox);
        assert_eq!(
            key_line(&inbox, FooterLine::Two, 80),
            "/ commands \u{b7} ? help \u{b7} Ctrl+C exit \u{b7} Ctrl+D exit"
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
        assert_eq!(line(10), "? help");
        assert_eq!(line(16), "Ctrl+D exit");
        assert_eq!(line(23), "? help \u{b7} Ctrl+D exit");
        assert_eq!(line(33), "/ commands \u{b7} ? help \u{b7} Ctrl+D exit");
        assert_eq!(line(34), "? help \u{b7} Ctrl+C exit \u{b7} Ctrl+D exit");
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

    /// The status row names the re-run command only when the whole line fits the row.
    #[test]
    fn status_row_appends_the_rerun_only_when_it_fits() {
        let line = "bots-ui: answer timed out after 1s, it may have landed";
        let command = "bots answer --scope once --repo /r -- x 'hold on'";
        let mut state = State {
            last_error: Some(StatusLine {
                source: Source::Answer,
                text: line.to_string(),
            }),
            ..state_on(Tab::Inbox)
        };
        state.overlay = Some(Overlay {
            item_id: ItemId("x".to_string()),
            options: Vec::new(),
            item: InboxItem::default(),
            phase: Phase::Refused(line.to_string()),
            buffer: String::new(),
            caret: 0,
            rerun: Some(command.to_string()),
        });
        let whole = format!("{line} Re-run: {command}");
        assert_eq!(status_row(&state, whole.len()), whole);
        assert_eq!(status_row(&state, whole.len() - 1), line);

        state.overlay = None;
        assert_eq!(status_row(&state, whole.len()), line);
    }
}
