// ───────────────────────────────────────────────────────────────────
// MODULE: Activity Row
// ───────────────────────────────────────────────────────────────────

//! One activity row: the focus mark, the state marker, the name, the age at its right end and the
//! question an open item asks under it.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::components::status_mark::{marker, state_color};
use crate::ids::EpochMs;
use crate::model::{parse_utc, ActivityGroup, ActivityRow, ItemState, RunState};
use crate::state::{activity_key, quiet_for, ActivityKey, State};
use crate::style::look::{Look, Surface};
use crate::text::age::{age, span};
use crate::text::printable;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The word an activity row draws for its state, with an empty one reading as missing.
pub fn state_word(row: &ActivityRow) -> String {
    let raw = row.state.as_str();
    if raw.is_empty() {
        "missing".to_string()
    } else {
        printable(raw)
    }
}

/// How long a working row's run has worked, from its `at`, which the runtime sets to the run's
/// dispatch. A clock behind the runtime's reads no time at all rather than a span that runs the
/// wrong way, and an `at` that does not parse has no age.
pub fn working_age(now: EpochMs, row: &ActivityRow) -> Option<String> {
    parse_utc(&row.at).map(|at| span((now - at).max(0)))
}

/// The time column of an activity row. A working row counts how long its run has worked, so a run
/// that has ground for an hour never reads like one that just began.
pub fn activity_time(state: &State, row: &ActivityRow) -> String {
    match row.state {
        RunState::Working => working_age(state.now, row).unwrap_or_else(|| "?".to_string()),
        RunState::Recurring => match row.schedule.as_deref() {
            Some(schedule) => printable(schedule),
            None => age(state.now, &row.at),
        },
        _ => age(state.now, &row.at),
    }
}

/// The question waiting on this row's bot, taken from the first open item in payload order.
///
/// The inbox read the app already makes on every tab answers it, so the second line costs no read
/// of its own.
pub fn question(state: &State, row: &ActivityRow) -> Option<String> {
    state
        .inbox
        .rows
        .iter()
        .find(|item| item.state == ItemState::Open && item.bot_id == row.bot_id)
        .map(|item| printable(&item.question))
}

/// Why a failed or a stopped row ended, or why a working row's run is in trouble, from a payload
/// that carries it, and what it rests on. A payload with no reason, an older one, leaves the row
/// on its one line.
///
/// The runtime gives a working row a reason only when its run died and the run's executor child
/// still holds the bot, so a reason there means the work on screen is no longer a live run's.
pub fn reason(row: &ActivityRow) -> Option<(String, Option<String>)> {
    if !matches!(
        row.state,
        RunState::Failed | RunState::Stopped | RunState::Working
    ) {
        return None;
    }
    let reason = printable(row.reason.as_deref()?.trim());
    if reason.is_empty() {
        return None;
    }
    let detail = row
        .detail
        .as_deref()
        .map(|detail| printable(detail.trim()))
        .filter(|detail| !detail.is_empty());
    Some((reason, detail))
}

/// What a working row's run is doing, from a payload that carries its progress: the last event it
/// printed and how long ago, then how much it has written, or that it has written nothing yet.
///
/// A row with a reason draws that reason instead, because the progress of a run that died says
/// nothing about the child still holding its bot. A quiet row, which the caller has already judged
/// with `quiet`, leaves the age to the quiet word in front of it, so the line never states one span
/// twice and the last output's instant is read once for the quiet check and once for its age.
pub fn progress(state: &State, look: &Look, row: &ActivityRow, quiet: bool) -> Option<String> {
    if row.state != RunState::Working || reason(row).is_some() {
        return None;
    }
    let progress = row.progress.as_ref()?;
    let Some(at) = progress.last_output_at.as_deref() else {
        return Some("no output yet".to_string());
    };
    let event = progress
        .last_event
        .as_deref()
        .map(|event| printable(event.trim()))
        .filter(|event| !event.is_empty())
        .unwrap_or_else(|| "output".to_string());
    let separator = look.glyph(|glyphs| glyphs.separator);
    let size = bytes(progress.output_bytes);
    if quiet {
        return Some(format!("last {event} {separator} {size}"));
    }
    Some(format!(
        "last {event} {} {separator} {size}",
        age(state.now, at)
    ))
}

