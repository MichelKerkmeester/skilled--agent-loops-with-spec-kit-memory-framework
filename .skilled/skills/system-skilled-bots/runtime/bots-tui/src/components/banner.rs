// ───────────────────────────────────────────────────────────────────
// MODULE: Banner Row
// ───────────────────────────────────────────────────────────────────

//! The items waiting on an answer, counted for the status row's notice and for the one-line form
//! of the same sentence.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::ids::Tab;
use crate::keys::{Action, Context, Key, KeyMatch};
use crate::state::{open_count, State};
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The label of the key bound to the inbox tab, read from the key table so it is never typed twice.
pub fn inbox_key() -> String {
    for row in crate::keys::rows() {
        if row.context != Context::Main || row.action != Action::SelectTab(Tab::Inbox) {
            continue;
        }
        return match row.key {
            KeyMatch::Exact(Key::Alt(c)) => format!("Alt+{c}"),
            KeyMatch::Exact(Key::Ctrl(c)) => format!("Ctrl+{}", c.to_uppercase()),
            KeyMatch::Exact(Key::Char(c)) => format!("{c}"),
            _ => "?".to_string(),
        };
    }
    "?".to_string()
}

/// The needs-you notice in styled parts, shortened a whole part at a time until it fits the width.
///
/// Absent where the notice would repeat what the screen already says: the inbox tab lists the
/// items itself, an open panel covers the row, an inbox that was never read has no count to draw
/// and an inbox with nothing open asks nothing of the reader.
///
/// The longest form names the key that reaches the items. A row too narrow for it keeps the words
/// and drops the key, and a row too narrow even for those draws nothing, so the notice never
/// arrives as half a sentence.
pub fn notice(state: &State, look: &Look, width: usize) -> Option<Vec<(String, Style)>> {
    if state.active_tab == Tab::Inbox
        || state.overlay.is_some()
        || state.palette.is_some()
        || state.help.is_some()
    {
        return None;
    }
    state.inbox.last_ok_at?;
    let count = open_count(state);
    if count == 0 {
        return None;
    }
    // One item reads as a singular sentence, so the verb agrees with the number in front of it.
    let words = if count == 1 {
        "1 needs you".to_string()
    } else {
        format!("{count} need you")
    };
    let mark = look.glyph(|glyphs| glyphs.needs_you);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let arrow = look.glyph(|glyphs| glyphs.arrow_to);
    let key = inbox_key();
    let room = width.saturating_sub(UnicodeWidthStr::width(mark));
    let forms = [
        format!(" {words} {separator} {key} {arrow} inbox"),
        format!(" {words} {separator} {key}"),
        format!(" {words}"),
    ];
    let tail = forms
        .into_iter()
        .find(|tail| UnicodeWidthStr::width(tail.as_str()) <= room)?;
    Some(vec![
        (mark.to_string(), look.role(|roles| roles.mark_needs_you)),
        (tail, look.role(|roles| roles.banner)),
    ])
}

/// The banner line, absent when nothing waits on an answer or a panel covers the row.
pub fn text(state: &State, look: &Look) -> Option<String> {
    if state.palette.is_some() || state.overlay.is_some() {
        return None;
    }
    state.inbox.last_ok_at?;
    let count = open_count(state);
    if count == 0 {
        return None;
    }
    let noun = if count == 1 {
        "pending approval"
    } else {
        "pending approvals"
    };
    Some(format!(
        "{} {count} {noun} {} {} {} inbox",
        look.glyph(|glyphs| glyphs.needs_you),
        look.glyph(|glyphs| glyphs.separator),
        inbox_key(),
        look.glyph(|glyphs| glyphs.arrow_to)
    ))
}

