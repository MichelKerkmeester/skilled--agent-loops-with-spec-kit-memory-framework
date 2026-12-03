// ───────────────────────────────────────────────────────────────────
// MODULE: Status Line
// ───────────────────────────────────────────────────────────────────

//! The status row under the key lines: the exit hint, the newest failure or the working count.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::state::{working_count, Source, State};
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The status row's text, the first of the failure line and the working count that applies.
///
/// The row draws only the first line, so a runtime message cannot move the cursor.
pub fn status_text(state: &State, look: &Look) -> String {
    if let Some(line) = &state.last_error {
        return crate::text::printable(line.text.lines().next().unwrap_or(""));
    }
    match state.activity.last_ok_at {
        None => String::new(),
        Some(at) => format!(
            "{} working {} read {}",
            working_count(state),
            look.glyph(|glyphs| glyphs.separator),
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
pub fn status_row(state: &State, width: usize, look: &Look) -> String {
    // The hint asks for the press that leaves, so it outranks every other line the row can hold.
    if let Some(hint) = crate::state::exit_hint_text(state, width) {
        return hint;
    }
    let line = status_text(state, look);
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

/// The status row's style, the failed role for a failure and the plain status role otherwise.
///
/// A send's removal notice is not a failure, so it draws in the status role, and neither is the
/// exit hint.
fn status_color(state: &State, look: &Look) -> Style {
    if state.exit_hint.is_some() {
        return look.role(|roles| roles.status);
    }
    match &state.last_error {
        Some(line) if crate::state::is_notice(line) => look.role(|roles| roles.status),
        Some(_) => look.role(|roles| roles.status_failed),
        None => look.role(|roles| roles.status),
    }
}

/// Draws the status row: the exit hint, the newest failure or the working count with its read age.
pub fn draw_status(frame: &mut Frame, area: Rect, state: &State, look: &Look) {
    let text = status_row(state, usize::from(area.width), look);
    frame.render_widget(Paragraph::new(text).style(status_color(state, look)), area);
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::InboxItem;
    use crate::state::{ItemId, Overlay, Phase, Size, Source, StatusLine, Tab};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The status row reads its words only, so one look draws every case of this module.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C16, false, false)
    }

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
        assert_eq!(status_text(&clean, &look()), "");

        let failed = State {
            last_error: Some(StatusLine {
                source: Source::Shell,
                text: "bots: index locked\nsecond".to_string(),
            }),
            ..state_on(Tab::Activity)
        };
        assert_eq!(status_text(&failed, &look()), "bots: index locked");

        let escaped = State {
            last_error: Some(StatusLine {
                source: Source::Shell,
                text: "bots: bad\u{1b}[2Jvalue".to_string(),
            }),
            ..state_on(Tab::Activity)
        };
        assert_eq!(status_text(&escaped, &look()), "bots: bad?[2Jvalue");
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
        assert_eq!(status_row(&state, whole.len(), &look()), whole);
        assert_eq!(status_row(&state, whole.len() - 1, &look()), line);

        state.overlay = None;
        assert_eq!(status_row(&state, whole.len(), &look()), line);
    }
}
