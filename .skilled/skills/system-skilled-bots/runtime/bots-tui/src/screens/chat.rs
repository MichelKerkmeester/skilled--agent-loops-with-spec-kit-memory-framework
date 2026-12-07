// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Screen
// ───────────────────────────────────────────────────────────────────

//! Draws the chat pane: its title, the transcript window and the composer.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::components::clip_spans;
use crate::components::composer::{chat_composer_block, draft_start};
use crate::components::empty_state::{note_line, CHAT_ERROR_NOTE};
use crate::components::pane_frame::{list_rect, row_at, Body, Composer};
use crate::components::pane_title::chat_title;
use crate::components::picker_row::{chat_picker_lines, chat_picker_row_title, picker_window};
use crate::components::scroll_marker;
use crate::components::turn;
use crate::components::welcome::{form_for_no_bot, welcome_rows, Form, Target};
use crate::components::working_line;
use crate::ids::{BotId, Tab};
use crate::layout::chat::{
    chat_ask_item, chat_composer_framed, chat_draft_drawn_rows, chat_draft_rows, chat_draft_width,
    chat_failed_turn, chat_file_list_rows, chat_held_step, chat_max_scroll, chat_notice,
    chat_notice_row, chat_search_line, chat_transcript_rows, chat_window, chat_window_rows,
    file_list_window, rename_line, viewer_lines, viewer_max, viewer_rows, viewer_width, ChatLine,
};
use crate::layout::pane::{geometry, PaneKind};
use crate::state::{
    chat_held, chat_held_step_words, chat_queued_line, file_list_matches, notice_key_label,
    picker_rows, refusal_of, refusal_words, ChatMode, NoticeKey, PaneState, PickerRow, State,
};
use crate::style::look::Look;
use crate::text::draft::{draft_caret, draft_index_at};
use crate::text::{clip, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The note a stale transcript draws under its messages.
const STALE_NOTE: &str = "  Messages from the last successful read stay on screen.";

/// The columns from which a transcript starts at the top of its pane, read beside `TOP_ROWS` so a
/// wide body reads from the top where a narrow one keeps its newest rows above the composer.
const TOP_COLS: u16 = 80;

/// The body rows from which a transcript starts at the top of its pane, past the 20 a classic
/// 80x24 terminal holds, so that frame keeps its newest rows above the composer.
const TOP_ROWS: usize = 22;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One transcript line, styled by the message it belongs to.
fn chat_line(
    state: &State,
    look: &Look,
    line: &ChatLine,
    bot: &BotId,
    width: usize,
) -> Line<'static> {
    match line {
        ChatLine::Earlier(n, lines) => {
            // The newest operator line among the messages wholly above the window. A turn the
            // window cut in half is on screen, so it names nothing.
            let above = state.chat.rows.messages[..(*n).min(state.chat.rows.messages.len())]
                .iter()
                .rev()
                .find(|message| matches!(message.role, crate::model::Role::Human))
                .map(|message| message.text.as_str());
            scroll_marker::earlier_line_naming(*lines, above, width, look)
        }
        ChatLine::EarlierLines(lines) => scroll_marker::earlier_lines_line(*lines, width, look),
        ChatLine::Newer(n) => scroll_marker::newer_line(*n, width, look),
        ChatLine::Below(n) => scroll_marker::below_line(*n, width, look),
        ChatLine::Text(text) => turn::text_line(state, look, text, width),
        ChatLine::Meta(index) => turn::meta_line(state, look, *index, width),
        ChatLine::Working => working_line::line(state, look, bot, width),
        ChatLine::FailedText(text) => turn::failed_text_line(text, look, width),
        ChatLine::FailedNote => match chat_failed_turn(state) {
            Some(failed) => turn::failed_note_line(&failed.reason, look, width),
            None => Line::from(""),
        },
        ChatLine::StaleNote => note_line(look, STALE_NOTE, width),
        ChatLine::Blank => Line::from(""),
    }
}

/// Whether the transcript starts at the top of its pane rather than above the composer.
///
/// A wide and tall body reads from the top like a page, which is the shape a reader of a
/// conversation on a desktop already knows, and its window scrolls once the turns outgrow it. A
/// narrow or short body keeps its newest rows above the composer, so a reply lands where a phone
/// reader is looking instead of below the fold.
fn from_the_top(state: &State) -> bool {
    state.size.cols >= TOP_COLS && state.body_rows() >= TOP_ROWS
}

/// The first open ask of the chat's bot, folded onto the row above the composer's rule: the
/// needs-you mark, the question the bot waits on and the key that reaches it.
///
/// The question takes the row's own ink and the key the muted one, so the one thing the row asks
/// the reader to do stands apart from the item it names.
fn chat_ask(state: &State, look: &Look, bot: &BotId, width: usize) -> Option<Line<'static>> {
    let item = chat_ask_item(state)?;
    let mark = look.glyph(|glyphs| glyphs.needs_you);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let arrow = look.glyph(|glyphs| glyphs.arrow_to);
    clip_spans(
        vec![
            Span::styled(format!("{mark} "), look.role(|roles| roles.mark_needs_you)),
            Span::styled(
                format!(
                    "{} asks: {}",
                    printable(&crate::state::bot_name(state, &bot.0)),
                    printable(&item.question)
                ),
                look.role(|roles| roles.row),
            ),
            Span::styled(
                format!(" {separator} {} {arrow} inbox", crate::keys::inbox_key()),
                look.role(|roles| roles.hint),
            ),
        ],
        width,
        look.glyph(|glyphs| glyphs.ellipsis),
    )
    .into()
}

