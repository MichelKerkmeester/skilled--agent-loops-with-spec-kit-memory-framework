// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Overlay Layout
// ───────────────────────────────────────────────────────────────────

//! The answer panel's place and its text: the rows it docks to under the pane above it, the lines
//! it draws, the line range each list row and the grant confirm take, the line the cursor mark
//! belongs on and the window the view shows them through.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use unicode_width::UnicodeWidthStr;

use crate::layout::frame::body_rect;
use crate::model::{parse_utc, InboxItem, ItemState};
use crate::state::{Overlay, Phase, State};
use crate::style::metrics::PANEL_MARGIN;
use crate::text::age::{age_label, short_date};
use crate::text::wrap;
use crate::text::{head_within, printable, tail_within};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The rows a docked panel's rule takes at the top of its rectangle.
const RULE_ROWS: u16 = 1;

/// The rows a docked panel leaves blank under its content, where the pane can spare them.
const GAP_ROWS: u16 = 1;

/// The main pane height from which a docked panel leaves its blank row under the content.
const GAP_FROM_ROWS: u16 = 20;

/// The main pane height below which a docked panel draws no rule row and no blank row, so the
/// words themselves keep every row a short screen has.
const BARE_BELOW_ROWS: u16 = 6;

/// The columns a docked panel gives up at each side, so its rule and its words stand one column in
/// from the pane's own edge.
const PANEL_INSET: u16 = PANEL_MARGIN / 2;

/// The columns a reply's number is indented by.
const REPLY_INDENT: usize = 2;

/// The columns between a reply's number and its label.
const REPLY_GAP: usize = 2;

/// The columns the typing mark takes in front of the line the operator types.
const TYPING_MARK: usize = 2;

/// The dot between two parts of one fact line, which a sentence writes as a word and not as a
/// glyph of the sheet.
const SEPARATOR: &str = "\u{b7}";

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The role one run of a content line draws in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// The line's own words: the question, a reply's label.
    Word,
    /// The same words in the panel's bold, for the title line and the reply the keys would send.
    Strong,
    /// The quiet part beside the words: the facts, a reply's number, the status line.
    Quiet,
    /// The status of a refused answer, which keeps the role a refused panel line draws in.
    Failed,
}

/// One run of a content line, in the role the panel draws it in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The characters the run draws.
    pub text: String,
    /// The role the run draws in.
    pub ink: Ink,
}

/// One content line, as the runs the panel draws in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContentLine {
    /// The runs of the line, in draw order. A line with no run draws blank.
    pub runs: Vec<Run>,
}

impl ContentLine {
    /// One line drawn as a single run of one role.
    fn one(text: impl Into<String>, ink: Ink) -> Self {
        Self {
            runs: vec![Run {
                text: text.into(),
                ink,
            }],
        }
    }
}

/// The panel's content at one width and one main pane: its lines, what the question, each list row
/// and the grant confirm take on them, and the lines the view shows at once.
#[derive(Debug, Default)]
pub struct Content {
    /// Every content line, in draw order.
    pub lines: Vec<ContentLine>,
    /// The first line and one past the last line of the question, before the replies that answer it.
    pub question: (usize, usize),
    /// The first line and one past the last line of each list row, in row order. Empty while gone.
    pub rows: Vec<(usize, usize)>,
    /// The first line and one past the last line of the grant's confirming question, while open.
    pub confirm: Option<(usize, usize)>,
    /// The content lines the view shows at once, the marker row aside.
    pub room: usize,
}

/// The prompt's content as drawn lines, with the line range each list row takes.
pub struct ListLayout {
    /// Every content line, in draw order.
    pub lines: Vec<ContentLine>,
    /// The content line that carries the cursor mark, if a row is selected.
    pub mark: Option<usize>,
    /// The first line and one past the last line of each list row, in row order. Empty while gone.
    pub rows: Vec<(usize, usize)>,
    /// The content lines the view shows at once.
    pub room: usize,
    /// The first line and one past the last line of the grant row's confirm question, while open.
    pub confirm: Option<(usize, usize)>,
}

