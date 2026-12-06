// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Titles
// ───────────────────────────────────────────────────────────────────

//! The pane titles: the stale title, the filtered title, the chat title and the title a list pane
//! carries on its rule.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::components::pane_frame::Pane;
use crate::ids::{BotId, EpochMs};
use crate::state::{ChatMode, PaneState, State};
use crate::style::look::Look;
use crate::text::{count, printable};
// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The title a stale pane draws, its name and the age of its last good read.
pub fn stale_title(state: &State, pane: &Pane, last_ok_at: Option<EpochMs>, look: &Look) -> String {
    match last_ok_at {
        Some(at) => format!(
            "{} {} {}",
            pane.name,
            look.glyph(|glyphs| glyphs.separator),
            crate::text::age::stale_label(state.now, at)
        ),
        None => pane.name.to_string(),
    }
}

/// The ink one part of a count caption takes on a pane's rule: a needs-you, working or failed
/// count in its state's hue, any other part in the title's own role.
fn count_style(part: &str, look: &Look) -> Option<Style> {
    if part.ends_with("need you") || part.ends_with("needs you") {
        return Some(look.role(|roles| roles.mark_needs_you));
    }
    if part.ends_with(" working") {
        return Some(look.role(|roles| roles.mark_working));
    }
    if part.ends_with(" failed") {
        return Some(look.role(|roles| roles.mark_failed));
    }
    None
}

/// The title a list pane carries on its rule: the tab's name, then the caption that counts its
/// rows, each count in its state's hue, so a reader sees what needs them before the rows.
pub fn rule_title(name: &str, caption: &str, look: &Look) -> Line<'static> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let gap = format!(" {separator} ");
    let meta = look.role(|roles| roles.row_meta);
    let mut spans = vec![Span::raw(name.to_string())];
    for part in caption.split(gap.as_str()).filter(|part| !part.is_empty()) {
        spans.push(Span::styled(gap.clone(), meta));
        match count_style(part, look) {
            Some(style) => spans.push(Span::styled(part.to_string(), style)),
            None => spans.push(Span::raw(part.to_string())),
        }
    }
    Line::from(spans)
}

/// A pane title with the tab's filter appended, so a narrowed list says why it is short.
pub fn filtered_title(title: &str, filter: &str, look: &Look) -> String {
    if filter.is_empty() {
        title.to_string()
    } else {
        format!(
            "{title} {} filter {}",
            look.glyph(|glyphs| glyphs.separator),
            printable(filter)
        )
    }
}

/// The chat pane's caption: the conversation's bot, how many messages it holds and whether a send
/// is out, so the state the side column used to carry is read in one line above the transcript.
///
/// A caption never repeats the tab's own name, because the tab bar already says which screen this
/// is. The picker says what a pick does and a pane with no bot says nothing at all, so the words
/// that follow carry the whole message. The caller cuts the caption to the pane it draws in, which
/// reads the same glyph for a cut line, and a caller that draws the caption as a title of its own
/// keeps passing that glyph here so one call shape serves both.
pub fn chat_title(
    state: &State,
    bot: Option<&BotId>,
    pane: PaneState,
    _ellipsis: &str,
    look: &Look,
) -> String {
    let separator = look.glyph(|glyphs| glyphs.separator);
    if state.chat_view.mode == ChatMode::Picking {
        return "choose a bot".to_string();
    }
    let Some(bot) = bot else {
        return String::new();
    };
    // The bot reads by its alias, and the conversation's title follows it when the last list read
    // gave one, so two conversations of one bot read apart.
    let mut name = printable(&crate::state::bot_name(state, &bot.0));
    if let Some(title) = crate::state::shown_title(state) {
        name.push_str(&format!(" {separator} {title}"));
    }
    // A conversation without a read has no count to draw, so its caption names the bot alone.
    if matches!(pane, PaneState::Loading | PaneState::Error) {
        return name;
    }
    let mut title = format!(
        "{name} {separator} {}",
        count(state.chat.rows.messages.len(), "message", "messages")
    );
    // The working word stands in for the elapsed label the side column used to count, because a
    // caption says what the conversation is doing and the working line under the turns says how
    // long it has been doing it.
    if state.chat_view.sending_to_chosen().is_some() {
        title.push_str(&format!(" {separator} working"));
    }
    if pane == PaneState::Stale {
        if let Some(at) = state.chat.last_ok_at {
            title.push_str(&format!(
                " {separator} {}",
                crate::text::age::stale_label(state.now, at)
            ));
        }
    }
    title
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::{Message, Role, Transcript};
    use crate::state::{ChatSending, Remote, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// A look over the sheet at the colour tier a terminal with colour draws at.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C256, false, false)
    }

    /// The bot the chat pane draws.
    fn hello() -> BotId {
        BotId("hello".to_string())
    }

    /// A chat state holding this many messages of the chosen bot, from a read that landed.
    fn state(messages: usize) -> State {
        let mut state = State {
            size: Size { cols: 80, rows: 24 },
            ..State::default()
        };
        state.chat_view.bot = Some(hello());
        state.chat = Remote {
            rows: Transcript {
                messages: (0..messages)
                    .map(|_| Message {
                        role: Role::Bot,
                        text: "a reply".to_string(),
                        ..Message::default()
                    })
                    .collect(),
                ..Transcript::default()
            },
            last_ok_at: Some(0),
            ..Remote::default()
        };
        state
    }

    /// The caption names the bot and its message count, in the singular for one. A send in flight
    /// adds the word that says the conversation is at work.
    #[test]
    fn the_chat_caption_names_the_bot_its_count_and_a_send() {
        let separator = look().glyph(|glyphs| glyphs.separator);
        assert_eq!(
            chat_title(
                &state(1),
                Some(&hello()),
                PaneState::Rows,
                "\u{2026}",
                &look()
            ),
            format!("hello {separator} 1 message")
        );
        let mut at_work = state(5);
        at_work.chat_view.sending = Some(ChatSending {
            bot: hello(),
            text: "hi".to_string(),
            removed: 0,
            started_at: 0,
        });
        assert_eq!(
            chat_title(
                &at_work,
                Some(&hello()),
                PaneState::Rows,
                "\u{2026}",
                &look()
            ),
            format!("hello {separator} 5 messages {separator} working")
        );
    }

    /// A caption never repeats the tab's own name. The picker says what a pick does, and a pane
    /// with no bot says nothing at all. A conversation whose first read has not landed names the
    /// bot alone, because it has no count to draw.
    #[test]
    fn the_chat_caption_leaves_the_tab_name_out() {
        let mut picking = state(4);
        picking.chat_view.mode = ChatMode::Picking;
        assert_eq!(
            chat_title(
                &picking,
                Some(&hello()),
                PaneState::Rows,
                "\u{2026}",
                &look()
            ),
            "choose a bot"
        );
        assert_eq!(
            chat_title(&state(4), None, PaneState::Empty, "\u{2026}", &look()),
            ""
        );
        assert_eq!(
            chat_title(
                &state(0),
                Some(&hello()),
                PaneState::Loading,
                "\u{2026}",
                &look()
            ),
            "hello"
        );
    }
}
