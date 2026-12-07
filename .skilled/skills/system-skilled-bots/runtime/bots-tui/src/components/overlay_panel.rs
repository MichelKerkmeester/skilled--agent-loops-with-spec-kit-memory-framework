// ───────────────────────────────────────────────────────────────────
// MODULE: Overlay Panel
// ───────────────────────────────────────────────────────────────────

//! The answer panel as drawn: the rule it docks under, the view its content scrolls through and
//! the cursor mark on the line the operator types.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::components::clip_spans;
use crate::components::panel;
use crate::layout::overlay::{answer_value, layout, rule_rows, split, view_size, ContentLine, Ink};
use crate::state::{Phase, State};
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The two blank columns a reply's number is indented by, which the cursor mark takes, so putting
/// the mark on a line leaves every width the view measured unchanged.
const INDENT: &str = "  ";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The style one run of a content line draws in, over the panel's own body style.
fn run_style(look: &Look, ink: Ink, body: Style) -> Style {
    match ink {
        Ink::Word => body,
        // The title line and the reply the keys would send carry the one bold the panel has.
        Ink::Strong => body.patch(look.role(|roles| roles.row_selected)),
        Ink::Quiet => look.role(|roles| roles.row_meta),
        // A refused answer keeps the role the sheet holds for a panel line that was refused.
        Ink::Failed => look.role(|roles| roles.panel_refused),
    }
}

/// The line the view draws in place of the content it hides: the arrow of the direction the
/// reading goes on in, then the count of the hidden lines.
fn marker_line(look: &Look, above: usize, below: usize) -> Line<'static> {
    let (glyph, count) = match below {
        0 => (look.glyph(|glyphs| glyphs.arrow_up), above),
        _ => (look.glyph(|glyphs| glyphs.arrow_down), below),
    };
    Line::from(Span::styled(
        format!("{glyph}{count}"),
        look.role(|roles| roles.row_meta),
    ))
}

/// The cells of one content line, in the roles it was built in.
///
/// A marked line gives up the two blank columns its number is indented by, so the mark takes cells
/// the line already had and every width the view measured stays whole.
fn spans_of(look: &Look, line: &ContentLine, marked: bool, body: Style) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = line
        .runs
        .iter()
        .map(|run| Span::styled(run.text.clone(), run_style(look, run.ink, body)))
        .collect();
    let Some(first) = spans.first_mut() else {
        return spans;
    };
    if !marked || !first.content.starts_with(INDENT) {
        return spans;
    }
    let rest: String = first.content.chars().skip(INDENT.len()).collect();
    let mark = look.glyph(|glyphs| glyphs.overlay_mark);
    *first = Span::styled(format!("{mark} {rest}"), run_style(look, Ink::Strong, body));
    spans
}

/// Hides the focus mark a selected row opens with, leaving the row's own weight in place.
///
/// A panel that is open holds the keys, so only the panel's own list says where they act. The row
/// behind it keeps the weight its selection gave it, so nothing but the mark moves.
pub fn unmark(line: &mut Line<'static>, look: &Look) {
    let mark = format!("{} ", look.glyph(|glyphs| glyphs.focus_mark));
    let Some(first) = line.spans.first_mut() else {
        return;
    };
    let text = first.content.to_string();
    let Some(rest) = text.strip_prefix(mark.as_str()) else {
        return;
    };
    first.content = format!("{}{rest}", " ".repeat(mark.chars().count())).into();
}