/// The main pane split by an open panel, with the content the panel draws in it.
struct Fit {
    /// The panel's own rectangle, one column in from each side of the pane.
    panel: Rect,
    /// The lines the panel draws, fitted to the rows the pane leaves it.
    content: Content,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The rows a docked panel's rule takes at this main pane.
///
/// Under six rows the pane has no row to spare, so the words of the question keep them all.
pub fn rule_rows(main: Rect) -> u16 {
    match main.height < BARE_BELOW_ROWS {
        true => 0,
        false => RULE_ROWS,
    }
}

/// The rows a docked panel leaves blank under its content at this main pane.
fn gap_rows(main: Rect) -> u16 {
    match main.height >= GAP_FROM_ROWS {
        true => GAP_ROWS,
        false => 0,
    }
}

/// The rows a docked panel has for its content and for the marker row that pages it.
fn capacity(main: Rect) -> usize {
    usize::from(
        main.height
            .saturating_sub(rule_rows(main))
            .saturating_sub(gap_rows(main)),
    )
}

/// The main pane split by a panel that takes the bottom of it under one rule: the rectangle the
/// pane above keeps and the panel's own.
///
/// The panel is one rule row, then the content rows, then one blank row when the pane has twenty
/// rows to spend. Under six rows of main pane it draws no rule row and no blank row, so the words
/// keep the rows a short screen has. It never takes more than the whole pane, and content that
/// does not fit pages through its view.
pub fn dock(main: Rect, content_rows: u16) -> (Rect, Rect) {
    let height = content_rows
        .saturating_add(rule_rows(main))
        .saturating_add(gap_rows(main))
        .min(main.height);
    let kept = main.height.saturating_sub(height);
    let pane = Rect::new(main.x, main.y, main.width, kept);
    let panel = Rect::new(
        main.x.saturating_add(PANEL_INSET),
        main.y.saturating_add(kept),
        main.width.saturating_sub(PANEL_MARGIN),
        height,
    );
    (pane, panel)
}

/// The main pane split by the state's open panel, so the pane above and the panel agree on the
/// rows each of them draws.
///
/// With no panel open the pane keeps every row and the panel's rectangle is empty.
pub fn split(main: Rect, state: &State) -> (Rect, Rect) {
    let Some(overlay) = state.overlay.as_ref() else {
        return (main, Rect::new(main.x, main.bottom(), main.width, 0));
    };
    let row = rows_at(main, state, overlay, capacity(main));
    dock(main, row)
}

/// The content rows an open panel takes at one main pane.
fn rows_at(main: Rect, state: &State, overlay: &Overlay, capacity: usize) -> u16 {
    let width = usize::from(main.width.saturating_sub(PANEL_MARGIN));
    let content = content(state, overlay, width, capacity);
    u16::try_from(content.lines.len().min(capacity)).unwrap_or(u16::MAX)
}

/// The panel's rectangle and its content at one main pane.
fn fit(main: Rect, state: &State, overlay: &Overlay) -> Fit {
    let capacity = capacity(main);
    let width = usize::from(main.width.saturating_sub(PANEL_MARGIN));
    let content = content(state, overlay, width, capacity);
    let row = u16::try_from(content.lines.len().min(capacity)).unwrap_or(u16::MAX);
    Fit {
        panel: dock(main, row).1,
        content,
    }
}

/// The panel's content at one width, fitted to the rows a panel has for it.
///
/// The fit drops the title line first, because the words already say the shape the title names,
/// then the blank rows around the question, because only space is lost. Content that does not fit
/// even in its leanest shape pages through the view, and the marker row it draws takes one of the
/// rows the panel has.
pub fn content(state: &State, overlay: &Overlay, width: usize, capacity: usize) -> Content {
    content_with(state, overlay, width, capacity, true)
}

/// The panel's content with or without the status line it ends on.
///
/// The ask guard measures the question and the replies beside the notice it writes itself, so that
/// notice can never decide whether the ask counts as read. A build with no status line is also what
/// ends the loop a notice that measured the content would open.
fn content_with(
    state: &State,
    overlay: &Overlay,
    width: usize,
    capacity: usize,
    status: bool,
) -> Content {
    let shapes = [(true, true), (false, true), (false, false)];
    let mut leanest = Content::default();
    for (head, gaps) in shapes {
        leanest = build(state, overlay, width, head, gaps, status);
        if leanest.lines.len() <= capacity {
            return leanest;
        }
    }
    leanest.room = capacity.saturating_sub(1);
    leanest
}

/// The panel's content lines at one width, in the shape the fit asks for.
///
/// `head` draws the title line and the blank under it, `gaps` the blank rows around the question
/// and `status` the line the panel ends on.
fn build(
    state: &State,
    overlay: &Overlay,
    width: usize,
    head: bool,
    gaps: bool,
    status: bool,
) -> Content {
    let item = &overlay.item;
    let facts = facts(state, item);
    let question = printable(&item.question);
    let mut content = Content::default();
    if head {
        // The title names the shape the item asks in, and the facts that date it ride beside it.
        content
            .lines
            .extend(with_facts(title(overlay), &facts, width, Ink::Strong));
        content.lines.push(ContentLine::default());
        let start = content.lines.len();
        content.lines.extend(lines_of(&question, width, Ink::Word));
        content.question = (start, content.lines.len());
    } else {
        // The question carries the title's facts once the title line has gone, so the two parts a
        // reader needs first lead the panel together.
        let start = content.lines.len();
        content
            .lines
            .extend(with_facts(&question, &facts, width, Ink::Strong));
        content.question = (start, content.lines.len());
    }
    if gaps {
        content.lines.push(ContentLine::default());
    }
    if overlay.phase == Phase::Gone {
        // A gone item lists what it offered without digits, so no key reads a reply in the list.
        content
            .lines
            .extend(lines_of(&gone_options(overlay), width, Ink::Quiet));
    } else {
        content.rows = replies(state, overlay, width, &mut content.lines);
    }
    // The grant's words stand under the replies that offered it.
    if let Some(grant) = item.grants.as_ref() {
        content.lines.push(ContentLine::default());
        if let Some(ask) = grant_confirm_text(state, overlay) {
            let start = content.lines.len();
            content.lines.extend(lines_of(&ask, width, Ink::Word));
            content.confirm = Some((start, content.lines.len()));
        }
        let facts = format!(
            "{} {SEPARATOR} {}",
            printable(&grant.kind),
            rung_phrase(&grant.rung)
        );
        content.lines.extend(lines_of(&facts, width, Ink::Quiet));
    }
    // The command is the failure's next step, so it wraps instead of clipping at the panel's edge.
    if let Some(rerun) = overlay.rerun.as_deref() {
        content.lines.push(ContentLine::default());
        content
            .lines
            .extend(lines_of(&format!("Re-run: {rerun}"), width, Ink::Word));
    }
    // The status line says nothing while the answer is ready to send.
    if status {
        if let Some(line) = status_text(state, overlay) {
            content.lines.push(ContentLine::default());
            // A refused answer is the panel's one failure, so its own words keep the role the sheet
            // holds for a panel line that was refused.
            let ink = match overlay.phase {
                Phase::Refused(_) if grant_confirm_text(state, overlay).is_none() => Ink::Failed,
                _ => Ink::Quiet,
            };
            content.lines.extend(lines_of(&line, width, ink));
        }
    }
    // The typed line is the last content line, so the cursor and the typing scroll both land on it.
    if overlay.phase == Phase::Typing || !overlay.buffer.is_empty() {
        content.lines.push(ContentLine::default());
        let (value, _) = answer_value(&overlay.buffer, overlay.caret, width);
        content.lines.push(ContentLine::one(value, Ink::Word));
    }
    content.room = content.lines.len();
    content
}

/// The numbered replies, with the line range each of them takes.
fn replies(
    state: &State,
    overlay: &Overlay,
    width: usize,
    lines: &mut Vec<ContentLine>,
) -> Vec<(usize, usize)> {
    let list = crate::state::list_rows(overlay);
    let number = list.len().to_string().len();
    let indent = REPLY_INDENT + number + REPLY_GAP;
    let budget = width.saturating_sub(indent).max(1);
    let mut rows: Vec<(usize, usize)> = Vec::with_capacity(list.len());
    for (index, row) in list.iter().enumerate() {
        let start = lines.len();
        let bot = crate::state::bot_name_with_id(state, &overlay.item.bot_id);
        let label = crate::state::row_label(overlay, *row, &bot, state.now, state.local_offset);
        // The reply the keys would send draws bold, and the panel puts the mark in the columns its
        // number is indented by.
        let ink = match state.overlay_view.cursor {
            Some(chosen) if chosen == index => Ink::Strong,
            _ => Ink::Word,
        };
        for (at, piece) in wrap(&label, budget).into_iter().enumerate() {
            let mut runs = Vec::with_capacity(3);
            if at == 0 {
                runs.push(Run {
                    text: " ".repeat(REPLY_INDENT),
                    ink: Ink::Word,
                });
                runs.push(Run {
                    text: format!("{:>number$}. ", index + 1),
                    ink: Ink::Quiet,
                });
            } else {
                runs.push(Run {
                    text: " ".repeat(indent),
                    ink,
                });
            }
            runs.push(Run { text: piece, ink });
            lines.push(ContentLine { runs });
        }
        rows.push((start, lines.len()));
    }
    rows
}

/// One line of the panel's words, wrapped at the panel's width.
fn lines_of(text: &str, width: usize, ink: Ink) -> Vec<ContentLine> {
    wrap(text, width)
        .into_iter()
        .map(|piece| ContentLine::one(piece, ink))
        .collect()
}

/// The words of a line and the facts that date them, on one line where the panel holds both.
///
/// A panel too narrow for the facts drops them rather than spend on them the rows its words need,
/// which is what the floor frame shows.
fn with_facts(words: &str, facts: &str, width: usize, ink: Ink) -> Vec<ContentLine> {
    let mut lines = lines_of(words, width, ink);
    let both = UnicodeWidthStr::width(words) + REPLY_INDENT + UnicodeWidthStr::width(facts);
    if both <= width {
        if let Some(last) = lines.last_mut() {
            last.runs.push(Run {
                text: format!("{}{facts}", " ".repeat(REPLY_INDENT)),
                ink: Ink::Quiet,
            });
        }
    }
    lines
}

/// The word the panel's first line opens with: the permission a decision asks for, or the
/// question any other item asks.
fn title(overlay: &Overlay) -> &'static str {
    // An item that offers replies asks a question, and one that offers none asks a permission.
    match overlay.options.is_empty() {
        true => "Permission needed",
        false => "Question",
    }
}

