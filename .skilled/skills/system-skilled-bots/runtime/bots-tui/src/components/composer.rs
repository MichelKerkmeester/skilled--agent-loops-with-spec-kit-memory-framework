// ───────────────────────────────────────────────────────────────────
// MODULE: Composer
// ───────────────────────────────────────────────────────────────────

//! The chat composer: the line a chat draft is written on, drawn inside a rounded frame that names
//! the bot it goes to.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::components::pane_frame::Composer;
use crate::ids::BotId;
use crate::layout::chat::{
    chat_draft_drawn_rows, chat_draft_rows, chat_draft_width, COMPOSER_FRAME_COLUMNS,
};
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

/// The composer's rows and the row and column its caret sits at, inside the frame's sides.
///
/// A composer at rest and one holding no draft draw the single row that says what Enter does. A
/// draft draws its own rows: the framed composer draws as many as the body leaves room for, the
/// first drawn row opening on the prompt and every row after it two spaces in so the prompt's own
/// two columns stay clear, and the bare composer draws the one row the caret is on.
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
        .skip(start)
        .take(drawn)
        .enumerate()
        .map(|(at, row)| {
            let text = printable(row);
            // The prompt stands on the first row the frame shows, so a draft scrolled inside the
            // frame still opens on it.
            if at == 0 {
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
/// shows and the rows around it are left for the frame's counts.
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
/// A body under the height the frame needs has no row to spare, so the row keeps no frame and no
/// bot label, and the draft rows it cannot draw are left out rather than counted. It draws only
/// while a draft is being written, so its prompt always takes the typing weight.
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

/// One edge of the input's rounded frame across the width.
///
/// The top edge names the bot the line goes to after its corner, with the bot's icon in front of
/// the name under the Nerd Font, and either edge carries at its far end the count of draft rows
/// the frame cannot show: the rows above the drawn ones on the top edge and the rows below them on
/// the bottom one. The top edge also carries the word stash while a draft is set aside, so the
/// reader knows Ctrl+S brings it back. A count or the stash that the width cannot hold is dropped
/// before the name is cut.
///
/// The frame draws in the accent, the name in the focused title's weight and the counts in the
/// rule's quiet weight, so the frame holds still while the line inside it changes.
fn frame_edge(
    look: &Look,
    title: Option<&str>,
    hidden: Option<usize>,
    stashed: bool,
    down: bool,
    width: usize,
) -> Line<'static> {
    let rule = look.glyph(|glyphs| glyphs.rule);
    let (left, right) = if down {
        (
            look.glyph(|glyphs| glyphs.corner_bottom_left),
            look.glyph(|glyphs| glyphs.corner_bottom_right),
        )
    } else {
        (
            look.glyph(|glyphs| glyphs.corner_top_left),
            look.glyph(|glyphs| glyphs.corner_top_right),
        )
    };
    let arrow = if down {
        look.glyph(|glyphs| glyphs.arrow_down)
    } else {
        look.glyph(|glyphs| glyphs.arrow_up)
    };
    let frame = look.role(|roles| roles.composer_frame);
    let quiet = look.role(|roles| roles.composer_rule);
    let mut tail: Vec<String> = Vec::new();
    if stashed {
        tail.push("stash".to_string());
    }
    if let Some(n) = hidden {
        tail.push(format!(
            "{arrow} {}",
            crate::text::count(n, "more line", "more lines")
        ));
    }
    // Each field of the tail stands on the rule with a blank at each side and one rule cell after
    // it, so it reads as a label on the edge and never meets the corner.
    let tail_width = |tail: &[String]| -> usize {
        tail.iter()
            .map(|field| UnicodeWidthStr::width(field.as_str()) + 3)
            .sum()
    };
    let name = title.map(|title| {
        let icon = look.glyph(|glyphs| glyphs.bot);
        if icon.is_empty() {
            format!(" {title} ")
        } else {
            format!(" {icon} {title} ")
        }
    });
    // The corners, the rule cell after the first one and at least one rule cell of fill.
    let fixed = 2 + usize::from(name.is_some()) + 1;
    let name_width = name.as_deref().map_or(0, UnicodeWidthStr::width);
    while !tail.is_empty() && fixed + name_width + tail_width(&tail) > width {
        tail.remove(0);
    }
    let mut spans = vec![Span::styled(left, frame)];
    let mut used = 1;
    if let Some(name) = name {
        spans.push(Span::styled(rule, frame));
        used += 1;
        let room = width.saturating_sub(used + 2 + tail_width(&tail));
        let cut = clip(&name, room, look.glyph(|glyphs| glyphs.ellipsis));
        used += UnicodeWidthStr::width(cut.as_str());
        spans.push(Span::styled(cut, look.role(|roles| roles.pane_title_focus)));
    }
    let fill = width.saturating_sub(used + tail_width(&tail) + 1);
    spans.push(Span::styled(rule.repeat(fill), frame));
    for field in tail {
        spans.push(Span::styled(format!(" {field} "), quiet));
        spans.push(Span::styled(rule, frame));
    }
    spans.push(Span::styled(right, frame));
    Line::from(spans)
}

/// One row inside the frame: the side and a blank, the row's own spans padded to the inner width,
/// then a blank and the far side, so the far side stands in the same column on every row.
fn framed_row(look: &Look, row: Line<'static>, width: usize) -> Line<'static> {
    let frame = look.role(|roles| roles.composer_frame);
    let side = look.glyph(|glyphs| glyphs.divider);
    let inner = width.saturating_sub(COMPOSER_FRAME_COLUMNS);
    let drawn: usize = row
        .spans
        .iter()
        .map(|span| UnicodeWidthStr::width(span.content.as_ref()))
        .sum();
    let mut spans = vec![Span::styled(format!("{side} "), frame)];
    // A row styled whole keeps that style on each of its spans, since the frame's sides are spans
    // of the same line and must not take it.
    let whole = row.style;
    spans.extend(
        row.spans
            .into_iter()
            .map(|span| Span::styled(span.content, whole.patch(span.style))),
    );
    spans.push(Span::raw(" ".repeat(inner.saturating_sub(drawn))));
    spans.push(Span::styled(format!(" {side}"), frame));
    Line::from(spans)
}

/// The composer and, in a tall body, the rounded frame around it.
pub fn chat_composer_block(
    state: &State,
    look: &Look,
    bot: &BotId,
    width: usize,
    framed: bool,
) -> Composer {
    let rows = chat_draft_rows(state);
    let drawn = chat_draft_drawn_rows(state);
    if !framed {
        let (lines, (caret_row, caret)) = chat_composer(state, look, width, false, &rows, drawn);
        return Composer {
            top: None,
            lines,
            caret_row,
            caret,
            bottom: None,
            status: None,
        };
    }
    let inner = width.saturating_sub(COMPOSER_FRAME_COLUMNS);
    let (lines, (caret_row, caret)) = chat_composer(state, look, inner, true, &rows, drawn);
    let name = printable(&crate::state::bot_name(state, &bot.0));
    let start = draft_start(state, &rows, drawn);
    let below = rows.len().saturating_sub(start).saturating_sub(drawn);
    Composer {
        top: Some(frame_edge(
            look,
            Some(&name),
            Some(start).filter(|n| *n > 0),
            !state.chat_view.stash.is_empty(),
            false,
            width,
        )),
        lines: lines
            .into_iter()
            .map(|line| framed_row(look, line, width))
            .collect(),
        caret_row,
        // The side and the blank after it stand before the row's own first cell.
        caret: caret + COMPOSER_FRAME_COLUMNS / 2,
        bottom: Some(frame_edge(
            look,
            None,
            Some(below).filter(|n| *n > 0),
            false,
            true,
            width,
        )),
        status: Some(crate::components::chat_status::status_line(
            state, look, width,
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

    /// The rows of a body tall enough to hold the rounded frame.
    const TALL_ROWS: u16 = 24;

    /// The rows of a body too short for the frame, so the composer draws its bare row.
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
        // A landed transcript read is what lets the chat pane keep a bot and frame its composer.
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

    /// A ten-line draft shows six rows inside the rounded frame, counts the four above them on the
    /// frame's top edge beside the bot's name, and stands every row between the frame's two sides.
    #[test]
    fn a_ten_line_draft_shows_six_rows_and_counts_the_four_above() {
        assert_eq!(crate::style::metrics::COMPOSER_MAX_ROWS, 6);
        let draft = (1..=10)
            .map(|n| format!("line {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let state = state_with(30, ChatMode::Typing, &draft);
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        assert_eq!(block.lines.len(), 6, "the rows the frame shows");
        let top = text(&drawn(block.top.expect("the top edge draws"), COLS));
        assert_eq!(
            top,
            format!("╭─ hello {} ↑ 4 more lines ─╮", "─".repeat(51)),
            "the top edge names the bot and counts the rows above"
        );
        let row = |at: usize| text(&drawn(block.lines[at].clone(), COLS));
        assert_eq!(row(0), format!("│ ❯ line 5{}│", " ".repeat(67)));
        assert_eq!(row(5), format!("│   line 10{}│", " ".repeat(66)));
        assert_eq!(
            text(&drawn(block.bottom.expect("the bottom edge draws"), COLS)),
            format!("╰{}╯", "─".repeat(76))
        );
        // The caret stands after the last row's text, past the side and the prompt's columns.
        assert_eq!((block.caret_row, block.caret), (5, 11));
    }

    /// A framed composer draws a rounded frame across the width with the bot's name after its top
    /// left corner, and one line between the frame's two sides.
    #[test]
    fn composer_frames_one_line_in_a_rounded_frame() {
        let state = state_with(TALL_ROWS, ChatMode::Main, "");
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        assert_eq!(
            text(&drawn(block.top.expect("the top edge draws"), COLS)),
            format!("╭─ hello {}╮", "─".repeat(68))
        );
        assert_eq!(
            text(&drawn(block.bottom.expect("the bottom edge draws"), COLS)),
            format!("╰{}╯", "─".repeat(76))
        );
        assert_eq!(block.lines.len(), 1);
        assert_eq!(
            text(&drawn(block.lines[0].clone(), COLS)),
            format!("│ ❯ Enter to type{}│", " ".repeat(60))
        );
        assert_eq!((block.caret_row, block.caret), (0, 4));
    }

    /// Under the Nerd Font the bot's icon stands in front of its name on the frame's top edge, and
    /// without the font the name stands alone.
    #[test]
    fn the_frame_names_the_bot_with_its_icon_under_the_nerd_font() {
        let state = state_with(TALL_ROWS, ChatMode::Main, "");
        let font = look().with_nerd_font(true);
        let block = chat_composer_block(&state, &font, &hello(), COLS.into(), true);
        let top = text(&drawn(block.top.expect("the top edge draws"), COLS));
        assert!(top.starts_with("╭─ \u{f06a9} hello ─"), "{top}");
    }

    /// At rest the one line between the rules is the muted hint in a single weight, so it never
    /// reads heavier than the frame around it.
    #[test]
    fn composer_hint_draws_at_rest_in_one_muted_weight() {
        let state = state_with(TALL_ROWS, ChatMode::Main, "");
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        let hint = look().role(|roles| roles.hint);
        let buffer = drawn(block.lines[0].clone(), COLS);
        // The frame's side and the blank after it take the row's first two cells.
        for column in 2..17u16 {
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
            format!("│ ❯   Message hello{}│", " ".repeat(58))
        );
        assert_eq!((block.caret_row, block.caret), (0, 4));
        let buffer = drawn(block.lines[0].clone(), COLS);
        let typing = look().role(|roles| roles.composer_rule_typing);
        let hint = look().role(|roles| roles.hint);
        assert_eq!(buffer[(2, 0)].modifier, typing.add_modifier, "the prompt");
        assert_eq!(buffer[(4, 0)].modifier, hint.add_modifier, "the caret cell");
        assert_eq!(
            buffer[(5, 0)].modifier,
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
        assert_eq!(
            text(&drawn(block.lines[0].clone(), COLS)),
            format!("│ ❯ zq7{}│", " ".repeat(70))
        );
        assert_eq!((block.caret_row, block.caret), (0, 7));
        let typing = look().role(|roles| roles.composer_rule_typing);
        let buffer = drawn(block.lines[0].clone(), COLS);
        assert_eq!(buffer[(2, 0)].modifier, typing.add_modifier, "the prompt");
        assert_eq!(
            buffer[(4, 0)].symbol(),
            "z",
            "the first character of the draft"
        );
    }

    /// A body too short for the frame draws the bare row, with no frame and no bot label, and the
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

    /// Each edge carries the count of draft rows it cannot show at its far end, the rows above the
    /// drawn ones on the top edge and the rows below them on the bottom one, and an edge too narrow
    /// for the count keeps the bot's name and drops the count.
    #[test]
    fn composer_edges_count_the_draft_rows_outside_the_window() {
        assert_eq!(
            text(&drawn(
                frame_edge(&look(), Some("hello"), Some(2), false, false, 40),
                40
            )),
            format!("╭─ hello {} ↑ 2 more lines ─╮", "─".repeat(13))
        );
        assert_eq!(
            text(&drawn(
                frame_edge(&look(), None, Some(1), false, true, 30),
                30
            )),
            format!("╰{} ↓ 1 more line ─╯", "─".repeat(12))
        );
        assert_eq!(
            text(&drawn(
                frame_edge(&look(), Some("hello"), Some(2), false, false, 20),
                20
            )),
            format!("╭─ hello {}╮", "─".repeat(10))
        );
    }

    /// A draft longer than the rows the composer draws leaves the rows it cannot show to the rules,
    /// the ones above the window to the top rule and the ones below it to the bottom one.
    #[test]
    fn composer_block_counts_a_long_draft_in_its_rules() {
        let mut state = state_with(TALL_ROWS, ChatMode::Typing, &long_draft());
        assert!(
            chat_draft_rows(&state).len() > 6,
            "the draft fits the rows the composer draws"
        );
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        let top = text(&drawn(block.top.expect("the top edge draws"), COLS));
        let bottom = text(&drawn(block.bottom.expect("the bottom edge draws"), COLS));
        assert!(top.contains('↑'), "the top rule counts no row: {top}");
        assert!(
            !bottom.contains('↓'),
            "the bottom rule counts a row: {bottom}"
        );

        state.chat_view.caret = 0;
        let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
        let top = text(&drawn(block.top.expect("the top edge draws"), COLS));
        let bottom = text(&drawn(block.bottom.expect("the bottom edge draws"), COLS));
        assert!(!top.contains('↑'), "the top rule counts a row: {top}");
        assert!(
            bottom.contains('↓'),
            "the bottom rule counts no row: {bottom}"
        );
    }

    /// The frame draws in the accent whether or not a draft is being written, so it holds still
    /// while the line inside it changes.
    #[test]
    fn composer_frame_holds_its_role_while_typing() {
        let frame = look().role(|roles| roles.composer_frame);
        for mode in [ChatMode::Main, ChatMode::Typing] {
            let state = state_with(TALL_ROWS, mode, "zq7");
            let block = chat_composer_block(&state, &look(), &hello(), COLS.into(), true);
            for line in [
                block.top.expect("the top edge draws"),
                block.bottom.expect("the bottom edge draws"),
                block.lines[0].clone(),
            ] {
                let buffer = drawn(line, COLS);
                assert_eq!(
                    Some(buffer[(0, 0)].fg),
                    frame.fg,
                    "the frame's ink in {mode:?}"
                );
                assert_eq!(
                    buffer[(0, 0)].modifier,
                    frame.add_modifier,
                    "the frame's weight in {mode:?}"
                );
            }
        }
    }
}
