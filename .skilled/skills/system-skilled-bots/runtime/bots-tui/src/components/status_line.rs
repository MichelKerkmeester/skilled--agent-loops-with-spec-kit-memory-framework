// ───────────────────────────────────────────────────────────────────
// MODULE: Status Line
// ───────────────────────────────────────────────────────────────────

//! The status row between the body and the key lines: the exit hint, the newest failure, the flag
//! the top bar could not hold, a run that just finished, or the working count beside the needs-you
//! notice.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::components::banner;
use crate::components::status_mark::marker;
use crate::layout::chat::chat_notice;
use crate::model::RunState;
use crate::state::{working_count, Source, State};
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The age of an activity read past which the working count describes the last poll rather than
/// the screen, so the row names the age of the read alone.
const FRESH_MS: i64 = 30_000;

/// The columns the failure mark and the blank after it take, which the failure line cannot use.
const MARK_COLUMNS: usize = 2;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The first line of the newest failure, with its control characters made visible.
///
/// The row draws only the first line, so a runtime message cannot move the cursor.
fn failure_text(state: &State) -> String {
    state
        .last_error
        .as_ref()
        .map(|line| crate::text::printable(line.text.lines().next().unwrap_or("")))
        .unwrap_or_default()
}

/// The finished-run line as styled parts. A failed run draws its mark and words in the failed
/// roles, as the failure line does, so it reads louder than a done one.
fn finished_parts(state: &State, look: &Look) -> Option<Vec<(String, Style)>> {
    let finished = state
        .finished
        .as_ref()
        .filter(|finished| state.now < finished.until)?;
    let outcome = match finished.state {
        RunState::Failed => "failed",
        _ => "done",
    };
    let mut text = format!(" {} {outcome}", crate::text::printable(&finished.bot));
    if finished.more > 0 {
        text.push_str(&format!(" +{}", finished.more));
    }
    let mark = marker(&finished.state, look).to_string();
    match finished.state {
        RunState::Failed => Some(vec![
            (mark, look.role(|roles| roles.mark_failed)),
            (text, look.role(|roles| roles.status_failed)),
        ]),
        _ => Some(vec![(
            format!("{mark}{text}"),
            look.role(|roles| roles.status),
        )]),
    }
}

/// The working text, absent until an activity read lands.
///
/// A fresh read says how much is running. An older one names its own age alone, because a count
/// from a poll two minutes ago describes the last read and not the screen.
fn working_text(state: &State, look: &Look) -> Option<String> {
    // A run that just finished outranks the count for a few seconds, and a failure line or the
    // exit hint still outranks it, because both draw before this text is asked for.
    if let Some(parts) = finished_parts(state, look) {
        return Some(parts.into_iter().map(|(text, _)| text).collect());
    }
    let at = state.activity.last_ok_at?;
    let age = crate::text::age::age_label(state.now, at);
    let working = working_count(state);
    if working > 0 && state.now - at < FRESH_MS {
        return Some(format!(
            "{working} working {} read {age}",
            look.glyph(|glyphs| glyphs.separator)
        ));
    }
    Some(format!("Activity read {age}"))
}

