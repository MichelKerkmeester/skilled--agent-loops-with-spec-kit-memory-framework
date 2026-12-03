// ───────────────────────────────────────────────────────────────────
// MODULE: Status Line
// ───────────────────────────────────────────────────────────────────

//! The status row under the key lines: the exit hint, the newest failure or the working count.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::components::footer_keys::SEPARATOR;
use crate::state::{working_count, Source, State};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The status row's text, the first of the failure line and the working count that applies.
///
/// The row draws only the first line, so a runtime message cannot move the cursor.
pub fn status_text(state: &State) -> String {
    if let Some(line) = &state.last_error {
        return crate::text::printable(line.text.lines().next().unwrap_or(""));
    }
    match state.activity.last_ok_at {
        None => String::new(),
        Some(at) => format!(
            "{} working{SEPARATOR}read {}",
            working_count(state),
            crate::text::age::age_label(state.now, at)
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

/// Draws the status row: the exit hint, the newest failure or the working count with its read age.
pub fn draw_status(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) {
    let text = status_row(state, usize::from(area.width));
    frame.render_widget(
        Paragraph::new(text).style(Style::default().fg(status_color(state, theme))),
        area,
    );
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::InboxItem;
    use crate::state::{ItemId, Overlay, Phase, Size, Source, StatusLine, Tab};

    /// A state at a size that is not the too-small context, on the given tab.
    fn state_on(tab: Tab) -> State {
        State {
            size: Size { cols: 80, rows: 24 },
            active_tab: tab,
            ..State::default()
        }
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