/// The item's facts: the bot and the age of the timestamp that matters, with the state word only
/// where the state is not open.
fn facts(state: &State, item: &InboxItem) -> String {
    // An expired item dates itself by the moment it stopped being answerable.
    let at = match item.state {
        ItemState::Expired => &item.expires_at,
        _ => &item.at,
    };
    let age = match parse_utc(at) {
        Some(at) => age_label(state.now, at),
        None => "?".to_string(),
    };
    let mut parts = vec![
        printable(&crate::state::bot_name_with_id(state, &item.bot_id)),
        age,
    ];
    if item.state != ItemState::Open {
        parts.push(printable(item.state.as_str()));
    }
    parts.join(&format!(" {SEPARATOR} "))
}

/// The reason a grant's rung names, in the words a reader meets it as.
fn rung_phrase(rung: &str) -> String {
    match rung {
        "kind" => "asks because of its kind".to_string(),
        "rule" => "asks because of a rule".to_string(),
        "auto-review" => "asks after an auto-review".to_string(),
        "extra-vigilant" => "asks because it is extra vigilant".to_string(),
        "bot" => "asks because its bot always asks".to_string(),
        other => printable(other),
    }
}

/// The gone panel's list of the replies the item offered, or the word none.
fn gone_options(overlay: &Overlay) -> String {
    if overlay.options.is_empty() {
        return "none".to_string();
    }
    let joined: Vec<String> = overlay
        .options
        .iter()
        .map(|option| printable(option))
        .collect();
    joined.join(", ")
}