/// The empty rows above the transcript's lines, out of the rows its window draws in and the lines
/// the window holds.
///
/// A transcript that reads from the top and fits its window whole starts on the window's first row,
/// so its air stands under its lines and the page ends where its text does. One that cannot fit,
/// because the window dropped whole turns, keeps the air above its lines instead, so its last line
/// stands on the window's last row. A body that keeps its newest turn above the composer keeps the
/// air above the lines at every length. A scrolled window fills every row it has, so it asks for no
/// air at all and its lines start on the window's first row.
fn transcript_pad(state: &State, rows: usize, drawn: usize) -> usize {
    if from_the_top(state) && chat_max_scroll(state) == 0 {
        return 0;
    }
    rows.saturating_sub(drawn)
}

/// The transcript's lines, filled out to the rows its window draws in.
///
/// The air stands under the lines of a transcript that fits its window whole and reads from the
/// top, and above them once the window drops turns the conversation cannot fit, so the anchor
/// decides where the air stands while the composer stays where the body puts it either way.
fn transcript_lines(
    state: &State,
    look: &Look,
    bot: &BotId,
    width: usize,
    rows: usize,
) -> Vec<Line<'static>> {
    let window = chat_window(state, width, rows);
    // The transcript reads plain on the page: no exchange stands on a sheet of its own.
    let lines: Vec<Line<'static>> = window
        .iter()
        .map(|line| chat_line(state, look, line, bot, width))
        .collect();
    let mut padded = vec![Line::from(""); transcript_pad(state, rows, lines.len())];
    padded.extend(lines);
    padded.resize(rows, Line::from(""));
    padded
}

/// The picker row drawn at one screen cell of the body, so a click picks the row under it.
pub fn picker_row_at(
    state: &State,
    look: &Look,
    area: Rect,
    column: u16,
    row: u16,
) -> Option<PickerRow> {
    if state.chat_view.mode != ChatMode::Picking {
        return None;
    }
    let (body, _) = chat_pane(state, look, area);
    let kind = if state.sidebar() {
        PaneKind::SidebarPage
    } else {
        PaneKind::Chat
    };
    let rows = picker_rows(state);
    let (_, start, end) = picker_window(state, geometry(area, kind).visible);
    let keys: Vec<Option<PickerRow>> = rows
        .get(start..end)
        .unwrap_or_default()
        .iter()
        .cloned()
        .map(Some)
        .collect();
    row_at(area, &body, &keys, column, row)
}

/// Which end of the transcript a click on one cell jumps to: `Some(true)` on the earlier marker,
/// `Some(false)` on the newer one, absent on every other cell.
pub fn marker_at(state: &State, look: &Look, area: Rect, column: u16, row: u16) -> Option<bool> {
    if state.chat_view.mode == ChatMode::Picking || state.chat_view.bot.is_none() {
        return None;
    }
    let (body, _) = chat_pane(state, look, area);
    let kind = if state.sidebar() {
        PaneKind::SidebarPage
    } else {
        PaneKind::Chat
    };
    let width = geometry(area, kind).width;
    let rows = chat_window_rows(state);
    let window = chat_window(state, width, rows);
    let pad = transcript_pad(state, rows, window.len());
    let mut keys: Vec<Option<bool>> = vec![None; body.lines.len()];
    for (at, line) in window.iter().enumerate() {
        let end = match line {
            // The marker that stands under part of the first message still has lines above it to
            // page up to, while the blank row at the top of the conversation carries no key at all.
            ChatLine::Earlier(..) | ChatLine::EarlierLines(_) => true,
            ChatLine::Newer(_) => false,
            _ => continue,
        };
        if let Some(slot) = keys.get_mut(pad + at) {
            *slot = Some(end);
        }
    }
    row_at(area, &body, &keys, column, row)
}

/// The welcome block's form while the chosen bot's conversation holds no turn: loading, refused or
/// ready. Absent once a turn is there or a send is out, so the block never covers a turn.
fn welcome_form(state: &State) -> Option<Form> {
    let bot = state.chat_view.bot.as_ref()?;
    if state.chat_view.mode == ChatMode::Picking {
        return None;
    }
    // A held composer takes no line, so an empty conversation gives the refusal's step instead of
    // the send line.
    if chat_held(state).is_some() && state.chat.rows.messages.is_empty() {
        let step = chat_held_step_words(state).unwrap_or(CHAT_ERROR_NOTE);
        return Some(Form::Refused(vec![step.to_string()]));
    }
    match state.chat.pane_state() {
        PaneState::Loading => Some(Form::Loading(bot.0.clone())),
        PaneState::Error => {
            let first = state
                .chat
                .error
                .as_deref()
                .and_then(|line| line.lines().next())
                .unwrap_or_default();
            // The failure itself is said once, on the notice row or the status row, so the block
            // gives the next step in its place.
            let lines = match refusal_of(first) {
                Some((reason, detail)) => vec![refusal_words(&reason, &detail)
                    .1
                    .unwrap_or(CHAT_ERROR_NOTE)
                    .to_string()],
                None => vec![CHAT_ERROR_NOTE.to_string()],
            };
            Some(Form::Refused(lines))
        }
        _ if state.chat.rows.messages.is_empty()
            && state.chat_view.sending_to_chosen().is_none() =>
        {
            Some(Form::Ready(bot.0.clone()))
        }
        _ => None,
    }
}

