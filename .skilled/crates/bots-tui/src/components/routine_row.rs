// ───────────────────────────────────────────────────────────────────
// MODULE: Routine Row
// ───────────────────────────────────────────────────────────────────

//! One routine's four display lines, the first carrying the focus mark.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::model::Routine;
use crate::state::BotId;
use crate::text::age::instant;
use crate::text::{clip, printable};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The start a routine draws, its summary first, then its expression, then its kind.
pub fn routine_start(routine: &Routine) -> String {
    let Some(start) = routine.starts.first() else {
        return "-".to_string();
    };
    let text = start
        .summary
        .as_deref()
        .or(start.expression.as_deref())
        .unwrap_or(start.kind.as_str());
    printable(text)
}

/// The second line of a routine: when it starts, what it does and when it is done.
fn routine_sentence(routine: &Routine) -> String {
    let mut line = format!(
        "    starts  {} \u{b7} does {}",
        routine_start(routine),
        printable(&routine.does)
    );
    if let Some(until) = routine.until.as_deref() {
        line.push_str(&format!(" \u{b7} until \"{}\"", printable(until)));
    }
    line
}

/// The third line of a routine: its switch, its failure streak, its next fire and its last run.
fn routine_state_line(routine: &Routine) -> String {
    let next = routine
        .next_fire_at
        .as_deref()
        .map_or_else(|| "-".to_string(), instant);
    let last = routine
        .last_run
        .as_ref()
        .map_or_else(|| "-".to_string(), |run| printable(&run.outcome));
    format!(
        "    state   {} \u{b7} streak {} \u{b7} next {next} \u{b7} last {last}",
        printable(&routine.switch),
        routine.failure_streak
    )
}

/// One of a routine's four display lines, the first carrying the focus mark and the reverse video.
pub fn routine_line(
    theme: &Theme,
    routine: &Routine,
    offset: usize,
    selected: Option<&BotId>,
    width: usize,
) -> Line<'static> {
    let is_selected = selected == Some(&routine.bot_id);
    match offset {
        0 => {
            let mut style = Style::default();
            if is_selected {
                // The reverse video marks the whole first line, so the row reads without colour.
                style = style.add_modifier(Modifier::REVERSED);
            }
            let focus = if is_selected { theme.focus_mark() } else { " " };
            clip_spans(
                vec![Span::styled(
                    format!("  {focus} {}", printable(&routine.bot_id.0)),
                    style,
                )],
                width,
                theme.ascii,
            )
        }
        1 => Line::from(clip(&routine_sentence(routine), width, theme.ascii)),
        2 => Line::from(clip(&routine_state_line(routine), width, theme.ascii)),
        _ => Line::from(""),
    }
}
