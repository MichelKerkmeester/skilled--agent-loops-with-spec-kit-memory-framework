// ───────────────────────────────────────────────────────────────────
// MODULE: Footer Key Lines
// ───────────────────────────────────────────────────────────────────

//! The two key lines under the body, built from the key table.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::keys::{FooterLine, Row};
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
        // An open file list takes every key but a few for itself and names its own on its row, so
        // the footer keeps only the keys that still reach the table.
        if state.file_list.is_some()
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

/// Each label a footer line draws in the band, with the first column it takes and the column
/// past its last, so a click can name the label under it.
pub fn hint_spans(state: &State, area: Rect, line: FooterLine) -> Vec<(u16, u16, &'static Row)> {
    let width = usize::from(area.width.saturating_sub(1));
    let gap = UnicodeWidthStr::width(separator(&plain_look()).as_str());
    let mut at = usize::from(area.x).saturating_add(1);
    let mut spans = Vec::new();
    for row in kept_rows(state, line, width) {
        let wide = UnicodeWidthStr::width(row.label);
        let start = u16::try_from(at).unwrap_or(u16::MAX);
        let end = u16::try_from(at.saturating_add(wide)).unwrap_or(u16::MAX);
        spans.push((start, end, row));
        at = at.saturating_add(wide).saturating_add(gap);
    }
    spans
}

/// The key a click on one footer cell runs: the key of the label drawn there, when every row that
/// label stands for here runs one action.
///
/// A label that names several keys doing different things, such as `↑↓ select` or
/// `Alt+1..4 tabs`, cannot say which one a click means, so it runs nothing. The blank between two
/// labels and the band past the last one run nothing either.
pub fn key_at(state: &State, column: u16, row: u16) -> Option<crate::keys::Key> {
    let band =
        crate::layout::frame::bands(Rect::new(0, 0, state.size.cols, state.size.rows)).footer;
    let line = match row.checked_sub(band.y)? {
        0 => FooterLine::One,
        1 if band.height >= 2 => FooterLine::Two,
        _ => return None,
    };
    let (_, _, hit) = hint_spans(state, band, line)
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

/// Every row bound here that carries this label, so a click can tell whether the label names one
/// action or several.
fn label_rows_all(state: &State, label: &str) -> Vec<&'static Row> {
    let stack = crate::state::context_stack(state);
    let facts = crate::state::cond(state);
    crate::keys::rows()
        .filter(|row| row.label == label)
        .filter(|row| stack.contains(&row.context))
        .filter(|row| crate::keys::row_holds(row, &facts))
        .collect()
}

/// The one-row band a footer line draws in, one column in from the left edge, empty when the area
/// has no such row.
///
/// The keys start where the row's own text starts, so the footer reads as one column of the page
/// and not as a band of its own.
fn row(area: Rect, index: u16) -> Rect {
    Rect {
        x: area.x.saturating_add(1),
        y: area.y.saturating_add(index),
        width: area.width.saturating_sub(1),
        height: area.height.saturating_sub(index).min(1),
    }
}

/// Draws the two key lines into the footer band, each one computed for the columns it fills.
pub fn draw(frame: &mut Frame, area: Rect, state: &State, look: &Look) {
    let style = look.role(|roles| roles.footer);
    // The band gives its first column to the margin `row` leaves, so a label that needs the last
    // column of the band still fits.
    let width = usize::from(area.width.saturating_sub(1));
    frame.render_widget(
        Paragraph::new(key_line(state, FooterLine::One, width)).style(style),
        row(area, 0),
    );
    if area.height >= 2 {
        frame.render_widget(
            Paragraph::new(key_line(state, FooterLine::Two, width)).style(style),
            row(area, 1),
        );
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::Tab;
    use crate::state::{Palette, Size};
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
            "Alt+1..4 tabs \u{b7} [ ] cycle \u{b7} \u{2191}\u{2193} scroll \u{b7} PgUp/PgDn page \u{b7} Enter type"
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

    /// Both key lines start one column in, and each one keeps every label that fits in W-1.
    #[test]
    fn footer_lines_start_one_column_in() {
        let state = state_on(Tab::Activity);
        let mut terminal = Terminal::new(TestBackend::new(34, 2)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                let area = frame.area();
                draw(frame, area, &state, &plain_look());
            })
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        for (index, line) in [FooterLine::One, FooterLine::Two].into_iter().enumerate() {
            let drawn: String = (0..34u16)
                .map(|x| buffer[(x, index as u16)].symbol())
                .collect();
            let expected = format!(" {}", key_line(&state, line, 33));
            assert_eq!(drawn.trim_end(), expected, "line {index}");
        }
    }
}
