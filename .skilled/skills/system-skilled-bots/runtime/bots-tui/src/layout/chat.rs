// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Pane Layout
// ───────────────────────────────────────────────────────────────────

//! The chat pane's measured lines, rows and windows, and the viewer's sizes. Nothing here draws.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use unicode_width::UnicodeWidthStr;

use crate::ids::{Surface, Tab};
use crate::model::{InboxItem, ItemState, Role};
use crate::state::{
    chat_held_step_words, chat_queued_line, file_list_matches, history_matches, is_notice,
    ChatFailed, ChatMode, NoticeKey, PaneState, Source, State, StatusLine,
};
use crate::style::metrics::{CHAT_ASK_ROWS, COMPOSER_FRAMED_ROWS, COMPOSER_MAX_ROWS};
use crate::text::draft::wrap_draft;
use crate::text::wrap_joined;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// One line of a message's text, with the message it belongs to and its place in the turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLine {
    /// The index of the message in the transcript.
    pub index: usize,
    /// One line of the message's text, wrapped to the text column and keeping its own indent.
    pub line: String,
    /// Whether this line opens the turn, which draws the turn's mark in front of the text.
    pub first: bool,
    /// The line as a reply's markdown renders it, absent for the operator's own turn, whose text
    /// draws as it was typed.
    pub md: Option<crate::text::markdown::MdLine>,
    /// How the line joins the one above it in the message's text, so a copy can undo the wrap.
    pub join: crate::text::markdown::Join,
}

/// One display line of the chat transcript, before the view styles it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatLine {
    /// The chip for what stands above the window: how many whole messages are above it, which name
    /// the operator line it shows, and how many display lines, which it counts.
    Earlier(usize, usize),
    /// The chip for the window that stands under part of the first message alone, holding how many
    /// display lines are above it, since no whole message is.
    EarlierLines(usize),
    /// The marker for the messages below the window, holding how many there are.
    Newer(usize),
    /// The marker under a turn too tall for the window, holding how many of its lines are below.
    Below(usize),
    /// One line of a message's text.
    Text(TextLine),
    /// The muted facts line under the message at this index.
    Meta(usize),
    /// The line under the newest human message while its send is in flight.
    Working,
    /// One line of the text of a send the CLI refused, drawn as the operator's own line.
    FailedText(String),
    /// The line under a refused send: why it did not go out and the key that sends it again.
    FailedNote,
    /// The note a stale transcript draws under its messages.
    StaleNote,
    /// An empty line.
    Blank,
}

// ───────────────────────────────────────────────────────────────────
// 3. THE PANE AND ITS ROWS
// ───────────────────────────────────────────────────────────────────

/// The display lines the transcript viewer reads, the whole transcript at the body's width.
pub fn viewer_lines(state: &State) -> Vec<ChatLine> {
    chat_lines(state, viewer_width(state))
}

/// The columns the viewer's lines wrap to: the whole body less the one-column margin each side.
pub fn viewer_width(state: &State) -> usize {
    usize::from(state.size.cols).saturating_sub(2).max(1)
}

/// The rows the viewer draws lines in: the whole body, since its keys take the footer.
pub fn viewer_rows(state: &State) -> usize {
    state.body_rows().max(1)
}

/// The viewer's largest first line, the one that puts the newest line on its last row.
pub fn viewer_max(state: &State) -> usize {
    viewer_lines(state).len().saturating_sub(viewer_rows(state))
}

/// The columns the transcript and the composer draw in: the chat pane's text columns.
pub fn chat_width(state: &State) -> usize {
    // The transcript is cut to the chat pane's text columns, the ones a ruled pane keeps inside
    // its rule, which is what the open pane draws in at every width.
    crate::layout::pane::geometry(
        crate::layout::frame::body_rect(state),
        crate::layout::pane::PaneKind::Chat,
    )
    .width
}

