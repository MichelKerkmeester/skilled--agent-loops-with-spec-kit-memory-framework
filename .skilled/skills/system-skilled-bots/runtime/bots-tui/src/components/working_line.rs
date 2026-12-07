// ───────────────────────────────────────────────────────────────────
// MODULE: Working Line
// ───────────────────────────────────────────────────────────────────

//! The line a chat turn draws while the bot behind it works, carrying the time since the send.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::components::status_mark::state_color;
use crate::ids::BotId;
use crate::model::{Role, RunState};
use crate::state::State;
use crate::style::look::Look;
use crate::text::age::elapsed_label;
use crate::text::printable;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The working line: the working mark, the bot it went to, the step its run reached, the time
/// since the send and the key that stops it.
///
/// The line stands where the reply will, so its mark takes the working ink and every word after
/// it is muted, which keeps the line quieter than a reply it has not written yet. The mark steps
/// through the spinner frames on the screen's clock, so a reader sees the bot is still working.
/// The step is `working` until the send reports one, and `stopping` once the operator asked for
/// a stop, when the key is dropped because a second Esc does nothing.
pub fn line(state: &State, look: &Look, bot: &BotId, width: usize) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let name = state
        .chat
        .rows
        .messages
        .iter()
        .rfind(|message| message.role == Role::Human)
        .map_or_else(|| bot.0.clone(), |message| message.bot_id.clone());
    let name = crate::state::bot_name(state, &name);
    let elapsed = state
        .chat_view
        .sending_to_chosen()
        .map_or(0, |sending| state.now - sending.started_at);
    let stopping = state.chat_view.stopping;
    let step = if stopping {
        "stopping"
    } else {
        state.chat_view.send_step.as_deref().unwrap_or("working")
    };
    let key = if stopping {
        String::new()
    } else {
        format!(" {separator} Esc to stop")
    };
    clip_spans(
        vec![
            Span::styled(
                format!("{} ", look.spinner(state.now)),
                state_color(look, &RunState::Working),
            ),
            Span::styled(
                format!(
                    "{} {separator} {}{ellipsis} {}{key}",
                    printable(&name),
                    printable(step),
                    elapsed_label(elapsed)
                ),
                look.role(|roles| roles.hint),
            ),
        ],
        width,
        ellipsis,
    )
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::{parse_utc, Message, Transcript};
    use crate::state::{ChatSending, Remote};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The fixture instant.
    const NOW: &str = "2026-11-25T21:14:04.000Z";

    /// A chat state whose send to the hello bot has been out for three seconds.
    fn state() -> State {
        let now = parse_utc(NOW).expect("the fixture instant parses");
        let mut state = State {
            now,
            ..State::default()
        };
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state.chat_view.sending = Some(ChatSending {
            bot: BotId("hello".to_string()),
            text: "is the release ready?".to_string(),
            removed: 0,
            started_at: now - 3_000,
        });
        state.chat = Remote {
            rows: Transcript {
                messages: vec![Message {
                    role: Role::Human,
                    bot_id: "hello".to_string(),
                    text: "is the release ready?".to_string(),
                    at: NOW.to_string(),
                    by: "ada".to_string(),
                    ..Message::default()
                }],
                ..Transcript::default()
            },
            ..Remote::default()
        };
        state
    }

    /// The working line opens on the working mark and names the bot and the time since the send
    /// in the muted ink, so it reads as one line where the reply will stand.
    #[test]
    fn the_working_line_marks_the_bot_and_its_time() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let line = line(&state(), &look, &BotId("hello".to_string()), 80);
        assert_eq!(line.spans.len(), 2);
        assert_eq!(
            line.spans[0].content.as_ref(),
            format!("{} ", look.spinner(state().now))
        );
        assert_eq!(line.spans[0].style, look.role(|roles| roles.mark_working));
        assert_eq!(
            line.spans[1].content.as_ref(),
            "hello \u{b7} working\u{2026} 3s \u{b7} Esc to stop"
        );
        assert_eq!(line.spans[1].style, look.role(|roles| roles.hint));
    }

    /// The step the send last reported stands where `working` stood, beside the seconds.
    #[test]
    fn the_working_line_names_the_step_the_run_reached() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let mut state = state();
        state.chat_view.send_step = Some("using a tool".to_string());
        let line = line(&state, &look, &BotId("hello".to_string()), 80);
        assert_eq!(
            line.spans[1].content.as_ref(),
            "hello \u{b7} using a tool\u{2026} 3s \u{b7} Esc to stop"
        );
    }

    /// While a stop runs the line says so and offers no second stop, since Esc then does nothing.
    #[test]
    fn a_stopping_send_says_so_and_offers_no_stop() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let mut state = state();
        state.chat_view.send_step = Some("using a tool".to_string());
        state.chat_view.stopping = true;
        let line = line(&state, &look, &BotId("hello".to_string()), 80);
        assert_eq!(
            line.spans[1].content.as_ref(),
            "hello \u{b7} stopping\u{2026} 3s"
        );
    }

    /// A width too narrow for the line cuts it, so the mark and the start of the words stay on
    /// one row rather than wrapping the row the composer sits under.
    #[test]
    fn a_narrow_working_line_is_cut() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let line = line(&state(), &look, &BotId("hello".to_string()), 12);
        assert_eq!(
            line.spans[0].content.as_ref(),
            format!("{} ", look.spinner(state().now))
        );
        assert_eq!(line.spans[0].style, look.role(|roles| roles.mark_working));
        let drawn: String = line
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect();
        assert_eq!(
            drawn,
            format!("{} hello \u{b7} w\u{2026}", look.spinner(state().now))
        );
    }

    /// The mark steps to the next frame a quarter second on, so a still clock and a moving one
    /// draw differently, and it returns to the same frame once the ten frames wrap.
    #[test]
    fn tx_07_the_working_mark_steps_with_the_clock() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let state = state();
        let bot = BotId("hello".to_string());
        let first = line(&state, &look, &bot, 80);

        let mut later = state.clone();
        later.now += 250;
        let second = line(&later, &look, &bot, 80);
        assert_ne!(
            first.spans[0].content, second.spans[0].content,
            "a quarter second on draws the same frame"
        );

        let mut wrapped = state.clone();
        wrapped.now += 2_500;
        let third = line(&wrapped, &look, &bot, 80);
        assert_eq!(
            first.spans[0].content, third.spans[0].content,
            "ten frames on does not return to the first frame"
        );
    }
}
