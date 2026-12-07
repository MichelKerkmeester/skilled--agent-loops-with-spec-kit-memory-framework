// ───────────────────────────────────────────────────────────────────
// MODULE: Routine Row
// ───────────────────────────────────────────────────────────────────

//! One routine's display lines: its name beside the start it draws, what it does, its next fire
//! and its switch.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::status_mark::{marker, state_color};
use crate::ids::{BotId, EpochMs};
use crate::model::{parse_utc, Routine, RunState};
use crate::style::look::{Look, Surface};
use crate::text::age::{age, when};
use crate::text::{clip, count, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The columns the focus mark, the state marker and the blanks around them take, which is where
/// the name starts and where every line under it is indented.
const MARK_COLUMNS: usize = 4;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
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

/// The display lines a routine takes: its name, what it does, its next fire and its switch, less
/// the next fire when it has none.
pub fn routine_height(routine: &Routine) -> usize {
    if routine.next_fire_at.is_some() {
        4
    } else {
        3
    }
}

/// The run state a routine's last run draws, so the marker names what that run did.
///
/// A routine that has not run yet carries the mark of its repeating schedule, because there is no
/// outcome to name.
fn last_run_state(routine: &Routine) -> RunState {
    let Some(run) = routine.last_run.as_ref() else {
        return RunState::Recurring;
    };
    match run.outcome.as_str() {
        "completed" => RunState::Done,
        "failed" => RunState::Failed,
        // A refused run never started and a parked one waits on the operator, so neither reads as
        // a failure of the work the routine does.
        "refused" => RunState::Stopped,
        "awaiting-decision" => RunState::NeedsYou,
        other => RunState::Unknown(other.to_string()),
    }
}

/// The name line: the focus mark, the state marker and the bot id, with the start held at the
/// row's right end.
fn name_line(look: &Look, routine: &Routine, selected: bool, width: usize) -> Line<'static> {
    let row = look.role(|roles| roles.row);
    // The focus mark and the name carry the selection's weight alone, so the state marker keeps
    // the ink its own state draws in.
    let marked = if selected {
        row.patch(look.role(|roles| roles.row_band))
    } else {
        row
    };
    let focus = if selected {
        look.glyph(|glyphs| glyphs.focus_mark)
    } else {
        " "
    };
    let state = last_run_state(routine);
    let start = routine_start(routine);
    let start_width = UnicodeWidthStr::width(start.as_str());
    // The start keeps the row's right end whole, so it holds its columns and the name is the part
    // that gives way when the two cannot both fit.
    let held = MARK_COLUMNS.saturating_add(1).saturating_add(start_width);
    let (name_room, start) = if held < width {
        (width - held, Some(start))
    } else {
        (width.saturating_sub(MARK_COLUMNS), None)
    };
    let name = clip(
        &printable(&routine.bot_id.0),
        name_room,
        look.glyph(|glyphs| glyphs.ellipsis),
    );
    let name_width = UnicodeWidthStr::width(name.as_str());
    let mut spans = vec![
        Span::styled(format!("{focus} "), marked),
        Span::styled(
            format!("{} ", marker(&state, look)),
            state_color(look, &state),
        ),
        Span::styled(name, marked),
    ];
    if let Some(start) = start {
        let gap = width.saturating_sub(MARK_COLUMNS + name_width + start_width);
        spans.push(Span::styled(" ".repeat(gap), row));
        spans.push(Span::styled(start, look.role(|roles| roles.row_meta)));
    }
    Line::from(spans)
}

/// A muted line four columns in, under the name it belongs to.
fn under(text: &str, look: &Look, width: usize) -> Line<'static> {
    let indent = MARK_COLUMNS.min(width);
    let room = width.saturating_sub(indent);
    let text = clip(text, room, look.glyph(|glyphs| glyphs.ellipsis));
    Line::styled(
        format!("{}{text}", " ".repeat(indent)),
        look.role(|roles| roles.row_meta),
    )
}

/// The line under the name: what the routine does and, when it has one, the condition that ends
/// it.
///
/// The condition is a phrase the routine ends on, so it draws with no quotes of its own.
fn sentence_line(look: &Look, routine: &Routine, width: usize) -> Line<'static> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let does = printable(&routine.does);
    let text = match routine.until.as_deref() {
        Some(until) => format!("{does} {separator} until {}", printable(until)),
        None => does,
    };
    under(&text, look, width)
}

