// ───────────────────────────────────────────────────────────────────
// MODULE: Composer
// ───────────────────────────────────────────────────────────────────

//! The chat composer: the draft box under the transcript with its rule, prompt, hint and caret.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::components::pane_frame::Composer;
use crate::state::{
    chat_draft_drawn_rows, chat_draft_rows, chat_draft_width, draft_caret, wrap_draft, BotId,
    ChatMode, State,
};
use crate::text::{clip, printable, tail};
use crate::theme::Theme;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The dim hint an empty draft draws after the prompt, absent while a send is out because Enter
/// is unbound then.
fn chat_hint(state: &State, theme: &Theme) -> Option<Span<'static>> {
    if !state.chat_view.draft.is_empty() || state.chat_view.sending.is_some() {
        return None;
    }
    Some(Span::styled(
        "Enter sends",
        Style::default().fg(theme.colors().dim),
    ))
}

/// The composer's rows and the row and column its caret sits at.
///
/// A framed composer draws the draft's rows around the caret, each row after the first starting
/// with two spaces so the prompt's own two columns stay clear. A bare composer draws one row, the
/// caret's, with the count of rows it does not draw. An empty draft in typing mode draws the hint
/// after the prompt, and the caret stays on the hint's first cell.
fn chat_composer(
    state: &State,
    theme: &Theme,
    bot: &BotId,
    width: usize,
    framed: bool,
    rows: &[String],
    drawn: usize,
) -> (Vec<Line<'static>>, (usize, usize)) {
    let ascii = theme.ascii;
    let prefix = if framed {
        "> ".to_string()
    } else {
        format!("[{}] > ", printable(&bot.0))
    };
    if state.chat_view.mode != ChatMode::Typing {
        let line = Line::from(clip(&format!("{prefix}(Enter to type)"), width, ascii));
        let caret = line.width();
        return (vec![line], (0, caret));
    }
    let hint = chat_hint(state, theme);
    if !framed {
        return chat_bare_composer(state, theme, &prefix, width, hint);
    }
    let start = draft_start(state, rows, drawn);
    let mut lines: Vec<Line<'static>> = rows
        .iter()
        .enumerate()
        .skip(start)
        .take(drawn)
        .map(|(index, row)| {
            let lead = if index == 0 { "> " } else { "  " };
            Line::from(clip(&format!("{lead}{}", printable(row)), width, ascii))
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
            *first = clip_spans(spans, width, ascii);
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
    theme: &Theme,
    prefix: &str,
    width: usize,
    hint: Option<Span<'static>>,
) -> (Vec<Line<'static>>, (usize, usize)) {
    let ascii = theme.ascii;
    let lead = UnicodeWidthStr::width(prefix);
    let room = width.saturating_sub(lead);
    if wrap_draft(&state.chat_view.draft, room).len() <= 1 {
        let body = tail(&printable(&state.chat_view.draft), room);
        let (_, column) = draft_caret(&state.chat_view.draft, room, state.chat_view.caret);
        let caret = lead + column;
        let text = format!("{prefix}{body}");
        let line = match hint {
            Some(hint) => clip_spans(vec![Span::raw(text), hint], width, ascii),
            None => Line::from(clip(&text, width, ascii)),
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
    (vec![Line::from(clip(&text, width, ascii))], (0, caret))
}

/// One full-width rule, titled with the bot id on the composer's top rule and ending with the
/// count of draft rows the composer does not draw, above it on the top rule and below it on the
/// bottom one.
fn chat_rule(
    theme: &Theme,
    title: Option<&str>,
    hidden: Option<usize>,
    down: bool,
    width: usize,
    color: Color,
) -> Line<'static> {
    let glyph = theme.rule();
    let mut text = String::new();
    if let Some(title) = title {
        text.push_str(glyph);
        text.push_str(glyph);
        text.push(' ');
        text.push_str(title);
        text.push(' ');
    }
    let (up_glyph, down_glyph) = if theme.ascii {
        ("^", "v")
    } else {
        ("\u{2191}", "\u{2193}")
    };
    let arrow = if down { down_glyph } else { up_glyph };
    let tail = match hidden {
        Some(n) => format!(" {arrow}{n} {glyph}"),
        None => String::new(),
    };
    let used = UnicodeWidthStr::width(text.as_str()) + UnicodeWidthStr::width(tail.as_str());
    text.push_str(&glyph.repeat(width.saturating_sub(used)));
    text.push_str(&tail);
    Line::from(Span::styled(
        clip(&text, width, theme.ascii),
        Style::default().fg(color),
    ))
}

/// The composer and, in a tall body, the two rules that frame it.
pub fn chat_composer_block(
    state: &State,
    theme: &Theme,
    bot: &BotId,
    width: usize,
    framed: bool,
) -> Composer {
    let colors = theme.colors();
    let color = if state.chat_view.mode == ChatMode::Typing {
        colors.accent
    } else {
        colors.dim
    };
    let rows = chat_draft_rows(state);
    let drawn = chat_draft_drawn_rows(state);
    let (lines, (caret_row, caret)) = chat_composer(state, theme, bot, width, framed, &rows, drawn);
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
            theme,
            Some(&name),
            Some(start).filter(|n| *n > 0),
            false,
            width,
            color,
        )),
        lines,
        caret_row,
        caret,
        bottom: Some(chat_rule(
            theme,
            None,
            Some(below).filter(|n| *n > 0),
            true,
            width,
            color,
        )),
    }
}
