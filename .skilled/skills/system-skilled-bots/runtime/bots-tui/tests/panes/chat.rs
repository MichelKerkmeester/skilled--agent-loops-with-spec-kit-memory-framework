// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Pane Tests
// ───────────────────────────────────────────────────────────────────

//! The chat body's pane test.

use super::support::*;
use bots_tui::ids::{BotId, Tab};
use bots_tui::state::Payload;
use bots_tui::Options;

/// The chat body draws the transcript's first turn and never more lines than its window holds.
#[test]
fn chat_body_draws_the_first_message() {
    let mut state = base(80, 24, Tab::Chat);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    land(&mut state, Payload::Chat(chat_fixture()));

    for (cols, rows) in [(80u16, 24u16), (120u16, 40u16)] {
        let (drawn, count) = draw_body(&state, cols, rows, Options::default());
        // The body band runs from the row under the pane's top rule to the row above its bottom one.
        let body = drawn[2..drawn.len() - 2].join("\n");
        assert!(
            body.contains("ada \u{2192} hello \u{b7} "),
            "the body draws the first turn's facts at {cols}x{rows}: {body}"
        );
        assert!(
            body.contains("\u{276f} what changed on main since yesterday?"),
            "the body draws the first message at {cols}x{rows}: {body}"
        );
        assert!(
            !body.contains("21:02"),
            "the body names a clock time over a turn at {cols}x{rows}: {body}"
        );
        assert!(
            !body.contains("phase 010"),
            "the body draws no placeholder at {cols}x{rows}: {body}"
        );
        // The tab strip, the status bar, the pane's two rules and the composer's three rows take
        // their rows, so the list has the rest of the frame.
        let list_rows = usize::from(rows) - 2 - 2 - 3;
        assert!(
            count <= list_rows,
            "the body built {count} lines for a {list_rows} line window at {cols}x{rows}"
        );
    }

    // A long transcript draws only the window, so the count stays inside the body's list rows.
    let first = state.chat.rows.messages[0].clone();
    state.chat.rows.messages = vec![first; 1_000];
    let (_, count) = draw_body(&state, 80, 24, Options::default());
    assert!(
        count <= 17,
        "a thousand messages built {count} lines for a 17 line window"
    );
}
