// ───────────────────────────────────────────────────────────────────
// MODULE: Transcript Page Tests
// ───────────────────────────────────────────────────────────────────

//! The chat transcript stands on the page inside the pane's rule: no exchange, no blank row
//! between two exchanges and no failed reply draws a fill of its own, at the richest tier and
//! under mono, so the prompt and reply marks alone tell the turns apart.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::{BotId, Tab};
use bots_tui::layout::frame::body_rect;
use bots_tui::state::{Payload, State};
use bots_tui::style::look::Tier;
use bots_tui::Options;

/// The two frames the transcript is read at: the tall body that frames its composer and the short
/// one that keeps the newest rows above a bare composer row.
const SIZES: [(u16, u16); 2] = [(80, 24), (92, 11)];

/// The words the fixture's last reply fails with when a case sets them before the transcript lands.
const FAILED: &str = "failed: the cache key is gone";

/// Draws the whole shell at the state's own size with the given options.
fn shell(state: &State, options: &Options) -> Buffer {
    let (cols, rows) = (state.size.cols, state.size.rows);
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, state, options))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// The chat tab at one size with the fixture's bot chosen and its transcript landed, with its last
/// reply failing where a case asks for it.
fn chat_state(cols: u16, rows: u16, failed: bool) -> State {
    let mut state = base(cols, rows, Tab::Chat);
    let mut transcript = chat_fixture();
    if failed {
        let last = transcript
            .messages
            .last_mut()
            .expect("the fixture transcript holds a last message");
        last.text = FAILED.to_string();
    }
    state.chat_view.bot = Some(BotId(transcript.conversation_id.clone()));
    land(&mut state, Payload::Chat(transcript));
    state
}

/// Every cell of the chat pane keeps the page, the composer and its rules included.
#[test]
fn dl_16_the_transcript_stands_on_the_page() {
    for (cols, rows) in SIZES {
        for failed in [false, true] {
            let state = chat_state(cols, rows, failed);
            let body = body_rect(&state);
            for (name, options) in [
                (
                    "colour",
                    Options {
                        tier: Tier::Rgb,
                        ..Options::default()
                    },
                ),
                (
                    "mono",
                    Options {
                        mono: true,
                        tier: Tier::Rgb,
                        ..Options::default()
                    },
                ),
            ] {
                let cells = shell(&state, &options);
                for y in body.top()..body.bottom() {
                    for x in body.left()..body.right() {
                        assert_eq!(
                            cells[(x, y)].bg,
                            Color::Reset,
                            "{cols}x{rows} failed {failed} {name} cell ({x},{y}) {:?} draws a fill",
                            cells[(x, y)].symbol()
                        );
                    }
                }
            }
        }
    }
}
