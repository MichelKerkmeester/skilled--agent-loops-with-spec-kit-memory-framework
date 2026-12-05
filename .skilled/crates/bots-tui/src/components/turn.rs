// ───────────────────────────────────────────────────────────────────
// MODULE: Turn
// ───────────────────────────────────────────────────────────────────

//! One transcript turn: the mark and the text of its message and the muted facts under it.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::components::markdown::md_spans;
use crate::components::status_mark::{marker, state_chip, state_color};
use crate::ids::EpochMs;
use crate::layout::chat::{chat_text_lines, TextLine};
use crate::model::{parse_utc, Message, Role, RunState};
use crate::state::{chat_unanswered, State};
use crate::style::look::Look;
use crate::text::age::age;
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The columns every line of a turn gives to its mark or to the hang under the text, so the text
/// of every turn starts in the same column and a wrapped line never lines up with a mark.
const HANG: usize = 2;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One line of a message's text, drawn as its turn draws it.
///
/// The operator's whole turn sits on one band, so its first line opens on the prompt mark and
/// every line after it hangs two columns in behind the same band. A reply opens on its own mark
/// and the text after it hangs under the same column. The band is drawn only where the look shows
/// a background, so at the 16-colour tier, under mono and in ASCII the prompt mark alone names
/// the operator's turn.
pub fn text_line(state: &State, look: &Look, text: &TextLine, width: usize) -> Line<'static> {
    let Some(message) = state.chat.rows.messages.get(text.index) else {
        return Line::from("");
    };
    match &message.role {
        Role::Human => human_line(message, look, text, width),
        Role::Bot | Role::Unknown(_) => {
            reply_line(message, look, text, width, !state.chat_view.highlight_off)
        }
    }
}

/// The age a turn's facts line draws: a turn under a minute old reads `now` rather than a count of
/// seconds, because the reader of the newest turn is looking at what just landed.
///
/// Every older turn keeps the unit the age formatter rounds it to, so a line of a conversation reads
/// `now`, `4m ago`, `3h ago` and `7d ago` without ever naming a clock time or a date. An instant the
/// clock cannot place keeps its question mark, and one ahead of the clock keeps its `in` form.
fn turn_age(now: EpochMs, at: &str) -> String {
    match parse_utc(at) {
        Some(instant) if (0..60_000).contains(&now.saturating_sub(instant)) => "now".to_string(),
        _ => age(now, at),
    }
}

/// The muted facts under a turn, two columns in: who wrote it, where it went and how long ago.
///
/// A turn gives an age and never a clock time or a date, so a message reads the same on any day
/// and no two turns of one day repeat it. A line too wide for the pane drops its age first, which
/// keeps the names and the missing reply, because those are what the operator reads it for.
pub fn meta_line(state: &State, look: &Look, index: usize, width: usize) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let Some(message) = state.chat.rows.messages.get(index) else {
        return Line::from("");
    };
    let age = turn_age(state.now, &message.at);
    let text = match &message.role {
        Role::Human => {
            let names = format!(
                "  {} {} {}",
                printable(&message.by),
                look.glyph(|glyphs| glyphs.arrow_to),
                printable(&message.bot_id)
            );
            let missing = if chat_unanswered(state, index) {
                format!(" {separator} no reply yet")
            } else {
                String::new()
            };
            let full = format!("{names} {separator} {age}{missing}");
            if UnicodeWidthStr::width(full.as_str()) <= width {
                full
            } else {
                format!("{names}{missing}")
            }
        }
        Role::Bot => format!("  {} {separator} {age}", printable(&message.bot_id)),
        Role::Unknown(raw) => format!(
            "  {} {separator} {} {separator} {age}",
            printable(raw),
            printable(&message.bot_id)
        ),
    };
    Line::styled(clip(&text, width, ellipsis), look.role(|roles| roles.hint))
}

/// One line of the operator's turn, on the band the whole turn shares.
///
/// The band is as wide as the turn's longest line and one cell more, so its right edge stands one
/// cell past the text. The cell is the look's to refuse, which is why the band is dropped when the
/// look shows none rather than drawn on the terminal's own background.
fn human_line(message: &Message, look: &Look, text: &TextLine, width: usize) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let prompt = look.glyph(|glyphs| glyphs.composer_prompt);
    let body = printable(&text.line);
    let lead = if text.first {
        format!("{prompt} ")
    } else {
        "  ".to_string()
    };
    if !look.banded(|roles| roles.turn_band) {
        return Line::styled(
            clip(&format!("{lead}{body}"), width, ellipsis),
            look.role(|roles| roles.turn_text),
        );
    }
    let longest = chat_text_lines(&message.text, width)
        .iter()
        .map(|line| HANG + UnicodeWidthStr::width(line.as_str()))
        .max()
        .unwrap_or(HANG);
    let band = (longest + 1).min(width);
    let pad = band.saturating_sub(HANG + UnicodeWidthStr::width(body.as_str()));
    let body = format!("{body}{}", " ".repeat(pad));
    let band_style = look.role(|roles| roles.turn_band);
    let spans = if text.first {
        vec![
            Span::styled(lead, look.role(|roles| roles.turn_band_mark)),
            Span::styled(body, band_style),
        ]
    } else {
        vec![Span::styled(format!("{lead}{body}"), band_style)]
    };
    clip_spans(spans, width, ellipsis)
}

