// ───────────────────────────────────────────────────────────────────
// MODULE: Footer Key Lines
// ───────────────────────────────────────────────────────────────────

//! The status bar under the body: its keys, built from the key table, and the status line at its
//! right end.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::components::status_line::without_speaker;
use crate::keys::{Action, Context, FooterLine, Row};
use crate::state::State;
use crate::style::look::{Look, Tier};
use crate::style::sheet::SHEET;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The look a key line reads when its caller holds no frame: the 16-colour tier, both flags off.
///
/// A key line is text and not a style, so its separator is the same at every tier and in Mono, and
/// the frame's last ASCII pass draws the stand-in of a terminal that cannot take the glyph.
fn plain_look() -> Look {
    Look::new(&SHEET, Tier::C16, false, false)
}

/// The text between two footer labels, so one label never runs into the next.
fn separator(look: &Look) -> String {
    format!(" {} ", look.glyph(|glyphs| glyphs.separator))
}

/// The rows one footer line draws, in table order so the shell's keys lead the list keys.
fn label_rows(state: &State, line: FooterLine) -> Vec<&'static Row> {
    let stack = crate::state::context_stack(state);
    let facts = crate::state::cond(state);
    let mut found: Vec<&'static Row> = Vec::new();
    for row in crate::keys::rows() {
        if !stack.contains(&row.context) {
            continue;
        }
        if row.line != line {
            continue;
        }
        if !crate::keys::row_holds(row, &facts) {
            continue;
        }
        if state.active_tab == crate::ids::Tab::Inbox
            && matches!(
                state.inbox.pane_state(),
                crate::state::PaneState::Empty | crate::state::PaneState::Error
            )
            && row.context == Context::List
            && matches!(
                row.action,
                Action::MoveUp | Action::MoveDown | Action::OpenItem
            )
        {
            continue;
        }
        // An open file list takes every key but a few for itself and names its own on its row, so
        // the footer keeps only the keys that still reach the table.
        if (state.file_list.is_some() || state.rename.is_some())
            && !matches!(row.key, crate::keys::KeyMatch::Exact(key) if crate::state::file_list_passes(key))
        {
            continue;
        }
        if found.iter().any(|kept| kept.label == row.label) {
            continue;
        }
        found.push(row);
    }
    // The selected row's own action leads the line, so the key that acts on the row is the first
    // the eye meets.
    let (lead, rest): (Vec<&'static Row>, Vec<&'static Row>) =
        found.into_iter().partition(|row| crate::keys::leads(row));
    lead.into_iter().chain(rest).collect()
}

/// The labels one footer line draws, in table order so the shell's keys lead the list keys.
pub fn labels(state: &State, line: FooterLine) -> Vec<&'static str> {
    label_rows(state, line)
        .into_iter()
        .map(|row| row.label)
        .collect()
}

/// The width a set of labels takes when drawn in the line's order.
fn drawn_width(rows: &[&'static Row], kept: &[&'static str], gap: &str) -> usize {
    let text = rows
        .iter()
        .map(|row| row.label)
        .filter(|label| kept.contains(label))
        .collect::<Vec<&'static str>>()
        .join(gap);
    UnicodeWidthStr::width(text.as_str())
}

/// The rows one footer line keeps at a width, the whole labels that fit kept by priority and
/// returned in the line's order.
fn kept_rows(state: &State, line: FooterLine, width: usize) -> Vec<&'static Row> {
    let gap = separator(&plain_look());
    let rows = label_rows(state, line);
    let mut kept: Vec<&'static str> = Vec::new();
    for priority in 1..=4u8 {
        for row in &rows {
            if crate::keys::label_priority(row) != priority {
                continue;
            }
            let mut candidate = kept.clone();
            candidate.push(row.label);
            if drawn_width(&rows, &candidate, gap.as_str()) <= width {
                kept = candidate;
            }
        }
    }
    rows.into_iter()
        .filter(|row| kept.contains(&row.label))
        .collect()
}

