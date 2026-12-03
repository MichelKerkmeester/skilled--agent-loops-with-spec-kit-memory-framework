// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Screen
// ───────────────────────────────────────────────────────────────────

//! Draws the chat pane: its title, the transcript window and the composer.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::components::composer::chat_composer_block;
use crate::components::detail_block::chat_detail;
use crate::components::empty_state::{CHAT_EMPTY_NOTE, CHAT_ERROR_NOTE, CHAT_NO_BOT, CHAT_NO_BOTS};
use crate::components::pane_frame::{Body, Composer};
use crate::components::pane_title::chat_title;
use crate::components::picker_row::{chat_picker_lines, chat_picker_row_title};
use crate::components::scroll_marker;
use crate::components::turn;
use crate::components::working_line;
use crate::layout::pane::geometry;
use crate::state::{
    chat_bots, chat_composer_framed, chat_draft_drawn_rows, chat_window, chat_window_rows, BotId,
    ChatLine, ChatMode, PaneState, State,
};
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::{clip, printable};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The note a stale transcript draws under its messages.
const STALE_NOTE: &str = "  Messages from the last successful read stay on screen.";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One transcript line, styled by the message it belongs to.
fn chat_line(
    state: &State,
    theme: &Theme,
    line: &ChatLine,
    bot: &BotId,
    width: usize,
) -> Line<'static> {
    let ascii = theme.ascii;
    match line {
        ChatLine::Earlier(n) => scroll_marker::earlier_line(*n, width, &theme.look()),
        ChatLine::Newer(n) => scroll_marker::newer_line(*n, width, &theme.look()),
        ChatLine::Label(index) => turn::chat_label(state, &theme.look(), *index, width),
        ChatLine::Text(text) => turn::text_line(text, width, &theme.look()),
        ChatLine::Working => working_line::line(state, &theme.look(), bot, width),
        ChatLine::StaleNote => Line::from(clip(STALE_NOTE, width, ascii)),
        ChatLine::Blank => Line::from(""),
    }
}

/// Builds the chat pane's body for whichever state its remote derives, with the composer's rows.
pub fn chat_pane(state: &State, theme: &Theme, area: Rect) -> (Body, Option<Composer>) {
    let g = geometry(area);
    let ascii = theme.ascii;
    let ellipsis = if ascii { "..." } else { "\u{2026}" };
    let bot = state.chat_view.bot.as_ref();
    let mode = state.chat_view.mode;
    let messages = &state.chat.rows.messages;
    let pane = state.chat.pane_state();
    let list_rows = g.visible;
    let framed = chat_composer_framed(state);
    // The composer takes the body's last rows, and its two rules take the rows around them.
    let window_rows = chat_window_rows(state);
    let drawn = chat_draft_drawn_rows(state);
    // A body of one row gives its only row to the picker's highlighted bot, so the bot Enter picks
    // is the bot on screen.
    let title = if mode == ChatMode::Picking && area.height == 1 {
        chat_picker_row_title(state, &theme.look(), g.width)
    } else {
        Line::from(clip(
            &chat_title(state, bot, pane, ellipsis, &theme.look()),
            g.width,
            ascii,
        ))
    };

    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut composer: Option<Composer> = None;
    if mode == ChatMode::Picking {
        lines.extend(chat_picker_lines(state, &theme.look(), g.width, list_rows));
    } else if let Some(bot) = bot {
        match pane {
            PaneState::Loading => {
                let line = format!(
                    "  Loading{ellipsis}  bots chat {} --transcript --json",
                    printable(&bot.0)
                );
                lines.push(Line::from(clip(&line, g.width, ascii)));
            }
            PaneState::Error => {
                let first = state
                    .chat
                    .error
                    .as_deref()
                    .and_then(|line| line.lines().next())
                    .unwrap_or_default();
                // The two spaces that indent the line come out of the list width, so it still fits.
                let text = clip(&printable(first), g.width.saturating_sub(2), ascii);
                lines.push(Line::from(format!("  {text}")));
                lines.push(Line::from(""));
                lines.push(Line::from(clip(CHAT_ERROR_NOTE, g.width, ascii)));
            }
            _ if messages.is_empty() && state.chat_view.sending_to_chosen().is_none() => {
                lines.push(Line::from(clip(CHAT_EMPTY_NOTE, g.width, ascii)));
                let line = format!(
                    "  Press Enter, type a line and press Enter to send it to {}.",
                    printable(&bot.0)
                );
                lines.push(Line::from(clip(&line, g.width, ascii)));
                // The composer takes the body's last rows, and its rules take the rows around them.
                let list_height = list_rows.saturating_sub(if framed { drawn + 2 } else { 1 });
                while lines.len() < list_height {
                    lines.push(Line::from(""));
                }
                composer = Some(chat_composer_block(
                    state,
                    &theme.look(),
                    bot,
                    g.width,
                    framed,
                ));
            }
            _ => {
                let window = chat_window(state, g.width, window_rows);
                for _ in 0..window_rows.saturating_sub(window.len()) {
                    lines.push(Line::from(""));
                }
                for line in &window {
                    lines.push(chat_line(state, theme, line, bot, g.width));
                }
                // The top rule takes the blank row above the composer, so only a bare row keeps it.
                if !framed {
                    lines.push(Line::from(""));
                }
                composer = Some(chat_composer_block(
                    state,
                    &theme.look(),
                    bot,
                    g.width,
                    framed,
                ));
            }
        }
    } else {
        let line = if chat_bots(state).is_empty() {
            CHAT_NO_BOTS
        } else {
            CHAT_NO_BOT
        };
        lines.push(Line::from(clip(line, g.width, ascii)));
    }

    (
        Body {
            title,
            lines,
            detail: chat_detail(state, bot, pane, DETAIL_WIDTH, &theme.look()),
        },
        composer,
    )
}
