// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Overlay
// ───────────────────────────────────────────────────────────────────

//! The decision and choice overlay: the item, its options, its grant, the typed line, the re-run command and the `Phase` it is in.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Clear, Padding, Paragraph};
use ratatui::Frame;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::model::{parse_utc, InboxItem, ItemState};
use crate::state::{wrap, Overlay, Phase, State};
use crate::theme::{self, Theme};
use crate::view::{header, panes};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The columns a field's key takes, so every value in the panel starts in the same column.
pub const LABEL_WIDTH: usize = 9;

/// The two cells the cursor mark takes at the start of a content line.
const MARK: &str = "\u{276f} ";

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The prompt's content as drawn lines, with the line range each list row takes.
pub struct ListLayout {
    /// Every content line above the status row, in draw order, the cursor mark included.
    pub lines: Vec<String>,
    /// The first line and one past the last line of each list row, in row order. Empty while gone.
    pub rows: Vec<(usize, usize)>,
    /// The content lines the view shows at once, the inner height less the status row.
    pub room: usize,
    /// The first line and one past the last line of the grant row's confirm line, while it is open.
    pub confirm: Option<(usize, usize)>,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One field line: a fixed key, then the value the caller already made printable.
pub fn field(key: &str, value: &str) -> String {
    format!("{key:<9}{value}")
}

/// The panel's rectangle, centred in the body and never wider than the body allows.
pub fn overlay_rect(body: Rect) -> Rect {
    let width = body.width.saturating_sub(2).min(100);
    let height = body.height.min(17);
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
        Phase::Refused(line) => theme::printable(line.lines().next().unwrap_or("")),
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
        theme::printable(&grant.kind),
        theme::printable(&overlay.item.bot_id),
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
    let text = theme::printable(buffer);
    let budget = width.saturating_sub(LABEL_WIDTH + 2);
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

/// The head of a line that fits a display width, so the text after the caret stops at the edge.
fn head_within(text: &str, width: usize) -> String {
    let mut kept = String::new();
    let mut used: usize = 0;
    for c in text.chars() {
        let step = UnicodeWidthChar::width(c).unwrap_or(0);
        if used.saturating_add(step) > width {
            break;
        }
        kept.push(c);
        used += step;
    }
    kept
}

/// The tail of a line that fits a display width, so the end of a long line stays in view.
fn tail_within(text: &str, width: usize) -> String {
    if UnicodeWidthStr::width(text) <= width {
        return text.to_string();
    }
    let mut kept: Vec<char> = Vec::new();
    let mut used: usize = 0;
    for c in text.chars().rev() {
        let step = UnicodeWidthChar::width(c).unwrap_or(0);
        if used.saturating_add(step) > width {
            break;
        }
        kept.push(c);
        used += step;
    }
    kept.iter().rev().collect()
}

/// The panel's inner width and its view height for the state's current terminal size.
pub fn view_size(state: &State) -> (usize, usize) {
    let body = crate::view::bands(Rect::new(0, 0, state.size.cols, state.size.rows)).body;
    let rect = overlay_rect(body);
    (
        usize::from(rect.width.saturating_sub(4)),
        usize::from(rect.height.saturating_sub(3)),
    )
}

/// Lays out the prompt's content for the state's current size.
pub fn layout(state: &State, overlay: &Overlay) -> ListLayout {
    let (width, room) = view_size(state);
    let (mut lines, rows, confirm) = content_rows(state, overlay, width);
    let max_top = lines.len().saturating_sub(room);
    let top = state.overlay_view.top.min(max_top);
    if let Some(index) = state.overlay_view.cursor {
        if let Some(&(start, end)) = rows.get(index) {
            // The mark follows the row into the view when its first line has scrolled above.
            let at = if start < top && end > top { top } else { start };
            mark_line(&mut lines, at);
        }
    }
    ListLayout {
        lines,
        rows,
        room,
        confirm,
    }
}

/// The panel lines above the status line, in the order the frame draws them.
pub fn content(state: &State, overlay: &Overlay, width: usize) -> Vec<String> {
    let (mut lines, rows, _) = content_rows(state, overlay, width);
    if let Some(index) = state.overlay_view.cursor {
        if let Some(&(start, _)) = rows.get(index) {
            mark_line(&mut lines, start);
        }
    }
    lines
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
    lines.extend(wrap(&theme::printable(&item.question), width));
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
                    theme::printable(&grant.kind),
                    theme::printable(&grant.rung)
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
        .map(|option| theme::printable(option))
        .collect();
    field("options", &joined.join(", "))
}

/// Puts the cursor mark at the start of one content line, in place of its first two cells.
fn mark_line(lines: &mut [String], at: usize) {
    if let Some(line) = lines.get_mut(at) {
        let rest: String = line.chars().skip(2).collect();
        *line = format!("{MARK}{rest}");
    }
}

/// The item's first line: the bot, the state word and the age of the timestamp that matters.
fn head(state: &State, item: &InboxItem) -> String {
    let at = if item.state == ItemState::Expired {
        &item.expires_at
    } else {
        &item.at
    };
    let age = match parse_utc(at) {
        Some(at) => header::age_label(state.now, at),
        None => "?".to_string(),
    };
    format!(
        "{} \u{b7} {} \u{b7} {}",
        theme::printable(&item.bot_id),
        theme::printable(item.state.as_str()),
        age
    )
}

/// Draws the panel over the body, or nothing when no overlay is open.
pub fn draw(frame: &mut Frame, body: Rect, state: &State, theme: &Theme) {
    let Some(overlay) = state.overlay.as_ref() else {
        return;
    };
    // The body outside the panel draws blank, so no pane row shows under the overlay.
    frame.render_widget(Clear, body);
    let rect = overlay_rect(body);
    let colors = theme.colors();
    let base = if overlay.phase == Phase::Sending {
        colors.dim
    } else {
        colors.text
    };
    let style = Style::default().fg(base);
    let width = view_size(state).0;
    let layout = layout(state, overlay);
    let max_top = layout.lines.len().saturating_sub(layout.room);
    let top = state.overlay_view.top.min(max_top);
    let hidden_above = top;
    let hidden_below = layout
        .lines
        .len()
        .saturating_sub(top.saturating_add(layout.room));
    // The title names the shape, so a choice item is not read as a yes or no decision.
    let title = if overlay.options.is_empty() {
        " Approval "
    } else {
        " Question "
    };
    let mut block = Block::bordered()
        .title(title)
        .padding(Padding::horizontal(1))
        .style(style);
    if hidden_above > 0 {
        block = block.title_top(Line::from(format!(" \u{2191}{hidden_above} ")).right_aligned());
    }
    if hidden_below > 0 {
        block = block.title_bottom(Line::from(format!(" \u{2193}{hidden_below} ")).right_aligned());
    }
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    if inner.width == 0 || inner.height == 0 {
        return;
    }
    // The status line keeps the last inner row, so the view takes the rows above it.
    let room = layout.room;
    let rows = u16::try_from(room).unwrap_or(u16::MAX);
    let drawn: Vec<Line> = layout
        .lines
        .iter()
        .skip(top)
        .take(room)
        .map(|line| Line::styled(panes::clip(line, width, theme.ascii), style))
        .collect();
    frame.render_widget(
        Paragraph::new(drawn).style(style),
        Rect::new(inner.x, inner.y, inner.width, rows),
    );
    // A confirm line waits on Enter, so the status says that nothing has been written yet.
    let confirming = grant_confirm_text(state, overlay).is_some();
    let status = if confirming {
        field("status", "waiting for Enter \u{b7} nothing is written yet")
    } else {
        status_text(overlay)
    };
    let status_style = if matches!(overlay.phase, Phase::Refused(_)) && !confirming {
        Style::default().fg(colors.error)
    } else {
        style
    };
    frame.render_widget(
        Paragraph::new(panes::clip(&status, width, theme.ascii)).style(status_style),
        Rect::new(inner.x, inner.y.saturating_add(rows), inner.width, 1),
    );
    if overlay.phase == Phase::Typing {
        // The cursor sits on the caret's cell, so the operator sees where typing lands.
        let index = layout.lines.len().saturating_sub(1);
        if index >= top && index < top.saturating_add(room) {
            let (_, column) = answer_value(&overlay.buffer, overlay.caret, width);
            let x = inner
                .x
                .saturating_add(u16::try_from(LABEL_WIDTH + column).unwrap_or(u16::MAX));
            let y = inner
                .y
                .saturating_add(u16::try_from(index - top).unwrap_or(u16::MAX));
            if x < inner.x.saturating_add(inner.width) && y < inner.y.saturating_add(inner.height) {
                frame.set_cursor_position((x, y));
            }
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{self, FooterLine, Key};
    use crate::model::Grant;
    use crate::state::{ItemId, Size, Source, StatusLine, Tab};
    use crate::Options;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    /// The clock every frame in this module draws against.
    const NOW: i64 = 1_795_641_244_000;

    /// The decision item: one question and no options.
    fn hello_item() -> InboxItem {
        InboxItem {
            id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
            bot_id: "hello".to_string(),
            question: "Ship the release?".to_string(),
            state: ItemState::Open,
            at: "2026-11-25T21:12:04.000Z".to_string(),
            expires_at: "2026-11-26T21:12:04.000Z".to_string(),
            options: Vec::new(),
            ..InboxItem::default()
        }
    }

    /// The choice item: one question and two options.
    fn digest_item() -> InboxItem {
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

    /// A state at the given size with this item open in this `Phase`.
    fn state_with(item: InboxItem, phase: Phase, buffer: &str, width: u16, height: u16) -> State {
        State {
            size: Size {
                cols: width,
                rows: height,
            },
            now: NOW,
            active_tab: Tab::Inbox,
            overlay: Some(Overlay {
                item_id: item.id.clone(),
                options: item.options.clone(),
                item,
                phase,
                buffer: buffer.to_string(),
                caret: buffer.chars().count(),
                rerun: None,
            }),
            ..State::default()
        }
    }

    /// Draws one frame at the given size and returns each row's text.
    fn rows_with(state: &State, width: u16, height: u16) -> Vec<String> {
        let mut terminal =
            Terminal::new(TestBackend::new(width, height)).expect("the test terminal opens");
        terminal
            .draw(|frame| crate::view::draw(frame, state, &Options::default()))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    /// The panel draws the deny key before the approve key, and the choice shape numbers its options.
    #[test]
    fn overlay_draws_deny_first() {
        let decision = rows_with(&state_with(hello_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert_eq!(
            decision[22].trim(),
            "\u{2191}\u{2193} move \u{b7} 1-9 pick \u{b7} t type \u{b7} n deny \u{b7} y approve once \u{b7} Esc close"
        );
        let deny = decision[22]
            .find("n deny")
            .expect("the deny label is drawn");
        let approve = decision[22]
            .find("y approve once")
            .expect("the approve label is drawn");
        assert!(deny < approve, "{}", decision[22]);
        assert_eq!(
            decision[23].trim(),
            "Enter pick \u{b7} PgUp/PgDn page \u{b7} Ctrl+C close \u{b7} Ctrl+D exit"
        );
        for row in &decision {
            assert!(!row.contains("always"), "{row}");
        }
        assert!(
            decision[3].starts_with(" \u{250c} Approval "),
            "{}",
            decision[3]
        );
        assert!(
            decision[4].starts_with(" \u{2502} hello \u{b7} open \u{b7} 2m ago"),
            "{}",
            decision[4]
        );
        assert!(
            decision[8].starts_with(" \u{2502}   1. Approve once"),
            "{}",
            decision[8]
        );
        assert!(
            decision[9].starts_with(" \u{2502}   2. Deny"),
            "{}",
            decision[9]
        );
        assert!(
            decision[10].starts_with(" \u{2502}   3. Type an answer\u{2026}"),
            "{}",
            decision[10]
        );
        assert!(
            decision[18].starts_with(" \u{2502} status   ready"),
            "{}",
            decision[18]
        );
        assert!(decision[19].starts_with(" \u{2514}"), "{}", decision[19]);

        let choice = rows_with(&state_with(digest_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert_eq!(
            choice[22].trim(),
            "\u{2191}\u{2193} move \u{b7} 1-9 pick \u{b7} t type \u{b7} n deny \u{b7} Esc close"
        );
        assert!(
            choice[8].starts_with(" \u{2502}   1. email"),
            "{}",
            choice[8]
        );
        assert!(
            choice[9].starts_with(" \u{2502}   2. chat"),
            "{}",
            choice[9]
        );
        assert!(
            choice[10].starts_with(" \u{2502}   3. Deny"),
            "{}",
            choice[10]
        );
        assert!(
            choice[11].starts_with(" \u{2502}   4. Type an answer\u{2026}"),
            "{}",
            choice[11]
        );

        let wide = rows_with(&state_with(hello_item(), Phase::Idle, "", 120, 40), 120, 40);
        assert!(
            wide[11].starts_with("          \u{250c} Approval "),
            "{}",
            wide[11]
        );
        for index in (3..=10).chain(28..=35) {
            assert_eq!(wide[index].trim_end(), "", "row {index}");
        }
    }

    /// The panel title names the shape: a decision item reads Approval and a choice item Question.
    #[test]
    fn ui_21_the_title_follows_the_shape() {
        let decision = rows_with(&state_with(hello_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert!(decision[3].contains("Approval"), "{}", decision[3]);
        assert!(!decision[3].contains("Question"), "{}", decision[3]);

        let choice = rows_with(&state_with(digest_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert!(choice[3].contains("Question"), "{}", choice[3]);
        assert!(!choice[3].contains("Approval"), "{}", choice[3]);
    }

    /// Every overlay row whose conditions hold draws its label on the footer line it names.
    #[test]
    fn overlay_labels_are_drawn() {
        let cases = [
            (
                "decision",
                state_with(hello_item(), Phase::Idle, "", 80, 24),
            ),
            ("choice", state_with(digest_item(), Phase::Idle, "", 80, 24)),
            (
                "typing",
                state_with(hello_item(), Phase::Typing, "", 80, 24),
            ),
        ];
        for (name, state) in cases {
            let drawn = rows_with(&state, 80, 24);
            let facts = crate::state::cond(&state);
            for row in keys::OVERLAY_ROWS {
                if !keys::row_holds(row, &facts) {
                    continue;
                }
                let line = match row.line {
                    FooterLine::One => &drawn[22],
                    FooterLine::Two => &drawn[23],
                    // A help row is listed in the help panel alone, so no footer line draws it.
                    FooterLine::Help => continue,
                };
                assert!(
                    line.contains(row.label),
                    "{name} does not draw {:?}: {line}",
                    row.label
                );
            }
        }

        let decision = state_with(hello_item(), Phase::Idle, "", 80, 24);
        let facts = crate::state::cond(&decision);
        assert!(keys::OVERLAY_ROWS
            .iter()
            .any(|row| row.label == "t type" && keys::row_holds(row, &facts)));

        let choice = rows_with(&state_with(digest_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert!(!choice[22].contains("y approve once"), "{}", choice[22]);
    }

    /// A sending overlay dims every cell inside the panel and leaves only the close key live.
    #[test]
    fn sending_dims_every_key() {
        let state = state_with(hello_item(), Phase::Sending, "", 80, 24);
        let mut terminal =
            Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
        terminal
            .draw(|frame| crate::view::draw(frame, &state, &Options::default()))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let drawn: Vec<String> = (0..24u16)
            .map(|y| (0..80u16).map(|x| buffer[(x, y)].symbol()).collect())
            .collect();
        assert!(
            drawn[18].starts_with(" \u{2502} status   sending\u{2026}  keys locked"),
            "{}",
            drawn[18]
        );
        assert_eq!(drawn[22].trim(), "Esc close");

        let rect = overlay_rect(crate::view::bands(Rect::new(0, 0, 80, 24)).body);
        let dim = Theme::new(&Options::default()).colors().dim;
        for y in (rect.y + 1)..=(rect.y + rect.height - 2) {
            for x in (rect.x + 2)..=(rect.x + rect.width - 3) {
                let cell = &buffer[(x, y)];
                if cell.symbol() == " " {
                    continue;
                }
                assert_eq!(cell.fg, dim, "the cell at {x},{y} is not dim");
            }
        }
    }

    /// A refusal draws its first stderr line in the panel and leaves the answer keys live.
    #[test]
    fn refused_adds_the_stderr_line() {
        let line = "bots: answer-not-approver";
        let mut state = state_with(hello_item(), Phase::Refused(line.to_string()), "", 80, 24);
        state.last_error = Some(StatusLine {
            source: Source::Answer,
            text: line.to_string(),
        });
        let drawn = rows_with(&state, 80, 24);
        assert!(
            drawn[18].starts_with(" \u{2502} status   bots: answer-not-approver"),
            "{}",
            drawn[18]
        );
        assert_eq!(drawn[21].trim(), "bots: answer-not-approver");
        assert_eq!(
            drawn[22].trim(),
            "\u{2191}\u{2193} move \u{b7} 1-9 pick \u{b7} t type \u{b7} n deny \u{b7} y approve once \u{b7} Esc close"
        );

        let escaped = "bots: x\u{1b}[2J\nsecond";
        let mut state = state_with(
            hello_item(),
            Phase::Refused(escaped.to_string()),
            "",
            80,
            24,
        );
        state.last_error = Some(StatusLine {
            source: Source::Answer,
            text: escaped.to_string(),
        });
        let drawn = rows_with(&state, 80, 24);
        assert!(
            drawn[18].starts_with(" \u{2502} status   bots: x?[2J"),
            "{}",
            drawn[18]
        );
        for row in &drawn {
            assert!(!row.contains("second"), "{row}");
        }
    }

    /// A gone item says so, lists its options without digits and leaves only the close key.
    #[test]
    fn gone_replaces_the_choices() {
        let decision = rows_with(&state_with(hello_item(), Phase::Gone, "", 80, 24), 80, 24);
        assert!(
            decision[18].starts_with(" \u{2502} status   This item is no longer open. Esc closes."),
            "{}",
            decision[18]
        );
        assert!(
            decision[8].starts_with(" \u{2502} options  none"),
            "{}",
            decision[8]
        );
        assert_eq!(decision[22].trim(), "Esc close");

        let choice = rows_with(&state_with(digest_item(), Phase::Gone, "", 80, 24), 80, 24);
        for row in &choice {
            assert!(!row.contains("  1  email"), "{row}");
        }
        assert!(
            choice
                .iter()
                .any(|row| row.starts_with(" \u{2502} options  email, chat")),
            "{}",
            choice[8]
        );
        assert_eq!(choice[22].trim(), "Esc close");
    }

    /// The grant row draws only when the item carries a grant.
    #[test]
    fn grant_row_draws_only_when_present() {
        let mut item = hello_item();
        item.grants = Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        });
        let drawn = rows_with(&state_with(item, Phase::Idle, "", 80, 24), 80, 24);
        assert!(
            drawn[9].starts_with(
                " \u{2502}   2. Approve and stop asking for send from hello until 22:14 UTC"
            ),
            "{}",
            drawn[9]
        );
        assert!(
            drawn[13].starts_with(" \u{2502} grant    kind send \u{b7} rung kind"),
            "{}",
            drawn[13]
        );

        let drawn = rows_with(&state_with(hello_item(), Phase::Idle, "", 80, 24), 80, 24);
        for row in &drawn {
            assert!(!row.contains("grant"), "{row}");
        }
    }

    /// The confirm line names the kind, the bot and the expiry, and the layout reports its range.
    #[test]
    fn ui_30_the_confirm_line_names_the_kind_the_bot_and_the_expiry() {
        let mut item = hello_item();
        item.grants = Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        });
        let mut state = state_with(item, Phase::Idle, "", 80, 24);
        state.overlay_view.confirm = true;
        let drawn = rows_with(&state, 80, 24);
        let confirm = drawn
            .iter()
            .filter(|row| {
                row.starts_with(
                    " \u{2502} confirm  Approve this and stop asking for send from hello until 22:14 UTC?",
                )
            })
            .count();
        assert_eq!(confirm, 1, "{drawn:?}");
        let waiting = drawn
            .iter()
            .filter(|row| {
                row.starts_with(
                    " \u{2502} status   waiting for Enter \u{b7} nothing is written yet",
                )
            })
            .count();
        assert_eq!(waiting, 1, "{drawn:?}");

        let overlay = state.overlay.as_ref().expect("the overlay is open");
        let layout = layout(&state, overlay);
        let (start, end) = layout.confirm.expect("the confirm line is open");
        assert_eq!(end, start + 1);
        assert!(
            layout.lines[start].starts_with("confirm  Approve this"),
            "{:?}",
            layout.lines[start]
        );
    }

    /// The confirm line is drawn only on an open decision item that carries a grant.
    #[test]
    fn ui_30_the_confirm_line_is_drawn_only_while_it_is_open() {
        let mut item = hello_item();
        item.grants = Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        });
        let closed = state_with(item.clone(), Phase::Idle, "", 80, 24);
        let drawn = rows_with(&closed, 80, 24);
        for row in &drawn {
            assert!(!row.contains("confirm  "), "{row}");
        }
        let overlay = closed.overlay.as_ref().expect("the overlay is open");
        assert_eq!(layout(&closed, overlay).confirm, None);
        assert!(
            drawn
                .iter()
                .any(|row| row.starts_with(" \u{2502} status   ready")),
            "{drawn:?}"
        );

        let mut choice = digest_item();
        choice.grants = Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        });
        let cases = [
            ("no grant", hello_item(), Phase::Idle),
            ("choice", choice, Phase::Idle),
            ("typing", item.clone(), Phase::Typing),
            ("gone", item, Phase::Gone),
        ];
        for (name, item, phase) in cases {
            let mut state = state_with(item, phase, "", 80, 24);
            state.overlay_view.confirm = true;
            let drawn = rows_with(&state, 80, 24);
            for row in &drawn {
                assert!(!row.contains("confirm  "), "{name}: {row}");
            }
            let overlay = state.overlay.as_ref().expect("the overlay is open");
            assert_eq!(layout(&state, overlay).confirm, None, "{name}");
        }
    }

    /// Typing draws the line, puts the cursor after it and keeps the end of a long line in view.
    #[test]
    fn typing_draws_the_line_and_the_cursor() {
        let state = state_with(
            hello_item(),
            Phase::Typing,
            "ship it after the freeze",
            80,
            24,
        );
        let mut terminal =
            Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
        terminal
            .draw(|frame| crate::view::draw(frame, &state, &Options::default()))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let drawn: Vec<String> = (0..24u16)
            .map(|y| (0..80u16).map(|x| buffer[(x, y)].symbol()).collect())
            .collect();
        assert!(
            drawn[12].starts_with(" \u{2502} answer   > ship it after the freeze"),
            "{}",
            drawn[12]
        );
        assert!(
            drawn[18].starts_with(" \u{2502} status   typing \u{b7} single-key shortcuts paused"),
            "{}",
            drawn[18]
        );
        assert_eq!(
            drawn[22].trim(),
            "type answer \u{b7} Enter send \u{b7} Bksp delete \u{b7} Esc close"
        );
        let cursor = terminal.backend().cursor_position();
        let used = UnicodeWidthStr::width("answer   > ship it after the freeze");
        assert_eq!(
            cursor.x,
            3 + u16::try_from(used).expect("the line fits a row")
        );
        assert_eq!(cursor.y, 12);

        let long = format!("{}END", "a".repeat(500));
        let drawn = rows_with(
            &state_with(hello_item(), Phase::Typing, &long, 80, 24),
            80,
            24,
        );
        assert!(
            drawn[12].trim_end().ends_with("END \u{2502}"),
            "{}",
            drawn[12]
        );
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

    /// A body shorter than the panel keeps the head line and the status line.
    #[test]
    fn short_body_keeps_the_head_and_status() {
        let drawn = rows_with(&state_with(hello_item(), Phase::Idle, "", 80, 12), 80, 12);
        assert!(
            drawn
                .iter()
                .any(|row| row.contains("hello \u{b7} open \u{b7} 2m ago")),
            "{drawn:?}"
        );
        assert!(
            drawn.iter().any(|row| row.contains("status   ready")),
            "{drawn:?}"
        );
    }

    /// A long question wraps to the panel width, and the borders count the lines the view hides.
    #[test]
    fn long_question_wraps_and_counts_hidden_lines() {
        let words: Vec<String> = (0..58).map(|index| format!("word{index:02}")).collect();
        let mut item = hello_item();
        item.question = words.join(" ");
        item.options = (1..=12).map(|index| format!("option {index}")).collect();
        let mut state = state_with(item, Phase::Idle, "", 80, 24);

        let drawn = rows_with(&state, 80, 24);
        for word in &words {
            assert!(
                drawn.iter().any(|row| row.contains(word.as_str())),
                "{word} is not drawn"
            );
        }
        assert!(!drawn[3].contains('\u{2191}'), "{}", drawn[3]);
        assert!(drawn[19].contains("\u{2193}9"), "{}", drawn[19]);

        crate::state::on_key(&mut state, Key::PageDown);
        let drawn = rows_with(&state, 80, 24);
        assert!(drawn[3].contains("\u{2191}9"), "{}", drawn[3]);
        assert!(!drawn[19].contains('\u{2193}'), "{}", drawn[19]);
    }
}