/// Whether the chat composer draws its rounded frame: a body of nine rows or more with a bot chosen.
///
/// The composer draws in every state a chosen bot's read can leave the pane in, loading and failed
/// included, so a key that types always types into a row the screen shows.
pub fn chat_composer_framed(state: &State) -> bool {
    state.body_rows() >= COMPOSER_FRAMED_ROWS
        && state.chat_view.bot.is_some()
        && state.chat_view.mode != ChatMode::Picking
}

/// The open Inbox item the chat's bot waits on, which the chat pane folds above its composer.
///
/// The row costs no read, because it comes from the inbox read the app already makes on every tab.
/// It stays away where the status row already carries the notice, which is under the width the bots
/// sidebar draws at. It stays away too where the body cannot hold the whole sentence, so one ask is
/// never said twice and never arrives cut in half.
pub fn chat_ask_item(state: &State) -> Option<&InboxItem> {
    if !chat_composer_framed(state) || !state.sidebar() || state.body_rows() < CHAT_ASK_ROWS {
        return None;
    }
    let bot = state.chat_view.bot.as_ref()?;
    state
        .inbox
        .rows
        .iter()
        .find(|item| item.state == ItemState::Open && item.bot_id == bot.0)
}

/// The row under the notice that gives a held composer's next step once the transcript holds
/// turns, where no welcome block is left to give it.
pub fn chat_held_step(state: &State) -> Option<&'static str> {
    chat_notice(state)?;
    if state.chat.rows.messages.is_empty() {
        return None;
    }
    chat_held_step_words(state)
}

/// The refused send the shown conversation keeps as a failed turn, absent when none is kept or
/// the one kept belongs to another conversation.
pub fn chat_failed_turn(state: &State) -> Option<&ChatFailed> {
    state.chat_view.failed.as_ref().filter(|failed| {
        state.chat_view.bot.as_ref() == Some(&failed.bot)
            && state.chat_view.conversation == failed.conversation
    })
}

/// Whether the notice row draws above the composer. A refusal the transcript already shows as a
/// failed turn says its reason there, so the row above the input does not say it a second time.
pub fn chat_notice_row(state: &State) -> bool {
    let Some((line, _)) = chat_notice(state) else {
        return false;
    };
    let told = chat_failed_turn(state)
        .is_some_and(|failed| line.source == Source::ChatSend && failed.reason == line.text);
    !told
}

/// The chat failure the Chat pane draws on its notice row, directly above the composer's top rule,
/// with the key that acts on it. The status row keeps every screen-wide notice. Absent where the
/// composer draws no rules, as on a short body, where the status row carries the failure instead.
pub fn chat_notice(state: &State) -> Option<(&StatusLine, Option<NoticeKey>)> {
    if state.active_tab != Tab::Chat || !chat_composer_framed(state) {
        return None;
    }
    let line = state.last_error.as_ref()?;
    match line.source {
        // A line that waits behind a busy bot and a removal notice report no failure, so the row
        // draws no mark and no key beside them.
        Source::ChatSend | Source::ChatWaiting if is_notice(line) => Some((line, None)),
        Source::ChatSend => Some((line, chat_resend_key(state))),
        Source::Read(Surface::Chat) => Some((line, Some(NoticeKey::Retry))),
        // A refused rename names the CLI's reason, and the key that fixes it is the rename key.
        Source::Rename => Some((line, None)),
        _ => None,
    }
}

/// The key that sends a failed chat line again, absent where no row offers it.
///
/// A focused composer with an empty draft offers none, because the key would only focus the
/// composer there. The key sends whatever the draft holds, so it draws only on the conversation the
/// line it would send again was written for.
pub fn chat_resend_key(state: &State) -> Option<NoticeKey> {
    if state.chat_view.mode == ChatMode::Typing && state.chat_view.draft.trim().is_empty() {
        return None;
    }
    let shown = state
        .chat_view
        .bot
        .clone()
        .map(|bot| (bot, state.chat_view.conversation.clone()));
    (state.chat_view.notice_target == shown).then_some(NoticeKey::Resend)
}

