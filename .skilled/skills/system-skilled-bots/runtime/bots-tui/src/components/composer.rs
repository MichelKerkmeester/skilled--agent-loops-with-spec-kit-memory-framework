// ───────────────────────────────────────────────────────────────────
// MODULE: Composer
// ───────────────────────────────────────────────────────────────────

//! The chat composer: the line a chat draft is written on, drawn as two quiet rules around it.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::components::pane_frame::Composer;
use crate::ids::BotId;
use crate::layout::chat::{chat_draft_drawn_rows, chat_draft_rows, chat_draft_width};
use crate::state::{chat_held, ChatMode, State};
use crate::style::look::Look;
use crate::text::draft::{draft_caret, wrap_draft};
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The words a composer line shows in place of a draft: `Enter to type` at rest and `Message` with
/// the bot's name while typing, absent while a send is out because Enter is unbound until it
/// lands. A held composer shows the refusal that holds it.
fn chat_hint(state: &State) -> Option<String> {
    if state.chat_view.mode != ChatMode::Typing {
        return Some(chat_held(state).unwrap_or_else(|| "Enter to type".to_string()));
    }
    let bot = state
        .chat_view
        .bot
        .as_ref()
        .map(|bot| printable(&crate::state::bot_name(state, &bot.0)))
        .unwrap_or_default();
    state
        .chat_view
        .sending
        .is_none()
        .then(|| format!("Message {bot}").trim_end().to_string())
}

/// The one row an empty composer draws: the prompt, then the words for whoever holds the keys.
///
/// At rest the prompt and the words share one muted weight, with the prompt's own space between
/// them. While typing the prompt takes the typing weight, the caret holds the cell after that
/// space and one more cell keeps the words off it, so the words never sit on a letter.
fn chat_hint_row(state: &State, look: &Look, width: usize) -> Line<'static> {
    let prompt = look.glyph(|glyphs| glyphs.composer_prompt);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let hint = look.role(|roles| roles.hint);
    let words = chat_hint(state).unwrap_or_default();
    if state.chat_view.mode != ChatMode::Typing {
        return Line::styled(clip(&format!("{prompt} {words}"), width, ellipsis), hint);
    }
    let mut spans = vec![Span::styled(
        prompt,
        look.role(|roles| roles.composer_rule_typing),
    )];
    if !words.is_empty() {
        spans.push(Span::styled(format!("   {words}"), hint));
    }
    clip_spans(spans, width, ellipsis)
}

/// The composer's rows and the row and column its caret sits at.
///
/// A composer at rest and one holding no draft draw the single row that says what Enter does. A
/// draft draws its own rows: the framed composer draws as many as the body leaves room for, each
/// row after the first starting with two spaces so the prompt's own two columns stay clear, and the
/// bare composer draws the one row the caret is on.
fn chat_composer(
    state: &State,
    look: &Look,
    width: usize,
    framed: bool,
    rows: &[String],
    drawn: usize,
) -> (Vec<Line<'static>>, (usize, usize)) {
    let prompt = look.glyph(|glyphs| glyphs.composer_prompt);
    // The caret holds the first cell past the prompt and its own space, which is where the next
    // character lands whether the row draws a draft or the words that say what Enter does.
    let caret = UnicodeWidthStr::width(prompt) + 1;
    if state.chat_view.mode != ChatMode::Typing || state.chat_view.draft.is_empty() {
        return (vec![chat_hint_row(state, look, width)], (0, caret));
    }
    if !framed {
        return chat_bare_composer(state, look, width);
    }
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let composer = look.role(|roles| roles.composer);
    let typing = look.role(|roles| roles.composer_rule_typing);
    let start = draft_start(state, rows, drawn);
    let lines: Vec<Line<'static>> = rows
        .iter()
        .enumerate()
        .skip(start)
        .take(drawn)
        .map(|(index, row)| {
            let text = printable(row);
            if index == 0 {
                clip_spans(
                    vec![
                        Span::styled(prompt, typing),
                        Span::styled(format!(" {text}"), composer),
                    ],
                    width,
                    ellipsis,
                )
            } else {
                Line::styled(clip(&format!("  {text}"), width, ellipsis), composer)
            }
        })
        .collect();
    let (caret_row, column) = draft_caret(
        &state.chat_view.draft,
        chat_draft_width(state),
        state.chat_view.caret,
    );
    (lines, (caret_row.saturating_sub(start), caret + column))
}

