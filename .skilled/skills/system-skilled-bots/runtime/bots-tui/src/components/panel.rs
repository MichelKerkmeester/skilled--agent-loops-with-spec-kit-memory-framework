// ───────────────────────────────────────────────────────────────────
// MODULE: Panel Frame
// ───────────────────────────────────────────────────────────────────

//! The parts a panel shares: the bold rule a docked panel draws across its top row and the
//! bordered box a frame may still draw its rows inside, with its title and its hidden-row counts.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Block;
use ratatui::Frame;

use crate::style::look::{Look, Surface};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The rule a docked panel draws across its top row, the one mark that separates it from the pane
/// above it.
///
/// It is the panel's only frame, so it spans the panel's whole width and carries the sheet's
/// heaviest rule role rather than a border character.
pub fn rule_line(look: &Look, width: u16) -> Line<'static> {
    let rule = look.glyph(|glyphs| glyphs.rule);
    Line::from(Span::styled(
        rule.repeat(usize::from(width)),
        look.role(|roles| roles.panel_rule),
    ))
}

/// Paints a docked panel's rows under its rule on the raised surface, and returns the rectangle
/// those rows take and the look they are drawn with.
///
/// The rule stays on the page as the panel's edge, so only the rows below it are raised, blank rows
/// included, and a panel too short for a rule is raised from its first row. Where the look draws no
/// surface the paint is empty and the returned look draws as the page did.
pub fn raise(frame: &mut Frame, rect: Rect, rule_rows: u16, look: &Look) -> (Rect, Look) {
    let rule = rule_rows.min(rect.height);
    let rows = Rect {
        y: rect.y.saturating_add(rule),
        height: rect.height - rule,
        ..rect
    };
    frame
        .buffer_mut()
        .set_style(rows, look.surface_style(Surface::Raised));
    (rows, look.on(Surface::Raised))
}

/// Builds the bordered box a panel draws its rows inside.
///
/// The title names the panel, and a nonzero `above` or `below` adds a right-aligned count of the
/// rows the panel hides, so a scrolled panel says what it does not draw. The count is added after
/// the title, because titles sharing a row are drawn in the order they were added.
pub fn block(
    look: &Look,
    title: impl Into<Line<'static>>,
    above: usize,
    below: usize,
    style: Style,
) -> Block<'static> {
    let mut block = look.panel_box().title(title).style(style);
    if above > 0 {
        let arrow = look.glyph(|glyphs| glyphs.arrow_up);
        block = block.title_top(Line::from(format!(" {arrow}{above} ")).right_aligned());
    }
    if below > 0 {
        let arrow = look.glyph(|glyphs| glyphs.arrow_down);
        block = block.title_bottom(Line::from(format!(" {arrow}{below} ")).right_aligned());
    }
    block
}
