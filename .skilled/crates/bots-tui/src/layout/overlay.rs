// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Overlay Layout
// ───────────────────────────────────────────────────────────────────

//! The answer panel's text: its lines, the line range each list row and the grant confirm take,
//! the line the cursor mark belongs on and the window the view shows them through.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use unicode_width::UnicodeWidthStr;

use crate::layout::frame::body_rect;
use crate::model::{parse_utc, InboxItem, ItemState};
use crate::state::{wrap, Overlay, Phase, State};
use crate::style::metrics::{
    PANEL_MARGIN, PANEL_MAX_COLS, PANEL_PADDING, PROMPT_LABEL, PROMPT_MAX_ROWS,
};
use crate::text::age::age_label;
use crate::text::{head_within, printable, tail_within};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The prompt's content as drawn lines, with the line range each list row takes.
pub struct ListLayout {
    /// Every content line above the status row, in draw order.
    pub lines: Vec<String>,
    /// The content line that carries the cursor mark, if a row is selected.
    pub mark: Option<usize>,
    /// The first line and one past the last line of each list row, in row order. Empty while gone.
    pub rows: Vec<(usize, usize)>,
    /// The content lines the view shows at once, the inner height less the status row.
    pub room: usize,
    /// The first line and one past the last line of the grant row's confirm line, while it is open.
    pub confirm: Option<(usize, usize)>,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One field line: a fixed key, then the value the caller already made printable.
pub fn field(key: &str, value: &str) -> String {
    format!("{key:<width$}{value}", width = PROMPT_LABEL)
}

/// The panel's rectangle, centred in the body and never wider than the body allows.
pub fn overlay_rect(body: Rect) -> Rect {
    let width = body.width.saturating_sub(PANEL_MARGIN).min(PANEL_MAX_COLS);
    let height = body.height.min(PROMPT_MAX_ROWS);
    let x = body.x.saturating_add(body.width.saturating_sub(width) / 2);
    let y = body
        .y
        .saturating_add(body.height.saturating_sub(height) / 2);
    Rect::new(x, y, width, height)
}

/// The status line the panel draws on its last inner row.
pub fn status_text(overlay: &Overlay) -> String {
    let value = match &overlay.phase {
        Phase::Idle => "ready".to_string(),
        Phase::Typing => "typing \u{b7} single-key shortcuts paused".to_string(),
        Phase::Sending => "sending\u{2026}  keys locked".to_string(),
        Phase::Refused(line) => printable(line.lines().next().unwrap_or("")),
        Phase::Gone => "This item is no longer open. Esc closes.".to_string(),
    };
    field("status", &value)
}

/// The grant row's confirm line, naming the kind, the bot and the expiry, while it is open.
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
        printable(&overlay.item.bot_id),
        crate::model::until_label(state.now, crate::state::grant_expiry(state.now))
    ))
}