/// One footer line, holding the whole labels that fit, kept by priority and drawn in the line's order.
pub fn key_line(state: &State, line: FooterLine, width: usize) -> String {
    let gap = separator(&plain_look());
    kept_rows(state, line, width)
        .iter()
        .map(|row| row.label)
        .collect::<Vec<&'static str>>()
        .join(gap.as_str())
}

/// The gap between two keys on the status bar.
const BAR_GAP: &str = "   ";

/// The narrower gap the bar falls back to when its keys do not all fit with the wide one.
const BAR_GAP_TIGHT: &str = "  ";

/// Every key the status bar could draw, the first footer line's then the second's, one label per
/// action, so a second key for the same action never takes the room of a key that does more.
fn bar_candidates(state: &State) -> Vec<&'static Row> {
    let mut rows = label_rows(state, FooterLine::One);
    for row in label_rows(state, FooterLine::Two) {
        if !rows.iter().any(|kept| kept.label == row.label) {
            rows.push(row);
        }
    }
    let mut unique: Vec<&'static Row> = Vec::new();
    for row in rows {
        if !unique.iter().any(|kept| kept.action == row.action) {
            unique.push(row);
        }
    }
    unique
}

/// The gap the bar draws its keys with at a width: the wide one while every key fits with it.
fn bar_gap(state: &State, width: usize) -> &'static str {
    let rows = bar_candidates(state);
    let all: Vec<&'static str> = rows.iter().map(|row| row.label).collect();
    if drawn_width(&rows, &all, BAR_GAP) <= width {
        BAR_GAP
    } else {
        BAR_GAP_TIGHT
    }
}

/// The rows the status bar draws, each kept by its priority while the bar's width holds them.
fn bar_rows(state: &State, width: usize) -> Vec<&'static Row> {
    let rows = bar_candidates(state);
    let gap = bar_gap(state, width);
    let mut kept: Vec<&'static str> = Vec::new();
    for priority in 1..=4u8 {
        for row in &rows {
            if crate::keys::label_priority(row) != priority {
                continue;
            }
            let mut candidate = kept.clone();
            candidate.push(row.label);
            if drawn_width(&rows, &candidate, gap) <= width {
                kept = candidate;
            }
        }
    }
    rows.into_iter()
        .filter(|row| kept.contains(&row.label))
        .collect()
}

/// The status bar's keys as one plain line at a width, the keys a reader sees from the left.
pub fn bar_line(state: &State, width: usize) -> String {
    bar_rows(state, width)
        .iter()
        .map(|row| row.label)
        .collect::<Vec<&'static str>>()
        .join(bar_gap(state, width))
}

/// The columns each key on the status bar spans, with the row it stands for, so a click on a key
/// can act as the key.
pub fn hint_spans(state: &State, area: Rect, width: usize) -> Vec<(u16, u16, &'static Row)> {
    let gap = UnicodeWidthStr::width(bar_gap(state, width));
    let mut at = usize::from(area.x).saturating_add(1);
    let mut spans = Vec::new();
    for row in bar_rows(state, width) {
        let wide = UnicodeWidthStr::width(row.label);
        let start = u16::try_from(at).unwrap_or(u16::MAX);
        let end = u16::try_from(at.saturating_add(wide)).unwrap_or(u16::MAX);
        spans.push((start, end, row));
        at = at.saturating_add(wide).saturating_add(gap);
    }
    spans
}

/// The key a click on the status bar names, when the cell holds a key whose label acts the same
/// way in every row that draws it.
pub fn key_at(state: &State, column: u16, row: u16) -> Option<crate::keys::Key> {
    let band =
        crate::layout::frame::bands(Rect::new(0, 0, state.size.cols, state.size.rows)).footer;
    if row != band.y || band.height == 0 {
        return None;
    }
    let look = plain_look();
    let status =
        crate::components::status_line::bar_parts(state, &look, usize::from(band.width), None);
    let width = keys_width(band, &status);
    let (_, _, hit) = hint_spans(state, band, width)
        .into_iter()
        .find(|(start, end, _)| column >= *start && column < *end)?;
    let same = label_rows_all(state, hit.label);
    if same.iter().any(|row| row.action != hit.action) {
        return None;
    }
    match hit.key {
        crate::keys::KeyMatch::Exact(key) => Some(key),
        _ => None,
    }
}

