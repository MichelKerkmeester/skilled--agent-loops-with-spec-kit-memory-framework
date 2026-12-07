// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Status
// ───────────────────────────────────────────────────────────────────

//! The status line under the chat input: the checkout's branch, the message count, the keys the
//! input takes where the width holds them and, at the far end, what waits on the operator.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::state::{chat_held, waiting_items, ChatMode, State};
use crate::style::look::Look;
use crate::text::{count, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The terminal width from which the line names the keys the input takes. Below it the branch,
/// the count and what waits keep the row, since the footer under it already names the keys.
pub const STATUS_KEYS_FROM: u16 = 90;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The keys the input takes in the mode it is in, as the footer names them, so the line never
/// offers a key that does something else.
fn input_keys(state: &State) -> &'static str {
    if state.chat_view.mode == ChatMode::Typing {
        if state.chat_view.sending.is_some() {
            "Enter queue  Ctrl+J new line  Esc leave"
        } else {
            "Enter send  Ctrl+J new line  Esc leave"
        }
    } else if chat_held(state).is_some() {
        "/ commands"
    } else {
        "Enter type  / commands"
    }
}

/// The status line at one width: the branch, with its icon under the Nerd Font, the message
/// count, from `STATUS_KEYS_FROM` up the keys the input takes, and at the far end the count of
/// what waits on the operator in the needs-you role.
///
/// The branch drops where none was read, and the count of what waits drops where nothing waits,
/// so neither leaves a word or an error in its place. A line too narrow for its parts drops the
/// keys first and then cuts the left part, so what waits keeps its place at the far end.
pub fn status_line(state: &State, look: &Look, width: usize) -> Line<'static> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let quiet = look.role(|roles| roles.hint);
    let gap = format!("  {separator}  ");
    let mut left = String::from("  ");
    if let Some(branch) = state.branch.as_deref() {
        let icon = look.glyph(|glyphs| glyphs.branch);
        if !icon.is_empty() {
            left.push_str(icon);
            left.push(' ');
        }
        left.push_str(&printable(branch));
        left.push_str(&gap);
    }
    left.push_str(&count(
        state.chat.rows.messages.len(),
        "message",
        "messages",
    ));
    let waiting = waiting_items(state).len();
    let right = (waiting > 0).then(|| {
        format!(
            "{} {waiting} waiting on you",
            look.glyph(|glyphs| glyphs.needs_you)
        )
    });
    let right_width = right
        .as_deref()
        .map_or(0, |right| UnicodeWidthStr::width(right) + 1);
    if state.size.cols >= STATUS_KEYS_FROM {
        let keyed = format!("{left}{gap}{}", input_keys(state));
        if UnicodeWidthStr::width(keyed.as_str()) + right_width <= width {
            left = keyed;
        }
    }
    let room = width.saturating_sub(right_width);
    let left = clip_spans(vec![Span::styled(left, quiet)], room, ellipsis);
    let used: usize = left
        .spans
        .iter()
        .map(|span| UnicodeWidthStr::width(span.content.as_ref()))
        .sum();
    let mut spans = left.spans;
    if let Some(right) = right {
        let pad = width.saturating_sub(used + UnicodeWidthStr::width(right.as_str()));
        spans.push(Span::raw(" ".repeat(pad)));
        spans.push(Span::styled(right, look.role(|roles| roles.mark_needs_you)));
    }
    Line::from(spans)
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ids::{BotId, ItemId};
    use crate::model::{InboxItem, ItemState, Message, Transcript};
    use crate::state::{Remote, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// A look over the sheet at the colour tier a terminal with colour draws at.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C256, false, false)
    }

    /// The words of one drawn line, as the row shows them.
    fn words(line: &Line<'static>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// A chat on `main` at one terminal width, holding three messages and two items that wait.
    fn state_at(cols: u16) -> State {
        let mut state = State {
            size: Size { cols, rows: 30 },
            branch: Some("main".to_string()),
            ..State::default()
        };
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state.chat = Remote {
            rows: Transcript {
                messages: vec![Message::default(); 3],
                ..Transcript::default()
            },
            last_ok_at: Some(0),
            ..Remote::default()
        };
        state.inbox = Remote {
            rows: ["i1", "i2"]
                .iter()
                .map(|id| InboxItem {
                    id: ItemId((*id).to_string()),
                    bot_id: "hello".to_string(),
                    state: ItemState::Open,
                    ..InboxItem::default()
                })
                .collect(),
            last_ok_at: Some(0),
            ..Remote::default()
        };
        state
    }

    /// From width 90 up the line names the branch, the message count and the keys the input takes,
    /// with what waits on you at its far end in the needs-you role.
    #[test]
    fn a_wide_line_names_the_branch_the_count_the_keys_and_what_waits() {
        let state = state_at(132);
        let line = status_line(&state, &look(), 96);
        let drawn = words(&line);
        assert_eq!(
            drawn.chars().count(),
            96,
            "the line spans the width: {drawn:?}"
        );
        assert!(
            drawn.starts_with("  main  ·  3 messages  ·  Enter type  / commands"),
            "{drawn:?}"
        );
        assert!(drawn.ends_with("● 2 waiting on you"), "{drawn:?}");
        let last = line.spans.last().expect("the waiting count draws");
        assert_eq!(last.style, look().role(|roles| roles.mark_needs_you));
    }

    /// Below width 90 the keys drop, and the branch, the count and what waits stay.
    #[test]
    fn a_narrow_line_drops_the_keys() {
        let state = state_at(80);
        let drawn = words(&status_line(&state, &look(), 74));
        assert!(drawn.starts_with("  main  ·  3 messages "), "{drawn:?}");
        assert!(!drawn.contains("Enter"), "{drawn:?}");
        assert!(drawn.ends_with("● 2 waiting on you"), "{drawn:?}");
    }

    /// Outside a git checkout the branch drops with no error in its place, and nothing waiting
    /// draws no count at the far end.
    #[test]
    fn no_branch_and_nothing_waiting_draw_nothing_in_their_place() {
        let mut state = state_at(80);
        state.branch = None;
        state.inbox.rows.clear();
        let drawn = words(&status_line(&state, &look(), 74));
        assert_eq!(drawn.trim_end(), "  3 messages");
    }

    /// Under the Nerd Font the branch takes its icon, and without the font it stands bare.
    #[test]
    fn the_branch_takes_its_icon_only_under_the_nerd_font() {
        let state = state_at(80);
        let font = look().with_nerd_font(true);
        let drawn = words(&status_line(&state, &font, 74));
        assert!(drawn.starts_with("  \u{e0a0} main  ·  "), "{drawn:?}");
    }
}