/// Whether the view shows the last line of the question, which is the ask the panel opened for.
///
/// An idle panel is measured without its status line, so the notice the ask guard writes can never
/// decide whether the ask counts as read. Any other phase draws a status line of its own, such as a
/// refusal's, which pages the panel sooner, so the measure counts it as the panel draws it.
pub fn ask_shown(state: &State, overlay: &Overlay) -> bool {
    let main = body_rect(state);
    let width = usize::from(main.width.saturating_sub(PANEL_MARGIN));
    let status = overlay.phase != Phase::Idle;
    let content = content_with(state, overlay, width, capacity(main), status);
    let room = content.room;
    if room == 0 {
        // A panel with no row left for its words shows no line of the question.
        return false;
    }
    let max_top = content.lines.len().saturating_sub(room);
    let top = state.overlay_view.top.min(max_top);
    let (_, end) = content.question;
    // The range ends one past the question's last line, so that line is in the view when the end
    // stands past the top row and no further than the last row the view draws.
    end > top && end <= top.saturating_add(room)
}

/// The status line the panel draws, or nothing while it has no more to say than ready.
pub fn status_text(state: &State, overlay: &Overlay) -> Option<String> {
    // A confirm line waits on Enter, so the status says that nothing has been written yet.
    if grant_confirm_text(state, overlay).is_some() {
        return Some(format!(
            "waiting for Enter {SEPARATOR} nothing is written yet"
        ));
    }
    // The one key that approves without a confirm waits on the ask, so the status names the line
    // the operator has to read before that key will act. A refused panel keeps its own words and a
    // gone one says so, because those are the more urgent sentences.
    if overlay.phase == Phase::Idle && overlay.options.is_empty() && !ask_shown(state, overlay) {
        return Some("read the ask first".to_string());
    }
    match &overlay.phase {
        Phase::Idle => None,
        Phase::Typing => Some(format!("typing {SEPARATOR} single-key shortcuts paused")),
        Phase::Sending => Some("sending\u{2026}  keys locked".to_string()),
        Phase::Refused(line) => Some(printable(line.lines().next().unwrap_or(""))),
        Phase::Gone => Some("This item is no longer open. Esc closes.".to_string()),
    }
}

