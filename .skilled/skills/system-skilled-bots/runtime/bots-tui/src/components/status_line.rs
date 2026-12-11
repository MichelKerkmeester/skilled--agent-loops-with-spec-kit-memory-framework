// ───────────────────────────────────────────────────────────────────
// MODULE: Status Line
// ───────────────────────────────────────────────────────────────────

//! The right end of the status bar: the exit hint, a toast, the newest failure, the flag the tab
//! strip could not hold, or a run that just finished, and nothing otherwise.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use unicode_width::UnicodeWidthStr;

use crate::components::status_mark::marker;
use crate::layout::chat::{chat_notice, chat_status_key};
use crate::model::RunState;
use crate::state::{Source, State};
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The columns the failure mark and the blank after it take, which the failure line cannot use.
const MARK_COLUMNS: usize = 2;

/// The speaker the screen writes on a line it composed, which names where the line came from
/// rather than what happened.
const SPEAKER: &str = "bots-ui: ";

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
    let name = crate::state::bot_name(state, &finished.bot);
    let mut text = format!(" {} {outcome}", crate::text::printable(&name));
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

/// The status bar's own words: the failure line, or a run that just finished.
pub fn status_text(state: &State, look: &Look) -> String {
    if state.last_error.is_some() && chat_notice(state).is_none() {
        return failure_text(state);
    }
    finished_parts(state, look)
        .map(|parts| parts.into_iter().map(|(text, _)| text).collect())
        .unwrap_or_default()
}

/// The command that re-runs the write the status bar reports, when the failure left one.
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

/// The failure line with the resend label the notice row would carry, while the whole of it fits.
///
/// A body too short for the notice row draws the failed send here instead, so the key that sends
/// the line again rides on this row. A clipped label is worse than none, so the line drops it
/// rather than leaving the reader half a key.
fn with_resend(state: &State, look: &Look, line: String, room: usize) -> String {
    let Some(key) = chat_status_key(state) else {
        return line;
    };
    let label = crate::state::notice_key_label(state, key);
    let whole = format!("{line} {} {label}", look.glyph(|glyphs| glyphs.separator));
    if UnicodeWidthStr::width(whole.as_str()) <= room {
        whole
    } else {
        line
    }
}

/// The bar end's leading cases as styled parts: the exit hint, a toast, the failure line and the
/// warning the tab strip could not hold.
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
        let room = width.saturating_sub(MARK_COLUMNS);
        // A chat send that failed on a body too short for the notice row keeps its resend key
        // here, and a re-run command belongs to a write the overlay explains, so one suffix shows.
        let text = with_resend(state, look, failure_text(state), room);
        let text = with_rerun(state, text, room);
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

