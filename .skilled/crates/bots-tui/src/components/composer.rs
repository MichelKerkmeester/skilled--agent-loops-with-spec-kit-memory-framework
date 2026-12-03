// ───────────────────────────────────────────────────────────────────
// MODULE: Composer
// ───────────────────────────────────────────────────────────────────

//! The chat composer: the draft box under the transcript with its rule, prompt, hint and caret.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::components::pane_frame::Composer;
use crate::state::{
    chat_draft_drawn_rows, chat_draft_rows, chat_draft_width, draft_caret, wrap_draft, BotId,
    ChatMode, State,
};
use crate::style::look::Look;
use crate::text::{clip, printable, tail};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The dim hint an empty draft draws after the prompt, absent while a send is out because Enter
/// is unbound then.
fn chat_hint(state: &State, look: &Look) -> Option<Span<'static>> {
    if !state.chat_view.draft.is_empty() || state.chat_view.sending.is_some() {
        return None;
    }
    Some(Span::styled("Enter sends", look.role(|roles| roles.hint)))
}

/// The composer's rows and the row and column its caret sits at.
///
/// A framed composer draws the draft's rows around the caret, each row after the first starting
/// with two spaces so the prompt's own two columns stay clear. A bare composer draws one row, the
/// caret's, with the count of rows it does not draw. An empty draft in typing mode draws the hint
/// after the prompt, and the caret stays on the hint's first cell.
fn chat_composer(
    state: &State,
    look: &Look,
    bot: &BotId,
    width: usize,
    framed: bool,
    rows: &[String],
    drawn: usize,
) -> (Vec<Line<'static>>, (usize, usize)) {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let composer = look.role(|roles| roles.composer);
    let prompt = look.glyph(|glyphs| glyphs.composer_prompt);
    let prefix = if framed {
        format!("{prompt} ")
    } else {
        format!("[{}] {prompt} ", printable(&bot.0))
    };
    if state.chat_view.mode != ChatMode::Typing {
        let line = Line::styled(
            clip(&format!("{prefix}(Enter to type)"), width, ellipsis),
            composer,
        );
        let caret = line.width();
        return (vec![line], (0, caret));
    }
    let hint = chat_hint(state, look);
    if !framed {
        return chat_bare_composer(state, look, &prefix, width, hint);
    }
    let start = draft_start(state, rows, drawn);
    let mut lines: Vec<Line<'static>> = rows
        .iter()
        .enumerate()
        .skip(start)
        .take(drawn)
        .map(|(index, row)| {
            let lead = if index == 0 { prefix.as_str() } else { "  " };
            Line::styled(
                clip(&format!("{lead}{}", printable(row)), width, ellipsis),
                composer,
            )
        })
        .collect();
    let (caret_row, column) = draft_caret(
        &state.chat_view.draft,
        chat_draft_width(state),
        state.chat_view.caret,
    );
    // The caret is read before the hint joins the row, so it stays on the hint's first cell.
    let caret = (caret_row.saturating_sub(start), 2 + column);
    if let Some(hint) = hint {
        if let Some(first) = lines.first_mut() {
            let mut spans = std::mem::take(&mut first.spans);
            spans.push(hint);
            *first = clip_spans(spans, width, ellipsis).patch_style(composer);
        }
    }
    (lines, caret)
}

/// The first draft row the framed composer draws, so the caret's row is the last one the window
/// shows and the rows around it are left for the two rules' counts.
fn draft_start(state: &State, rows: &[String], drawn: usize) -> usize {
    let (caret_row, _) = draft_caret(
        &state.chat_view.draft,
        chat_draft_width(state),
        state.chat_view.caret,
    );
    (caret_row + 1)
        .saturating_sub(drawn)
        .min(rows.len().saturating_sub(drawn))
}