/// The grant row's confirming question, naming the kind, the bot and the expiry in the reader's own
/// zone, while it is open.
///
/// It is drawn only on an open decision item that carries a grant, so a choice item, a typed
/// answer and a gone or sending item never show it.
pub fn grant_confirm_text(state: &State, overlay: &Overlay) -> Option<String> {
    if !state.overlay_view.confirm
        || !overlay.options.is_empty()
        || !matches!(overlay.phase, Phase::Idle | Phase::Refused(_))
    {
        return None;
    }
    let grant = overlay.item.grants.as_ref()?;
    Some(format!(
        "Approve this and stop asking for {} from {} until {}?",
        printable(&grant.kind),
        printable(&crate::state::bot_name_with_id(state, &overlay.item.bot_id)),
        short_date(
            state.now,
            crate::state::grant_expiry(state.now),
            state.local_offset
        )
    ))
}

/// The typed line as the panel draws it, with the caret's display column inside that value.
///
/// The value starts with the panel's `> ` mark, so a drawn column counts from the value's first
/// column. A line wider than the panel keeps the caret in view: the text before the caret keeps
/// its tail and the text after it keeps its head, so an edit in the middle of a long answer stays
/// visible.
pub fn answer_value(buffer: &str, caret: usize, width: usize) -> (String, usize) {
    let text = printable(buffer);
    let budget = width.saturating_sub(TYPING_MARK);
    let total = text.chars().count();
    let caret = caret.min(total);
    if UnicodeWidthStr::width(text.as_str()) <= budget {
        let before: String = text.chars().take(caret).collect();
        let column = 2 + UnicodeWidthStr::width(before.as_str());
        return (format!("> {text}"), column);
    }
    if caret == total {
        let tail = tail_within(&text, budget);
        let column = 2 + UnicodeWidthStr::width(tail.as_str());
        return (format!("> {tail}"), column);
    }
    let before: String = text.chars().take(caret).collect();
    let tail = tail_within(&before, budget.saturating_sub(1));
    let kept = UnicodeWidthStr::width(tail.as_str());
    let after: String = text.chars().skip(caret).collect();
    let rest = head_within(&after, budget.saturating_sub(kept));
    (format!("> {tail}{rest}"), 2 + kept)
}

