// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Rule
// ───────────────────────────────────────────────────────────────────

//! The thin rounded rule around a pane, with the pane's title on its top edge: in the accent for
//! the pane that holds the keys and quiet for every other pane.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::components::clip_spans;
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The cells the top rule keeps around its title: the corner, one rule cell and a blank before it,
/// and a blank, one rule cell and the corner after it, so a title never meets a corner.
const TITLE_MARGIN: usize = 6;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The styles a pane's rule and title take, by whether the pane holds the keys.
fn styles(focused: bool, look: &Look) -> (Style, Style) {
    match focused {
        true => (
            look.role(|roles| roles.pane_rule_focus),
            look.role(|roles| roles.pane_title_focus),
        ),
        false => (
            look.role(|roles| roles.pane_rule),
            look.role(|roles| roles.pane_title),
        ),
    }
}

/// The top edge of a pane at one width: the corner, a rule cell, the title padded with a blank
/// each side, the rule to the far corner. A span the title styles itself keeps its own ink, such as
/// a count in its state's colour, and every other span takes the title's role.
pub fn top_line(width: usize, title: &Line<'static>, focused: bool, look: &Look) -> Line<'static> {
    let (rule_style, title_style) = styles(focused, look);
    let rule = look.glyph(|glyphs| glyphs.rule);
    let left = look.glyph(|glyphs| glyphs.corner_top_left);
    let right = look.glyph(|glyphs| glyphs.corner_top_right);
    if width < 2 {
        return Line::styled(left.repeat(width), rule_style);
    }
    let mut spans = vec![Span::styled(format!("{left}{rule}"), rule_style)];
    let mut used = 2;
    let room = width.saturating_sub(TITLE_MARGIN);
    let titled = title
        .spans
        .iter()
        .any(|span| !span.content.trim().is_empty());
    if titled && room > 0 {
        let styled: Vec<Span<'static>> = title
            .spans
            .iter()
            .map(|span| Span::styled(span.content.clone(), title_style.patch(span.style)))
            .collect();
        let cut = clip_spans(styled, room, look.glyph(|glyphs| glyphs.ellipsis));
        let cut_width: usize = cut
            .spans
            .iter()
            .map(|span| UnicodeWidthStr::width(span.content.as_ref()))
            .sum();
        spans.push(Span::styled(" ", rule_style));
        spans.extend(cut.spans);
        spans.push(Span::styled(" ", rule_style));
        used += cut_width + 2;
    }
    let fill = width.saturating_sub(used + 1);
    spans.push(Span::styled(
        format!("{}{right}", rule.repeat(fill)),
        rule_style,
    ));
    Line::from(spans)
}

/// A pane's caption with no rule around it, clipped to `width`: the title in the title's role, a
/// span that styles itself keeping its own ink, for a pane that stands open on the page.
pub fn caption_line(
    width: usize,
    title: &Line<'static>,
    focused: bool,
    look: &Look,
) -> Line<'static> {
    let (_, title_style) = styles(focused, look);
    let styled: Vec<Span<'static>> = title
        .spans
        .iter()
        .map(|span| Span::styled(span.content.clone(), title_style.patch(span.style)))
        .collect();
    clip_spans(styled, width, look.glyph(|glyphs| glyphs.ellipsis))
}

/// Draws the rounded rule around `area` with `title` on its top edge, leaving the cells inside the
/// rule as they are.
pub fn draw(frame: &mut Frame, area: Rect, title: &Line<'static>, focused: bool, look: &Look) {
    if area.width < 2 || area.height < 2 {
        return;
    }
    let (rule_style, _) = styles(focused, look);
    let rule = look.glyph(|glyphs| glyphs.rule);
    let side = look.glyph(|glyphs| glyphs.divider);
    let bottom_left = look.glyph(|glyphs| glyphs.corner_bottom_left);
    let bottom_right = look.glyph(|glyphs| glyphs.corner_bottom_right);
    let width = usize::from(area.width);
    let buffer = frame.buffer_mut();
    buffer.set_line(
        area.x,
        area.y,
        &top_line(width, title, focused, look),
        area.width,
    );
    let bottom = area.y.saturating_add(area.height - 1);
    let bottom_line = Line::styled(
        format!(
            "{bottom_left}{}{bottom_right}",
            rule.repeat(width.saturating_sub(2))
        ),
        rule_style,
    );
    buffer.set_line(area.x, bottom, &bottom_line, area.width);
    let right = area.x.saturating_add(area.width - 1);
    for y in area.y.saturating_add(1)..bottom {
        for x in [area.x, right] {
            if let Some(cell) = buffer.cell_mut((x, y)) {
                cell.set_symbol(side);
                cell.set_style(rule_style);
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

    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The drawn rows of a pane rule of one size.
    fn drawn(width: u16, height: u16, title: &str, ascii: bool) -> Vec<String> {
        let look = Look::new(&SHEET, Tier::C16, false, ascii);
        let mut terminal =
            Terminal::new(TestBackend::new(width, height)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                draw(
                    frame,
                    Rect::new(0, 0, width, height),
                    &Line::from(title.to_string()),
                    true,
                    &look,
                )
            })
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    /// The rule rounds its corners and carries the title on its top edge.
    #[test]
    fn the_rule_rounds_its_corners_and_titles_its_top_edge() {
        let rows = drawn(16, 3, "Bots 2", false);
        assert_eq!(rows[0], "╭─ Bots 2 ─────╮");
        assert_eq!(rows[1], "│              │");
        assert_eq!(rows[2], "╰──────────────╯");
    }

    /// A title too long for the edge is cut with the ellipsis, and the ASCII frame draws stand-ins.
    #[test]
    fn a_long_title_is_cut_and_ascii_draws_stand_ins() {
        let rows = drawn(12, 2, "Activity and more", true);
        assert_eq!(rows[0], "+- Act... -+");
        assert_eq!(rows[1], "+----------+");
    }
}