fn label_rows_all(state: &State, label: &str) -> Vec<&'static Row> {
    let stack = crate::state::context_stack(state);
    let facts = crate::state::cond(state);
    crate::keys::rows()
        .filter(|row| row.label == label)
        .filter(|row| stack.contains(&row.context))
        .filter(|row| crate::keys::row_holds(row, &facts))
        .collect()
}

/// The columns the keys may take: the bar less its margin cells and, while a status line stands at
/// its right end, that line and a gap before it.
fn keys_width(area: Rect, status: &[(String, Style)]) -> usize {
    let status_width: usize = status
        .iter()
        .map(|(text, _)| UnicodeWidthStr::width(text.as_str()))
        .sum();
    let reserved = match status_width {
        0 => 0,
        wide => wide + BAR_GAP.len(),
    };
    usize::from(area.width)
        .saturating_sub(2)
        .saturating_sub(reserved)
}

/// Splits a label into the key and the words after it at its first blank, so the key reads in
/// the accent and the words quiet.
fn split_label(label: &str) -> (&str, &str) {
    match label.find(' ') {
        Some(at) => (&label[..at], &label[at..]),
        None => (label, ""),
    }
}

/// Draws the status bar on the page itself, with no band behind it: the keys from its left edge and
/// the status line at its right end.
pub fn draw(frame: &mut Frame, area: Rect, state: &State, look: &Look, status: &[(String, Style)]) {
    if area.height == 0 {
        return;
    }
    let bar = Rect::new(area.x, area.y, area.width, 1);
    let width = keys_width(bar, status);
    let gap = bar_gap(state, width);
    let mut spans: Vec<Span<'static>> = vec![Span::raw(" ")];
    for (index, row) in bar_rows(state, width).into_iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw(gap));
        }
        let (key, words) = split_label(row.label);
        spans.push(Span::styled(
            key.to_string(),
            look.role(|roles| roles.footer_key),
        ));
        spans.push(Span::styled(
            words.to_string(),
            look.role(|roles| roles.footer),
        ));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), bar);
    let room = usize::from(bar.width).saturating_sub(2);
    // The row keeps the cause of a line it has to clip, so the speaker goes before the words do.
    let status = without_speaker(status.to_vec(), room);
    let status_width: usize = status
        .iter()
        .map(|(text, _)| UnicodeWidthStr::width(text.as_str()))
        .sum();
    if status_width == 0 {
        return;
    }
    let shown = status_width.min(room);
    let x = bar
        .right()
        .saturating_sub(1)
        .saturating_sub(u16::try_from(shown).unwrap_or(u16::MAX));
    let line = clip_spans(
        status
            .iter()
            .map(|(text, style)| Span::styled(text.clone(), *style))
            .collect(),
        room,
        look.glyph(|glyphs| glyphs.ellipsis),
    );
    frame.render_widget(
        Paragraph::new(line),
        Rect::new(x, bar.y, u16::try_from(shown).unwrap_or(u16::MAX), 1),
    );
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::Tab;
    use crate::state::{Palette, Size, Source, StatusLine};
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    /// A state at a size that is not the too-small context, on the given tab.
    fn state_on(tab: Tab) -> State {
        State {
            size: Size { cols: 80, rows: 24 },
            active_tab: tab,
            ..State::default()
        }
    }

    /// The footer follows the context stack, so each tab and the palette draw their own keys.
    #[test]
    fn key_line_follows_the_context() {
        let chat = state_on(Tab::Chat);
        assert_eq!(
            key_line(&chat, FooterLine::One, 80),
            "Alt+1..4 tabs \u{b7} \u{2191}\u{2193} scroll \u{b7} Enter type"
        );

        let activity = state_on(Tab::Activity);
        assert_eq!(
            key_line(&activity, FooterLine::Two, 80),
            "/ commands \u{b7} ? help \u{b7} Ctrl+D exit"
        );

        let inbox = state_on(Tab::Inbox);
        assert_eq!(
            key_line(&inbox, FooterLine::Two, 80),
            "/ commands \u{b7} ? help \u{b7} Ctrl+D exit"
        );

        let palette = State {
            palette: Some(Palette::default()),
            ..state_on(Tab::Activity)
        };
        assert_eq!(
            key_line(&palette, FooterLine::One, 80),
            "\u{2191}\u{2193} select \u{b7} type to filter \u{b7} Bksp delete \u{b7} Enter select \u{b7} Esc close"
        );
        assert_eq!(
            key_line(&palette, FooterLine::Two, 80),
            "Ctrl+C close \u{b7} Ctrl+D exit"
        );
    }

    /// A label that does not fit is dropped whole, and a later label still takes the room it leaves.
    #[test]
    fn key_line_drops_whole_labels() {
        let state = state_on(Tab::Activity);
        let line = |width: usize| key_line(&state, FooterLine::Two, width);
        assert_eq!(line(10), "? help");
        assert_eq!(line(16), "Ctrl+D exit");
        assert_eq!(line(23), "? help \u{b7} Ctrl+D exit");
        assert_eq!(line(33), "/ commands \u{b7} ? help \u{b7} Ctrl+D exit");
        // The second exit key is listed in help only, so a wider line draws no more.
        assert_eq!(line(80), "/ commands \u{b7} ? help \u{b7} Ctrl+D exit");
    }

    /// The status bar draws one key per action, so the command menu's `Ctrl+C close` gives its
    /// room to the keys that do something else, and it narrows its gap before it drops a key.
    #[test]
    fn the_bar_draws_one_key_per_action_and_narrows_its_gap() {
        let palette = State {
            palette: Some(Palette::default()),
            ..state_on(Tab::Activity)
        };
        let wide = bar_line(&palette, 200);
        assert!(wide.contains("Esc close"), "{wide}");
        assert!(!wide.contains("Ctrl+C close"), "{wide}");
        assert!(wide.contains(BAR_GAP), "{wide}");
        let all = UnicodeWidthStr::width(wide.as_str());
        let tight = bar_line(&palette, all - 2);
        assert!(!tight.contains(BAR_GAP), "{tight}");
        assert_eq!(
            tight.split(BAR_GAP_TIGHT).count(),
            wide.split(BAR_GAP).count(),
            "{tight}"
        );
    }

    /// The status bar starts one column in and keeps every key that fits in W-1.
    #[test]
    fn footer_lines_start_one_column_in() {
        let state = state_on(Tab::Activity);
        let mut terminal = Terminal::new(TestBackend::new(34, 1)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                let area = frame.area();
                draw(frame, area, &state, &plain_look(), &[]);
            })
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let drawn: String = (0..34u16).map(|x| buffer[(x, 0)].symbol()).collect();
        let expected = format!(" {}", bar_line(&state, 33));
        assert_eq!(drawn.trim_end(), expected);
    }

    /// The row the status bar draws at a width, with the status parts the screens hand it.
    fn drawn_status(state: &State, width: u16) -> String {
        let look = plain_look();
        let status =
            crate::components::status_line::bar_parts(state, &look, usize::from(width), None);
        let mut terminal =
            Terminal::new(TestBackend::new(width, 1)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                let area = frame.area();
                draw(frame, area, state, &look, &status);
            })
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        (0..width).map(|x| buffer[(x, 0)].symbol()).collect()
    }

    /// A row too narrow for the line keeps the cause and gives up the speaker, because the cause is
    /// the part the reader acts on, while a row that fits the line keeps both.
    #[test]
    fn a_narrow_status_row_drops_the_speaker() {
        let state = State {
            last_error: Some(StatusLine {
                source: Source::Answer,
                text: "bots-ui: answer timed out after 1s, it may have landed".to_string(),
            }),
            ..state_on(Tab::Activity)
        };
        let wide = drawn_status(&state, 100);
        assert!(wide.contains("bots-ui:"), "{wide}");

        let narrow = drawn_status(&state, 40);
        assert!(narrow.contains("answer timed out"), "{narrow}");
        assert!(!narrow.contains("bots-ui:"), "{narrow}");
    }
}