/// The line after it: how far the next fire is, or how long ago it passed, and the local time it
/// falls on.
///
/// A fire still ahead reads as the wait that is left and one that has passed reads as due, so the
/// two never read alike, and the time beside either one says when that is on the reader's clock.
fn next_line(
    named: &str,
    now: EpochMs,
    zone: fn(EpochMs) -> i64,
    look: &Look,
    width: usize,
) -> Line<'static> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let word = match parse_utc(named) {
        Some(at) if at > now => "next",
        _ => "due",
    };
    let text = match when(now, named, zone) {
        Some((wait, date)) => format!("{word} {wait} {separator} {date}"),
        // A fire whose timestamp does not parse has no time to name, so the line keeps the bare age.
        None => format!("{word} {}", age(now, named)),
    };
    under(&text, look, width)
}

/// The last line: the switch, what the last run did and the slots the routine missed.
fn switch_line(look: &Look, routine: &Routine, width: usize) -> Line<'static> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let mut text = printable(&routine.switch);
    // A routine that has not run has no outcome to name, so its switch stands alone.
    if let Some(run) = routine.last_run.as_ref() {
        if routine.failure_streak >= 2 {
            text.push_str(&format!(
                " {separator} last {} runs failed",
                routine.failure_streak
            ));
        } else {
            text.push_str(&format!(
                " {separator} last run {}",
                printable(&run.outcome)
            ));
            // A run that did not complete names why, where the payload carries a reason.
            let why = run
                .reason
                .as_deref()
                .map(|reason| printable(reason.trim()))
                .filter(|reason| !reason.is_empty() && run.outcome != "completed");
            if let Some(why) = why {
                text.push_str(&format!(": {why}"));
            }
        }
        if let Some(missed) = routine.missed.as_ref().filter(|missed| missed.count > 0) {
            let slots = usize::try_from(missed.count).unwrap_or(usize::MAX);
            text.push_str(&format!(
                " {separator} {} missed",
                count(slots, "slot", "slots")
            ));
        }
    }
    under(&text, look, width)
}