/// The first draft row the framed composer draws, so the caret's row is the last one the window
/// shows and the rows around it are left for the two rules' counts.
pub fn draft_start(state: &State, rows: &[String], drawn: usize) -> usize {
    let (caret_row, _) = draft_caret(
        &state.chat_view.draft,
        chat_draft_width(state),
        state.chat_view.caret,
    );
    (caret_row + 1)
        .saturating_sub(drawn)
        .min(rows.len().saturating_sub(drawn))
}

/// The bare composer's one row and its caret: the prompt and the draft row the caret sits on.
///
/// A body under the height the rules need has no row to spare, so the row keeps no rule and no bot
/// label, and the draft rows it cannot draw are left out rather than counted. It draws only while a
/// draft is being written, so its prompt always takes the typing weight.
fn chat_bare_composer(
    state: &State,
    look: &Look,
    width: usize,
) -> (Vec<Line<'static>>, (usize, usize)) {
    let prompt = look.glyph(|glyphs| glyphs.composer_prompt);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let composer = look.role(|roles| roles.composer);
    let lead = UnicodeWidthStr::width(prompt) + 1;
    let room = width.saturating_sub(lead).max(1);
    let (caret_row, column) = draft_caret(&state.chat_view.draft, room, state.chat_view.caret);
    let drawn = wrap_draft(&state.chat_view.draft, room)
        .get(caret_row)
        .map_or(String::new(), |row| printable(row));
    (
        vec![clip_spans(
            vec![
                Span::styled(prompt, look.role(|roles| roles.composer_rule_typing)),
                Span::styled(format!(" {drawn}"), composer),
            ],
            width,
            ellipsis,
        )],
        (0, lead + column),
    )
}

/// One composer rule across the width: the top one names the bot the line goes to at its right end,
/// and either one carries the count of draft rows the composer cannot draw. The top one also carries
/// the word stash while a draft is set aside, so the reader knows Ctrl+S brings it back.
///
/// The count stands inside the rule as a field of its own, the rows above the drawn ones on the top
/// rule and the rows below them on the bottom one, so a reader learns what the window leaves out
/// without leaving the frame. Both rules draw in the muted weight the sheet gives a rule, so the
/// frame holds still while the line inside it changes.
fn chat_rule(
    look: &Look,
    title: Option<&str>,
    hidden: Option<usize>,
    stashed: bool,
    down: bool,
    width: usize,
) -> Line<'static> {
    let glyph = look.glyph(|glyphs| glyphs.rule);
    let arrow = if down {
        look.glyph(|glyphs| glyphs.arrow_down)
    } else {
        look.glyph(|glyphs| glyphs.arrow_up)
    };
    let mut tail = String::new();
    if let Some(n) = hidden {
        tail.push_str(&format!(" {arrow}{n} {glyph}{glyph}"));
    }
    if stashed {
        tail.push_str(&format!(" stash {glyph}{glyph}"));
    }
    if let Some(title) = title {
        tail.push_str(&format!(" {title} {glyph}{glyph}"));
    }
    let used = UnicodeWidthStr::width(tail.as_str());
    let text = format!("{}{tail}", glyph.repeat(width.saturating_sub(used)));
    Line::styled(
        clip(&text, width, look.glyph(|glyphs| glyphs.ellipsis)),
        look.role(|roles| roles.composer_rule),
    )
}