/// The status row's text, the failure line or the working text that applies.
pub fn status_text(state: &State, look: &Look) -> String {
    if state.last_error.is_some() && chat_notice(state).is_none() {
        return failure_text(state);
    }
    working_text(state, look).unwrap_or_default()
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

/// The failure line with the re-run command appended while the whole of it fits the room it has.
///
/// A clipped command is worse than none, so the line drops the suffix rather than leaving the
/// reader half a command to type back wrong.
fn with_rerun(state: &State, line: String, room: usize) -> String {
    let Some(rerun) = rerun_of(state) else {
        return line;
    };
    let whole = format!("{line} Re-run: {rerun}");
    if UnicodeWidthStr::width(whole.as_str()) <= room {
        whole
    } else {
        line
    }
}

/// The row's first three cases as styled parts: the exit hint, the failure line and the warning
/// the top bar could not hold.
///
/// Each one stands alone, because each one is news the reader has to act on and none of them is
/// worth less than the whole row.
fn lead_parts(
    state: &State,
    look: &Look,
    width: usize,
    overflow: Option<&str>,
) -> Option<Vec<(String, Style)>> {
    // The hint asks for the press that leaves, so it outranks every other line the row can hold.
    if let Some(hint) = crate::state::exit_hint_text(state, width) {
        return Some(vec![(hint, look.role(|roles| roles.status))]);
    }
    // A copy's toast answers the release that just happened, so it leads for its few seconds.
    if let Some(toast) = state.toast.as_ref().filter(|toast| state.now < toast.until) {
        if toast.failed {
            return Some(vec![
                (
                    look.glyph(|glyphs| glyphs.failed).to_string(),
                    look.role(|roles| roles.mark_failed),
                ),
                (
                    format!(" {}", crate::text::printable(&toast.text)),
                    look.role(|roles| roles.status_failed),
                ),
            ]);
        }
        return Some(vec![(
            crate::text::printable(&toast.text),
            look.role(|roles| roles.status),
        )]);
    }
    // A chat failure the Chat pane draws on its own notice row is said there alone.
    let shown = chat_notice(state).is_none();
    if let Some(line) = state.last_error.as_ref().filter(|_| shown) {
        // A send's removal notice is not a failure, so it draws plain and carries no mark.
        if crate::state::is_notice(line) {
            return Some(vec![(failure_text(state), look.role(|roles| roles.status))]);
        }
        let text = with_rerun(
            state,
            failure_text(state),
            width.saturating_sub(MARK_COLUMNS),
        );
        return Some(vec![
            (
                look.glyph(|glyphs| glyphs.failed).to_string(),
                look.role(|roles| roles.mark_failed),
            ),
            (format!(" {text}"), look.role(|roles| roles.status_failed)),
        ]);
    }
    let flag = overflow?;
    // The header reads its own warning by the same rule, so a flag keeps one meaning in both rows:
    // a failed read and a listener that is down are failures, and a stale age is not.
    let style = if flag == "status failed" || flag.starts_with("listener down") {
        look.role(|roles| roles.flag_failed)
    } else {
        look.role(|roles| roles.flag_stale)
    };
    Some(vec![(flag.to_string(), style)])
}

/// The columns a set of styled parts fills.
fn parts_width(parts: &[(String, Style)]) -> usize {
    parts
        .iter()
        .map(|(text, _)| UnicodeWidthStr::width(text.as_str()))
        .sum()
}

/// The spans a set of styled parts draws, so each part reaches the cells it fills in its own style.
fn spans(parts: &[(String, Style)]) -> Line<'static> {
    Line::from(
        parts
            .iter()
            .map(|(text, style)| Span::styled(text.clone(), *style))
            .collect::<Vec<Span<'static>>>(),
    )
}

/// The working text at the left margin and the notice at the right one.
///
/// The count gives way first, because the notice names an item waiting on the reader while the
/// count only says what the last poll saw. Beside the bots sidebar the row keeps no notice at all,
/// because the sidebar and the Inbox tab's own count already name what waits, and the row's few
/// columns are better spent on the count.
fn activity_parts(state: &State, look: &Look, width: usize) -> Vec<(String, Style)> {
    let left = finished_parts(state, look).or_else(|| {
        working_text(state, look).map(|text| vec![(text, look.role(|roles| roles.status))])
    });
    let left_width = left.as_deref().map(parts_width).unwrap_or(0);
    let notice = match state.sidebar() {
        true => None,
        false => banner::notice(state, look, width),
    };
    let notice_width = notice.as_deref().map(parts_width).unwrap_or(0);
    let style = look.role(|roles| roles.status);
    match (left, notice) {
        (Some(mut parts), Some(notice)) if left_width + 1 + notice_width <= width => {
            let gap = width.saturating_sub(left_width + notice_width);
            parts.push((" ".repeat(gap), style));
            parts.extend(notice);
            parts
        }
        (_, Some(notice)) => {
            let gap = width.saturating_sub(notice_width);
            let mut parts = vec![(" ".repeat(gap), style)];
            parts.extend(notice);
            parts
        }
        (Some(parts), None) => parts,
        (None, None) => Vec::new(),
    }
}