/// The bare composer row and its caret: the prompt, the draft row the caret sits on and the count
/// of rows it does not draw.
///
/// The count keeps the row's last four columns, so a draft that wraps is measured inside what is
/// left and a draft that fits draws as it always has.
fn chat_bare_composer(
    state: &State,
    look: &Look,
    prefix: &str,
    width: usize,
    hint: Option<Span<'static>>,
) -> (Vec<Line<'static>>, (usize, usize)) {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let composer = look.role(|roles| roles.composer);
    let lead = UnicodeWidthStr::width(prefix);
    let room = width.saturating_sub(lead);
    if wrap_draft(&state.chat_view.draft, room).len() <= 1 {
        let body = tail(&printable(&state.chat_view.draft), room);
        let (_, column) = draft_caret(&state.chat_view.draft, room, state.chat_view.caret);
        let caret = lead + column;
        let text = format!("{prefix}{body}");
        let line = match hint {
            Some(hint) => {
                clip_spans(vec![Span::raw(text), hint], width, ellipsis).patch_style(composer)
            }
            None => Line::styled(clip(&text, width, ellipsis), composer),
        };
        return (vec![line], (0, caret));
    }
    let room = room.saturating_sub(4).max(1);
    let kept = wrap_draft(&state.chat_view.draft, room);
    let hidden = kept.len().saturating_sub(1);
    let (caret_row, column) = draft_caret(&state.chat_view.draft, room, state.chat_view.caret);
    let drawn = kept
        .get(caret_row)
        .map_or(String::new(), |row| printable(row));
    let caret = lead + column;
    let mut text = format!("{prefix}{drawn}");
    let field = format!("+{hidden}");
    let field_width = UnicodeWidthStr::width(field.as_str());
    let used = UnicodeWidthStr::width(text.as_str());
    let pad_to = width.saturating_sub(4);
    if used < pad_to {
        text.push_str(&" ".repeat(pad_to - used));
    }
    if field_width < 4 {
        text.push_str(&" ".repeat(4 - field_width));
    }
    text.push_str(&field);
    (
        vec![Line::styled(clip(&text, width, ellipsis), composer)],
        (0, caret),
    )
}

/// One full-width rule, titled with the bot id on the composer's top rule and ending with the
/// count of draft rows the composer does not draw, above it on the top rule and below it on the
/// bottom one.
fn chat_rule(
    look: &Look,
    title: Option<&str>,
    hidden: Option<usize>,
    down: bool,
    width: usize,
    style: Style,
) -> Line<'static> {
    let glyph = look.glyph(|glyphs| glyphs.rule);
    let mut text = String::new();
    if let Some(title) = title {
        text.push_str(glyph);
        text.push_str(glyph);
        text.push(' ');
        text.push_str(title);
        text.push(' ');
    }
    let arrow = if down {
        look.glyph(|glyphs| glyphs.arrow_down)
    } else {
        look.glyph(|glyphs| glyphs.arrow_up)
    };
    let tail = match hidden {
        Some(n) => format!(" {arrow}{n} {glyph}"),
        None => String::new(),
    };
    let used = UnicodeWidthStr::width(text.as_str()) + UnicodeWidthStr::width(tail.as_str());
    text.push_str(&glyph.repeat(width.saturating_sub(used)));
    text.push_str(&tail);
    Line::styled(
        clip(&text, width, look.glyph(|glyphs| glyphs.ellipsis)),
        style,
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
    let style = if state.chat_view.mode == ChatMode::Typing {
        look.role(|roles| roles.composer_rule_typing)
    } else {
        look.role(|roles| roles.composer_rule)
    };
    let rows = chat_draft_rows(state);
    let drawn = chat_draft_drawn_rows(state);
    let (lines, (caret_row, caret)) = chat_composer(state, look, bot, width, framed, &rows, drawn);
    if !framed {
        return Composer {
            top: None,
            lines,
            caret_row,
            caret,
            bottom: None,
        };
    }
    let name = printable(&bot.0);
    let start = draft_start(state, &rows, drawn);
    let below = rows.len().saturating_sub(start).saturating_sub(drawn);
    Composer {
        top: Some(chat_rule(
            look,
            Some(&name),
            Some(start).filter(|n| *n > 0),
            false,
            width,
            style,
        )),
        lines,
        caret_row,
        caret,
        bottom: Some(chat_rule(
            look,
            None,
            Some(below).filter(|n| *n > 0),
            true,
            width,
            style,
        )),
    }
}