/// The key a failed chat send keeps where the body is too short to draw the notice row, absent
/// where that row draws the line or the line reports no failure.
///
/// The status row carries the failure there, so it names the same key the notice row would have
/// carried, and the reader keeps the step that sends the line again.
pub fn chat_status_key(state: &State) -> Option<NoticeKey> {
    if state.active_tab != Tab::Chat || chat_composer_framed(state) {
        return None;
    }
    let line = state.last_error.as_ref()?;
    if line.source != Source::ChatSend || is_notice(line) {
        return None;
    }
    chat_resend_key(state)
}

/// The rename prompt's row at one width, its two-space indent included: `title: ` and the end of
/// what was typed with its caret, then the two keys that end it while they fit. The typed text
/// gives way from its start, so the newest characters and the caret stay in view, and the keys
/// leave before the typed text would shrink under a few cells.
pub fn rename_line(text: &str, width: usize) -> String {
    const HEAD: &str = "  title: ";
    const KEYS: &str = " \u{b7} Enter rename \u{b7} Esc cancel";
    const FLOOR: usize = 8;
    let typed = crate::text::printable(text);
    let fixed = HEAD.len() + 1;
    let keys_width = UnicodeWidthStr::width(KEYS);
    let (room, keys) = match width.checked_sub(fixed + keys_width) {
        Some(room) if room >= FLOOR => (room, KEYS),
        _ => (width.saturating_sub(fixed), ""),
    };
    let tail = crate::text::tail_within(&typed, room);
    format!("{HEAD}{tail}_{keys}")
}

/// The search line drawn above the composer while a search is open: the transcript search's text,
/// its place among the matches and its keys, or the history search's text and keys.
pub fn chat_search_line(state: &State) -> Option<String> {
    // The rename prompt stands where a search line would, on the Chat tab only, so it takes the
    // row here. The pane draws that row through `rename_line` at its own width, and this unclipped
    // form only counts the row.
    if let Some(prompt) = &state.rename {
        if state.active_tab != Tab::Chat {
            return None;
        }
        return Some(rename_line(&prompt.text, usize::MAX));
    }
    if let Some(search) = &state.transcript_search {
        let found = transcript_matches(state).len();
        let query = crate::text::printable(&search.query);
        let place = match (search.query.is_empty(), found) {
            (true, _) => String::new(),
            (false, 0) => " (no match)".to_string(),
            (false, n) if search.typing => {
                format!(" · {}", crate::text::count(n, "match", "matches"))
            }
            // The place is counted from the newest match, the one the search starts on.
            (false, n) => format!(" · {} of {n}", n.saturating_sub(search.at)),
        };
        let keys = if search.typing {
            "Enter jump · Esc close"
        } else {
            "n N match · Esc end search"
        };
        return Some(format!("search: {query}{place} · {keys}"));
    }
    let search = state.history_search.as_ref()?;
    let found = if search.query.is_empty() || !history_matches(state).is_empty() {
        ""
    } else {
        " (no match)"
    };
    Some(format!(
        "history: {}{found} · Ctrl+R older · Enter use · Esc cancel",
        crate::text::printable(&search.query)
    ))
}

/// The rows above the transcript's window: the row the folded ask takes and the rows of the lines
/// that dock above the composer. The caption stands on the pane's first row and takes none.
pub(super) fn chat_head_rows(state: &State) -> usize {
    usize::from(chat_ask_item(state).is_some())
        + usize::from(chat_notice_row(state))
        + usize::from(chat_held_step(state).is_some())
        + usize::from(chat_search_line(state).is_some())
        + usize::from(chat_queued_line(state).is_some())
        + chat_file_list_rows(state)
}

/// The most file rows the open file list draws: five on a body of 14 rows or more, two below.
pub fn file_list_window(state: &State) -> usize {
    if state.body_rows() >= 14 {
        5
    } else {
        2
    }
}

