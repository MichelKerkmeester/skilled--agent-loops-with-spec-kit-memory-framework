// ───────────────────────────────────────────────────────────────────
// MODULE: Inbox Row
// ───────────────────────────────────────────────────────────────────

//! One inbox row: the focus mark, the needs-you mark, the question and the age at its end.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::components::status_mark::state_color;
use crate::model::{InboxItem, RunState};
use crate::state::{waiting, Outcome, State};
use crate::style::look::{Look, Surface};
use crate::text::age::age;
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The columns a row takes before its question: the focus mark and the state mark, one mark and
/// one space each, so every question starts in the same column on every row.
const GUTTER: usize = 4;

/// The columns a row's second line gives up at the start, so the bot id stands under the question
/// it belongs to.
const INDENT: usize = 4;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The outcome word an answered item draws, when a mark still names it.
fn answered_word(state: &State, item: &InboxItem) -> Option<&'static str> {
    state
        .answered
        .iter()
        .find(|mark| mark.id == item.id)
        .map(|mark| match mark.outcome {
            Outcome::Approved => "approved",
            Outcome::Denied => "denied",
            Outcome::Answered => "answered",
        })
}

/// Whether an item still waits for an answer, so its row draws the needs-you mark.
///
/// It reads the one waiting predicate the counts read, so an answer already out stops marking the
/// row on the same draw that drops it from the counts.
pub fn is_open(state: &State, item: &InboxItem) -> bool {
    waiting(state, item)
}

/// The word an inbox row draws for its state, the answered word when one is marked.
pub fn item_word(state: &State, item: &InboxItem) -> String {
    match answered_word(state, item) {
        Some(word) => word.to_string(),
        None => printable(item.state.as_str()),
    }
}

/// The text a row draws at its end: the outcome word of an answer just sent, else the age of the ask.
///
/// The ask is what every row has in common, so the ages read on one scale and the expiry that only
/// some items carry stays in the detail column. An answer just sent says what it did until the next
/// read drops the item, so the operator sees the key took effect.
fn item_age(state: &State, item: &InboxItem) -> String {
    match answered_word(state, item) {
        Some(word) => word.to_string(),
        None => age(state.now, &item.at),
    }
}

/// One inbox row line: the focus mark, the needs-you mark, the question and the age at its end.
///
/// The age stands on the row's last column rather than in a column of its own, so the questions are
/// as wide as the list allows and the ages still line up under each other.
pub fn inbox_row_line(state: &State, look: &Look, item: &InboxItem, width: usize) -> Line<'static> {
    let open = is_open(state, item);
    let selected = state.inbox_view.selected.as_ref() == Some(&item.id);
    // The selected row is built on the selection surface, so its inks are the ones chosen against
    // the band the list paints under it.
    let banded = look.on(Surface::Selection);
    let look = if selected { &banded } else { look };
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    // A row that cannot be answered draws in the closed role, so the weight alone says which rows
    // can still take an answer.
    let text = if open {
        look.role(|roles| roles.row)
    } else {
        look.role(|roles| roles.row_closed)
    };
    // The selection adds weight to the focus mark and to the question alone, so the row needs no
    // reverse video and the age keeps the muted role it has on every other row.
    let over = text.patch(look.role(|roles| roles.row_band));
    let focus = if selected {
        format!("{} ", look.glyph(|glyphs| glyphs.focus_mark))
    } else {
        " ".repeat(2)
    };
    let mark = if open {
        format!("{} ", look.glyph(|glyphs| glyphs.needs_you))
    } else {
        " ".repeat(2)
    };
    let mark_style = if open {
        state_color(look, &RunState::NeedsYou)
    } else {
        text
    };
    let when = item_age(state, item);
    let question = printable(&item.question);
    // The question gives up the age's columns and one space, so the age lands on the row's last
    // column at every width that holds it whole.
    let room = width.saturating_sub(GUTTER);
    let when_width = UnicodeWidthStr::width(when.as_str());
    let (question, gap) = if room > when_width {
        let field = room - when_width;
        let drawn = clip(&question, field.saturating_sub(1), ellipsis);
        let gap = field.saturating_sub(UnicodeWidthStr::width(drawn.as_str()));
        (drawn, gap)
    } else {
        // A row too narrow for the age whole keeps the question alone rather than half an age.
        (clip(&question, room, ellipsis), 0)
    };
    let mut spans = vec![
        Span::styled(focus, if selected { over } else { text }),
        Span::styled(mark, mark_style),
        Span::styled(question, if selected { over } else { text }),
    ];
    if gap > 0 {
        spans.push(Span::styled(" ".repeat(gap), text));
        spans.push(Span::styled(when, look.role(|roles| roles.row_meta)));
    }
    clip_spans(spans, width, ellipsis)
}

/// The second line of an inbox row: the bot the item came from, by the name the screen draws for
/// it, under the question it asks.
pub fn inbox_bot_line(state: &State, look: &Look, item: &InboxItem, width: usize) -> Line<'static> {
    let name = crate::state::bot_name(state, &item.bot_id);
    let text = format!("{}{}", " ".repeat(INDENT), printable(&name));
    Line::styled(
        clip(&text, width, look.glyph(|glyphs| glyphs.ellipsis)),
        look.role(|roles| roles.row_meta),
    )
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::{parse_utc, ItemState};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The instant the row cases read their age against.
    const NOW: &str = "2026-11-25T21:14:04.000Z";

    /// The look every case draws with.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C16, false, false)
    }

    /// The open item every case draws, asked two minutes before the instant.
    fn item() -> InboxItem {
        InboxItem {
            id: crate::ids::ItemId("20261125T211204Z-7c1e9a40".to_string()),
            bot_id: "hello".to_string(),
            question: "Ship the release?".to_string(),
            state: ItemState::Open,
            at: "2026-11-25T21:12:04.000Z".to_string(),
            ..InboxItem::default()
        }
    }

    /// A state at the reading instant with the item selected.
    fn state(item: &InboxItem) -> State {
        let mut state = State {
            now: parse_utc(NOW).expect("the fixture instant parses"),
            ..State::default()
        };
        state.inbox_view.selected = Some(item.id.clone());
        state
    }

    /// The text one line draws, every span joined in order.
    fn drawn(line: &Line) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// The age ends on the row's last column and the question starts after the two marks, so a
    /// question of any length still leaves the ages in one column.
    #[test]
    fn the_age_takes_the_rows_last_columns() {
        let item = item();
        let state = state(&item);
        let look = look();
        let text = drawn(&inbox_row_line(&state, &look, &item, 40));
        assert_eq!(UnicodeWidthStr::width(text.as_str()), 40, "{text:?}");
        assert!(text.ends_with("2m ago"), "{text:?}");
        assert!(
            text.starts_with(&format!(
                "{} {}{}",
                look.glyph(|glyphs| glyphs.focus_mark),
                look.glyph(|glyphs| glyphs.needs_you),
                " Ship the release?"
            )),
            "{text:?}"
        );
    }

    /// A row narrower than the age itself drops the age and cuts the question, because half an age
    /// says less than the question it was taken from.
    #[test]
    fn a_row_too_narrow_for_the_age_keeps_the_question_alone() {
        let item = item();
        let state = state(&item);
        let look = look();
        let text = drawn(&inbox_row_line(&state, &look, &item, 10));
        assert_eq!(UnicodeWidthStr::width(text.as_str()), 10, "{text:?}");
        assert!(!text.contains("ago"), "{text:?}");
        assert!(
            text.contains(look.glyph(|glyphs| glyphs.ellipsis)),
            "{text:?}"
        );
    }
}