/// The row's styled parts at a text width: the first of the hint, the failure and the flag, and
/// the working text beside the notice otherwise.
fn row_parts(
    state: &State,
    look: &Look,
    width: usize,
    overflow: Option<&str>,
) -> Vec<(String, Style)> {
    match lead_parts(state, look, width, overflow) {
        Some(parts) => parts,
        None => activity_parts(state, look, width),
    }
}

/// What the status bar draws at its right end: the exit hint, a toast, the newest failure, the
/// flag the tab strip had no room for or a run that just finished, and nothing at all otherwise,
/// because the tab strip says how old the reads are and the Inbox tab counts what waits.
pub fn bar_parts(
    state: &State,
    look: &Look,
    width: usize,
    overflow: Option<&str>,
) -> Vec<(String, Style)> {
    lead_parts(state, look, width, overflow)
        .or_else(|| finished_parts(state, look))
        .unwrap_or_default()
}

/// The status row's text at a text width: the exit hint, the failure line with the re-run command
/// while the whole of it fits, or else the working text.
///
/// A caller whose row holds a notice places that notice itself, so this is the text the row says
/// on the left of it.
pub fn status_row(state: &State, width: usize, look: &Look) -> String {
    match lead_parts(state, look, width, None) {
        Some(parts) => parts.into_iter().map(|(text, _)| text).collect(),
        None => working_text(state, look).unwrap_or_default(),
    }
}

/// Draws the status row between two blank columns, so its words never touch the pane's own edge.
///
/// The notice's last character lands in the column before the right margin, which is why it is
/// padded to the row rather than drawn flush left with the count.
pub fn draw_status_row(
    frame: &mut Frame,
    area: Rect,
    state: &State,
    look: &Look,
    overflow: Option<&str>,
) {
    let inner = Rect {
        x: area.x.saturating_add(1),
        width: area.width.saturating_sub(2),
        ..area
    };
    let parts = row_parts(state, look, usize::from(inner.width), overflow);
    frame.render_widget(Paragraph::new(spans(&parts)), inner);
}