/// The rows the open file list takes above the composer: its file rows, or the one row that says
/// it is listing or found no file, and its key row. None while it is closed or off the Chat tab.
pub fn chat_file_list_rows(state: &State) -> usize {
    if state.file_list.is_none() || state.active_tab != Tab::Chat {
        return 0;
    }
    let files = file_list_matches(state).len().min(file_list_window(state));
    files.max(1) + 1
}

/// The rows the framed composer takes beside its draft rows: the frame's two edges and the status
/// line under it.
pub const COMPOSER_FRAME_ROWS: usize = 3;

/// The rows the composer takes with a one-row draft: its frame, the line inside it and the status
/// line under it, or its one bare row under the height the frame needs.
pub(super) fn chat_composer_rows(state: &State) -> usize {
    if chat_composer_framed(state) {
        1 + COMPOSER_FRAME_ROWS
    } else {
        1
    }
}

/// The rows the transcript draws in: the body less the caption, the composer as it draws and the
/// folded ask.
pub fn chat_transcript_rows(state: &State) -> usize {
    let composer = if chat_composer_framed(state) {
        chat_draft_drawn_rows(state) + COMPOSER_FRAME_ROWS
    } else {
        1
    };
    state
        .body_rows()
        .saturating_sub(chat_head_rows(state) + composer)
}

/// The transcript window's rows: the transcript's rows less the blank row above the composer and
/// one row less again for each draft row the composer draws past its first.
pub fn chat_window_rows(state: &State) -> usize {
    chat_window_rows_one_row(state)
        .saturating_sub(chat_draft_drawn_rows(state).saturating_sub(1))
        .max(1)
}

/// The transcript window's rows with a one-row composer, which is what the draft rows come out of.
///
/// One blank row sets the transcript off from the composer's rule and the ask above it, and is kept
/// while the body can spare it, so a body of two rows gives both to the newest lines.
pub(super) fn chat_window_rows_one_row(state: &State) -> usize {
    let room = state
        .body_rows()
        .saturating_sub(chat_head_rows(state) + chat_composer_rows(state));
    let rows = if room > 2 { room - 1 } else { room };
    rows.max(1)
}

/// The columns the framed input's sides and their padding take from a row: a side and a blank at
/// each end.
pub const COMPOSER_FRAME_COLUMNS: usize = 4;

/// The columns one draft row holds: the composer width less the two the prompt takes, and less the
/// frame's sides and padding where the input draws its frame.
pub fn chat_draft_width(state: &State) -> usize {
    let frame = if chat_composer_framed(state) {
        COMPOSER_FRAME_COLUMNS
    } else {
        0
    };
    chat_width(state).saturating_sub(2 + frame).max(1)
}

/// The draft's rows at the composer width, top first.
pub fn chat_draft_rows(state: &State) -> Vec<String> {
    wrap_draft(&state.chat_view.draft, chat_draft_width(state))
}

/// The draft rows the composer draws. An unframed composer draws one. A framed one always draws its
/// first row, however short the body, and one more for each further draft row while the transcript
/// window keeps three rows, up to `COMPOSER_MAX_ROWS`, six.
pub fn chat_draft_drawn_rows(state: &State) -> usize {
    if !chat_composer_framed(state) {
        return 1;
    }
    let room = 1 + chat_window_rows_one_row(state).saturating_sub(3);
    chat_draft_rows(state)
        .len()
        .min(COMPOSER_MAX_ROWS)
        .min(room)
        .max(1)
}

// ───────────────────────────────────────────────────────────────────
// 4. THE TEXT COLUMN
// ───────────────────────────────────────────────────────────────────

/// The widest the transcript's text column grows, so a line stays readable on a wide terminal.
pub(super) const CHAT_TEXT_MAX: usize = 100;

