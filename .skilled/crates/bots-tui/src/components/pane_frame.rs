// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Frame
// ───────────────────────────────────────────────────────────────────

//! One pane's frame: the title row, the list, the detail column and the composer's rows.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::components::clip_spans;
use crate::layout::pane::geometry;
use crate::style::look::Look;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// One data pane's name and the verb its loading line names.
pub struct Pane {
    /// The pane's name, drawn as its title.
    pub name: &'static str,
    /// The verb the loading line names.
    pub verb: &'static str,
}

/// One pane's title, list lines and detail lines, ready to paint.
pub struct Body {
    /// The pane title, drawn on the body's first row.
    pub title: Line<'static>,
    /// The list lines, drawn from the body's third row.
    pub lines: Vec<Line<'static>>,
    /// The detail lines, drawn from the body's first row when the body is wide.
    pub detail: Vec<Line<'static>>,
}

/// The chat composer's rows and, in a tall body, the two rules that frame them.
pub struct Composer {
    /// The rule above the composer, titled with the bot id, drawn only in a tall body.
    pub top: Option<Line<'static>>,
    /// The composer's own rows.
    pub lines: Vec<Line<'static>>,
    /// The row of the composer's own rows the caret sits on, 0 at the first.
    pub caret_row: usize,
    /// The column the caret sits at on its row, one cell per display cell before it.
    pub caret: usize,
    /// The rule below the composer, drawn only in a tall body.
    pub bottom: Option<Line<'static>>,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws one pane body and returns the number of list lines it built.
///
/// The composer keeps the body's last row at every height, so the rows above it give way to it.
/// A caret names the cell the terminal cursor sits on, inside the composer's own rows.
pub fn paint(
    frame: &mut Frame,
    area: Rect,
    look: &Look,
    body: Body,
    composer: Option<Composer>,
    caret: bool,
) -> usize {
    let Body {
        title,
        lines,
        detail,
    } = body;
    let count = lines.len();
    let g = geometry(area);
    let has_composer = composer.is_some();
    // A framed composer takes its own rows and the two rules around them.
    let framed = composer
        .as_ref()
        .is_some_and(|composer| composer.top.is_some());
    let rows = composer
        .as_ref()
        .map_or(0, |composer| composer.lines.len())
        .max(1);
    let taken = rows + if framed { 2 } else { 0 };
    let composer_row = area
        .y
        .saturating_add(area.height.saturating_sub(1))
        .saturating_sub(u16::from(framed));
    let list = if has_composer {
        Rect {
            height: g
                .list
                .height
                .saturating_sub(u16::try_from(taken).unwrap_or(u16::MAX)),
            ..g.list
        }
    } else {
        g.list
    };
    let title = clip_spans(title.spans, g.width, look.glyph(|glyphs| glyphs.ellipsis));
    // A one-row body holds the composer alone, so the title gives way to it.
    if !has_composer || area.height > 1 {
        frame.render_widget(
            Paragraph::new(title).style(look.role(|roles| roles.pane_title)),
            Rect::new(area.x, area.y, g.list.width, 1),
        );
    }
    frame.render_widget(Paragraph::new(lines), list);
    if let Some(column) = g.rule {
        let rule = look.glyph(|glyphs| glyphs.divider);
        let divider = look.role(|roles| roles.divider);
        let buffer = frame.buffer_mut();
        for row in 0..area.height {
            if let Some(cell) = buffer.cell_mut((column, area.y.saturating_add(row))) {
                cell.set_symbol(rule);
                cell.set_style(divider);
            }
        }
    }
    if let Some(rect) = g.detail {
        frame.render_widget(
            Paragraph::new(detail).style(look.role(|roles| roles.detail)),
            rect,
        );
    }
    if let Some(composer) = composer {
        let Composer {
            top,
            lines,
            caret_row,
            caret: column,
            bottom,
        } = composer;
        let height = u16::try_from(lines.len()).unwrap_or(u16::MAX).max(1);
        let first = composer_row.saturating_sub(height.saturating_sub(1));
        if let Some(top) = top {
            frame.render_widget(
                Paragraph::new(top),
                Rect::new(area.x, first.saturating_sub(1), g.list.width, 1),
            );
        }
        frame.render_widget(
            Paragraph::new(lines),
            Rect::new(area.x, first, g.list.width, height),
        );
        if let Some(bottom) = bottom {
            frame.render_widget(
                Paragraph::new(bottom),
                Rect::new(area.x, composer_row.saturating_add(1), g.list.width, 1),
            );
        }
        // A caret with no cell of its own stays hidden, so it never lands on another pane's row.
        let caret_row = first.saturating_add(u16::try_from(caret_row).unwrap_or(u16::MAX));
        if caret && caret_row < area.y.saturating_add(area.height) {
            let x = area
                .x
                .saturating_add(u16::try_from(column).unwrap_or(u16::MAX));
            if x < area.x.saturating_add(g.list.width) {
                frame.set_cursor_position((x, caret_row));
            }
        }
    }
    count
}