/// One line of a bot reply, or of a role this build does not know, opening on its own mark.
fn reply_line(
    message: &Message,
    look: &Look,
    text: &TextLine,
    width: usize,
    highlight: bool,
) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let body = look.role(|roles| roles.turn_text);
    // A reply with no text says so in the muted ink, so its mark never stands alone on the row.
    if text.first && message.text.trim().is_empty() {
        let mut spans = mark_spans(message, look, body);
        spans.push(Span::styled(
            "(empty reply)",
            look.role(|roles| roles.row_meta),
        ));
        return clip_spans(spans, width, ellipsis);
    }
    let Some(md) = &text.md else {
        let line = printable(&text.line);
        if !text.first {
            return Line::styled(clip(&format!("  {line}"), width, ellipsis), body);
        }
        let mut spans = mark_spans(message, look, body);
        spans.push(Span::styled(line, body));
        return clip_spans(spans, width, ellipsis);
    };
    // A rendered line draws each run in its own role, behind the mark or the hang that keeps the
    // reply's column.
    let mut spans = if text.first {
        mark_spans(message, look, body)
    } else {
        vec![Span::styled("  ", body)]
    };
    spans.extend(md_spans(look, md, highlight));
    clip_spans(spans, width, ellipsis)
}

/// The mark a reply opens on and the space after it. A mark on a chip keeps the chip to its own
/// cell, so the space after it stands on the surface under the reply like the text does.
fn mark_spans(message: &Message, look: &Look, body: Style) -> Vec<Span<'static>> {
    let (mark, style) = reply_mark(message, look);
    if style.bg.is_some() && style.bg != body.bg {
        vec![Span::styled(mark, style), Span::styled(" ", body)]
    } else {
        vec![Span::styled(format!("{mark} "), style)]
    }
}