/// A message's text as the lines its turn draws: split on each line feed, made printable and
/// wrapped to the text column, with the indent each line came with kept inside that column.
///
/// The column leaves two cells for the turn's mark and never grows past its own widest measure,
/// so a reply reads as one column on a terminal of any width.
pub fn chat_text_lines(text: &str, width: usize) -> Vec<String> {
    chat_text_rows(text, width)
        .into_iter()
        .map(|(line, _)| line)
        .collect()
}

/// The lines `chat_text_lines` gives, each with how it joins the line above it.
pub(super) fn chat_text_rows(
    text: &str,
    width: usize,
) -> Vec<(String, crate::text::markdown::Join)> {
    let budget = chat_text_budget(width);
    let mut lines = Vec::new();
    for piece in text.split('\n') {
        let piece = piece.strip_suffix('\r').unwrap_or(piece);
        lines.extend(wrap_joined(&crate::text::printable(piece), budget));
    }
    lines
}

/// The cells a turn's text takes at a pane width: two fewer for the turn's mark, never past the
/// column's widest measure.
pub(super) fn chat_text_budget(width: usize) -> usize {
    width.saturating_sub(2).clamp(1, CHAT_TEXT_MAX)
}

/// The text lines one turn draws at a pane width.
///
/// A reply's markdown renders as structure, so its markers take no cell and its wrap counts only
/// what draws. The operator's own turn keeps its text as typed.
pub fn chat_turn_lines(state: &State, index: usize, width: usize) -> Vec<TextLine> {
    let Some(message) = state.chat.rows.messages.get(index) else {
        return Vec::new();
    };
    if matches!(message.role, Role::Human) {
        return chat_text_rows(&message.text, width)
            .into_iter()
            .enumerate()
            .map(|(at, (line, join))| TextLine {
                index,
                line,
                first: at == 0,
                md: None,
                join,
            })
            .collect();
    }
    crate::text::markdown::render(&message.text, chat_text_budget(width))
        .into_iter()
        .enumerate()
        .map(|(at, md)| TextLine {
            index,
            line: md.text(),
            first: at == 0,
            join: md.join,
            md: Some(md),
        })
        .collect()
}

// ───────────────────────────────────────────────────────────────────
// 5. THE TRANSCRIPT WINDOW
// ───────────────────────────────────────────────────────────────────

/// Every display line of the transcript in file order, with the working line and the stale note after it.
///
/// A turn is its text lines and the facts line under them, and one blank line stands between two
/// turns, so a reply never sits against the message above it.
pub fn chat_lines(state: &State, width: usize) -> Vec<ChatLine> {
    let mut lines = Vec::new();
    for index in 0..state.chat.rows.messages.len() {
        if index > 0 {
            lines.push(ChatLine::Blank);
        }
        lines.extend(
            chat_turn_lines(state, index, width)
                .into_iter()
                .map(ChatLine::Text),
        );
        lines.push(ChatLine::Meta(index));
    }
    if let Some(failed) = chat_failed_turn(state) {
        if !lines.is_empty() {
            lines.push(ChatLine::Blank);
        }
        lines.extend(
            chat_text_rows(&failed.text, width)
                .into_iter()
                .map(|(line, _)| ChatLine::FailedText(line)),
        );
        lines.push(ChatLine::FailedNote);
    }
    if state.chat_view.sending_to_chosen().is_some() {
        if !lines.is_empty() {
            lines.push(ChatLine::Blank);
        }
        lines.push(ChatLine::Working);
    }
    if state.chat.pane_state() == PaneState::Stale {
        if !lines.is_empty() {
            lines.push(ChatLine::Blank);
        }
        lines.push(ChatLine::StaleNote);
    }
    lines
}

/// The transcript's display lines holding the search text, as indexes into `chat_lines`, oldest
/// first, so a reply that lands at the end keeps every earlier match at its index. An empty search
/// text holds no match.
pub fn transcript_matches(state: &State) -> Vec<usize> {
    let Some(search) = &state.transcript_search else {
        return Vec::new();
    };
    if search.query.is_empty() {
        return Vec::new();
    }
    let needle = search.query.to_lowercase();
    chat_lines(state, chat_width(state))
        .iter()
        .enumerate()
        .filter(|(_, line)| {
            matches!(line, ChatLine::Text(text) if text.line.to_lowercase().contains(&needle))
        })
        .map(|(at, _)| at)
        .collect()
}