/// Draws the panel at the bottom of the main pane, or nothing when no overlay is open.
pub fn draw(frame: &mut Frame, body: Rect, state: &State, look: &Look) {
    let Some(overlay) = state.overlay.as_ref() else {
        return;
    };
    let (width, _) = view_size(state, overlay);
    let (_, panel) = split(body, state);
    if panel.width == 0 || panel.height == 0 {
        return;
    }
    // The panel reads as a sheet raised over the page, with its rule as the edge, so the rule keeps
    // the page look and every row under it is raised.
    let rule = rule_rows(body);
    let (rows, raised) = panel::raise(frame, panel, rule, look);
    if rule > 0 {
        let edge = Rect::new(panel.x, panel.y, panel.width, 1);
        // The rule takes the page body style too, so a sending panel dims its edge as before.
        let edge_style = match overlay.phase == Phase::Sending {
            true => look.role(|roles| roles.panel_sending),
            false => look.role(|roles| roles.panel),
        };
        // A sending panel draws its edge in the dim ink too, so the accent never marks a locked
        // panel as live.
        let line = match overlay.phase == Phase::Sending {
            true => Line::styled(
                look.glyph(|glyphs| glyphs.rule)
                    .repeat(usize::from(panel.width)),
                edge_style,
            ),
            false => panel::rule_line(look, panel.width),
        };
        frame.render_widget(Paragraph::new(line).style(edge_style), edge);
    }
    // A panel whose line is on its way dims, so the keys it waits on read as locked.
    let body_style = match overlay.phase == Phase::Sending {
        true => raised.role(|roles| roles.panel_sending),
        false => raised.role(|roles| roles.panel),
    };
    let layout = layout(state, overlay);
    let room = layout.room;
    let max_top = layout.lines.len().saturating_sub(room);
    let top = state.overlay_view.top.min(max_top);
    let hidden_above = top;
    let hidden_below = layout.lines.len().saturating_sub(top.saturating_add(room));
    // A view that hides lines spends one of its rows on the marker that counts them, and the
    // marker stands where the reading goes on.
    let paging = hidden_above > 0 || hidden_below > 0;
    let marker_at_top = paging && hidden_below == 0;
    let ellipsis = raised.glyph(|glyphs| glyphs.ellipsis);
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(layout.lines.len() + 2);
    if marker_at_top {
        lines.push(marker_line(&raised, hidden_above, hidden_below));
    }
    for (offset, line) in layout.lines.iter().skip(top).take(room).enumerate() {
        let at = top.saturating_add(offset);
        let spans = spans_of(&raised, line, layout.mark == Some(at), body_style);
        lines.push(clip_spans(spans, width, ellipsis));
    }
    if paging && !marker_at_top {
        lines.push(marker_line(&raised, hidden_above, hidden_below));
    }
    frame.render_widget(Paragraph::new(lines).style(body_style), rows);
    if overlay.phase == Phase::Typing {
        // The typed line is the panel's last content line, so the caret's cell is the one cell the
        // operator has to see.
        let index = layout.lines.len().saturating_sub(1);
        if index >= top && index < top.saturating_add(room) {
            let marker = u16::from(marker_at_top);
            let offset = u16::try_from(index - top).unwrap_or(u16::MAX);
            let row = rule.saturating_add(marker).saturating_add(offset);
            let (_, column) = answer_value(&overlay.buffer, overlay.caret, width);
            let x = panel
                .x
                .saturating_add(u16::try_from(column).unwrap_or(u16::MAX));
            let y = panel.y.saturating_add(row);
            if x < panel.right() && y < panel.bottom() {
                frame.set_cursor_position((x, y));
            }
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{ItemId, Tab};
    use crate::keys::{self, FooterLine};
    use crate::model::{Grant, InboxItem, ItemState};
    use crate::state::{Overlay, Size, Source, StatusLine};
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
            .draw(|frame| crate::screens::draw(frame, state, &Options::default()))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    /// One drawn row, its trailing cells taken off so a case reads as the line it wants.
    fn row(drawn: &[String], at: usize) -> String {
        drawn[at].trim_end().to_string()
    }

    /// Whether one drawn row reads as the given line, its trailing cells aside.
    fn has(drawn: &[String], line: &str) -> bool {
        drawn.iter().any(|line_row| line_row.trim_end() == line)
    }

    /// The live key rows the overlay draws on the status bar at a width that holds them all. A key
    /// whose action another drawn key already shows is left to that key.
    #[test]
    fn overlay_labels_are_drawn() {
        let cases = [
            (
                "decision",
                state_with(hello_item(), Phase::Idle, "", 132, 24),
            ),
            (
                "choice",
                state_with(digest_item(), Phase::Idle, "", 132, 24),
            ),
            (
                "typing",
                state_with(hello_item(), Phase::Typing, "", 132, 24),
            ),
        ];
        for (name, state) in cases {
            let drawn = rows_with(&state, 132, 24);
            let line = &drawn[23];
            let facts = crate::state::cond(&state);
            let live: Vec<&keys::Row> = keys::OVERLAY_ROWS
                .iter()
                .filter(|row| keys::row_holds(row, &facts) && row.line != FooterLine::Help)
                .collect();
            for row in &live {
                let shown_by_another = live
                    .iter()
                    .any(|other| other.action == row.action && line.contains(other.label));
                assert!(
                    line.contains(row.label) || shown_by_another,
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
        assert!(!choice[23].contains("y approve once"), "{}", choice[23]);
    }

    /// The panel docks to the bottom of the main pane under one rule, and its words stand one
    /// column in from the pane's edge with no box around them.
    #[test]
    fn the_panel_docks_to_the_bottom_under_one_rule() {
        let drawn = rows_with(&state_with(hello_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert_eq!(drawn[14].trim(), "\u{2500}".repeat(76));
        assert_eq!(row(&drawn, 15), "  Permission needed  hello \u{b7} 2m ago");
        assert_eq!(drawn[16].trim_end(), "");
        assert_eq!(row(&drawn, 17), "  Ship the release?");
        assert_eq!(drawn[18].trim_end(), "");
        assert_eq!(row(&drawn, 19), "    1. Approve once");
        assert_eq!(row(&drawn, 20), "    2. Deny");
        assert_eq!(row(&drawn, 21), "    3. Type an answer\u{2026}");
        // No box reaches the panel: no corner, no border column and no bottom edge.
        for row in &drawn[14..=21] {
            for corner in ['\u{250c}', '\u{2502}', '\u{2514}', '\u{2510}', '\u{2518}'] {
                assert!(!row.contains(corner), "{row}");
            }
        }
    }

    /// The title names the shape: an item that offers no reply asks a permission, and one that
    /// offers replies asks a question.
    #[test]
    fn the_title_follows_the_shape() {
        let decision = rows_with(&state_with(hello_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert!(
            has(&decision, "  Permission needed  hello \u{b7} 2m ago"),
            "{decision:?}"
        );
        assert!(
            !decision.iter().any(|row| row.contains("Question")),
            "{decision:?}"
        );

        let choice = rows_with(&state_with(digest_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert!(
            choice
                .iter()
                .any(|row| row.starts_with("  Question  digest \u{b7}")),
            "{choice:?}"
        );
        assert!(
            !choice.iter().any(|row| row.contains("Permission needed")),
            "{choice:?}"
        );
    }

    /// Every reply is numbered two columns in, and the one the keys would send carries the mark
    /// the panel opens without.
    #[test]
    fn the_replies_are_numbered_and_the_chosen_one_is_marked() {
        let drawn = rows_with(&state_with(digest_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert_eq!(row(&drawn, 18), "    1. email");
        assert_eq!(row(&drawn, 19), "    2. chat");
        let mut state = state_with(digest_item(), Phase::Idle, "", 80, 24);
        state.overlay_view.cursor = Some(1);
        let drawn = rows_with(&state, 80, 24);
        assert_eq!(row(&drawn, 18), "    1. email");
        assert_eq!(row(&drawn, 19), "  \u{276f} 2. chat");
    }

    /// The status line is drawn only where the phase has more to say than ready.
    #[test]
    fn the_status_line_draws_only_what_it_says() {
        let ready = rows_with(&state_with(hello_item(), Phase::Idle, "", 80, 24), 80, 24);
        assert!(!ready.iter().any(|row| row.contains("ready")), "{ready:?}");

        let typing = rows_with(
            &state_with(hello_item(), Phase::Typing, "ship it", 80, 24),
            80,
            24,
        );
        assert_eq!(
            row(&typing, 19),
            "  typing \u{b7} single-key shortcuts paused"
        );
        assert_eq!(row(&typing, 21), "  > ship it");
    }

    /// A refusal keeps its own words and the command that re-runs the write, so a retry needs no
    /// retyping.
    #[test]
    fn a_refused_answer_keeps_its_words_and_its_command() {
        let line = "bots: answer-not-approver";
        let mut state = state_with(hello_item(), Phase::Refused(line.to_string()), "", 80, 24);
        state.last_error = Some(StatusLine {
            source: Source::Answer,
            text: line.to_string(),
        });
        if let Some(overlay) = state.overlay.as_mut() {
            overlay.rerun = Some("bots answer 7c1e9a40 -- text approve".to_string());
        }
        let drawn = rows_with(&state, 80, 24);
        assert!(
            has(&drawn, "  Re-run: bots answer 7c1e9a40 -- text approve"),
            "{drawn:?}"
        );
        assert!(has(&drawn, &format!("  {line}")), "{drawn:?}");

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
        assert!(has(&drawn, "  bots: x?[2J"), "{drawn:?}");
        for row in &drawn {
            assert!(!row.contains("second"), "{row}");
        }
    }

    /// A gone item says so in its own words, lists the replies it offered without digits and
    /// leaves only the close key live.
    #[test]
    fn gone_lists_its_replies_without_digits() {
        let decision = rows_with(&state_with(hello_item(), Phase::Gone, "", 80, 24), 80, 24);
        assert_eq!(row(&decision, 19), "  none");
        assert!(
            has(&decision, "  This item is no longer open. Esc closes."),
            "{decision:?}"
        );
        assert!(decision[23].contains("Esc close"), "{}", decision[23]);

        let choice = rows_with(&state_with(digest_item(), Phase::Gone, "", 80, 24), 80, 24);
        assert_eq!(row(&choice, 19), "  email, chat");
        assert!(
            !choice.iter().any(|row| row.contains("1. email")),
            "{choice:?}"
        );
        assert!(choice[23].contains("Esc close"), "{}", choice[23]);
    }

    /// The grant's facts say why its bot asks, and the confirming question stands over them while
    /// the confirm waits on Enter.
    #[test]
    fn the_grant_draws_its_reason_and_its_confirm() {
        let mut item = hello_item();
        item.grants = Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        });
        let mut state = state_with(item, Phase::Idle, "", 80, 24);
        let drawn = rows_with(&state, 80, 24);
        assert!(
            has(&drawn, "  send \u{b7} asks because of its kind"),
            "{drawn:?}"
        );
        assert!(
            !drawn.iter().any(|row| row.contains("Approve this")),
            "{drawn:?}"
        );
        assert!(!drawn.iter().any(|row| row.contains("waiting for Enter")));

        state.overlay_view.confirm = true;
        let drawn = rows_with(&state, 80, 24);
        let ask = drawn
            .iter()
            .position(|row| row.starts_with("  Approve this and stop asking for send from hello"))
            .expect("the confirming question is drawn");
        assert_eq!(
            row(&drawn, ask + 1),
            "  send \u{b7} asks because of its kind"
        );
        assert!(
            has(&drawn, "  waiting for Enter \u{b7} nothing is written yet"),
            "{drawn:?}"
        );
    }

    /// The confirming question is drawn only on an open decision item that carries a grant.
    #[test]
    fn the_confirm_is_drawn_only_while_it_is_open() {
        let mut item = hello_item();
        item.grants = Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        });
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
            assert!(
                !drawn.iter().any(|row| row.contains("Approve this")),
                "{name}: {drawn:?}"
            );
        }
    }

    /// With a panel open the list behind it keeps the weight its selection gave it and loses the
    /// focus mark, so the only mark on the screen is the one the panel's own list draws.
    #[test]
    fn the_list_behind_the_panel_loses_its_mark() {
        let item = hello_item();
        let mut state = state_with(item.clone(), Phase::Idle, "", 80, 24);
        state.inbox = crate::state::Remote {
            rows: vec![item.clone()],
            last_ok_at: Some(NOW),
            ..crate::state::Remote::default()
        };
        state.inbox_view.selected = Some(item.id.clone());
        let drawn = rows_with(&state, 80, 24);
        assert!(
            drawn
                .iter()
                .any(|row| row.contains("\u{2502}   \u{25cf} Ship the release?")),
            "{drawn:?}"
        );
        assert!(
            !drawn.iter().any(|row| row.contains('\u{276f}')),
            "{drawn:?}"
        );

        state.overlay = None;
        let drawn = rows_with(&state, 80, 24);
        assert!(
            drawn
                .iter()
                .any(|row| row.contains("\u{2502} \u{276f} \u{25cf} Ship the release?")),
            "{drawn:?}"
        );
    }

    /// A pane too short for the whole panel keeps the leanest shape and pages the rest, and the
    /// marker counts the lines past the edge it stands on. A page down moves the question out of
    /// view, so the ask guard's notice joins the content and the marker below counts its rows.
    #[test]
    fn a_short_pane_pages_with_the_marker() {
        let mut item = digest_item();
        item.options = (1..=6).map(|n| format!("option {n}")).collect();
        let mut state = state_with(item, Phase::Idle, "", 80, 8);
        state.overlay_view.cursor = Some(0);
        let drawn = rows_with(&state, 80, 8);
        assert!(has(&drawn, "  \u{276f} 1. option 1"), "{drawn:?}");
        assert!(
            drawn
                .iter()
                .any(|row| row.trim_start().starts_with('\u{2193}')),
            "{drawn:?}"
        );

        crate::update::on_key(&mut state, crate::keys::Key::PageDown);
        let drawn = rows_with(&state, 80, 8);
        assert!(!has(&drawn, "  \u{276f} 1. option 1"), "{drawn:?}");
        assert!(
            drawn
                .iter()
                .any(|row| row.trim_start().starts_with('\u{2191}')),
            "{drawn:?}"
        );
    }

    /// A sending overlay dims every cell of the panel and leaves only the close key live.
    #[test]
    fn sending_dims_every_key() {
        let state = state_with(hello_item(), Phase::Sending, "", 80, 24);
        let mut terminal =
            Terminal::new(TestBackend::new(80, 24)).expect("the test terminal opens");
        terminal
            .draw(|frame| crate::screens::draw(frame, &state, &Options::default()))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let drawn: Vec<String> = (0..24u16)
            .map(|y| (0..80u16).map(|x| buffer[(x, y)].symbol()).collect())
            .collect();
        assert_eq!(
            row(&drawn, 21),
            "  sending\u{2026}  keys locked",
            "{drawn:?}"
        );
        assert!(drawn[23].contains("Esc close"), "{}", drawn[23]);

        let (_, panel) = split(crate::layout::frame::body_rect(&state), &state);

        let look = crate::style::Theme::new(&Options::default()).look();
        let dim = look
            .role(|roles| roles.panel_sending)
            .fg
            .expect("the sending panel draws an ink");
        for y in panel.y..panel.bottom() {
            for x in panel.x..panel.right() {
                let cell = &buffer[(x, y)];
                if cell.symbol() == " " {
                    continue;
                }
                assert_eq!(cell.fg, dim, "the cell at {x},{y} is not dim");
            }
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
            .draw(|frame| crate::screens::draw(frame, &state, &Options::default()))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let drawn: Vec<String> = (0..24u16)
            .map(|y| (0..80u16).map(|x| buffer[(x, y)].symbol()).collect())
            .collect();
        assert_eq!(row(&drawn, 21), "  > ship it after the freeze");
        let cursor = terminal.backend().cursor_position();
        let used = "ship it after the freeze".len();
        assert_eq!(
            cursor.x,
            2 + 2 + u16::try_from(used).expect("the line fits a row")
        );
        assert_eq!(cursor.y, 21);

        let long = format!("{}END", "a".repeat(500));
        let drawn = rows_with(
            &state_with(hello_item(), Phase::Typing, &long, 80, 24),
            80,
            24,
        );
        assert!(drawn[21].trim_end().ends_with("END"), "{}", drawn[21]);
    }

    /// A body too short for the title line drops it first, and the facts then follow the question.
    #[test]
    fn a_short_body_drops_the_title() {
        let drawn = rows_with(&state_with(hello_item(), Phase::Idle, "", 80, 9), 80, 9);
        assert!(
            !drawn.iter().any(|row| row.contains("Permission needed")),
            "{drawn:?}"
        );
        assert!(
            has(&drawn, "  Ship the release?  hello \u{b7} 2m ago"),
            "{drawn:?}"
        );
    }
}