/// The welcome block's click target at one screen cell, absent on every other cell.
pub fn welcome_at(state: &State, look: &Look, area: Rect, column: u16, row: u16) -> Option<Target> {
    if state.chat_view.mode == ChatMode::Picking {
        return None;
    }
    let (form, rows, head) = match state.chat_view.bot.as_ref() {
        Some(_) => (welcome_form(state)?, chat_transcript_rows(state), 0),
        None => {
            let kind = if state.sidebar() {
                PaneKind::SidebarPage
            } else {
                PaneKind::Chat
            };
            (form_for_no_bot(state), geometry(area, kind).visible, 0)
        }
    };
    let (body, _) = chat_pane(state, look, area);
    let kind = body.kind;
    let width = geometry(area, kind).width;
    let mut keys: Vec<Option<Vec<(usize, usize, Target)>>> = vec![None; body.lines.len()];
    for (at, (_, targets)) in welcome_rows(state, look, &form, width, rows)
        .into_iter()
        .enumerate()
    {
        if let Some(slot) = keys.get_mut(head + at) {
            *slot = Some(targets);
        }
    }
    let targets = row_at(area, &body, &keys, column, row)?;
    let list = list_rect(area, kind, !body.title.spans.is_empty());
    let cell = usize::from(column.checked_sub(list.x)?);
    targets
        .into_iter()
        .find(|(start, end, _)| cell >= *start && cell < *end)
        .map(|(_, _, target)| target)
}

/// The cells a notice's key label takes on its row, and the key it runs.
type KeyCells = (usize, usize, NoticeKey);

/// The notice row: the failure's mark, its first line clipped to leave room, then the key that
/// acts on it, with the column range that key's label takes.
fn notice_line(
    state: &State,
    look: &Look,
    width: usize,
) -> Option<(Line<'static>, Option<KeyCells>)> {
    if !chat_notice_row(state) {
        return None;
    }
    let (line, key) = chat_notice(state)?;
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let label = key.map(|key| (notice_key_label(state, key), key));
    let tail = label.map_or(0, |(label, _)| label.len() + 3 + separator.chars().count());
    let first = line.text.lines().next().unwrap_or_default();
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut used = 0;
    if key.is_some() {
        let mark = look.glyph(|glyphs| glyphs.failed);
        spans.push(Span::styled(
            format!("{mark} "),
            look.role(|roles| roles.mark_failed),
        ));
        used += mark.chars().count() + 1;
    }
    let text = clip(
        &printable(first),
        width.saturating_sub(used + tail),
        ellipsis,
    );
    used += unicode_width::UnicodeWidthStr::width(text.as_str());
    // A failure the row marks reads in the error role, so the send that did not go out stands
    // apart from the transcript above it, while a notice that reports no failure stays plain.
    let reason = if key.is_some() {
        look.role(|roles| roles.turn_failed)
    } else {
        look.role(|roles| roles.status_failed)
    };
    spans.push(Span::styled(text, reason));
    let mut range = None;
    if let Some((label, key)) = label {
        spans.push(Span::styled(
            format!(" {separator} "),
            look.role(|roles| roles.row_meta),
        ));
        let start = used + 2 + separator.chars().count();
        spans.push(Span::styled(label, look.role(|roles| roles.row)));
        range = Some((start, start + label.len(), key));
    }
    Some((Line::from(spans), range))
}

/// The key a click on the notice row's key label runs, absent on every other cell.
pub fn notice_at(
    state: &State,
    look: &Look,
    area: Rect,
    column: u16,
    row: u16,
) -> Option<NoticeKey> {
    let (body, _) = chat_pane(state, look, area);
    let width = geometry(area, body.kind).width;
    let (_, range) = notice_line(state, look, width)?;
    let (start, end, key) = range?;
    let mut keys: Vec<Option<()>> = vec![None; body.lines.len()];
    let at = body.lines.len().checked_sub(1 + rows_below_notice(state))?;
    *keys.get_mut(at)? = Some(());
    row_at(area, &body, &keys, column, row)?;
    let list = list_rect(area, body.kind, !body.title.spans.is_empty());
    let cell = usize::from(column.checked_sub(list.x)?);
    (cell >= start && cell < end).then_some(key)
}

/// The rows the pane draws between the notice row and the composer: the held step, the search
/// line and the queued line, in that order.
fn rows_below_notice(state: &State) -> usize {
    usize::from(chat_held_step(state).is_some())
        + usize::from(chat_search_line(state).is_some())
        + usize::from(chat_queued_line(state).is_some())
        + chat_file_list_rows(state)
}

/// The open file list's rows, directly above the composer: a window of the matching files around
/// the highlighted one, or a row that says the list is being read or found no file, then the
/// list's keys. The highlighted path takes the selected-row role, and a path is drawn as text.
fn file_list_lines(state: &State, look: &Look, width: usize) -> Vec<Line<'static>> {
    let Some(list) = state.file_list.as_ref() else {
        return Vec::new();
    };
    if chat_file_list_rows(state) == 0 {
        return Vec::new();
    }
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let matches = file_list_matches(state);
    let mut lines = Vec::new();
    if list.files.is_none() {
        lines.push(note_line(
            look,
            &format!("  listing files{ellipsis}"),
            width,
        ));
    } else if matches.is_empty() {
        lines.push(note_line(look, "  no files", width));
    } else {
        let window = file_list_window(state);
        let first = list.selected.saturating_sub(window - 1);
        for (index, path) in matches.iter().enumerate().skip(first).take(window) {
            let chosen = index == list.selected;
            let mark = if chosen {
                look.glyph(|glyphs| glyphs.focus_mark)
            } else {
                " "
            };
            let role = if chosen {
                look.role(|roles| roles.row_selected)
            } else {
                look.role(|roles| roles.row)
            };
            lines.push(Line::styled(
                clip(&format!("  {mark} {}", printable(path)), width, ellipsis),
                role,
            ));
        }
    }
    let up = look.glyph(|glyphs| glyphs.arrow_up);
    let down = look.glyph(|glyphs| glyphs.arrow_down);
    lines.push(Line::styled(
        clip(
            &format!("  {up}{down} move {separator} Enter insert {separator} Esc close"),
            width,
            ellipsis,
        ),
        look.role(|roles| roles.hint),
    ));
    lines
}