/// The rows the marker for the messages below the window takes. A window of four rows or more
/// gives it its own row and the blank above it, except a five-row window, which gives it the
/// marker alone. A three-row window gives it the marker alone too. A shorter window gives it
/// nothing, so its rows stay with the messages. The rows left for messages are therefore never
/// exactly three, which is too few to hold the earlier marker, a blank and one message line.
pub(super) fn chat_marker_rows(rows: usize) -> usize {
    match rows {
        0..=2 => 0,
        3 | 5 => 1,
        _ => 2,
    }
}

/// The rows a scrolled window gives the lines above the scroll position, and whether the blank
/// that sets the jump marker off them is among the rows it has.
///
/// The earlier marker and the blank under it take two rows and the jump marker one, so a window
/// of four rows draws a single line. The blank above the jump marker is the first row spent: only
/// a window with a line to spare, under a marker that keeps such a blank, spends one on it.
pub(super) fn chat_scrolled_room(rows: usize) -> (usize, bool) {
    let room = rows.saturating_sub(3);
    let blank = room > 1 && chat_marker_rows(rows) > 1;
    (room.saturating_sub(usize::from(blank)), blank)
}

/// The largest scroll a window of these rows takes over a transcript of this many lines.
///
/// A scrolled window hides its rows behind the markers, so its last step is the one that brings
/// the first line to the top of the lines it draws. A window a whole-turn cut draws in, three rows
/// or fewer, keeps the room that cut leaves it.
fn scroll_limit(rows: usize, len: usize) -> usize {
    if len <= rows {
        0
    } else if rows > 3 {
        len.saturating_sub(chat_scrolled_room(rows).0)
    } else {
        len.saturating_sub(rows.saturating_sub(chat_marker_rows(rows)))
    }
}

/// The row above a window: the chip counting the display lines above it, with the count of the
/// messages wholly above it where there are any, or a blank where nothing is above.
///
/// A blank row is the honest first row at the top of the conversation, where a count of zero would
/// claim there are earlier lines to page up to.
fn earlier_row(earlier: usize, lines_above: usize) -> ChatLine {
    match (earlier, lines_above) {
        (0, 0) => ChatLine::Blank,
        (0, lines) => ChatLine::EarlierLines(lines),
        (count, lines) => ChatLine::Earlier(count, lines),
    }
}

/// The lines a scrolled window draws: the marker for the lines above it, the blank under it, the
/// last lines above the scroll position and the jump marker, with the blank above the marker where
/// the window has the row.
///
/// The lines are cut by line rather than at the start of a turn, so every row the window has draws
/// a line of the conversation and one notch moves the text by one line. A cut that lands inside a
/// turn leaves that turn's mark and its first lines above the window, on the rows the reader
/// scrolled past.
fn scrolled_window(lines: &[ChatLine], rows: usize, scroll: usize) -> Vec<ChatLine> {
    let (room, blank) = chat_scrolled_room(rows);
    let end = lines.len() - scroll;
    let start = end - room;
    // A message counts as above the window once its facts line, the last line of its turn, stands
    // above the first line the window draws.
    let earlier = lines[..start]
        .iter()
        .filter(|line| matches!(line, ChatLine::Meta(_)))
        .count();
    // A message counts as below the window only while its first line is still to come.
    let newer = lines[end..]
        .iter()
        .filter(|line| matches!(line, ChatLine::Text(TextLine { first: true, .. })))
        .count();
    let mut window = vec![earlier_row(earlier, start), ChatLine::Blank];
    window.extend(lines[start..end].iter().cloned());
    if blank {
        window.push(ChatLine::Blank);
    }
    window.push(ChatLine::Newer(newer));
    window
}