/// The word a working row leads its progress with once its run has written nothing for longer
/// than the quiet bound, with how long. A dead run says its reason instead.
pub fn quiet(state: &State, row: &ActivityRow) -> Option<String> {
    if reason(row).is_some() {
        return None;
    }
    quiet_for(state.now, row).map(|still| format!("quiet {}", span(still)))
}

/// A byte count in the largest unit that keeps it at one decimal place or more.
fn bytes(n: u64) -> String {
    const KB: f64 = 1024.0;
    let value = n as f64;
    if value < KB {
        format!("{n} B")
    } else if value < KB * KB {
        format!("{:.1} KB", value / KB)
    } else {
        format!("{:.1} MB", value / (KB * KB))
    }
}

/// Whether a done row's run ended after the run the operator last saw for its bot. Before the
/// first status read sets what was seen, no run counts as news.
pub fn done_unseen(state: &State, row: &ActivityRow) -> bool {
    if row.state != RunState::Done {
        return false;
    }
    let Some(run) = row.run_id.as_deref() else {
        return false;
    };
    state
        .seen_runs
        .iter()
        .find(|(bot, _)| bot == &row.bot_id)
        .is_some_and(|(_, seen)| run > seen.as_str())
}

/// How many display lines one activity row takes: its name line and, under a needs-you row, the
/// question it waits on, under a failed or stopped row the reason it ended, or under a working row
/// why it needs a look or else what its run is doing.
pub fn activity_row_lines(state: &State, row: &ActivityRow) -> usize {
    let asks = row.state == RunState::NeedsYou && question(state, row).is_some();
    let doing = row.state == RunState::Working && row.progress.is_some();
    if asks || doing || reason(row).is_some() {
        2
    } else {
        1
    }
}