/// The queued line, on the row directly above the composer: the line as typed, in the muted ink,
/// so it reads as waiting rather than sent.
fn queued_row(state: &State, look: &Look, width: usize) -> Option<Line<'static>> {
    let queued = chat_queued_line(state)?;
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let first = queued.text.lines().next().unwrap_or_default();
    let more = if queued.text.lines().nth(1).is_some() {
        format!(" {ellipsis}")
    } else {
        String::new()
    };
    Some(Line::styled(
        clip(
            &format!("  queued {separator} {}{more}", printable(first)),
            width,
            ellipsis,
        ),
        look.role(|roles| roles.row_meta),
    ))
}

/// Whether a click lands on the queued line's row.
pub fn queued_at(state: &State, look: &Look, area: Rect, column: u16, row: u16) -> bool {
    chat_queued_line(state).is_some() && {
        let (body, _) = chat_pane(state, look, area);
        let mut keys: Vec<Option<()>> = vec![None; body.lines.len()];
        // The file list, when open, draws under the queued line.
        let at = body.lines.len().checked_sub(1 + chat_file_list_rows(state));
        if let Some(slot) = at.and_then(|at| keys.get_mut(at)) {
            *slot = Some(());
        }
        row_at(area, &body, &keys, column, row).is_some()
    }
}

/// The draft index a click on one composer cell puts the caret at, absent off the composer's own
/// draft rows. The rows are found as the pane paints them: the last row of the body, less the
/// bottom rule, holds the composer's last row, and each row shows the draft row its scroll reached.
pub fn composer_index_at(
    state: &State,
    look: &Look,
    area: Rect,
    column: u16,
    row: u16,
) -> Option<usize> {
    let (body, composer) = chat_pane(state, look, area);
    let composer = composer?;
    // The composer stands at the foot of the text inside the pane's rule, not of the whole pane.
    let g = geometry(area, body.kind);
    let text = g.list;
    let under = composer.rows_under();
    let framed =
        composer.top.is_some() && usize::from(text.height) >= composer.lines.len() + 1 + under;
    let under = if framed { under } else { 0 };
    let height = composer
        .lines
        .len()
        .clamp(1, usize::from(text.height).max(1));
    let last = text
        .y
        .checked_add(text.height)?
        .checked_sub(1 + u16::try_from(under).ok()?)?;
    let first = last.checked_sub(u16::try_from(height - 1).ok()?)?;
    if row < first || row > last {
        return None;
    }
    if column < g.list.x || column >= g.list.right() {
        return None;
    }
    let draft = &state.chat_view.draft;
    let width = chat_draft_width(state);
    let rows = chat_draft_rows(state);
    let start = if framed {
        draft_start(state, &rows, chat_draft_drawn_rows(state))
    } else {
        draft_caret(draft, width, state.chat_view.caret).0
    };
    // The prompt and its space take the row's first two cells, after the frame's side and the
    // blank inside it where the input draws its frame.
    let lead = if framed {
        2 + crate::layout::chat::COMPOSER_FRAME_COLUMNS / 2
    } else {
        2
    };
    let cell = usize::from(column - g.list.x).saturating_sub(lead);
    let at = start + usize::from(row - first);
    Some(draft_index_at(draft, width, at, cell))
}

/// Builds the chat pane's body for whichever state its remote derives, with the composer's rows.
/// What each drawn transcript row holds, by screen row, so a copy and a link read the message's
/// own text: a text row names the column its text starts on and how it joins the row above, and a
/// facts line or a marker, which a copy leaves out, holds `None`. Empty off a conversation.
pub fn transcript_rows(
    state: &State,
    look: &Look,
    area: Rect,
) -> Vec<(u16, Option<(u16, crate::text::markdown::Join)>)> {
    if state.chat_view.mode == ChatMode::Picking || state.chat_view.bot.is_none() {
        return Vec::new();
    }
    if welcome_form(state).is_some() {
        return Vec::new();
    }
    let (body, _) = chat_pane(state, look, area);
    let kind = if state.sidebar() {
        PaneKind::SidebarPage
    } else {
        PaneKind::Chat
    };
    let list = list_rect(area, kind, !body.title.spans.is_empty());
    let width = geometry(area, kind).width;
    let rows = chat_window_rows(state);
    let window = chat_window(state, width, rows);
    let pad = transcript_pad(state, rows, window.len());
    let from = list.x.saturating_add(2);
    window
        .iter()
        .enumerate()
        .filter_map(|(at, line)| {
            let kind = match line {
                ChatLine::Text(text) => Some((from, text.join)),
                ChatLine::Meta(_)
                | ChatLine::Earlier(..)
                | ChatLine::EarlierLines(_)
                | ChatLine::Newer(_)
                | ChatLine::Below(_) => None,
                _ => return None,
            };
            let y = list.y.checked_add(u16::try_from(pad + at).ok()?)?;
            (y < list.bottom()).then_some((y, kind))
        })
        .collect()
}

/// The full-screen viewer's lines: the whole transcript from its first drawn line, as many as its
/// rows hold, each styled as the pane styles it.
pub fn viewer_body(state: &State, look: &Look) -> Vec<Line<'static>> {
    let Some(bot) = state.chat_view.bot.as_ref() else {
        return Vec::new();
    };
    let width = viewer_width(state);
    let lines = viewer_lines(state);
    let top = state.viewer.unwrap_or(0).min(viewer_max(state));
    lines
        .iter()
        .skip(top)
        .take(viewer_rows(state))
        .map(|line| chat_line(state, look, line, bot, width))
        .collect()
}