/// The display lines a window at rest draws over a transcript, and whether the marker rows stand
/// above them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RestWindow {
    /// The first display line the window draws.
    start: usize,
    /// The line past the last one it draws, the transcript's length in the common case.
    end: usize,
    /// Whether the marker for the messages above stands over its lines.
    marker: bool,
}

/// How a window of more than three rows cuts the transcript's tail at rest.
///
/// A window at rest draws the transcript's end. Under a last turn taller than the window it draws
/// that turn from its own start instead and stops short, so the lines under it keep the marker that
/// names them. A window whose cut would drop only status lines draws its last lines with no marker
/// at all, since nothing of the conversation is left above it.
fn rest_window(lines: &[ChatLine], rows: usize) -> RestWindow {
    let len = lines.len();
    let tail = RestWindow {
        start: len.saturating_sub(rows),
        end: len,
        marker: false,
    };
    // A transcript that fits its window, and a window of three rows or fewer, draw no marker and
    // stop nowhere short of the end.
    if rows <= 3 || len <= rows {
        return RestWindow {
            start: 0,
            end: len,
            marker: false,
        };
    }
    let turns: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| matches!(line, ChatLine::Text(TextLine { first: true, .. })))
        .map(|(index, _)| index)
        .collect();
    // The oldest turn whose lines all fit under the marker rows opens the window.
    if let Some(at) = turns.iter().copied().find(|at| 2 + (len - at) <= rows) {
        return RestWindow {
            start: at,
            end: len,
            marker: true,
        };
    }
    if turns.last().is_some_and(|at| {
        len - rows <= *at
            && !lines[at + rows - 2..len]
                .iter()
                .any(|line| matches!(line, ChatLine::Text(_) | ChatLine::Meta(_)))
    }) {
        return tail;
    }
    if let Some(at) = turns.last().copied() {
        return RestWindow {
            start: at,
            end: at + rows - 3,
            marker: true,
        };
    }
    tail
}

/// The lines the transcript window draws at rest, top first.
fn rest_lines(lines: &[ChatLine], rows: usize) -> Vec<ChatLine> {
    let rest = rest_window(lines, rows);
    let mut window = Vec::new();
    if rest.marker {
        let above = lines[..rest.start]
            .iter()
            .filter(|line| matches!(line, ChatLine::Meta(_)))
            .count();
        // A first turn taller than the window fills it from its own start, so nothing stands above
        // that window and its first row is a blank rather than a count of nothing.
        window.push(earlier_row(above, rest.start));
        window.push(ChatLine::Blank);
    }
    window.extend(lines[rest.start..rest.end].iter().cloned());
    if rest.end < lines.len() {
        let hidden = lines[rest.end..]
            .iter()
            .filter(|line| matches!(line, ChatLine::Text(_)))
            .count();
        window.push(ChatLine::Below(hidden));
    }
    window
}