/// One of a routine's display lines, the first carrying the focus mark and the name.
pub fn routine_line(
    look: &Look,
    routine: &Routine,
    offset: usize,
    selected: Option<&BotId>,
    width: usize,
    now: EpochMs,
    zone: fn(EpochMs) -> i64,
) -> Line<'static> {
    let is_selected = selected == Some(&routine.bot_id);
    // The selected row is built on the selection surface, so its inks are the ones chosen against
    // the band and the list paints the band under it.
    let banded = look.on(Surface::Selection);
    let look = if is_selected { &banded } else { look };
    match (offset, routine.next_fire_at.as_deref()) {
        (0, _) => name_line(look, routine, is_selected, width),
        (1, _) => sentence_line(look, routine, width),
        // A routine with a next fire names it on the line its switch takes when it has none.
        (2, Some(next)) => next_line(next, now, zone, look, width),
        _ => switch_line(look, routine, width),
    }
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::{LastRun, Missed, Start};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The look every case draws with, so a case reads the words and not a palette.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C16, false, false)
    }

    /// The cells one drawn line fills.
    fn text(line: &Line<'_>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// The fixture instant the ages are read against.
    const NOW: EpochMs = 1_796_000_000_000;

    /// The zone every case reads unless it names another.
    fn utc(_: EpochMs) -> i64 {
        0
    }

    /// One hour ahead of UTC, the zone that moves a late evening into the next day.
    fn plus_hour(_: EpochMs) -> i64 {
        3_600
    }

    /// A routine that fired, so its switch has an outcome to name.
    fn fired() -> Routine {
        Routine {
            bot_id: BotId("digest".to_string()),
            starts: vec![Start {
                kind: "cron".to_string(),
                summary: Some("every 6h".to_string()),
                ..Start::default()
            }],
            does: "tell".to_string(),
            until: Some("the digest is sent".to_string()),
            next_fire_at: Some("2026-12-01T00:15:00.000Z".to_string()),
            last_run: Some(LastRun {
                run_id: "20261130T181500Z-digest".to_string(),
                at: "2026-11-30T18:15:00.000Z".to_string(),
                outcome: "completed".to_string(),
                reason: None,
            }),
            switch: "enabled".to_string(),
            ..Routine::default()
        }
    }

    /// A routine with no next fire takes three lines, and its switch is the third.
    #[test]
    fn a_routine_without_a_next_fire_draws_three_lines() {
        let mut routine = fired();
        assert_eq!(routine_height(&routine), 4);
        routine.next_fire_at = None;
        assert_eq!(routine_height(&routine), 3);
        assert_eq!(
            text(&routine_line(&look(), &routine, 2, None, 40, NOW, utc)),
            "    enabled \u{b7} last run completed"
        );
    }

    /// A next fire still ahead reads as a wait and one that has passed reads as due, so the row
    /// never says a fire is coming after it went by, and either one names the time it falls on.
    #[test]
    fn the_next_fire_reads_as_a_wait_or_as_due() {
        let ahead = fired();
        let drawn = text(&routine_line(&look(), &ahead, 2, None, 40, NOW, utc));
        assert!(drawn.starts_with("    next in "), "{drawn}");
        assert!(drawn.ends_with(" \u{b7} 1 Dec 00:15"), "{drawn}");

        let mut passed = fired();
        passed.next_fire_at = Some("2026-11-24T18:15:00.000Z".to_string());
        let drawn = text(&routine_line(&look(), &passed, 2, None, 40, NOW, utc));
        assert!(drawn.starts_with("    due "), "{drawn}");
        assert!(drawn.ends_with(" ago \u{b7} 24 Nov 18:15"), "{drawn}");
    }

    /// The zone the row is read in decides the day the date names, so a fire late in the UTC day
    /// draws the day it lands on at home.
    #[test]
    fn the_next_fire_names_the_local_day() {
        let ahead = Routine {
            next_fire_at: Some("2026-12-01T23:30:00.000Z".to_string()),
            ..fired()
        };
        assert_eq!(
            text(&routine_line(&look(), &ahead, 2, None, 60, NOW, utc)),
            "    next in 1d \u{b7} 1 Dec 23:30"
        );
        assert_eq!(
            text(&routine_line(&look(), &ahead, 2, None, 60, NOW, plus_hour)),
            "    next in 1d \u{b7} 2 Dec 00:30"
        );
    }

    /// The selection bolds the focus mark and the name alone, so the marker keeps the ink its own
    /// state draws in and the start keeps the muted role of the row's second lines.
    #[test]
    fn the_selection_marks_the_focus_and_the_name_alone() {
        let look = look();
        let routine = fired();
        let row = look.role(|roles| roles.row);
        let selected = row.patch(look.role(|roles| roles.row_selected));

        let drawn = routine_line(&look, &routine, 0, Some(&routine.bot_id), 40, NOW, utc);
        assert_eq!(drawn.spans[0].style, selected, "the focus mark");
        assert_eq!(
            drawn.spans[1].style,
            look.role(|roles| roles.mark_done),
            "the state marker"
        );
        assert_eq!(drawn.spans[2].style, selected, "the name");
        assert_eq!(
            drawn.spans[4].style,
            look.role(|roles| roles.row_meta),
            "the start at the row's end"
        );

        let drawn = routine_line(&look, &routine, 0, None, 40, NOW, utc);
        assert_eq!(drawn.spans[0].style, row, "the blank in front of a row");
        assert_eq!(drawn.spans[2].style, row, "a name that is not selected");
    }

    /// The switch line names the streak in place of the outcome once it reaches two, and adds the
    /// slots the routine missed, so both facts reach the reader without a second column.
    #[test]
    fn the_switch_line_names_the_streak_and_the_missed_slots() {
        let mut routine = fired();
        assert_eq!(
            text(&routine_line(&look(), &routine, 3, None, 60, NOW, utc)),
            "    enabled \u{b7} last run completed"
        );

        routine.failure_streak = 3;
        routine.missed = Some(Missed {
            count: 1,
            ..Missed::default()
        });
        assert_eq!(
            text(&routine_line(&look(), &routine, 3, None, 60, NOW, utc)),
            "    enabled \u{b7} last 3 runs failed \u{b7} 1 slot missed"
        );

        let mut unrun = fired();
        unrun.last_run = None;
        unrun.missed = None;
        assert_eq!(
            text(&routine_line(&look(), &unrun, 3, None, 60, NOW, utc)),
            "    enabled"
        );
    }

    /// A failed last run names why on the switch line, from a payload that carries the reason.
    #[test]
    fn a_failed_last_run_names_its_reason() {
        let mut routine = fired();
        if let Some(run) = routine.last_run.as_mut() {
            run.outcome = "failed".to_string();
            run.reason = Some("the model refused".to_string());
        }
        assert_eq!(
            text(&routine_line(&look(), &routine, 3, None, 60, NOW, utc)),
            "    enabled \u{b7} last run failed: the model refused"
        );
    }
}