/// The parts with the `bots-ui:` speaker dropped while the line is wider than the room it has.
///
/// The clip keeps a line's head and cuts its tail, so the speaker would cost the reader the cause
/// of the failure, which is the part to act on. A line that fits the room keeps its speaker.
pub fn without_speaker(parts: Vec<(String, Style)>, room: usize) -> Vec<(String, Style)> {
    let width: usize = parts
        .iter()
        .map(|(text, _)| UnicodeWidthStr::width(text.as_str()))
        .sum();
    if width <= room {
        return parts;
    }
    let mut parts = parts;
    // A failure draws its mark in a part of its own, so the speaker is not always the first one.
    let Some(at) = parts
        .iter()
        .position(|(text, _)| text.trim_start().starts_with(SPEAKER))
    else {
        return parts;
    };
    let lead = if parts[at].0.starts_with(' ') {
        " "
    } else {
        ""
    };
    let rest = parts[at].0.trim_start();
    parts[at].0 = format!("{lead}{}", &rest[SPEAKER.len()..]);
    parts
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

/// The text the status bar's right end says at a text width: the exit hint, a toast, the failure
/// line with the re-run command while the whole of it fits, the flag or a finished run.
pub fn bar_text(state: &State, width: usize, look: &Look, overflow: Option<&str>) -> String {
    bar_parts(state, look, width, overflow)
        .into_iter()
        .map(|(text, _)| text)
        .collect()
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{BotId, ItemId, Tab};
    use crate::keys::ExitKey;
    use crate::model::{ActivityGroup, ActivityRow, InboxItem, ItemState, RunState};
    use crate::state::{ChatMode, ExitHint, Overlay, Phase, Remote, Size, Source, StatusLine};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The bar end reads its words only, so one look draws every case of this module.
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

    /// The words the status bar's right end says at a width.
    fn row_of(width: u16, state: &State, overflow: Option<&str>) -> String {
        bar_text(state, usize::from(width), &look(), overflow)
    }

    /// The status bar draws the first stderr line only, with control characters made visible.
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

    /// The bar end names no working count and no notice for the items that wait, because the tab
    /// strip and the pane titles carry those, and it is blank until something happens.
    #[test]
    fn the_bar_end_holds_no_count_and_no_notice() {
        let state = with_open(state_read(vec![working("hello")], 0), 2);
        assert_eq!(status_text(&state, &look()), "");
        assert_eq!(row_of(100, &state, None), "");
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
        assert_eq!(row_of(80, &state, None), "Second Ctrl+C quits");
        assert_eq!(row_of(40, &state, Some("stale 2m")), "Second Ctrl+C quits");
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
        assert_eq!(row, format!("{mark} bots: bad?[2Jvalue"));
        assert!(!row.contains("need you"), "the failure takes the row alone");

        state.last_error = Some(StatusLine {
            source: Source::ChatSend,
            text: "Removed 2 hidden characters before sending.".to_string(),
        });
        assert_eq!(
            row_of(60, &state, None),
            "Removed 2 hidden characters before sending."
        );
    }

    /// The warning the tab strip could not hold takes the bar end alone, in the strip's own role
    /// rule.
    #[test]
    fn the_overflow_flag_takes_the_row() {
        let state = state_read(vec![working("hello")], 0);
        assert_eq!(row_of(40, &state, Some("status failed")), "status failed");
        assert_eq!(row_of(40, &state, Some("stale 2m")), "stale 2m");
        assert_eq!(
            row_of(40, &state, Some("listener down: telegram")),
            "listener down: telegram"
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

    /// A failure says its mark and its line, and nothing after them.
    #[test]
    fn a_failure_row_is_exact() {
        let line = "bots: status --json exited 1: index locked";
        let mut state = state_on(Tab::Activity);
        state.last_error = Some(StatusLine {
            source: Source::Shell,
            text: line.to_string(),
        });
        let mark = look().glyph(|glyphs| glyphs.failed);
        assert_eq!(row_of(60, &state, None), format!("{mark} {line}"));
    }

    /// The status bar names the re-run command only when the whole line fits the bar end.
    #[test]
    fn the_bar_end_appends_the_rerun_only_when_it_fits() {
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
            bar_text(&state, whole.len() + 2, &look(), None),
            format!("{mark} {whole}")
        );
        assert_eq!(
            bar_text(&state, whole.len() + 1, &look(), None),
            format!("{mark} {line}")
        );

        state.overlay = None;
        assert_eq!(
            bar_text(&state, whole.len() + 2, &look(), None),
            format!("{mark} {line}")
        );
    }

    /// A state on the Chat tab with a failed send for the bot on screen, on a body of that height.
    fn failed_send(rows: u16) -> State {
        let bot = BotId("hello".to_string());
        let mut state = State {
            last_error: Some(StatusLine {
                source: Source::ChatSend,
                text: "bots: quota-spent".to_string(),
            }),
            size: Size { cols: 80, rows },
            active_tab: Tab::Chat,
            ..State::default()
        };
        state.chat_view.bot = Some(bot.clone());
        state.chat_view.mode = ChatMode::Typing;
        state.chat_view.draft = "ship it".to_string();
        state.chat_view.notice_target = Some((bot, None));
        state
    }

    /// A body too short for the notice row names the resend key on the status row, so the failed
    /// send keeps the step that sends it again.
    #[test]
    fn a_short_body_names_the_resend_key() {
        let look = look();
        let mark = look.glyph(|glyphs| glyphs.failed);
        let separator = look.glyph(|glyphs| glyphs.separator);
        assert_eq!(
            row_of(80, &failed_send(10), None),
            format!("{mark} bots: quota-spent {separator} Enter sends it again")
        );
    }

    /// A framed body draws the failure on the notice row above the composer, so the status row
    /// says nothing about it and names no key.
    #[test]
    fn a_framed_body_draws_no_status_row_copy() {
        assert_eq!(row_of(80, &failed_send(24), None), "");
    }
}