/// Draws the count into a row of its own, or nothing when no item waits on an answer.
///
/// The shell names this count in the status row, which it shares with the working count, so this
/// form is drawn only by a caller that gives the sentence a whole row.
pub fn draw(frame: &mut Frame, area: Rect, state: &State, look: &Look) {
    let Some(line) = text(state, look) else {
        return;
    };
    frame.render_widget(
        Paragraph::new(line).style(look.role(|roles| roles.banner)),
        area,
    );
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::ItemId;
    use crate::model::{InboxItem, ItemState};
    use crate::state::{AnsweredRow, Help, Outcome, Overlay, Palette, Phase, Remote, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    /// The banner reads no colour in its words, so one look draws every case of this module.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C16, false, false)
    }

    /// One inbox item in the given state.
    fn item(id: &str, state: ItemState) -> InboxItem {
        InboxItem {
            id: ItemId(id.to_string()),
            state,
            ..InboxItem::default()
        }
    }

    /// A state at 80x24 whose inbox read landed with these rows.
    fn state_with(rows: Vec<InboxItem>) -> State {
        State {
            size: Size { cols: 80, rows: 24 },
            inbox: Remote {
                rows,
                last_ok_at: Some(0),
                ..Remote::default()
            },
            ..State::default()
        }
    }

    /// Draws the count into one row and returns it with its trailing spaces trimmed.
    fn banner_row(state: &State) -> String {
        let mut terminal = Terminal::new(TestBackend::new(80, 1)).expect("the test terminal opens");
        terminal
            .draw(|frame| draw(frame, frame.area(), state, &look()))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let row: String = (0..80u16).map(|x| buffer[(x, 0)].symbol()).collect();
        row.trim_end().to_string()
    }

    /// The banner counts the open items, drops the answered ones and names the inbox key.
    #[test]
    fn banner_counts_open_items() {
        let one = state_with(vec![item("a", ItemState::Open)]);
        assert_eq!(
            text(&one, &look()).as_deref(),
            Some("\u{25cf} 1 pending approval \u{b7} Alt+2 \u{2192} inbox")
        );
        assert_eq!(
            banner_row(&one),
            "\u{25cf} 1 pending approval \u{b7} Alt+2 \u{2192} inbox"
        );

        let two = state_with(vec![
            item("a", ItemState::Open),
            item("b", ItemState::Open),
            item("c", ItemState::Expired),
        ]);
        assert_eq!(
            text(&two, &look()).as_deref(),
            Some("\u{25cf} 2 pending approvals \u{b7} Alt+2 \u{2192} inbox")
        );
        assert_eq!(
            banner_row(&two),
            "\u{25cf} 2 pending approvals \u{b7} Alt+2 \u{2192} inbox"
        );

        let answered = State {
            answered: vec![AnsweredRow {
                id: ItemId("a".to_string()),
                outcome: Outcome::Approved,
                inbox_generation: 0,
            }],
            ..two
        };
        assert_eq!(
            text(&answered, &look()).as_deref(),
            Some("\u{25cf} 1 pending approval \u{b7} Alt+2 \u{2192} inbox")
        );
        assert_eq!(
            banner_row(&answered),
            "\u{25cf} 1 pending approval \u{b7} Alt+2 \u{2192} inbox"
        );
    }

    /// Nothing waits, or a panel covers the row, so the banner draws no text and no cells.
    #[test]
    fn banner_is_blank_with_none() {
        let cases = [
            state_with(Vec::new()),
            state_with(vec![item("a", ItemState::Expired)]),
            State {
                inbox: Remote {
                    rows: vec![item("a", ItemState::Open)],
                    last_ok_at: None,
                    ..Remote::default()
                },
                ..state_with(Vec::new())
            },
            State {
                palette: Some(Palette::default()),
                ..state_with(vec![item("a", ItemState::Open)])
            },
        ];
        for state in cases {
            assert_eq!(text(&state, &look()), None);
            assert_eq!(banner_row(&state), "");
        }
    }

    /// The parts of a notice read as the one line the row draws.
    fn said(parts: &[(String, Style)]) -> String {
        parts.iter().map(|(text, _)| text.as_str()).collect()
    }

    /// A state holding two items that wait on an answer, on a tab that draws the notice.
    fn two_open() -> State {
        state_with(vec![item("a", ItemState::Open), item("b", ItemState::Open)])
    }

    /// The notice keeps the mark, the words and then as much of the key as the width holds.
    #[test]
    fn notice_shortens_a_part_at_a_time() {
        let state = two_open();
        let look = look();
        let said_at = |width: usize| notice(&state, &look, width).as_deref().map(said);
        assert_eq!(
            said_at(28).as_deref(),
            Some("\u{25cf} 2 need you \u{b7} Alt+2 \u{2192} inbox")
        );
        assert_eq!(
            said_at(27).as_deref(),
            Some("\u{25cf} 2 need you \u{b7} Alt+2")
        );
        assert_eq!(said_at(19).as_deref(), Some("\u{25cf} 2 need you"));
        assert_eq!(said_at(11), None);
    }

    /// One item says it needs you where two say they need you.
    #[test]
    fn notice_words_agree_with_the_count() {
        let one = state_with(vec![item("a", ItemState::Open)]);
        assert_eq!(
            notice(&one, &look(), 80).as_deref().map(said).as_deref(),
            Some("\u{25cf} 1 needs you \u{b7} Alt+2 \u{2192} inbox")
        );
    }

    /// The mark reads as the needs-you role and the words as the banner role.
    #[test]
    fn notice_parts_read_their_roles() {
        let look = look();
        let parts = notice(&two_open(), &look, 80).expect("the notice fits a wide row");
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].1, look.role(|roles| roles.mark_needs_you));
        assert_eq!(parts[1].1, look.role(|roles| roles.banner));
    }

    /// A notice hides on the inbox tab, under a panel, before the first read and with nothing open.
    #[test]
    fn notice_hides_where_it_cannot_help() {
        let open = two_open();
        let cases = [
            State {
                active_tab: Tab::Inbox,
                ..two_open()
            },
            State {
                overlay: Some(Overlay {
                    item_id: ItemId("a".to_string()),
                    options: Vec::new(),
                    item: InboxItem::default(),
                    phase: Phase::Idle,
                    buffer: String::new(),
                    caret: 0,
                    rerun: None,
                }),
                ..two_open()
            },
            State {
                palette: Some(Palette::default()),
                ..two_open()
            },
            State {
                help: Some(Help::default()),
                ..two_open()
            },
            State {
                inbox: Remote {
                    rows: vec![item("a", ItemState::Open)],
                    last_ok_at: None,
                    ..Remote::default()
                },
                ..state_with(Vec::new())
            },
            state_with(vec![item("a", ItemState::Expired)]),
        ];
        for state in cases {
            assert_eq!(notice(&state, &look(), 80), None);
        }
        assert!(notice(&open, &look(), 80).is_some());
    }
}
