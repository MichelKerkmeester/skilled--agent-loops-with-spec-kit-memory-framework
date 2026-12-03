// ───────────────────────────────────────────────────────────────────
// MODULE: Header Row
// ───────────────────────────────────────────────────────────────────

//! The header row: the bot count, the index age, the stale-read warning and the listener warning.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::{Alignment, Rect};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::model::parse_utc;
use crate::state::{bot_count, State};
use crate::style::look::{Look, Tier};
use crate::style::sheet::SHEET;
use crate::text::age::{age_label, stale_label};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The look a sentence with no frame behind it reads: the 16-colour tier with both flags off.
///
/// A sentence is text and not a style, so its glyph is the same at every tier and in Mono, and the
/// frame's last ASCII pass draws the stand-in of a terminal that cannot take it. One fixed look
/// therefore reads every glyph this row's words carry.
fn plain_look() -> Look {
    Look::new(&SHEET, Tier::C16, false, false)
}

/// The header's one line, the bot count and the age of the index it came from.
pub fn title(state: &State) -> String {
    let separator = plain_look().glyph(|glyphs| glyphs.separator);
    let count = bot_count(state);
    let bots = if count == 1 {
        "1 bot".to_string()
    } else {
        format!("{count} bots")
    };
    let age = match state.status.rows.updated_at.as_deref().or(state
        .status
        .rows
        .built_at
        .as_deref())
    {
        None => "never".to_string(),
        Some(text) => match parse_utc(text) {
            Some(at) => age_label(state.now, at),
            None => "?".to_string(),
        },
    };
    format!("bots {separator} {bots} {separator} index {age}")
}

/// The warning the header draws on the right: a failed read first, then the stale label, then each
/// channel whose listener is down.
pub fn flag(state: &State) -> Option<String> {
    if state.status.error.is_some() {
        return Some("status failed".to_string());
    }
    if !state.status.rows.stale {
        return listener_flag(state);
    }
    match state.status.rows.updated_at.as_deref().and_then(parse_utc) {
        Some(at) => Some(stale_label(state.now, at)),
        None => Some("stale".to_string()),
    }
}

/// The listener warning: each channel whose listener is down, absent while every listener is up.
pub fn listener_flag(state: &State) -> Option<String> {
    let mut down: Vec<&str> = state
        .status
        .rows
        .listeners
        .iter()
        .filter(|listener| listener.state == "down")
        .map(|listener| listener.channel.as_str())
        .collect();
    down.sort_unstable();
    down.dedup();
    if down.is_empty() {
        None
    } else {
        Some(format!("listener down: {}", down.join(", ")))
    }
}

/// Draws the title on the left and the warning on the right of one row.
pub fn draw(frame: &mut Frame, area: Rect, state: &State, look: &Look) {
    frame.render_widget(
        Paragraph::new(title(state)).style(look.role(|roles| roles.app_title)),
        area,
    );
    if let Some(text) = flag(state) {
        let style = if text == "status failed" || text.starts_with("listener down") {
            look.role(|roles| roles.flag_failed)
        } else {
            look.role(|roles| roles.flag_stale)
        };
        frame.render_widget(
            Paragraph::new(text)
                .style(style)
                .alignment(Alignment::Right),
            area,
        );
    }
}

/// Draws the header row, dropping the title whole when the flag cannot sit beside it.
///
/// The flag is the row's warning, so it keeps its place and the title gives way rather than
/// letting the two overwrite each other.
pub fn draw_header(frame: &mut Frame, area: Rect, state: &State, look: &Look) {
    let flag = flag(state);
    let fits = match flag.as_deref() {
        Some(flag) => {
            let title = title(state);
            UnicodeWidthStr::width(title.as_str()) + 1 + UnicodeWidthStr::width(flag)
                <= usize::from(area.width)
        }
        None => true,
    };
    if fits {
        draw(frame, area, state, look);
        return;
    }
    let Some(flag) = flag else {
        return;
    };
    let style = if flag == "status failed" {
        look.role(|roles| roles.flag_failed)
    } else {
        look.role(|roles| roles.flag_stale)
    };
    frame.render_widget(
        Paragraph::new(flag)
            .style(style)
            .alignment(Alignment::Right),
        area,
    );
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{StatusPayload, StatusRow};
    use crate::state::Remote;

    /// The header counts bot rows only, and the flag follows the read that filled them.
    #[test]
    fn title_counts_only_bot_rows() {
        let mut state = State {
            status: Remote {
                rows: StatusPayload {
                    updated_at: Some("2026-11-25T21:13:52.000Z".to_string()),
                    rows: vec![
                        StatusRow {
                            kind: "bot".to_string(),
                            ..StatusRow::default()
                        },
                        StatusRow {
                            kind: "bot".to_string(),
                            ..StatusRow::default()
                        },
                        StatusRow {
                            kind: "bot".to_string(),
                            ..StatusRow::default()
                        },
                        StatusRow {
                            kind: "needs-you".to_string(),
                            ..StatusRow::default()
                        },
                    ],
                    ..StatusPayload::default()
                },
                ..Remote::default()
            },
            now: parse_utc("2026-11-25T21:14:04.000Z").unwrap(),
            ..State::default()
        };
        assert_eq!(title(&state), "bots \u{b7} 3 bots \u{b7} index 12s ago");
        assert_eq!(flag(&state), None);

        state.status.rows.stale = true;
        state.now = parse_utc("2026-11-25T21:15:52.000Z").unwrap();
        assert_eq!(flag(&state), Some("stale 2m".to_string()));

        state.status.error = Some("x".to_string());
        assert_eq!(flag(&state), Some("status failed".to_string()));
        assert_eq!(title(&state), "bots \u{b7} 3 bots \u{b7} index 2m ago");

        state.status.rows.rows.clear();
        state.status.rows.updated_at = None;
        state.status.rows.built_at = None;
        assert_eq!(title(&state), "bots \u{b7} 0 bots \u{b7} index never");
    }
}