/// One activity row's display lines: the focus mark, the state marker, the name and the age at the
/// row's right end, then the question an open item asks.
pub fn activity_row_line(
    state: &State,
    look: &Look,
    group: &ActivityGroup,
    row: &ActivityRow,
    selected: Option<&ActivityKey>,
    width: usize,
) -> Vec<Line<'static>> {
    let is_selected = selected == Some(&activity_key(group, row));
    // The selected row is built on the selection surface, so its inks are the ones chosen against
    // the band, and the list paints that band under the whole row.
    let banded = look.on(Surface::Selection);
    let look = if is_selected { &banded } else { look };
    let text = look.role(|roles| roles.row);
    let meta = look.role(|roles| roles.row_meta);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    // The selected row is named by its focus glyph and by the weight of the name alone, so the row
    // still reads with no colour and with no background to spend on a mark.
    let fresh = done_unseen(state, row);
    let name = if is_selected {
        text.patch(look.role(|roles| roles.row_band))
    } else if fresh {
        // A result not yet looked at takes the selected weight on its name, a weight and no ink,
        // so it reads apart without colour.
        text.patch(look.role(|roles| roles.row_selected))
    } else {
        text
    };
    let mark_style = if fresh {
        look.role(|roles| roles.mark_done_unseen)
    } else {
        state_color(look, &row.state)
    };
    let focus = if is_selected {
        look.glyph(|glyphs| glyphs.focus_mark)
    } else {
        " "
    };
    let bot = printable(&crate::state::bot_name(state, &row.bot_id));
    let time = activity_time(state, row);
    // The four cells before the name are the focus mark, its space, the marker and its space, and
    // one space is kept at least, so the age never runs into the name it belongs to.
    let gap = width
        .saturating_sub(
            4 + UnicodeWidthStr::width(bot.as_str()) + UnicodeWidthStr::width(time.as_str()),
        )
        .max(1);
    let mut lines = vec![clip_spans(
        vec![
            Span::styled(format!("{focus} "), name),
            Span::styled(marker(&row.state, look), mark_style),
            Span::styled(format!(" {bot}"), name),
            Span::styled(format!("{}{time}", " ".repeat(gap)), meta),
        ],
        width,
        ellipsis,
    )];
    if row.state == RunState::NeedsYou {
        if let Some(question) = question(state, row) {
            // The question sits under the name it belongs to and never carries the selection's
            // weight, so the row reads as one name above one quiet ask.
            lines.push(clip_spans(
                vec![Span::styled(format!("    {question}"), meta)],
                width,
                ellipsis,
            ));
        }
    }
    let separator = look.glyph(|glyphs| glyphs.separator);
    // A working row that needs a look says so in the stale warning's ink, the one ink the sheet
    // keeps for a reading not to be trusted as it stands, so no new colour enters the sheet.
    let warn = look.role(|roles| roles.flag_stale);
    if let Some((reason, detail)) = reason(row) {
        // The reason of an ended run takes the quiet ink and the state's ink stays on the glyph
        // above it. A working run's reason is the warning itself, so its word takes the warn ink.
        let ink = if row.state == RunState::Working {
            warn
        } else {
            meta
        };
        let mut spans = vec![
            Span::styled("    ".to_string(), meta),
            Span::styled(reason, ink),
        ];
        if let Some(detail) = detail {
            spans.push(Span::styled(format!(" {separator} {detail}"), meta));
        }
        lines.push(clip_spans(spans, width, ellipsis));
    }
    // The quiet word is judged once per row, and the progress line takes that judgement rather
    // than reading the last output's instant again.
    let quiet = quiet(state, row);
    if let Some(doing) = progress(state, look, row, quiet.is_some()) {
        // What the run is doing sits under its name in the quiet ink, so the working glyph above
        // stays the one moving thing on the row, and only a quiet spell takes the warn ink.
        let mut spans = vec![Span::styled("    ".to_string(), meta)];
        if let Some(quiet) = quiet {
            spans.push(Span::styled(quiet, warn));
            spans.push(Span::styled(format!(" {separator} "), meta));
        }
        spans.push(Span::styled(doing, meta));
        lines.push(clip_spans(spans, width, ellipsis));
    }
    lines
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::InboxItem;
    use crate::state::Remote;

    /// The row one case draws, named by its bot.
    fn row(bot: &str, state: RunState) -> ActivityRow {
        ActivityRow {
            bot_id: bot.to_string(),
            identity: format!("skilled-scratch/{bot}"),
            state,
            at: "2026-11-25T21:12:04.000Z".to_string(),
            ..ActivityRow::default()
        }
    }

    /// An inbox item in one state, asked by one bot.
    fn item(bot: &str, question: &str, state: ItemState) -> InboxItem {
        InboxItem {
            bot_id: bot.to_string(),
            question: question.to_string(),
            state,
            ..InboxItem::default()
        }
    }

    /// A state holding the inbox rows one case reads.
    fn with_inbox(items: Vec<InboxItem>) -> State {
        State {
            inbox: Remote {
                rows: items,
                ..Remote::default()
            },
            ..State::default()
        }
    }

    /// The ask under a row is the first open item of its bot in payload order, while an answered
    /// or an expired item waits on nothing and gives the row one line.
    #[test]
    fn the_question_is_the_first_open_item_of_the_rows_bot() {
        let state = with_inbox(vec![
            item("hello", "Is the date fixed?", ItemState::Answered),
            item("hello", "Ship the release?", ItemState::Open),
            item("hello", "Which branch?", ItemState::Open),
            item("digest", "Which channel?", ItemState::Expired),
        ]);
        let asks = row("hello", RunState::NeedsYou);
        assert_eq!(
            question(&state, &asks).as_deref(),
            Some("Ship the release?")
        );
        assert_eq!(activity_row_lines(&state, &asks), 2);
        let quiet = row("digest", RunState::NeedsYou);
        assert_eq!(question(&state, &quiet), None);
        assert_eq!(activity_row_lines(&state, &quiet), 1);
    }

    /// The plain text of the lines one row draws at a width, the row unselected.
    fn drawn(state: &State, row: &ActivityRow) -> Vec<String> {
        let look = Look::new(
            &crate::style::sheet::SHEET,
            crate::style::look::Tier::C16,
            false,
            false,
        );
        let group = ActivityGroup::default();
        activity_row_line(state, &look, &group, row, None, 40)
            .iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect()
            })
            .collect()
    }

    /// A failed or a stopped row carries the reason it ended on a second line, in the quiet ink, the
    /// way a needs-you row carries its question.
    #[test]
    fn a_failed_or_stopped_row_says_why_on_its_second_line() {
        let state = State::default();
        for run in [RunState::Failed, RunState::Stopped] {
            let mut ended = row("nightly", run.clone());
            ended.reason = Some("timed out after 300s".to_string());
            assert_eq!(activity_row_lines(&state, &ended), 2, "{run:?}");
            let lines = drawn(&state, &ended);
            assert_eq!(lines[1], "    timed out after 300s", "{run:?}");
        }
    }

    /// A working row whose payload says what the run is doing draws that on a second line: the last
    /// event the run printed, how long ago, and how much it has written.
    #[test]
    fn a_working_row_says_what_the_run_is_doing() {
        use crate::model::RunProgress;
        let state = State {
            now: crate::model::parse_utc("2026-11-25T21:12:07.000Z").unwrap_or_default(),
            ..State::default()
        };
        let mut live = row("nightly", RunState::Working);
        live.progress = Some(RunProgress {
            output_bytes: 2048,
            last_output_at: Some("2026-11-25T21:12:04.000Z".to_string()),
            last_event: Some("assistant".to_string()),
        });
        assert_eq!(activity_row_lines(&state, &live), 2);
        assert_eq!(
            drawn(&state, &live)[1],
            "    last assistant 3s ago \u{b7} 2.0 KB"
        );
        live.progress = Some(RunProgress {
            output_bytes: 0,
            last_output_at: None,
            last_event: None,
        });
        assert_eq!(drawn(&state, &live)[1], "    no output yet");
        live.progress = Some(RunProgress {
            output_bytes: 312,
            last_output_at: Some("2026-11-25T21:12:04.000Z".to_string()),
            last_event: None,
        });
        assert_eq!(
            drawn(&state, &live)[1],
            "    last output 3s ago \u{b7} 312 B"
        );
    }

    /// A working row from a payload with no progress keeps its one line, and progress on a row that
    /// is not working draws nothing.
    #[test]
    fn a_row_with_no_progress_keeps_one_line() {
        use crate::model::RunProgress;
        let state = State::default();
        let live = row("nightly", RunState::Working);
        assert_eq!(activity_row_lines(&state, &live), 1);
        let mut done = row("nightly", RunState::Done);
        done.progress = Some(RunProgress {
            output_bytes: 10,
            last_output_at: None,
            last_event: None,
        });
        assert_eq!(activity_row_lines(&state, &done), 1);
    }

    /// A row from a payload with no reason keeps its one line, and a done row never draws one.
    #[test]
    fn a_row_with_no_reason_keeps_one_line() {
        let state = State::default();
        let older = row("nightly", RunState::Failed);
        assert_eq!(activity_row_lines(&state, &older), 1);
        assert_eq!(drawn(&state, &older).len(), 1);
        let mut done = row("nightly", RunState::Done);
        done.reason = Some("completed".to_string());
        assert_eq!(activity_row_lines(&state, &done), 1);
    }

    /// The look the plain-text cases draw with, so a case can compare a span's ink to a role.
    fn plain_look() -> Look {
        Look::new(
            &crate::style::sheet::SHEET,
            crate::style::look::Tier::C16,
            false,
            false,
        )
    }

    /// A state whose clock stands this many milliseconds after the rows' own `at`.
    fn after_dispatch(ms: EpochMs) -> State {
        State {
            now: parse_utc("2026-11-25T21:12:04.000Z").unwrap_or_default() + ms,
            ..State::default()
        }
    }

    /// A working row's time column counts how long its run has worked from its dispatch, and the
    /// name line carries that span at its right end where it used to read `now`.
    #[test]
    fn a_working_row_counts_how_long_it_has_worked() {
        let state = after_dispatch(3 * 60_000 + 20_000);
        let live = row("nightly", RunState::Working);
        assert_eq!(activity_time(&state, &live), "3m");
        assert!(
            drawn(&state, &live)[0].ends_with(" 3m"),
            "{:?}",
            drawn(&state, &live)
        );
        assert_eq!(activity_time(&after_dispatch(9_000), &live), "9s");
    }

    /// A working row whose `at` does not parse has no age to count, and one dispatched ahead of the
    /// screen's clock reads no time at all rather than a span that runs the wrong way.
    #[test]
    fn a_working_row_with_no_usable_start_reads_no_span() {
        let mut odd = row("nightly", RunState::Working);
        odd.at = "not a time".to_string();
        assert_eq!(activity_time(&after_dispatch(60_000), &odd), "?");
        let live = row("nightly", RunState::Working);
        assert_eq!(activity_time(&after_dispatch(-90_000), &live), "0s");
    }

    /// A working row whose run died while its child holds the bot draws the runtime's reason and
    /// its detail in place of the progress, with the reason word in the warn ink.
    #[test]
    fn a_dead_working_row_says_why_instead_of_its_progress() {
        use crate::model::RunProgress;
        let look = plain_look();
        let state = after_dispatch(60_000);
        let mut dead = row("nightly", RunState::Working);
        dead.reason = Some("leftover-child".to_string());
        dead.detail = Some("child pid 42".to_string());
        dead.progress = Some(RunProgress {
            output_bytes: 2048,
            last_output_at: Some("2026-11-25T21:12:04.000Z".to_string()),
            last_event: Some("assistant".to_string()),
        });
        assert_eq!(activity_row_lines(&state, &dead), 2);
        let lines = activity_row_line(&state, &look, &ActivityGroup::default(), &dead, None, 40);
        assert_eq!(lines.len(), 2);
        assert_eq!(
            drawn(&state, &dead)[1],
            "    leftover-child \u{b7} child pid 42"
        );
        assert_eq!(lines[1].spans[1].style, look.role(|roles| roles.flag_stale));
    }

    /// A working row whose reason is blank keeps its progress line, and the reason of a failed row
    /// keeps the quiet ink, so only a working run's trouble reads as a warning.
    #[test]
    fn a_blank_reason_leaves_a_working_row_its_progress() {
        use crate::model::RunProgress;
        let look = plain_look();
        let state = after_dispatch(60_000);
        let mut live = row("nightly", RunState::Working);
        live.reason = Some("  ".to_string());
        live.progress = Some(RunProgress {
            output_bytes: 0,
            last_output_at: None,
            last_event: None,
        });
        assert_eq!(drawn(&state, &live)[1], "    no output yet");
        let mut ended = row("nightly", RunState::Failed);
        ended.reason = Some("timed out".to_string());
        let lines = activity_row_line(&state, &look, &ActivityGroup::default(), &ended, None, 40);
        assert_eq!(lines[1].spans[1].style, look.role(|roles| roles.row_meta));
    }

    /// A working row whose log has been still past the quiet bound leads its progress with how
    /// long, in the warn ink, and drops the age the quiet word already states.
    #[test]
    fn a_quiet_working_row_says_how_long_it_has_been_quiet() {
        use crate::model::RunProgress;
        use crate::state::QUIET_MS;
        let look = plain_look();
        let state = after_dispatch(QUIET_MS + 60_000);
        let mut live = row("nightly", RunState::Working);
        live.progress = Some(RunProgress {
            output_bytes: 2048,
            last_output_at: Some("2026-11-25T21:12:04.000Z".to_string()),
            last_event: Some("assistant".to_string()),
        });
        assert_eq!(
            drawn(&state, &live)[1],
            "    quiet 6m \u{b7} last assistant \u{b7} 2.0 KB"
        );
        let lines = activity_row_line(&state, &look, &ActivityGroup::default(), &live, None, 40);
        assert_eq!(lines[1].spans[1].style, look.role(|roles| roles.flag_stale));
        // At the bound itself the run is not yet quiet, so the line reads as it always has.
        let state = after_dispatch(QUIET_MS);
        assert_eq!(
            drawn(&state, &live)[1],
            "    last assistant 5m ago \u{b7} 2.0 KB"
        );
    }

    /// A done row whose run the operator has not looked at takes a weight on its glyph and its name,
    /// and drops it once the run is seen.
    #[test]
    fn a_done_run_not_yet_seen_draws_heavier() {
        use ratatui::style::Modifier;
        let look = Look::new(
            &crate::style::sheet::SHEET,
            crate::style::look::Tier::C16,
            true,
            false,
        );
        let mut state = State::default();
        state
            .seen_runs
            .push(("nightly".to_string(), "r1".to_string()));
        let mut done = row("nightly", RunState::Done);
        done.run_id = Some("r2".to_string());
        let group = ActivityGroup::default();
        let lines = activity_row_line(&state, &look, &group, &done, None, 40);
        let bold = |index: usize| {
            lines[0].spans[index]
                .style
                .add_modifier
                .contains(Modifier::BOLD)
        };
        assert!(bold(1), "the glyph is not heavier: {:?}", lines[0]);
        assert!(bold(2), "the name is not heavier: {:?}", lines[0]);

        done.run_id = Some("r1".to_string());
        let lines = activity_row_line(&state, &look, &group, &done, None, 40);
        assert!(!lines[0].spans[1]
            .style
            .add_modifier
            .contains(Modifier::BOLD));
        assert!(!lines[0].spans[2]
            .style
            .add_modifier
            .contains(Modifier::BOLD));
    }
}