/// The typed line as the panel draws it, with the caret's display column inside that value.
///
/// The value starts with the panel's `> ` mark, so a drawn column counts from the value's first
/// column rather than from the line's. A line wider than the panel keeps the caret in view: the
/// text before the caret keeps its tail and the text after it keeps its head, so an edit in the
/// middle of a long answer stays visible.
pub fn answer_value(buffer: &str, caret: usize, width: usize) -> (String, usize) {
    let text = printable(buffer);
    let budget = width.saturating_sub(PROMPT_LABEL + 2);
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

/// The panel's inner width and its view height for the state's current terminal size.
pub fn view_size(state: &State) -> (usize, usize) {
    // The panel draws in the main pane, so it is measured there and not across a sidebar.
    let body = body_rect(state);
    let rect = overlay_rect(body);
    (
        usize::from(rect.width.saturating_sub(2 + 2 * PANEL_PADDING)),
        usize::from(rect.height.saturating_sub(3)),
    )
}

/// Lays out the prompt's content for the state's current size.
pub fn layout(state: &State, overlay: &Overlay) -> ListLayout {
    let (width, room) = view_size(state);
    let (lines, rows, confirm) = content_rows(state, overlay, width);
    let max_top = lines.len().saturating_sub(room);
    let top = state.overlay_view.top.min(max_top);
    let mut mark = None;
    if let Some(index) = state.overlay_view.cursor {
        if let Some(&(start, end)) = rows.get(index) {
            // The mark follows the row into the view when its first line has scrolled above.
            mark = Some(if start < top && end > top { top } else { start });
        }
    }
    ListLayout {
        lines,
        rows,
        mark,
        room,
        confirm,
    }
}

/// The panel lines above the status line, in the order the frame draws them, with the start line
/// of the cursor's row beside them.
pub fn content(state: &State, overlay: &Overlay, width: usize) -> (Vec<String>, Option<usize>) {
    let (lines, rows, _) = content_rows(state, overlay, width);
    let mark = state
        .overlay_view
        .cursor
        .and_then(|index| rows.get(index).map(|&(start, _)| start));
    (lines, mark)
}

/// The panel's content lines and the line range each list row takes, before the view scrolls.
// Both callers destructure the three parts in place, so a named type would add a hop and no field.
#[allow(clippy::type_complexity)]
fn content_rows(
    state: &State,
    overlay: &Overlay,
    width: usize,
) -> (Vec<String>, Vec<(usize, usize)>, Option<(usize, usize)>) {
    let item = &overlay.item;
    let mut lines: Vec<String> = Vec::new();
    lines.extend(wrap(&head(state, item), width));
    lines.push(String::new());
    lines.extend(wrap(&printable(&item.question), width));
    lines.push(String::new());
    let mut rows: Vec<(usize, usize)> = Vec::new();
    if overlay.phase == Phase::Gone {
        lines.extend(wrap(&gone_options(overlay), width));
    } else {
        let list = crate::state::list_rows(overlay);
        let number_width = list.len().to_string().len();
        let indent = 2 + number_width + 2;
        let budget = width.saturating_sub(indent).max(1);
        for (index, row) in list.iter().enumerate() {
            let start = lines.len();
            let label = crate::state::row_label(overlay, *row, state.now);
            for (at, piece) in wrap(&label, budget).into_iter().enumerate() {
                if at == 0 {
                    lines.push(format!("  {:>number_width$}. {piece}", index + 1));
                } else {
                    lines.push(format!("{}{piece}", " ".repeat(indent)));
                }
            }
            rows.push((start, lines.len()));
        }
    }
    if let Some(grant) = item.grants.as_ref() {
        // The list sits between the question and the grant, so the grant keeps a blank row of its own.
        if overlay.phase != Phase::Gone {
            lines.push(String::new());
        }
        lines.extend(wrap(
            &field(
                "grant",
                &format!(
                    "kind {} \u{b7} rung {}",
                    printable(&grant.kind),
                    printable(&grant.rung)
                ),
            ),
            width,
        ));
    }
    if let Some(rerun) = overlay.rerun.as_deref() {
        // The command is the failure's next step, so it wraps instead of clipping at the panel edge.
        lines.push(String::new());
        lines.extend(wrap(&format!("Re-run: {rerun}"), width));
    }
    // The confirm line sits under the grant it would give, so the operator reads both before Enter.
    let mut confirm: Option<(usize, usize)> = None;
    if let Some(text) = grant_confirm_text(state, overlay) {
        lines.push(String::new());
        let start = lines.len();
        lines.extend(wrap(&field("confirm", &text), width));
        confirm = Some((start, lines.len()));
    }
    // The typed line is the last content line, so the cursor and the typing scroll both land on it.
    if overlay.phase == Phase::Typing || !overlay.buffer.is_empty() {
        lines.push(String::new());
        let (value, _) = answer_value(&overlay.buffer, overlay.caret, width);
        lines.push(field("answer", &value));
    }
    (lines, rows, confirm)
}

/// The gone panel's options line: every option on one line, or the word none.
fn gone_options(overlay: &Overlay) -> String {
    if overlay.options.is_empty() {
        return field("options", "none");
    }
    let joined: Vec<String> = overlay
        .options
        .iter()
        .map(|option| printable(option))
        .collect();
    field("options", &joined.join(", "))
}

/// The item's first line: the bot, the state word and the age of the timestamp that matters.
fn head(state: &State, item: &InboxItem) -> String {
    let at = if item.state == ItemState::Expired {
        &item.expires_at
    } else {
        &item.at
    };
    let age = match parse_utc(at) {
        Some(at) => age_label(state.now, at),
        None => "?".to_string(),
    };
    format!(
        "{} \u{b7} {} \u{b7} {}",
        printable(&item.bot_id),
        printable(item.state.as_str()),
        age
    )
}
