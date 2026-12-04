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
use crate::model::{ActivityGroup, ActivityRow, ItemState, RunState};
use crate::state::{activity_key, ActivityKey, State};
use crate::style::look::{Look, Surface};
use crate::text::age::age;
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

/// The time column of an activity row.
pub fn activity_time(state: &State, row: &ActivityRow) -> String {
    match row.state {
        RunState::Working => "now".to_string(),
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

/// How many display lines one activity row takes: its name line and, under a needs-you row, the
/// question it waits on.
pub fn activity_row_lines(state: &State, row: &ActivityRow) -> usize {
    if row.state == RunState::NeedsYou && question(state, row).is_some() {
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
    let name = if is_selected {
        text.patch(look.role(|roles| roles.row_band))
    } else {
        text
    };
    let focus = if is_selected {
        look.glyph(|glyphs| glyphs.focus_mark)
    } else {
        " "
    };
    let bot = printable(&row.bot_id);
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
            Span::styled(marker(&row.state, look), state_color(look, &row.state)),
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
}