/// The lines the transcript window draws, top first, never more than its rows.
///
/// Scroll counts display lines up from the bottom. While the window is scrolled and taller than
/// three rows it fills every row it has: it draws the lines above the scroll position, cut by line
/// so one step of the scroll moves the text by one line, under the marker for the messages left
/// above and over the blank and the marker that jump back down.
///
/// A window at rest, or one of three rows or fewer, is cut at the start of a turn instead: when
/// the lines above its end do not fit, whole turns are dropped from the top and the marker and a
/// blank take their place, so no turn is drawn without its mark. Such a window that does not fit
/// its lines ends on a line of a turn, a working line or a stale note, so it never ends on a blank;
/// a window whose cut would drop only status lines draws its last lines instead. A window whose
/// only turn is taller than the window itself opens on two blank rows, because nothing stands
/// above that turn's own start. The scroll stops where the first line reaches the top of the
/// window, and a transcript that fits its window whole does not scroll at all.
pub fn chat_window(state: &State, width: usize, rows: usize) -> Vec<ChatLine> {
    let lines = chat_lines(state, width);
    let len = lines.len();
    let scroll = state
        .chat_view
        .scroll_from_bottom
        .min(scroll_limit(rows, len));
    if rows > 3 {
        return if scroll > 0 {
            scrolled_window(&lines, rows, scroll)
        } else {
            rest_lines(&lines, rows)
        };
    }
    // A window of three rows or fewer keeps the whole-turn cut and the scroll step it always had,
    // so its few rows stay with the conversation rather than with markers.
    let marker = chat_marker_rows(rows);
    let tail = if scroll > 0 { marker } else { 0 };
    let room = rows - tail;
    let mut end = len - scroll;
    if len > rows {
        let keeps = |line: &ChatLine| {
            matches!(
                line,
                ChatLine::Text(_)
                    | ChatLine::Meta(_)
                    | ChatLine::Working
                    | ChatLine::StaleNote
                    | ChatLine::FailedText(_)
                    | ChatLine::FailedNote
            )
        };
        if let Some(first) = lines.iter().position(keeps) {
            end = lines[..end]
                .iter()
                .rposition(keeps)
                .map_or(first + 1, |at| at + 1);
        }
    }
    let mut window = lines[end.saturating_sub(room)..end].to_vec();
    // The marker is the jump-to-bottom button, so it stands whenever the window is scrolled, also
    // when the scroll hides only the lines under the newest message and it has no message to count.
    if tail > 0 {
        if tail > 1 {
            window.push(ChatLine::Blank);
        }
        let newer = lines[end..]
            .iter()
            .filter(|line| matches!(line, ChatLine::Text(TextLine { first: true, .. })))
            .count();
        window.push(ChatLine::Newer(newer));
    }
    window
}

/// The largest scroll the window takes: the display lines that do not fit above it, so the last
/// step still reaches the first line. A transcript that fits its window whole takes no scroll.
pub fn chat_max_scroll(state: &State) -> usize {
    let rows = chat_window_rows(state);
    let len = chat_lines(state, chat_width(state)).len();
    scroll_limit(rows, len)
}

/// The transcript window's scroll steps at one size, shared by the window the pane draws and the
/// keys and the wheel that move it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatScroll {
    /// The display lines under the window at rest. They are the ones the marker under a turn too
    /// tall for the window names, and the whole-transcript viewer owns them, so the scroll never
    /// comes to rest among them.
    pub base: usize,
    /// The scroll one line up from the window at rest makes.
    pub line: usize,
    /// The scroll one page up from the window at rest makes, its first line still drawn.
    pub from_rest: usize,
    /// The scroll one page up from a scrolled window makes, its last line still drawn.
    pub page: usize,
}

/// The transcript window's scroll steps at the state's size.
///
/// The scroll counts display lines up from the transcript's last line, while the window at rest
/// stops short of that end under a turn too tall for it. The steps therefore count from the line
/// that window really ends on, and a page keeps one line of the text in view, so the line the
/// window drew before the key is the last one it draws after: no line of the conversation is a
/// page away from the ones drawn.
pub fn chat_scroll(state: &State) -> ChatScroll {
    let rows = chat_window_rows(state);
    let lines = chat_lines(state, chat_width(state));
    let len = lines.len();
    let rest = rest_window(&lines, rows);
    let most = scroll_limit(rows, len);
    let base = len.saturating_sub(rest.end);
    // A window of three rows or fewer takes no notice of a line its whole-turn cut leaves, so it
    // keeps the page it always had.
    let page = if rows > 3 {
        chat_scrolled_room(rows).0.saturating_sub(1).max(1)
    } else {
        rows
    };
    let line = (base + 1).min(most);
    ChatScroll {
        base,
        line,
        from_rest: if rows > 3 {
            // The first line the window at rest drew is the last one the page from rest draws.
            len.saturating_sub(rest.start + 1).min(most).max(line)
        } else {
            page.min(most)
        },
        page,
    }
}
