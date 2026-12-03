// ───────────────────────────────────────────────────────────────────
// MODULE: Routine Row
// ───────────────────────────────────────────────────────────────────

//! One routine's four display lines, the first carrying the focus mark.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::model::Routine;
use crate::state::BotId;
use crate::style::look::Look;
use crate::text::age::instant;
use crate::text::{clip, printable};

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
fn routine_sentence(routine: &Routine, separator: &str) -> String {
    let mut line = format!(
        "    starts  {} {separator} does {}",
        routine_start(routine),
        printable(&routine.does)
    );
    if let Some(until) = routine.until.as_deref() {
        line.push_str(&format!(" {separator} until \"{}\"", printable(until)));
    }
    line
}

/// The third line of a routine: its switch, its failure streak, its next fire and its last run.
fn routine_state_line(routine: &Routine, separator: &str) -> String {
    let next = routine
        .next_fire_at
        .as_deref()
        .map_or_else(|| "-".to_string(), instant);
    let last = routine
        .last_run
        .as_ref()
        .map_or_else(|| "-".to_string(), |run| printable(&run.outcome));
    format!(
        "    state   {} {separator} streak {} {separator} next {next} {separator} last {last}",
        printable(&routine.switch),
        routine.failure_streak
    )
}

/// One of a routine's four display lines, the first carrying the focus mark and the reverse video.
pub fn routine_line(
    look: &Look,
    routine: &Routine,
    offset: usize,
    selected: Option<&BotId>,
    width: usize,
) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let is_selected = selected == Some(&routine.bot_id);
    let row = look.role(|roles| roles.row);
    match offset {
        0 => {
            let style = if is_selected {
                // The selected role carries no ink, so the reverse video marks the whole first line
                // and the row still reads without colour.
                row.patch(look.role(|roles| roles.row_selected))
            } else {
                row
            };
            let focus = if is_selected {
                look.glyph(|glyphs| glyphs.focus_mark)
            } else {
                " "
            };
            clip_spans(
                vec![Span::styled(
                    format!("  {focus} {}", printable(&routine.bot_id.0)),
                    style,
                )],
                width,
                ellipsis,
            )
        }
        1 => {
            let separator = look.glyph(|glyphs| glyphs.separator);
            Line::styled(
                clip(&routine_sentence(routine, separator), width, ellipsis),
                row,
            )
        }
        2 => {
            let separator = look.glyph(|glyphs| glyphs.separator);
            Line::styled(
                clip(&routine_state_line(routine, separator), width, ellipsis),
                row,
            )
        }
        _ => Line::from(""),
    }
}