/// The mark a reply opens on and the ink it draws in: the reply bullet for a plain reply, the
/// failed mark for a text that begins `failed: `, standing on its chip where the look draws one,
/// the needs-you mark for one that begins `needs you: ` and a question mark for a role this build
/// does not know.
fn reply_mark(message: &Message, look: &Look) -> (&'static str, Style) {
    let body = look.role(|roles| roles.turn_text);
    if matches!(message.role, Role::Unknown(_)) {
        return (look.glyph(|glyphs| glyphs.unknown), body);
    }
    if message.text.starts_with("needs you: ") {
        let state = RunState::NeedsYou;
        return (marker(&state, look), state_color(look, &state));
    }
    if message.text.starts_with("failed: ") {
        let state = RunState::Failed;
        return (marker(&state, look), state_chip(look, &state));
    }
    (look.glyph(|glyphs| glyphs.reply), body)
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ids::BotId;
    use crate::model::{parse_utc, Transcript};
    use crate::state::{Remote, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The fixture instant, and the instant a week before it.
    const NOW: &str = "2026-11-25T21:14:04.000Z";
    const WEEK_AGO: &str = "2026-11-18T21:14:04.000Z";

    /// One message the fixtures draw, sent at the given instant.
    fn message(role: Role, text: &str, at: &str) -> Message {
        let human = matches!(role, Role::Human);
        Message {
            bot_id: "hello".to_string(),
            role,
            text: text.to_string(),
            at: at.to_string(),
            by: if human { "ada" } else { "bot" }.to_string(),
            ..Message::default()
        }
    }

    /// A chat state whose transcript holds these messages, oldest first.
    fn state(messages: Vec<Message>) -> State {
        let mut state = State {
            now: parse_utc(NOW).expect("the fixture instant parses"),
            size: Size { cols: 80, rows: 24 },
            ..State::default()
        };
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state.chat = Remote {
            rows: Transcript {
                messages,
                ..Transcript::default()
            },
            last_ok_at: Some(state.now),
            ..Remote::default()
        };
        state
    }

    /// One drawn text line of the message at this index, wrapped the way the transcript wraps it.
    fn text(state: &State, index: usize, width: usize) -> TextLine {
        let line = chat_text_lines(&state.chat.rows.messages[index].text, width)
            .into_iter()
            .next()
            .unwrap_or_default();
        TextLine {
            index,
            line,
            first: true,
            md: None,
            join: Default::default(),
        }
    }

    /// The band behind a turn is as wide as its longest line and one cell, so its right edge
    /// stands one cell past the text and the prompt mark inside it takes its own ink.
    #[test]
    fn the_band_is_as_wide_as_the_longest_line_and_one_cell() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let state = state(vec![message(
            Role::Human,
            "what changed?\nand since when?",
            WEEK_AGO,
        )]);
        let line = text_line(&state, &look, &text(&state, 0, 80), 80);
        assert_eq!(line.spans.len(), 2, "the mark and the banded text");
        assert_eq!(line.spans[0].content.as_ref(), "\u{276f} ");
        assert_eq!(
            line.spans[0].style,
            look.role(|roles| roles.turn_band_mark),
            "the prompt mark takes the mark ink"
        );
        assert_eq!(
            line.spans[1].content.as_ref(),
            "what changed?   ",
            "the first line pads out to the longest line and one cell"
        );
        assert_eq!(line.spans[1].style, look.role(|roles| roles.turn_band));
    }

    /// A wrapped line of the operator's turn hangs two columns in and keeps the same band behind
    /// it, so the turn reads as one block rather than as a stack of lines.
    #[test]
    fn a_wrapped_line_hangs_on_the_same_band() {
        let look = Look::new(&SHEET, Tier::Rgb, false, false);
        let state = state(vec![message(
            Role::Human,
            "what changed?\nand since when?",
            WEEK_AGO,
        )]);
        let wrapped = TextLine {
            index: 0,
            line: "and since when?".to_string(),
            first: false,
            md: None,
            join: Default::default(),
        };
        let line = text_line(&state, &look, &wrapped, 80);
        assert_eq!(line.spans.len(), 1);
        assert_eq!(line.spans[0].content.as_ref(), "  and since when? ");
        assert_eq!(line.spans[0].style, look.role(|roles| roles.turn_band));
    }

    /// At the 16-colour tier, under mono and in ASCII no band draws, so the prompt mark alone
    /// names the operator's turn and the text takes the plain ink.
    #[test]
    fn no_band_draws_where_the_look_shows_none() {
        let state = state(vec![message(Role::Human, "what changed?", WEEK_AGO)]);
        for (tier, mono, ascii, mark) in [
            (Tier::C16, false, false, "\u{276f}"),
            (Tier::C256, true, false, "\u{276f}"),
            (Tier::C256, false, true, ">"),
        ] {
            let look = Look::new(&SHEET, tier, mono, ascii);
            let line = text_line(&state, &look, &text(&state, 0, 80), 80);
            assert_eq!(line.spans.len(), 1, "{tier:?} mono {mono} ascii {ascii}");
            assert_eq!(
                line.spans[0].content.as_ref(),
                format!("{mark} what changed?"),
                "{tier:?} mono {mono} ascii {ascii}"
            );
            assert_eq!(
                line.style,
                look.role(|roles| roles.turn_text),
                "{tier:?} mono {mono} ascii {ascii}"
            );
        }
    }

    /// A reply opens on the reply bullet, a failed reply's mark stands on the failed chip where
    /// the look draws one, and a needs-you reply's mark carries that state's own ink, so the glyph
    /// and the word tell the states apart even where no chip draws.
    #[test]
    fn a_reply_opens_on_the_mark_its_state_names() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        for (role, words, mark, style) in [
            (
                Role::Bot,
                "Three merges landed.",
                "\u{2022} ",
                look.role(|roles| roles.turn_text),
            ),
            (
                Role::Bot,
                "failed: environment",
                "\u{2717} ",
                state_chip(&look, &RunState::Failed),
            ),
            (
                Role::Bot,
                "needs you: approve the release",
                "\u{25cf} ",
                look.role(|roles| roles.mark_needs_you),
            ),
            (
                Role::Unknown("system".to_string()),
                "the transcript was rewritten",
                "? ",
                look.role(|roles| roles.turn_text),
            ),
        ] {
            let state = state(vec![message(role, words, WEEK_AGO)]);
            let line = text_line(&state, &look, &text(&state, 0, 80), 80);
            // A mark on a chip keeps the chip to its own cell, so its space is the next span.
            let lead: String = line.spans[..line.spans.len().min(2)]
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>()
                .chars()
                .take(mark.chars().count())
                .collect();
            assert_eq!(lead, mark, "for {words:?}");
            assert_eq!(line.spans[0].style, style, "for {words:?}");
        }
    }

    /// A failed reply's mark stands on the failed chip where the look draws one, so the failure
    /// reads as a chip on the mark rather than as a fill across the words under it.
    #[test]
    fn a_failed_reply_mark_takes_the_failed_chip() {
        let state = state(vec![message(
            Role::Bot,
            "failed: the cache key is gone",
            WEEK_AGO,
        )]);
        let filled = Look::new(&SHEET, Tier::Rgb, false, false);
        let line = text_line(&state, &filled, &text(&state, 0, 80), 80);
        assert_eq!(
            line.spans[0].style,
            state_chip(&filled, &RunState::Failed),
            "the failed mark stands on its chip"
        );
        let bare = Look::new(&SHEET, Tier::C16, false, false);
        let line = text_line(&state, &bare, &text(&state, 0, 80), 80);
        assert_eq!(
            line.spans[0].style,
            state_color(&bare, &RunState::Failed),
            "the 16-colour tier draws no chip"
        );
    }

    /// A reply's second line hangs two columns in with no mark of its own, and a list item or a
    /// code line keeps the indent it came with inside that column.
    #[test]
    fn a_reply_line_hangs_under_its_text() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let state = state(vec![message(Role::Bot, "a reply\n- a list item", WEEK_AGO)]);
        let line = text_line(
            &state,
            &look,
            &TextLine {
                index: 0,
                line: "- a list item".to_string(),
                first: false,
                md: None,
                join: Default::default(),
            },
            80,
        );
        assert_eq!(line.spans.len(), 1);
        assert_eq!(line.spans[0].content.as_ref(), "  - a list item");
        assert_eq!(line.style, look.role(|roles| roles.turn_text));
    }

    /// The facts line names the sender, the bot and the age, and an unanswered turn says so after
    /// the age in the same muted ink.
    #[test]
    fn the_facts_line_names_the_turn_and_its_age() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let separator = "\u{b7}";
        let arrow = "\u{2192}";

        let asked = state(vec![message(Role::Human, "what changed?", WEEK_AGO)]);
        let line = meta_line(&asked, &look, 0, 80);
        assert_eq!(
            line.spans[0].content.as_ref(),
            format!("  ada {arrow} hello {separator} 7d ago {separator} no reply yet")
        );
        assert_eq!(line.style, look.role(|roles| roles.hint));

        let answered = state(vec![
            message(Role::Human, "what changed?", WEEK_AGO),
            message(Role::Bot, "three merges", WEEK_AGO),
        ]);
        assert_eq!(
            meta_line(&answered, &look, 0, 80).spans[0].content.as_ref(),
            format!("  ada {arrow} hello {separator} 7d ago")
        );
        assert_eq!(
            meta_line(&answered, &look, 1, 80).spans[0].content.as_ref(),
            format!("  hello {separator} 7d ago")
        );

        let unknown = state(vec![message(
            Role::Unknown("system".to_string()),
            "the transcript was rewritten",
            WEEK_AGO,
        )]);
        assert_eq!(
            meta_line(&unknown, &look, 0, 80).spans[0].content.as_ref(),
            format!("  system {separator} hello {separator} 7d ago")
        );
    }

    /// A facts line too wide for the pane drops its age before anything else, so the sender and
    /// the bot it went to stay on screen.
    #[test]
    fn a_narrow_facts_line_drops_its_age_first() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let state = state(vec![
            message(Role::Human, "what changed?", WEEK_AGO),
            message(Role::Bot, "three merges", WEEK_AGO),
        ]);
        let line = meta_line(&state, &look, 0, 14);
        assert_eq!(
            line.spans[0].content.as_ref(),
            "  ada \u{2192} hello",
            "the age is the first part to go"
        );
    }

    /// A turn under a minute old reads `now` rather than a count of seconds, and every older turn
    /// keeps the unit its age rounds to, so a conversation of one day never repeats a clock time.
    #[test]
    fn a_turn_of_the_last_minute_reads_now() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let separator = "\u{b7}";
        let state = state(vec![
            message(Role::Bot, "just landed", NOW),
            message(Role::Bot, "half a minute ago", "2026-11-25T21:13:34.000Z"),
            message(Role::Bot, "four minutes ago", "2026-11-25T21:10:04.000Z"),
            message(Role::Bot, "three hours ago", "2026-11-25T18:14:04.000Z"),
        ]);
        for (index, age) in [(0, "now"), (1, "now"), (2, "4m ago"), (3, "3h ago")] {
            assert_eq!(
                meta_line(&state, &look, index, 80).spans[0]
                    .content
                    .as_ref(),
                format!("  hello {separator} {age}"),
                "the age of the turn at {index}"
            );
        }
    }
}