/// The panel's inner width and the number of content lines its view shows at once.
pub fn view_size(state: &State, overlay: &Overlay) -> (usize, usize) {
    let placed = fit(body_rect(state), state, overlay);
    (usize::from(placed.panel.width), placed.content.room)
}

/// The list row an open panel draws at one screen cell, so a click picks it the way the arrows
/// and `Enter` would. The window is the one the panel draws: its rule, the marker that counts the
/// lines above when it stands at the top, then the content lines from the view's top.
pub fn list_row_at(state: &State, column: u16, row: u16) -> Option<usize> {
    let overlay = state.overlay.as_ref()?;
    let main = body_rect(state);
    let (_, panel) = split(main, state);
    if column < panel.x || column >= panel.right() || row < panel.y || row >= panel.bottom() {
        return None;
    }
    let layout = layout(state, overlay);
    let top = state
        .overlay_view
        .top
        .min(layout.lines.len().saturating_sub(layout.room));
    let hidden_below = layout
        .lines
        .len()
        .saturating_sub(top.saturating_add(layout.room));
    let marker_at_top = (top > 0 || hidden_below > 0) && hidden_below == 0;
    let first = usize::from(panel.y)
        .saturating_add(usize::from(rule_rows(main)))
        .saturating_add(usize::from(marker_at_top));
    let offset = usize::from(row).checked_sub(first)?;
    if offset >= layout.room {
        return None;
    }
    let line = top.saturating_add(offset);
    layout
        .rows
        .iter()
        .position(|(start, end)| line >= *start && line < *end)
}

/// Lays out the prompt's content for the state's current size.
pub fn layout(state: &State, overlay: &Overlay) -> ListLayout {
    let placed = fit(body_rect(state), state, overlay);
    let room = placed.content.room;
    let max_top = placed.content.lines.len().saturating_sub(room);
    let top = state.overlay_view.top.min(max_top);
    let mark = mark_line(&placed.content, top, state.overlay_view.cursor);
    ListLayout {
        lines: placed.content.lines,
        mark,
        rows: placed.content.rows,
        room,
        confirm: placed.content.confirm,
    }
}