pub fn chat_pane(state: &State, look: &Look, area: Rect) -> (Body, Option<Composer>) {
    // The chat holds one column at every width, so beside the bots sidebar it starts at the pane's
    // own first column, where the blank column and the divider in front of the pane are the margin
    // the other bodies keep.
    let kind = if state.sidebar() {
        PaneKind::SidebarPage
    } else {
        PaneKind::Chat
    };
    let g = geometry(area, kind);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let bot = state.chat_view.bot.as_ref();
    let mode = state.chat_view.mode;
    let pane = state.chat.pane_state();
    let framed = chat_composer_framed(state);
    // The transcript's own rows, which the caption, the composer and the ask have already left.
    let rows = chat_transcript_rows(state);
    // A body of one row gives its only row to the picker's highlighted bot, so the bot Enter picks
    // is the bot on screen.
    let title = if mode != ChatMode::Picking {
        // The caption names the conversation on the pane's top rule, which costs no row, because
        // the tab bar already says which screen this is.
        match bot {
            Some(bot) => Line::from(chat_title(state, Some(bot), pane, ellipsis, look)),
            None => Line::default(),
        }
    } else if area.height == 1 {
        chat_picker_row_title(state, look, g.width)
    } else {
        Line::from(clip(
            &chat_title(state, bot, pane, ellipsis, look),
            g.width,
            ellipsis,
        ))
    };
    let head = 0;
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut composer: Option<Composer> = None;
    if mode == ChatMode::Picking {
        lines.extend(chat_picker_lines(state, look, g.width, g.visible));
    } else if let Some(bot) = bot {
        match pane {
            _ if welcome_form(state).is_some() => {
                if let Some(form) = welcome_form(state) {
                    lines.extend(
                        welcome_rows(state, look, &form, g.width, rows)
                            .into_iter()
                            .map(|(line, _)| line),
                    );
                }
                composer = Some(chat_composer_block(state, look, bot, g.width, framed));
            }
            _ => {
                lines.extend(transcript_lines(
                    state,
                    look,
                    bot,
                    g.width,
                    chat_window_rows(state),
                ));
                composer = Some(chat_composer_block(state, look, bot, g.width, framed));
            }
        }
        // Every state that keeps a composer ends on the same rows, so the rule above it and the ask
        // in front of that rule never move when the conversation under them changes.
        if composer.is_some() {
            lines.resize(head + rows, Line::from(""));
            if let Some(ask) = chat_ask(state, look, bot, g.width) {
                lines.push(ask);
            }
            if let Some(notice) = notice_line(state, look, g.width) {
                lines.push(notice.0);
            }
            if let Some(step) = chat_held_step(state) {
                lines.push(note_line(look, &format!("  {step}"), g.width));
            }
            if let Some(prompt) = state
                .rename
                .as_ref()
                .filter(|_| state.active_tab == Tab::Chat)
            {
                lines.push(Line::styled(
                    clip(&rename_line(&prompt.text, g.width), g.width, ellipsis),
                    look.role(|roles| roles.hint),
                ));
            } else if let Some(search) = chat_search_line(state) {
                lines.push(Line::styled(
                    clip(&format!("  {search}"), g.width, ellipsis),
                    look.role(|roles| roles.hint),
                ));
            }
            if let Some(queued) = queued_row(state, look, g.width) {
                lines.push(queued);
            }
            lines.extend(file_list_lines(state, look, g.width));
        }
    } else {
        let form = form_for_no_bot(state);
        lines.extend(
            welcome_rows(state, look, &form, g.width, g.visible)
                .into_iter()
                .map(|(line, _)| line),
        );
    }

    (
        Body {
            title,
            lines,
            // A transcript is one column of turns, so the chat draws no detail column beside it.
            detail: Vec::new(),
            kind,
        },
        composer,
    )
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ids::{ItemId, Tab};
    use crate::layout::frame::body_rect;
    use crate::model::{InboxItem, ItemState, Message, Role, StatusPayload, StatusRow, Transcript};
    use crate::state::{Remote, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The instant the fixture reads at, which every turn of it was written at.
    const NOW: &str = "2026-11-25T21:14:04.000Z";

    /// A look over the sheet at the colour tier a terminal with colour draws at.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C256, false, false)
    }

    /// The words of one drawn line, as the pane draws them.
    fn words(line: &Line<'static>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// The words of every line the body holds, so a case reads the pane it drew.
    fn rows(body: &Body) -> Vec<String> {
        body.lines.iter().map(words).collect()
    }

    /// The body one frame's pane draws, which is the half a case reads its rows and its title from.
    fn pane(state: &State, look: &Look, area: Rect) -> Body {
        chat_pane(state, look, area).0
    }

    /// The bot the pane draws.
    fn hello() -> BotId {
        BotId("hello".to_string())
    }

    /// A status read naming four bots, so a body at the sidebar's width draws the column of bots.
    fn bots() -> StatusPayload {
        StatusPayload {
            rows: ["archive", "digest", "hello", "nightly-report"]
                .iter()
                .map(|id| StatusRow {
                    kind: "bot".to_string(),
                    bot_id: (*id).to_string(),
                    ..StatusRow::default()
                })
                .collect(),
            ..StatusPayload::default()
        }
    }

    /// One message of the fixture transcript.
    fn message(role: Role, text: &str, by: &str) -> Message {
        Message {
            bot_id: "hello".to_string(),
            role,
            text: text.to_string(),
            at: NOW.to_string(),
            by: by.to_string(),
            ..Message::default()
        }
    }

    /// The two turns the transcript cases read: a question and the reply it got.
    fn messages() -> Vec<Message> {
        vec![
            message(Role::Human, "what changed on main since yesterday?", "ada"),
            message(
                Role::Bot,
                "Three merges: the lint fix, the changelog and the CI cache bump.",
                "bot",
            ),
        ]
    }

    /// The open ask of the drawn bot, so the folded row has an item to name.
    fn ask_item() -> InboxItem {
        InboxItem {
            id: ItemId("i1".to_string()),
            bot_id: "hello".to_string(),
            question: "Ship the release?".to_string(),
            state: ItemState::Open,
            ..InboxItem::default()
        }
    }

    /// A chat state at one terminal size, with a landed transcript, a status read and one open ask,
    /// drawn at the body rectangle that size gives the pane.
    fn state_at(cols: u16, rows: u16) -> (State, Rect) {
        let now = crate::model::parse_utc(NOW).expect("the fixture instant parses");
        let mut state = State {
            size: Size { cols, rows },
            now,
            active_tab: Tab::Chat,
            ..State::default()
        };
        state.status = Remote {
            rows: bots(),
            last_ok_at: Some(0),
            ..Remote::default()
        };
        state.chat = Remote {
            rows: Transcript {
                messages: messages(),
                ..Transcript::default()
            },
            last_ok_at: Some(now),
            ..Remote::default()
        };
        state.chat_view.bot = Some(hello());
        state.inbox = Remote {
            rows: vec![ask_item()],
            last_ok_at: Some(0),
            ..Remote::default()
        };
        let area = body_rect(&state);
        (state, area)
    }

    /// The caption is the pane's title on its top rule, so the transcript starts on the first row
    /// inside the pane and the tab bar's own name is never repeated over a turn.
    #[test]
    fn the_caption_names_the_bot_and_its_messages() {
        let (state, area) = state_at(140, 40);
        let body = pane(&state, &look(), area);
        assert_eq!(words(&body.title), "hello \u{b7} 2 messages");
        assert_eq!(
            words(&body.lines[0]),
            "\u{258e} what changed on main since yesterday?"
        );
    }

    /// Your line stands behind the bar in the accent with who sent it and when on the row under it
    /// in the quiet ink, and a reply opens on the dot in the page's own ink with its text two cells
    /// in, so the two voices part by their marks alone.
    #[test]
    fn your_line_stands_behind_the_bar_and_a_reply_behind_the_dot() {
        let (state, area) = state_at(140, 40);
        let look = look();
        let body = pane(&state, &look, area);
        let drawn = rows(&body);
        assert_eq!(drawn[0], "▎ what changed on main since yesterday?");
        assert_eq!(drawn[1], "  ada → hello · now");
        assert_eq!(
            drawn[3],
            "● Three merges: the lint fix, the changelog and the CI cache bump."
        );
        assert_eq!(
            body.lines[0].spans[0].style,
            look.role(|roles| roles.turn_bar),
            "the bar draws in the accent role"
        );
        assert_eq!(
            body.lines[0].spans[1].style,
            look.role(|roles| roles.turn_text),
            "your words draw in the transcript's own ink"
        );
        assert_eq!(
            body.lines[1].style,
            look.role(|roles| roles.hint),
            "who sent it and when draw in the quiet role"
        );
        assert_eq!(
            body.lines[3].spans[0].style,
            look.role(|roles| roles.turn_text),
            "the reply's dot draws in the terminal's own foreground"
        );
    }

    /// The chat pane draws no box: its caption stands on the pane's first row as plain text and no
    /// corner or side rule frames the transcript.
    #[test]
    fn the_chat_pane_draws_no_box() {
        let (state, _) = state_at(80, 24);
        let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24))
            .expect("the test terminal opens");
        terminal
            .draw(|frame| crate::screens::draw(frame, &state, &crate::Options::default()))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let row = |y: u16| -> String { (0..80).map(|x| buffer[(x, y)].symbol()).collect() };
        assert_eq!(row(1).trim(), "hello · 2 messages", "the caption row");
        // The pane's box stood on columns 1 and 78, the input's own frame stands inside them.
        for y in 1..23 {
            let drawn: Vec<char> = row(y).chars().collect();
            for x in [1, 78] {
                assert!(
                    !"│╭╮╰╯".contains(drawn[x]),
                    "a box cell at row {y} column {x}: {}",
                    row(y)
                );
            }
        }
    }

    /// The status line stands on the row under the input's frame, the pane's last text row, and a
    /// click on the frame's text row still lands the caret in the draft.
    #[test]
    fn the_status_line_stands_under_the_input_frame() {
        let (mut state, area) = state_at(80, 24);
        state.branch = Some("main".to_string());
        state.chat_view.mode = ChatMode::Typing;
        state.chat_view.draft = "hello there".to_string();
        state.chat_view.caret = 11;
        let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24))
            .expect("the test terminal opens");
        terminal
            .draw(|frame| crate::screens::draw(frame, &state, &crate::Options::default()))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let row = |y: u16| -> String { (0..80).map(|x| buffer[(x, y)].symbol()).collect() };
        let bottom = (0..24)
            .find(|y| row(*y).trim_start().starts_with('╰'))
            .expect("the frame's bottom edge draws");
        let status = row(bottom + 1);
        assert!(
            status.trim_start().starts_with("main  ·  2 messages"),
            "{status}"
        );
        assert!(
            status.trim_end().ends_with("● 1 waiting on you"),
            "{status}"
        );
        // The row under it is the one the box's bottom edge stood on, left blank above the footer.
        assert_eq!(
            bottom + 1,
            21,
            "the status line is the pane's last text row"
        );
        assert_eq!(row(22).trim(), "", "the blank row above the footer");
        assert_eq!(
            row(bottom - 1).trim(),
            format!("│ ❯ hello there{}│", " ".repeat(58)),
            "the draft row inside the frame"
        );
        // A click on the draft's sixth character puts the caret before it.
        let list = crate::layout::pane::geometry(area, crate::layout::pane::PaneKind::Chat).list;
        let at = composer_index_at(&state, &look(), area, list.x + 4 + 5, bottom - 1);
        assert_eq!(at, Some(5));
    }

    /// A failed send stays above the input marked in the error role with its reason, and while
    /// its words wait in the input the row's key reads `Enter sends it again`.
    #[test]
    fn a_failed_send_reads_in_the_error_role_and_offers_to_send_it_again() {
        let (mut state, area) = state_at(80, 24);
        state.chat_view.mode = ChatMode::Typing;
        state.chat_view.draft = "@digest summarize the open review threads".to_string();
        state.last_error = Some(crate::state::StatusLine {
            source: crate::state::Source::ChatSend,
            text: "Not sent: the bots listener is not running".to_string(),
        });
        let look = look();
        let body = pane(&state, &look, area);
        let notice = body
            .lines
            .iter()
            .find(|line| words(line).contains("Not sent"))
            .expect("the failed send draws its row");
        assert_eq!(
            words(notice),
            "✗ Not sent: the bots listener is not running · Enter sends it again"
        );
        assert_eq!(notice.spans[0].style, look.role(|roles| roles.mark_failed));
        assert_eq!(
            notice.spans[1].style,
            look.role(|roles| roles.turn_failed),
            "the reason reads in the error role"
        );
    }

    /// A refused send stands at the bottom of the transcript as the operator's own turn, with the
    /// reason and the key that sends it again under it in the error role, and the notice row above
    /// the input does not say it a second time.
    #[test]
    fn a_failed_send_stands_as_a_turn_with_its_reason_and_the_hint() {
        let (mut state, area) = state_at(80, 24);
        let text = "@digest summarize the open review threads";
        let reason = "Not sent: the bots listener is not running";
        state.chat_view.mode = ChatMode::Typing;
        state.chat_view.draft = text.to_string();
        state.chat_view.caret = text.chars().count();
        state.last_error = Some(crate::state::StatusLine {
            source: crate::state::Source::ChatSend,
            text: reason.to_string(),
        });
        state.chat_view.failed = Some(crate::state::ChatFailed {
            bot: hello(),
            conversation: None,
            text: text.to_string(),
            reason: reason.to_string(),
        });
        let look = look();
        let body = pane(&state, &look, area);
        let drawn = rows(&body);
        let at = drawn
            .iter()
            .position(|row| row == &format!("\u{258e} {text}"))
            .unwrap_or_else(|| panic!("no failed turn: {drawn:#?}"));
        let under = &drawn[at + 1];
        assert!(
            under.starts_with(&format!("  \u{2717} {reason}")),
            "{under:?}"
        );
        assert!(under.ends_with("Enter sends it again"), "{under:?}");
        assert_eq!(
            drawn.iter().filter(|row| row.contains(reason)).count(),
            1,
            "the reason is said once: {drawn:#?}"
        );
        let line = &body.lines[at + 1];
        assert!(
            line.spans
                .iter()
                .filter(|span| !span.content.trim().is_empty())
                .all(|span| span.style == look.role(|roles| roles.turn_failed)),
            "the reason and the hint read in the error role"
        );
    }

    /// A reply taller than the window, scrolled up a few lines, draws the chip that counts the
    /// lines above the window rather than the messages.
    #[test]
    fn a_tall_reply_scrolled_counts_the_lines_above() {
        let (mut state, area) = state_at(80, 24);
        let tall: String = (1..=40)
            .map(|n| format!("{n}. a merge"))
            .collect::<Vec<_>>()
            .join("\n");
        state.chat.rows.messages[1].text = tall;
        state.chat_view.scroll_from_bottom = 5;
        let drawn = rows(&pane(&state, &look(), area));
        let chip = drawn
            .iter()
            .find(|row| row.contains("lines above"))
            .unwrap_or_else(|| panic!("no chip counts the lines: {drawn:#?}"));
        assert!(chip.trim_start().starts_with("↑ "), "{chip}");
        assert!(chip.contains("lines above · PgUp"), "{chip}");
    }

    /// A send in flight adds one word to the caption, so the count keeps its place and the reader
    /// learns the conversation is at work without waiting for a tick.
    #[test]
    fn a_send_in_flight_turns_the_caption_to_working() {
        let (mut state, area) = state_at(140, 40);
        state.chat_view.sending = Some(crate::state::ChatSending {
            bot: hello(),
            text: "hi".to_string(),
            removed: 0,
            started_at: state.now,
        });
        let body = pane(&state, &look(), area);
        assert_eq!(words(&body.title), "hello · 2 messages · working");
    }

    /// A wide and tall body starts its transcript on the first row inside the pane and leaves the
    /// empty rows between the last turn and the folded ask.
    #[test]
    fn a_wide_and_tall_body_starts_the_transcript_at_the_top() {
        let (state, area) = state_at(140, 40);
        let body = pane(&state, &look(), area);
        let drawn = rows(&body);
        assert_eq!(drawn[0], "▎ what changed on main since yesterday?");
        assert_eq!(drawn[1], "  ada → hello · now");
        assert_eq!(drawn[2], "");
        assert_eq!(
            drawn[3],
            "● Three merges: the lint fix, the changelog and the CI cache bump."
        );
        assert_eq!(drawn[4], "  hello · now");
        for (at, row) in drawn.iter().enumerate().skip(5).take(26) {
            assert_eq!(row, "", "the empty row at {at}");
        }
        assert_eq!(drawn[31], "● hello asks: Ship the release? · Alt+2 → inbox");
        assert_eq!(body.lines.len(), 32, "the rows the composer leaves");
    }

    /// A narrow body keeps its newest rows at the bottom, right above the composer, so the reply a
    /// phone reader is waiting for lands in view rather than under the fold.
    #[test]
    fn a_narrow_body_keeps_the_newest_rows_above_the_composer() {
        let (state, area) = state_at(80, 24);
        let body = pane(&state, &look(), area);
        let drawn = rows(&body);
        for (at, row) in drawn.iter().enumerate().take(10) {
            assert_eq!(row, "", "the empty row at {at}");
        }
        assert_eq!(drawn[10], "▎ what changed on main since yesterday?");
        assert_eq!(drawn[14], "  hello · now");
        assert_eq!(drawn[15], "", "the blank row above the composer");
        assert_eq!(body.lines.len(), 16, "the rows the composer leaves");
    }

    /// The folded ask draws on the row above the composer's rule, and only where the status row
    /// already keeps quiet: beside the bots sidebar and in a body tall enough for the long form.
    #[test]
    fn the_folded_ask_draws_only_above_the_composer_beside_the_sidebar() {
        let ask = |cols: u16, rows: u16| {
            let (state, area) = state_at(cols, rows);
            let body = pane(&state, &look(), area);
            body.lines
                .last()
                .map(words)
                .filter(|last| last.contains("asks:"))
        };
        assert_eq!(
            ask(80, 24),
            None,
            "a phone body says the ask in the status row"
        );
        assert_eq!(ask(140, 20), None, "a short body has no row to spend on it");
        assert_eq!(
            ask(140, 40),
            Some("● hello asks: Ship the release? · Alt+2 → inbox".to_string())
        );

        // The mark takes the needs-you ink, the items named in the row's own ink and the key in the
        // muted one, so the one action the row offers stands apart from the ask it names.
        let (state, area) = state_at(140, 40);
        let body = pane(&state, &look(), area);
        let line = body.lines.last().expect("the ask draws");
        assert_eq!(
            line.spans[0].style,
            look().role(|roles| roles.mark_needs_you)
        );
        assert_eq!(line.spans[1].style, look().role(|roles| roles.row));
        assert_eq!(line.spans[2].style, look().role(|roles| roles.hint));
    }

    /// A conversation with no turn yet centres the welcome block in the transcript's rows and keeps
    /// the composer at the bottom, so the rows the first reply lands on are already the rows it
    /// will stand in.
    #[test]
    fn an_empty_conversation_keeps_the_composer_at_the_bottom() {
        let (mut state, area) = state_at(140, 40);
        state.chat.rows.messages.clear();
        let body = pane(&state, &look(), area);
        let drawn = rows(&body);
        assert_eq!(words(&body.title), "hello · 0 messages");
        assert_eq!(drawn[0], "");
        assert_eq!(drawn[2], "", "the block is centred, not at the top");
        let heading = drawn
            .iter()
            .position(|row| row.trim() == "hello · 4 bots ready")
            .unwrap_or_else(|| panic!("the block names the bot: {drawn:#?}"));
        assert!(heading > 2 && heading < 20, "{drawn:#?}");
        assert!(
            drawn.iter().any(
                |row| row.contains("type + Enter") && row.trim_end().ends_with("send to hello")
            ),
            "{drawn:#?}"
        );
        assert_eq!(drawn[30], "", "the blank row under the empty page");
        assert_eq!(drawn[31], "● hello asks: Ship the release? · Alt+2 → inbox");
        assert_eq!(body.lines.len(), 32, "the rows the composer leaves");
        let composer = body_composer(&state, &look(), area);
        assert!(composer.top.is_some(), "the composer keeps its rules");
    }

    /// A body under the height the rules need gives the composer one bare row, and the caption
    /// stays on the pane's rule, so the newest turn stays on screen in a phone's landscape.
    #[test]
    fn a_short_body_drops_the_composer_rules() {
        let (state, area) = state_at(92, 11);
        let body = pane(&state, &look(), area);
        let drawn = rows(&body);
        assert_eq!(drawn[0], "▎ what changed on main since yesterday?");
        assert_eq!(drawn[4], "  hello · now");
        assert_eq!(drawn[5], "", "the blank row above the composer");
        assert_eq!(body.lines.len(), 6);
        let composer = body_composer(&state, &look(), area);
        assert!(
            composer.top.is_none(),
            "the bare composer draws no top rule"
        );
        assert!(
            composer.bottom.is_none(),
            "the bare composer draws no bottom rule"
        );
        assert_eq!(composer.lines.len(), 1);
    }

    /// The picker and the pane with no bot keep their own words without the tab's name, so the tab
    /// bar is the only place the word `Chat` stands.
    #[test]
    fn the_picker_and_the_no_bot_pane_drop_the_tab_name() {
        let (mut picking, area) = state_at(80, 24);
        picking.chat_view.mode = ChatMode::Picking;
        let body = pane(&picking, &look(), area);
        assert_eq!(words(&body.title), "choose a bot");

        let (mut none, area) = state_at(80, 24);
        none.chat_view.bot = None;
        let body = pane(&none, &look(), area);
        assert!(body.title.spans.is_empty(), "a pane with no bot names none");
        assert!(
            rows(&body).iter().any(|row| row.trim() == "No bot chosen."),
            "{:#?}",
            rows(&body)
        );
    }

    /// The composer block of one frame, read for the rows it draws.
    fn body_composer(state: &State, look: &Look, area: Rect) -> Composer {
        chat_pane(state, look, area)
            .1
            .expect("the pane keeps a composer")
    }
}