/// Draws the status row with every warning the top bar kept to itself.
pub fn draw_status(frame: &mut Frame, area: Rect, state: &State, look: &Look) {
    draw_status_row(frame, area, state, look, None);
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{ItemId, Tab};
    use crate::keys::ExitKey;
    use crate::model::{
        ActivityGroup, ActivityRow, InboxItem, ItemState, RunState, StatusPayload, StatusRow,
    };
    use crate::state::{ExitHint, Overlay, Phase, Remote, Size, Source, StatusLine};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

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

    /// One activity row in the state the row counts.
    fn working(bot: &str) -> ActivityRow {
        ActivityRow {
            bot_id: bot.to_string(),
            state: RunState::Working,
            ..ActivityRow::default()
        }
    }

    /// A state whose activity read landed this long ago, holding these rows.
    fn state_read(rows: Vec<ActivityRow>, age_ms: i64) -> State {
        let at = 1_000_000;
        State {
            now: at + age_ms,
            size: Size { cols: 80, rows: 24 },
            activity: Remote {
                rows: vec![ActivityGroup {
                    id: "today".to_string(),
                    title: "Today".to_string(),
                    rows,
                }],
                last_ok_at: Some(at),
                ..Remote::default()
            },
            ..State::default()
        }
    }

    /// The same state with an inbox read that landed and this many items waiting on an answer.
    fn with_open(mut state: State, count: usize) -> State {
        state.inbox = Remote {
            rows: (0..count)
                .map(|index| InboxItem {
                    id: ItemId(format!("i{index}")),
                    state: ItemState::Open,
                    ..InboxItem::default()
                })
                .collect(),
            last_ok_at: Some(0),
            ..Remote::default()
        };
        state
    }

    /// The status row drawn into a one-row terminal, its trailing blanks and all.
    fn row_of(width: u16, state: &State, overflow: Option<&str>) -> String {
        let mut terminal =
            Terminal::new(TestBackend::new(width, 1)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                let area = frame.area();
                draw_status_row(frame, area, state, &look(), overflow);
            })
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        (0..width).map(|x| buffer[(x, 0)].symbol()).collect()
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

    /// The count draws only at a fresh read, and the row names the age of the read otherwise.
    #[test]
    fn working_text_counts_only_a_fresh_read() {
        let fresh = state_read(vec![working("hello")], 29_000);
        assert_eq!(
            status_text(&fresh, &look()),
            "1 working \u{b7} read 29s ago"
        );
        assert!(row_of(40, &fresh, None).starts_with(" 1 working \u{b7} read 29s ago"));

        let old = state_read(vec![working("hello")], 31_000);
        assert_eq!(status_text(&old, &look()), "Activity read 31s ago");
        assert!(row_of(40, &old, None).starts_with(" Activity read 31s ago"));

        let idle = state_read(Vec::new(), 0);
        assert_eq!(status_text(&idle, &look()), "Activity read 0s ago");

        let unread = state_on(Tab::Activity);
        assert_eq!(status_text(&unread, &look()), "");
        assert_eq!(row_of(40, &unread, None), " ".repeat(40));
    }

    /// The exit hint takes the row alone, ahead of a failure and of the working count.
    #[test]
    fn the_exit_hint_leads() {
        let mut state = state_read(vec![working("hello")], 0);
        state.last_error = Some(StatusLine {
            source: Source::Shell,
            text: "bots: index locked".to_string(),
        });
        state.exit_hint = Some(ExitHint {
            key: ExitKey::CtrlC,
            at: 0,
        });
        assert_eq!(status_row(&state, 80, &look()), "Second Ctrl+C quits");
        assert_eq!(
            row_of(40, &state, Some("stale 2m")).trim_end(),
            " Second Ctrl+C quits"
        );
    }

    /// A failure draws its mark and its first line alone, and a removal notice draws plain.
    #[test]
    fn a_failure_marks_the_row_and_a_notice_does_not() {
        let mut state = with_open(state_on(Tab::Activity), 2);
        let mark = look().glyph(|glyphs| glyphs.failed);
        state.last_error = Some(StatusLine {
            source: Source::Shell,
            text: "bots: bad\u{1b}[2Jvalue\nsecond".to_string(),
        });
        let row = row_of(60, &state, None);
        assert_eq!(row.trim_end(), format!(" {mark} bots: bad?[2Jvalue"));
        assert!(!row.contains("need you"), "the failure takes the row alone");

        state.last_error = Some(StatusLine {
            source: Source::ChatSend,
            text: "Removed 2 hidden characters before sending.".to_string(),
        });
        assert_eq!(
            row_of(60, &state, None).trim_end(),
            " Removed 2 hidden characters before sending."
        );
    }

    /// The warning the top bar could not hold takes the row alone, in the header's own role rule.
    #[test]
    fn the_overflow_flag_takes_the_row() {
        let state = state_read(vec![working("hello")], 0);
        assert_eq!(
            row_of(40, &state, Some("status failed")).trim_end(),
            " status failed"
        );
        assert_eq!(row_of(40, &state, Some("stale 2m")).trim_end(), " stale 2m");
        assert_eq!(
            row_of(40, &state, Some("listener down: telegram")).trim_end(),
            " listener down: telegram"
        );

        let look = look();
        let failed = lead_parts(&state, &look, 40, Some("status failed")).expect("the flag draws");
        assert_eq!(failed[0].1, look.role(|roles| roles.flag_failed));
        let down =
            lead_parts(&state, &look, 40, Some("listener down: telegram")).expect("the flag draws");
        assert_eq!(down[0].1, look.role(|roles| roles.flag_failed));
        let stale = lead_parts(&state, &look, 40, Some("stale 2m")).expect("the flag draws");
        assert_eq!(stale[0].1, look.role(|roles| roles.flag_stale));
    }

    /// A wide row draws the count at the left margin and the whole notice under the right one.
    #[test]
    fn a_wide_row_holds_both() {
        let state = with_open(state_read(vec![working("hello")], 0), 2);
        let working = "1 working \u{b7} read 0s ago";
        let notice = "\u{25cf} 2 need you \u{b7} Alt+2 \u{2192} inbox";
        let gap = 100 - 2 - UnicodeWidthStr::width(working) - UnicodeWidthStr::width(notice);
        assert_eq!(
            row_of(100, &state, None),
            format!(" {working}{}{notice} ", " ".repeat(gap))
        );
    }

    /// Forty-six columns hold the whole notice but not the count beside it.
    #[test]
    fn a_medium_row_gives_the_notice_the_whole_row() {
        let state = with_open(state_read(vec![working("hello")], 0), 2);
        let notice = "\u{25cf} 2 need you \u{b7} Alt+2 \u{2192} inbox";
        let gap = 46 - 2 - UnicodeWidthStr::width(notice);
        assert_eq!(
            row_of(46, &state, None),
            format!(" {}{notice} ", " ".repeat(gap))
        );
    }

    /// Twenty-four columns hold the form that drops the key, and no count beside it.
    #[test]
    fn a_narrow_row_drops_the_key() {
        let state = with_open(state_read(vec![working("hello")], 0), 2);
        let notice = "\u{25cf} 2 need you \u{b7} Alt+2";
        let gap = 24 - 2 - UnicodeWidthStr::width(notice);
        assert_eq!(
            row_of(24, &state, None),
            format!(" {}{notice} ", " ".repeat(gap))
        );
    }

    /// A status read that names one bot, which is what puts the bots sidebar on the screen.
    fn status_with_a_bot() -> Remote<StatusPayload> {
        Remote {
            rows: StatusPayload {
                rows: vec![StatusRow {
                    kind: "bot".to_string(),
                    ..StatusRow::default()
                }],
                ..StatusPayload::default()
            },
            ..Remote::default()
        }
    }

    /// A read two minutes old names its age, and the notice keeps the right margin.
    #[test]
    fn an_old_read_names_its_age() {
        let state = with_open(state_read(vec![working("hello")], 120_000), 2);
        let working = "Activity read 2m ago";
        let notice = "\u{25cf} 2 need you \u{b7} Alt+2 \u{2192} inbox";
        let gap = 80 - 2 - UnicodeWidthStr::width(working) - UnicodeWidthStr::width(notice);
        assert_eq!(
            row_of(80, &state, None),
            format!(" {working}{}{notice} ", " ".repeat(gap))
        );
    }

    /// A failure keeps its mark after the left margin and leaves the right one blank.
    #[test]
    fn a_failure_row_is_exact() {
        let line = "bots: status --json exited 1: index locked";
        let mut state = state_on(Tab::Activity);
        state.last_error = Some(StatusLine {
            source: Source::Shell,
            text: line.to_string(),
        });
        let mark = look().glyph(|glyphs| glyphs.failed);
        let gap = 60 - 1 - 2 - line.len();
        assert_eq!(
            row_of(60, &state, None),
            format!(" {mark} {line}{}", " ".repeat(gap))
        );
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
        let mark = look().glyph(|glyphs| glyphs.failed);
        // The mark and the blank after it take two columns of the row, so the line that carries
        // them is measured against the row less those two.
        assert_eq!(
            status_row(&state, whole.len() + 2, &look()),
            format!("{mark} {whole}")
        );
        assert_eq!(
            status_row(&state, whole.len() + 1, &look()),
            format!("{mark} {line}")
        );

        state.overlay = None;
        assert_eq!(
            status_row(&state, whole.len() + 2, &look()),
            format!("{mark} {line}")
        );
    }

    /// Beside the bots sidebar the row keeps no needs-you notice, because the column of bots and
    /// the Inbox tab's own count already name what waits, and every other part of the row stays.
    #[test]
    fn the_sidebar_hides_the_notice() {
        let mut state = with_open(state_read(vec![working("hello")], 0), 2);
        state.size = Size {
            cols: 140,
            rows: 40,
        };
        state.status = status_with_a_bot();
        assert_eq!(
            row_of(140, &state, None).trim_end(),
            " 1 working \u{b7} read 0s ago"
        );

        // One column below the sidebar width the row keeps the notice, so the column of bots and
        // not the row's own room is what takes it away.
        state.size.cols = 131;
        assert!(
            row_of(131, &state, None).contains("2 need you"),
            "{}",
            row_of(131, &state, None)
        );
    }
}