/// The composer and, in a tall body, the two rules that frame it.
pub fn chat_composer_block(
    state: &State,
    look: &Look,
    bot: &BotId,
    width: usize,
    framed: bool,
) -> Composer {
    let rows = chat_draft_rows(state);
    let drawn = chat_draft_drawn_rows(state);
    let (lines, (caret_row, caret)) = chat_composer(state, look, width, framed, &rows, drawn);
    if !framed {
        return Composer {
            top: None,
            lines,
            caret_row,
            caret,
            bottom: None,
        };
    }
    let name = printable(&crate::state::bot_name(state, &bot.0));
    let start = draft_start(state, &rows, drawn);
    let below = rows.len().saturating_sub(start).saturating_sub(drawn);
    Composer {
        top: Some(chat_rule(
            look,
            Some(&name),
            Some(start).filter(|n| *n > 0),
            !state.chat_view.stash.is_empty(),
            false,
            width,
        )),
        lines,
        caret_row,
        caret,
        bottom: Some(chat_rule(
            look,
            None,
            Some(below).filter(|n| *n > 0),
            false,
            true,
            width,
        )),
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::widgets::Paragraph;
    use ratatui::Terminal;

    use crate::layout::chat::chat_composer_framed;
    use crate::state::Size;
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The columns every case draws at.
    const COLS: u16 = 78;

    /// The rows of a body tall enough to hold the two rules.
    const TALL_ROWS: u16 = 24;

    /// The rows of a body too short for the rules, so the composer draws its bare row.
    const SHORT_ROWS: u16 = 10;

    /// One look for every case, so two cases read as the same frame.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C16, false, false)
    }

    /// The bot the composer sends to, named as the mockups name it.
    fn hello() -> BotId {
        BotId("hello".to_string())
    }

    /// A chat state of the given body height, in the given mode, holding the given draft with the
    /// caret past its last character.
    fn state_with(rows: u16, mode: ChatMode, draft: &str) -> State {
        let mut state = State {
            size: Size { cols: COLS, rows },
            ..State::default()
        };
        // A landed transcript read is what lets the chat pane keep a bot and draw its two rules.
        state.chat.last_ok_at = Some(0);
        state.chat_view.bot = Some(hello());
        state.chat_view.mode = mode;
        state.chat_view.draft = draft.to_string();
        state.chat_view.caret = draft.chars().count();
        state
    }

    /// A draft of more rows than the composer draws, so its rules have rows to count.
    fn long_draft() -> String {
        "the release notes are ready and the three merges are on main ".repeat(8)
    }

    /// One composer row drawn into a row of its own, so a case can read its cells and their
    /// weights.
    fn drawn(line: Line<'static>, width: u16) -> Buffer {
        let mut terminal =
            Terminal::new(TestBackend::new(width, 1)).expect("the test terminal opens");
        terminal
            .draw(|frame| frame.render_widget(Paragraph::new(line), frame.area()))
            .expect("the frame draws");
        terminal.backend().buffer().clone()
    }

    /// The cells of one drawn row with its trailing blanks trimmed, so a case reads as the row it
    /// expects.
    fn text(buffer: &Buffer) -> String {
        let row: String = (0..buffer.area.width)
            .map(|x| buffer[(x, 0)].symbol())
            .collect();
        row.trim_end().to_string()
    }

    /// A framed composer draws its top rule shut with the bot id and exactly two rule glyphs, its
    /// bottom rule across the whole width, and one line between the two.
    #[test]
    fn composer_frames_one_line_between_two_rules() {
        let state = state_with(TALL_ROWS, ChatMode::Main, "");
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        assert_eq!(
            text(&drawn(block.top.expect("the top rule draws"), COLS)),
            format!("{} hello ──", "─".repeat(69))
        );
        assert_eq!(
            text(&drawn(block.bottom.expect("the bottom rule draws"), COLS)),
            "─".repeat(78)
        );
        assert_eq!(block.lines.len(), 1);
        assert_eq!(
            text(&drawn(block.lines[0].clone(), COLS)),
            "❯ Enter to type"
        );
        assert_eq!((block.caret_row, block.caret), (0, 2));
    }

    /// At rest the one line between the rules is the muted hint in a single weight, so it never
    /// reads heavier than the frame around it.
    #[test]
    fn composer_hint_draws_at_rest_in_one_muted_weight() {
        let state = state_with(TALL_ROWS, ChatMode::Main, "");
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        let hint = look().role(|roles| roles.hint);
        let buffer = drawn(block.lines[0].clone(), COLS);
        for column in 0..15u16 {
            assert_eq!(
                buffer[(column, 0)].modifier,
                hint.add_modifier,
                "the hint weight at {column}"
            );
        }
    }

    /// While typing an empty draft the prompt takes the typing weight, the caret holds the first
    /// blank past the prompt and its space, and the muted words follow one blank cell later.
    #[test]
    fn composer_hint_keeps_a_cell_for_the_caret_while_typing() {
        let state = state_with(TALL_ROWS, ChatMode::Typing, "");
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        assert_eq!(
            text(&drawn(block.lines[0].clone(), COLS)),
            "❯   Message hello"
        );
        assert_eq!((block.caret_row, block.caret), (0, 2));
        let buffer = drawn(block.lines[0].clone(), COLS);
        let typing = look().role(|roles| roles.composer_rule_typing);
        let hint = look().role(|roles| roles.hint);
        assert_eq!(buffer[(0, 0)].modifier, typing.add_modifier, "the prompt");
        assert_eq!(buffer[(2, 0)].modifier, hint.add_modifier, "the caret cell");
        assert_eq!(
            buffer[(3, 0)].modifier,
            hint.add_modifier,
            "the cell of air"
        );
    }

    /// A draft draws after a bold prompt with one space between them, and the caret follows the
    /// text it sits in.
    #[test]
    fn composer_draws_the_draft_after_a_bold_prompt() {
        let state = state_with(TALL_ROWS, ChatMode::Typing, "zq7");
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        assert_eq!(text(&drawn(block.lines[0].clone(), COLS)), "❯ zq7");
        assert_eq!((block.caret_row, block.caret), (0, 5));
        let typing = look().role(|roles| roles.composer_rule_typing);
        let buffer = drawn(block.lines[0].clone(), COLS);
        assert_eq!(buffer[(0, 0)].modifier, typing.add_modifier, "the prompt");
        assert_eq!(
            buffer[(2, 0)].symbol(),
            "z",
            "the first character of the draft"
        );
    }

    /// A body too short for the rules draws the bare row, with no rule and no bot label, and the
    /// draft row the caret sits on.
    #[test]
    fn composer_draws_one_bare_row_under_the_rule_height() {
        let state = state_with(SHORT_ROWS, ChatMode::Main, "");
        assert!(
            !chat_composer_framed(&state),
            "the short body framed its composer"
        );
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), false);
        assert!(block.top.is_none(), "the bare composer drew a top rule");
        assert!(
            block.bottom.is_none(),
            "the bare composer drew a bottom rule"
        );
        assert_eq!(
            text(&drawn(block.lines[0].clone(), COLS)),
            "❯ Enter to type"
        );
        assert_eq!((block.caret_row, block.caret), (0, 2));

        let typing = state_with(SHORT_ROWS, ChatMode::Typing, "zq7");
        let block = chat_composer_block(&typing, &look(), &hello(), COLS.into(), false);
        assert_eq!(text(&drawn(block.lines[0].clone(), COLS)), "❯ zq7");
        assert_eq!((block.caret_row, block.caret), (0, 5));
    }

    /// Each rule carries the count of draft rows it cannot show, the rows above the drawn ones
    /// inside the top rule and the rows below them inside the bottom one.
    #[test]
    fn composer_rules_count_the_draft_rows_outside_the_window() {
        assert_eq!(
            text(&drawn(
                chat_rule(&look(), Some("hello"), Some(2), false, false, 30),
                30
            )),
            format!("{} ↑2 ── hello ──", "─".repeat(15))
        );
        assert_eq!(
            text(&drawn(
                chat_rule(&look(), None, Some(1), false, true, 30),
                30
            )),
            format!("{} ↓1 ──", "─".repeat(24))
        );
        assert_eq!(
            text(&drawn(
                chat_rule(&look(), Some("hello"), None, false, false, 30),
                30
            )),
            format!("{} hello ──", "─".repeat(21))
        );
    }

    /// A draft longer than the rows the composer draws leaves the rows it cannot show to the rules,
    /// the ones above the window to the top rule and the ones below it to the bottom one.
    #[test]
    fn composer_block_counts_a_long_draft_in_its_rules() {
        let mut state = state_with(TALL_ROWS, ChatMode::Typing, &long_draft());
        assert!(
            chat_draft_rows(&state).len() > 5,
            "the draft fits the rows the composer draws"
        );
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        let top = text(&drawn(block.top.expect("the top rule draws"), COLS));
        let bottom = text(&drawn(block.bottom.expect("the bottom rule draws"), COLS));
        assert!(top.contains('↑'), "the top rule counts no row: {top}");
        assert!(
            !bottom.contains('↓'),
            "the bottom rule counts a row: {bottom}"
        );

        state.chat_view.caret = 0;
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        let top = text(&drawn(block.top.expect("the top rule draws"), COLS));
        let bottom = text(&drawn(block.bottom.expect("the bottom rule draws"), COLS));
        assert!(!top.contains('↑'), "the top rule counts a row: {top}");
        assert!(
            bottom.contains('↓'),
            "the bottom rule counts no row: {bottom}"
        );
    }

    /// The rules keep the muted rule weight whether or not a draft is being written, so the frame
    /// holds still while the line inside it changes.
    #[test]
    fn composer_rules_hold_their_weight_while_typing() {
        let state = state_with(TALL_ROWS, ChatMode::Typing, "zq7");
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        let rule = look().role(|roles| roles.composer_rule);
        let typing = look().role(|roles| roles.composer_rule_typing);
        for line in [
            block.top.expect("the top rule draws"),
            block.bottom.expect("the bottom rule draws"),
        ] {
            let buffer = drawn(line, COLS);
            assert_eq!(
                buffer[(0, 0)].modifier,
                rule.add_modifier,
                "the rule weight"
            );
            assert_ne!(
                buffer[(0, 0)].modifier,
                typing.add_modifier,
                "the resting rule drew the typing weight"
            );
        }
    }
}