/// The content line the cursor mark belongs on, while the content holds the row the cursor is on.
fn mark_line(content: &Content, top: usize, cursor: Option<usize>) -> Option<usize> {
    let index = cursor?;
    let &(start, end) = content.rows.get(index)?;
    // The mark follows the row into the view when its first line has scrolled above.
    Some(if start < top && end > top { top } else { start })
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::ItemId;
    use crate::model::Grant;
    use crate::state::{OverlayView, Size};
    use unicode_width::UnicodeWidthStr;

    /// The clock every case in this module reads.
    const NOW: i64 = 1_795_641_244_000;

    /// The decision item: one question and no replies of its own.
    fn decision_item() -> InboxItem {
        InboxItem {
            id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
            bot_id: "hello".to_string(),
            question: "Ship the release?".to_string(),
            state: ItemState::Open,
            at: "2026-11-25T21:12:04.000Z".to_string(),
            expires_at: "2026-11-26T21:12:04.000Z".to_string(),
            ..InboxItem::default()
        }
    }

    /// The choice item: one question and two replies.
    fn choice_item() -> InboxItem {
        InboxItem {
            id: ItemId("20261125T210504Z-3f9d2b11".to_string()),
            bot_id: "digest".to_string(),
            question: "Which channel?".to_string(),
            state: ItemState::Open,
            at: "2026-11-25T21:05:04.000Z".to_string(),
            expires_at: "2026-11-26T21:05:04.000Z".to_string(),
            options: vec!["email".to_string(), "chat".to_string()],
            ..InboxItem::default()
        }
    }

    /// The overlay of one item, in the phase the answer flow opens it in.
    fn overlay_of(item: InboxItem) -> Overlay {
        Overlay {
            item_id: item.id.clone(),
            options: item.options.clone(),
            item,
            phase: Phase::Idle,
            buffer: String::new(),
            caret: 0,
            rerun: None,
        }
    }

    /// A state whose overlay view names one reply, which is the one the keys would send.
    fn state_with(cursor: Option<usize>) -> State {
        State {
            now: NOW,
            overlay_view: OverlayView {
                cursor,
                ..OverlayView::default()
            },
            ..State::default()
        }
    }

    /// The words of one content line, as the panel draws them.
    fn words(line: &ContentLine) -> String {
        line.runs.iter().map(|run| run.text.as_str()).collect()
    }

    /// The words of every content line, so a case reads as the panel's own text.
    fn drawn(content: &Content) -> Vec<String> {
        content.lines.iter().map(words).collect()
    }

    /// `dock` gives the pane the rows above the panel and the panel the rule, the content and the
    /// blank row a tall pane can spare.
    #[test]
    fn dock_takes_the_bottom_of_the_pane_under_one_rule() {
        let main = Rect::new(0, 2, 80, 35);
        let (pane, panel) = dock(main, 7);
        assert_eq!(pane, Rect::new(0, 2, 80, 26));
        assert_eq!(panel, Rect::new(1, 28, 78, 9));
    }

    /// The blank row under the content is drawn only from twenty rows of main pane, and the rule
    /// row only from six, so a short pane spends its rows on the words.
    #[test]
    fn dock_keeps_its_rule_and_its_blank_row_only_where_the_pane_can_spare_them() {
        let (_, tall) = dock(Rect::new(0, 2, 80, 20), 5);
        assert_eq!(tall, Rect::new(1, 15, 78, 7));
        let (_, short) = dock(Rect::new(0, 2, 80, 19), 5);
        assert_eq!(short, Rect::new(1, 15, 78, 6));
        let (_, floor) = dock(Rect::new(0, 2, 24, 3), 3);
        assert_eq!(floor, Rect::new(1, 2, 22, 3));
    }

    /// A panel never takes more than the whole pane it docks to.
    #[test]
    fn dock_never_takes_more_than_the_pane() {
        let main = Rect::new(0, 2, 24, 4);
        let (pane, panel) = dock(main, 40);
        assert_eq!(pane, Rect::new(0, 2, 24, 0));
        assert_eq!(panel, Rect::new(1, 2, 22, 4));
    }

    /// The content a pane holds whole keeps its title line and its blank rows.
    #[test]
    fn content_keeps_the_title_line_where_the_panel_holds_it() {
        // The ask guard measures the question at the state's own screen, so the fixture carries
        // the size this content is built for: a main pane of twenty rows and eighty columns,
        // which leaves the panel seventy-eight columns and eighteen rows.
        let mut state = state_with(None);
        state.size = Size { cols: 80, rows: 25 };
        let overlay = overlay_of(decision_item());
        let content = content(&state, &overlay, 78, 18);
        assert_eq!(
            drawn(&content),
            vec![
                "Permission needed  hello \u{b7} 2m ago",
                "",
                "Ship the release?",
                "",
                "  1. Approve once",
                "  2. Deny",
                "  3. Type an answer\u{2026}",
            ]
        );
        assert_eq!(content.room, 7);
        assert_eq!(content.rows, vec![(4, 5), (5, 6), (6, 7)]);
    }

    /// A panel that does not hold the whole content drops the title line first and stands its
    /// facts after the question, then drops the blank rows around it.
    #[test]
    fn content_drops_the_title_then_the_blank_rows() {
        // The ask guard measures the question at the state's own screen, so the fixture carries
        // the size this content is built for: a main pane of seven rows and eighty columns, which
        // leaves the panel seventy-eight columns and six rows.
        let mut state = state_with(None);
        state.size = Size { cols: 80, rows: 12 };
        let overlay = overlay_of(decision_item());
        let lean = content(&state, &overlay, 78, 6);
        assert_eq!(
            drawn(&lean),
            vec![
                "Ship the release?  hello \u{b7} 2m ago",
                "",
                "  1. Approve once",
                "  2. Deny",
                "  3. Type an answer\u{2026}",
            ]
        );
        let leaner = content(&state, &overlay, 78, 4);
        assert_eq!(
            drawn(&leaner),
            vec![
                "Ship the release?  hello \u{b7} 2m ago",
                "  1. Approve once",
                "  2. Deny",
                "  3. Type an answer\u{2026}",
            ]
        );
    }

    /// Content that does not fit even without its title and its blank rows pages, and the marker
    /// row it draws takes one of the rows the panel has. The fixture is the default state, whose
    /// screen has no rows, so the ask guard finds no row for the question and the two rows of its
    /// notice are part of the panel.
    #[test]
    fn content_pages_what_it_cannot_hold() {
        let state = state_with(None);
        let overlay = overlay_of(decision_item());
        let content = content(&state, &overlay, 78, 3);
        assert_eq!(content.lines.len(), 6);
        assert_eq!(words(&content.lines[5]), "read the ask first");
        assert_eq!(content.room, 2);
        assert_eq!(content.rows, vec![(1, 2), (2, 3), (3, 4)]);
    }

    /// A reply the keys would send draws bold, and its number keeps the quiet role.
    #[test]
    fn content_marks_the_reply_the_keys_would_send() {
        let state = state_with(Some(1));
        let overlay = overlay_of(choice_item());
        let content = content(&state, &overlay, 78, 18);
        let reply = &content.lines[4];
        assert_eq!(words(reply), "  1. email");
        assert_eq!(reply.runs[2].ink, Ink::Word);
        let chosen = &content.lines[5];
        assert_eq!(words(chosen), "  2. chat");
        assert_eq!(chosen.runs[2].ink, Ink::Strong);
    }

    /// The grant's facts name the kind and the rung that made its bot ask, one phrase a rung.
    #[test]
    fn content_names_the_reason_a_grant_rung_gives() {
        for (rung, phrase) in [
            ("kind", "asks because of its kind"),
            ("rule", "asks because of a rule"),
            ("auto-review", "asks after an auto-review"),
            ("extra-vigilant", "asks because it is extra vigilant"),
            ("bot", "asks because its bot always asks"),
            ("other", "other"),
        ] {
            assert_eq!(rung_phrase(rung), phrase);
        }
        let mut item = decision_item();
        item.grants = Some(Grant {
            kind: "post".to_string(),
            rung: "kind".to_string(),
        });
        let state = state_with(None);
        let overlay = overlay_of(item);
        let content = content(&state, &overlay, 78, 18);
        assert!(
            drawn(&content).contains(&"post \u{b7} asks because of its kind".to_string()),
            "{:?}",
            drawn(&content)
        );
    }

    /// The status line is drawn only where it says more than ready.
    #[test]
    fn content_draws_the_status_line_only_where_it_says_something() {
        let state = state_with(None);
        let overlay = overlay_of(decision_item());
        let ready = content(&state, &overlay, 78, 18);
        assert!(!drawn(&ready).iter().any(|line| line.contains("ready")));
        let typing = Overlay {
            phase: Phase::Typing,
            ..overlay_of(decision_item())
        };
        let drawn = drawn(&content(&state, &typing, 78, 18));
        assert!(drawn.contains(&"typing \u{b7} single-key shortcuts paused".to_string()));
    }

    /// A caret inside a line wider than the panel keeps its own column inside the drawn value.
    #[test]
    fn answer_value_keeps_the_caret_in_view() {
        let text = "0123456789".repeat(20);
        let (value, column) = answer_value(&text, 10, 60);
        assert!(
            column < UnicodeWidthStr::width(value.as_str()),
            "the column {column} is outside {value:?}"
        );
        assert!(value.contains("0123456789"), "{value:?}");
    }
}
