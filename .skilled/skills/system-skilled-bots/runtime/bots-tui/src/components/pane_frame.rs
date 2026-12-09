// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Frame
// ───────────────────────────────────────────────────────────────────

//! One pane's frame: the title row, the list, the detail column and the composer's rows, and the
//! backend wrapper that sends each web link of a draw once per run of cells.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::num::NonZeroU16;

use ratatui::backend::{Backend, ClearType, WindowSize};
use ratatui::buffer::{Cell, CellDiffOption};
use ratatui::layout::{Position, Rect, Size};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::layout::pane::{geometry, PaneKind};
use crate::style::look::{Look, Surface};
use crate::style::metrics::DOCK_LINES;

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
    /// The pane title, drawn on the body's first row. An empty line leaves the pane's name to
    /// another part, and the list takes the first row instead.
    pub title: Line<'static>,
    /// The list lines, drawn below the title and the gap under it.
    pub lines: Vec<Line<'static>>,
    /// The detail lines, drawn from the body's first row when the body is wide enough to hold a
    /// column beside the list, and in the dock under the list when it is narrow and tall enough
    /// for the four lines that fit there.
    pub detail: Vec<Line<'static>>,
    /// What the body holds, which decides how much room its list keeps and whether a detail
    /// column stands beside it. The list panes keep a column at each side and draw their detail
    /// text beside the rows. The pages keep the same column and draw no detail. The chat keeps one
    /// column at every width, so a pane that draws within a margin of its cell says so here rather
    /// than in the geometry.
    pub kind: PaneKind,
}

impl Body {
    /// A list row's detail page drawn over the whole body, laid out at the width of a page body so
    /// a narrow terminal reads every fact the side column draws.
    ///
    /// The page's first line, the bot and what it does now, stands on the pane's rule as its
    /// title, as it does on the detail pane beside a list, and the blank line under it goes too.
    pub fn detail_page(
        area: Rect,
        sidebar: bool,
        page: impl FnOnce(usize) -> Vec<Line<'static>>,
    ) -> Body {
        let kind = if sidebar {
            PaneKind::SidebarPage
        } else {
            PaneKind::Page
        };
        let mut lines = page(geometry(area, kind).width);
        let title = if lines.is_empty() {
            Line::default()
        } else {
            lines.remove(0)
        };
        if lines.first().is_some_and(|line| line.width() == 0) {
            lines.remove(0);
        }
        Body {
            title,
            lines,
            detail: Vec::new(),
            kind,
        }
    }
}

/// The chat composer's rows and, in a tall body, the frame around them and the status line under
/// it.
pub struct Composer {
    /// The frame's top edge, titled with the bot's shown name, drawn only in a tall body.
    pub top: Option<Line<'static>>,
    /// The composer's own rows.
    pub lines: Vec<Line<'static>>,
    /// The row of the composer's own rows the caret sits on, 0 at the first.
    pub caret_row: usize,
    /// The column the caret sits at on its row, one cell per display cell before it.
    pub caret: usize,
    /// The frame's bottom edge, drawn only in a tall body.
    pub bottom: Option<Line<'static>>,
    /// The status line under the frame, drawn only with the frame.
    pub status: Option<Line<'static>>,
}

impl Composer {
    /// The rows the composer takes under its own text rows where it draws its frame: the bottom
    /// edge and the status line under it when it has one.
    pub fn rows_under(&self) -> usize {
        usize::from(self.bottom.is_some()) + usize::from(self.status.is_some())
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The rectangle a body's list lines are painted into, the first line on its first row.
///
/// A body that names itself elsewhere carries no caption, so its list takes the caption row and
/// the gap row under it as well. A docked detail takes the bottom of the pane, so the list keeps
/// the rows above it and never draws a row the rule would cover.
pub fn list_rect(area: Rect, kind: PaneKind, _captioned: bool) -> Rect {
    geometry(area, kind).list
}

/// The row key drawn at one screen cell, read from the keys a list body built beside its lines.
///
/// `keys` holds one entry per list line, `None` for a caption, a heading or a blank row, so a cell
/// outside the list's own rectangle or past its last line names no row. A body without a composer
/// paints its list exactly where this reads it, because both go through `list_rect`.
pub fn row_at<K: Clone>(
    area: Rect,
    body: &Body,
    keys: &[Option<K>],
    column: u16,
    row: u16,
) -> Option<K> {
    let list = list_rect(area, body.kind, !body.title.spans.is_empty());
    if column < list.x || column >= list.right() || row < list.y || row >= list.bottom() {
        return None;
    }
    let line = usize::from(row - list.y);
    if line >= body.lines.len() {
        return None;
    }
    keys.get(line).cloned().flatten()
}

/// Paints every line standing on `surface` across the whole width of `rect`, the first line on its
/// first row.
///
/// A `Paragraph` styles only the cells that hold a glyph and only inside its own rectangle, so a
/// row that should read as one sheet is painted across the rectangle first and painted over after.
/// Where the surface draws no fill no line stands on it, so nothing is painted and the frame is as
/// before.
fn sheet_rows(
    frame: &mut Frame,
    rect: Rect,
    lines: &[Line<'static>],
    look: &Look,
    surface: Surface,
) {
    for (index, line) in lines.iter().enumerate() {
        if index < usize::from(rect.height) && look.stands_on(line, surface) {
            let row = u16::try_from(index).unwrap_or(u16::MAX);
            frame.buffer_mut().set_style(
                Rect::new(rect.x, rect.y.saturating_add(row), rect.width, 1),
                look.surface_style(surface),
            );
        }
    }
}

/// Paints the selection band under every line that stands on the selection fill, across the
/// whole width of `rect`, the first line on its first row.
///
/// The selected row's spans stand on the selection fill, and a `Paragraph` styles only the cells
/// that hold a glyph, so the band is painted across the rectangle and the row reads as one band
/// from its first cell to the last, a wrapped row on both lines. Where the look draws no surface
/// there is no fill to find and the frame is as before. Call it before the lines are rendered.
pub fn band(frame: &mut Frame, rect: Rect, lines: &[Line<'static>], look: &Look) {
    sheet_rows(frame, rect, lines, look, Surface::Selection);
}

/// Wraps every web link drawn in `rect` in OSC 8 pairs, so a click or a tap opens its target.
///
/// A span drops control characters, so the pairs are written into the buffer's own cells after the
/// paragraph drew them: each cell carries its whole pair around its own character, so any subset
/// the diff redraws still opens and closes on the right target. A pair split across the link's
/// first and last cells would leave an open with no close beside it whenever a redraw changed one
/// of them alone, and every cell after it would read as a link. Each cell is given a one-cell
/// width so its escape bytes cost no column and the diff never skips the cell after it. A cell's
/// colour and weight are left as the paragraph drew them, so a link on a fill keeps the fill, and
/// no cell's visible text changes. A look the terminal never told about links writes nothing.
fn link_cells(frame: &mut Frame, rect: Rect, look: &Look) {
    if !look.links() {
        return;
    }
    for row in rect.y..rect.bottom() {
        let buffer = frame.buffer_mut();
        // One char per cell, so a link's char range is the run of cells it covers: a cell holding
        // a wide glyph or no glyph at all reads as one space, so no column after it shifts.
        let mut text = String::new();
        for column in rect.x..rect.right() {
            let symbol = buffer.cell((column, row)).map_or(" ", |cell| cell.symbol());
            let mut symbols = symbol.chars();
            let only = match (symbols.next(), symbols.next()) {
                (Some(only), None) => only,
                _ => ' ',
            };
            text.push(only);
        }
        let chars: Vec<char> = text.chars().collect();
        for (start, end) in crate::text::web_links(&text) {
            let target: String = chars[start..end].iter().collect();
            let open = format!("\x1b]8;;{target}\x1b\\");
            let close = "\x1b]8;;\x1b\\";
            for (index, ch) in chars[start..end].iter().enumerate() {
                let column = rect
                    .x
                    .saturating_add(u16::try_from(start + index).unwrap_or(u16::MAX));
                if let Some(cell) = buffer.cell_mut((column, row)) {
                    cell.set_symbol(&format!("{open}{ch}{close}"))
                        .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::MIN));
                }
            }
        }
    }
}

/// Draws one pane body inside its rule and returns the number of list lines it built.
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
    focused: bool,
) -> usize {
    paint_framed(frame, area, look, body, composer, caret, focused, true)
}

/// Draws one pane body open on the page, with its caption on the pane's first row and no rule
/// around it, and returns the number of list lines it built.
///
/// The text keeps the rectangle a ruled pane gives it, so every row and column the keys and the
/// clicks measure stays where it was and only the rule's cells stand empty.
pub fn paint_open(
    frame: &mut Frame,
    area: Rect,
    look: &Look,
    body: Body,
    composer: Option<Composer>,
    caret: bool,
    focused: bool,
) -> usize {
    paint_framed(frame, area, look, body, composer, caret, focused, false)
}

/// Draws one pane body, inside its rule when `ruled` and open on the page otherwise.
#[allow(clippy::too_many_arguments)]
fn paint_framed(
    frame: &mut Frame,
    area: Rect,
    look: &Look,
    body: Body,
    composer: Option<Composer>,
    caret: bool,
    focused: bool,
    ruled: bool,
) -> usize {
    let Body {
        title,
        lines,
        mut detail,
        kind,
    } = body;
    let count = lines.len();
    let g = geometry(area, kind);
    // The composer and the list share the text rows inside the pane's rule.
    let inner = g.list;
    let has_composer = composer.is_some();
    // A framed composer takes its own rows, the frame's two edges and the status line under it.
    let framed = composer
        .as_ref()
        .is_some_and(|composer| composer.top.is_some());
    let rows = composer
        .as_ref()
        .map_or(0, |composer| composer.lines.len())
        .max(1);
    let under = composer.as_ref().map_or(0, Composer::rows_under);
    // A pane a docked panel left too short for the frame draws the composer's rows alone, so no
    // edge and no row of it lands above the pane, on the top bar.
    let framed = framed && usize::from(inner.height) >= rows + 1 + under;
    let under = if framed { under } else { 0 };
    let rows = rows.min(usize::from(inner.height).max(1));
    let taken = rows + if framed { 1 + under } else { 0 };
    let composer_row = inner
        .y
        .saturating_add(inner.height.saturating_sub(1))
        .saturating_sub(u16::try_from(under).unwrap_or(u16::MAX));
    let mut list = list_rect(area, kind, true);
    if has_composer {
        list.height = list
            .height
            .saturating_sub(u16::try_from(taken).unwrap_or(u16::MAX));
    }
    // Each pane stands on the page in its own thin rule with its title on the top edge, and the
    // pane that holds the keys draws its rule in the accent.
    // A pane a docked panel left with no text row draws no rule, so two edges never stack empty.
    if !ruled {
        // An open pane names itself on its first row in the text's own columns, where its rule's
        // title stood, so the caption costs the transcript no row.
        if g.frame.height >= crate::layout::pane::RULED_FROM_ROWS {
            let caption = crate::components::rule::caption_line(
                usize::from(g.list.width),
                &title,
                focused,
                look,
            );
            frame
                .buffer_mut()
                .set_line(g.list.x, g.frame.y, &caption, g.list.width);
        }
    } else if g.frame.height >= crate::layout::pane::RULED_FROM_ROWS {
        crate::components::rule::draw(frame, g.frame, &title, focused, look);
    }
    if let Some(detail_frame) = g.detail_frame {
        // The detail pane names its bot on its own top rule, so the page's first line, the bot's
        // name, moves there and the rest of the page starts under the rule.
        let detail_title = if detail.is_empty() {
            Line::default()
        } else {
            detail.remove(0)
        };
        // The blank line that set the name off from the page goes with it, so the page's first
        // block stands on the pane's first text row.
        if detail.first().is_some_and(|line| line.width() == 0) {
            detail.remove(0);
        }
        crate::components::rule::draw(frame, detail_frame, &detail_title, false, look);
    }
    band(frame, list, &lines, look);
    frame.render_widget(Paragraph::new(lines), list);
    // A reply and a detail page may draw a web link and a list of rows never does, so only those
    // bodies reach for the link pair.
    if matches!(
        kind,
        PaneKind::Chat | PaneKind::Page | PaneKind::SidebarPage
    ) {
        link_cells(frame, list, look);
    }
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
    // The detail draws in the column beside a wide list, or under a narrow one in the dock its
    // geometry reserved, never in both places at once.
    // The detail reads as a raised sheet beside the list, so the list and the detail stand as two
    // surfaces of one window. The paint covers the blank cells a paragraph leaves unstyled, and
    // where the look draws no surface it is empty and the frame is as before.
    if let Some(rect) = g.detail {
        // A paragraph styles only the cells that hold a glyph, so the ask draws on its own
        // rectangle, a block of chrome across the pane's text columns and one cell past each side.
        for (index, line) in detail.iter().enumerate() {
            if index < usize::from(rect.height) && look.stands_on(line, Surface::Ask) {
                let row = u16::try_from(index).unwrap_or(u16::MAX);
                frame.buffer_mut().set_style(
                    Rect::new(
                        rect.x.saturating_sub(1),
                        rect.y.saturating_add(row),
                        rect.width.saturating_add(2),
                        1,
                    ),
                    look.surface_style(Surface::Ask),
                );
            }
        }
        let mut style = look.role(|roles| roles.detail);
        style.bg = None;
        frame.render_widget(Paragraph::new(detail).style(style), rect);
        link_cells(frame, rect, look);
    } else if let Some(dock) = g.dock {
        // The rule sets the docked detail off from the list above it, and the blank row under the
        // four lines keeps them off the status row that follows the pane.
        let rule = look.glyph(|glyphs| glyphs.rule);
        let style = look.role(|roles| roles.pane_rule);
        let buffer = frame.buffer_mut();
        for column in dock.x..dock.x.saturating_add(dock.width) {
            if let Some(cell) = buffer.cell_mut((column, dock.y)) {
                cell.set_symbol(rule);
                cell.set_style(style);
            }
        }
        let detail_rect = Rect::new(dock.x, dock.y.saturating_add(1), dock.width, DOCK_LINES);
        frame.render_widget(
            Paragraph::new(detail).style(look.role(|roles| roles.detail)),
            detail_rect,
        );
        link_cells(frame, detail_rect, look);
    }
    if let Some(composer) = composer {
        let Composer {
            top,
            lines,
            caret_row,
            caret: column,
            bottom,
            status,
        } = composer;
        let height = u16::try_from(rows).unwrap_or(u16::MAX).max(1);
        // Rows that do not fit the pane are the ones above the caret's, so the caret stays drawn.
        let skipped = lines.len().saturating_sub(rows);
        let lines: Vec<Line<'static>> = lines.into_iter().skip(skipped).collect();
        let caret_row = caret_row.saturating_sub(skipped);
        let first = composer_row.saturating_sub(height.saturating_sub(1));
        if let Some(top) = top.filter(|_| framed) {
            frame.render_widget(
                Paragraph::new(top),
                Rect::new(g.list.x, first.saturating_sub(1), g.list.width, 1),
            );
        }
        frame.render_widget(
            Paragraph::new(lines),
            Rect::new(g.list.x, first, g.list.width, height),
        );
        if let Some(bottom) = bottom.filter(|_| framed) {
            frame.render_widget(
                Paragraph::new(bottom),
                Rect::new(g.list.x, composer_row.saturating_add(1), g.list.width, 1),
            );
        }
        if let Some(status) = status.filter(|_| framed) {
            frame.render_widget(
                Paragraph::new(status),
                Rect::new(g.list.x, composer_row.saturating_add(2), g.list.width, 1),
            );
        }
        // A caret with no cell of its own stays hidden, so it never lands on another pane's row.
        let caret_row = first.saturating_add(u16::try_from(caret_row).unwrap_or(u16::MAX));
        if caret && caret_row < inner.y.saturating_add(inner.height) {
            let x = g
                .list
                .x
                .saturating_add(u16::try_from(column).unwrap_or(u16::MAX));
            if x < g.list.x.saturating_add(g.list.width) {
                frame.set_cursor_position((x, caret_row));
            }
        }
    }
    count
}

/// The bytes that open a web link before its target.
const LINK_OPEN: &str = "\x1b]8;;";
/// The string terminator that ends a link's open.
const LINK_END: &str = "\x1b\\";
/// The bytes that close a web link.
const LINK_CLOSE: &str = "\x1b]8;;\x1b\\";

/// A backend that sends a web link once per run of cells instead of once per cell.
///
/// The pane frame writes each link cell as a whole OSC 8 pair around its own character, so any
/// subset of cells the diff redraws opens and closes on the right target. Sent as is, a full
/// redraw pays the target's bytes once per cell, which grows with the square of a link's length.
/// This wrapper reads the cells of one draw and, where neighbouring cells on one row carry the
/// same target, sends one open before the first, the bare characters and one close after the
/// last. A run never crosses a draw, so every open still has its close in the same write.
pub struct LinkRuns<B> {
    inner: B,
}

impl<B> LinkRuns<B> {
    /// Wraps `inner`, the backend that writes to the terminal.
    pub fn new(inner: B) -> LinkRuns<B> {
        LinkRuns { inner }
    }

    /// The wrapped backend.
    pub fn inner(&self) -> &B {
        &self.inner
    }
}

/// A link cell's target and the character it wraps, or nothing for any other cell.
fn link_parts(symbol: &str) -> Option<(&str, &str)> {
    let rest = symbol.strip_prefix(LINK_OPEN)?;
    let (target, rest) = rest.split_once(LINK_END)?;
    let body = rest.strip_suffix(LINK_CLOSE)?;
    (!target.is_empty()).then_some((target, body))
}

/// The cells of one draw with each run of same-target link cells sent as one open, the bare
/// characters and one close.
fn coalesce_links(cells: &[(u16, u16, &Cell)]) -> Vec<(u16, u16, Cell)> {
    let mut out = Vec::with_capacity(cells.len());
    let mut index = 0;
    while index < cells.len() {
        let (x, y, cell) = cells[index];
        let Some((target, _)) = link_parts(cell.symbol()) else {
            out.push((x, y, cell.clone()));
            index += 1;
            continue;
        };
        // The run ends at a gap, a row change or a cell that is not this target's.
        let mut end = index + 1;
        while let Some(&(next_x, next_y, next)) = cells.get(end) {
            let (last_x, last_y, _) = cells[end - 1];
            let joins = next_y == last_y
                && u32::from(next_x) == u32::from(last_x) + 1
                && link_parts(next.symbol()).is_some_and(|(other, _)| other == target);
            if !joins {
                break;
            }
            end += 1;
        }
        for (offset, &(cell_x, cell_y, run_cell)) in cells[index..end].iter().enumerate() {
            let body = link_parts(run_cell.symbol()).map_or("", |(_, body)| body);
            let mut symbol = String::new();
            if offset == 0 {
                symbol.push_str(LINK_OPEN);
                symbol.push_str(target);
                symbol.push_str(LINK_END);
            }
            symbol.push_str(body);
            if index + offset + 1 == end {
                symbol.push_str(LINK_CLOSE);
            }
            let mut sent = run_cell.clone();
            sent.set_symbol(&symbol);
            out.push((cell_x, cell_y, sent));
        }
        index = end;
    }
    out
}

impl<B: Backend> Backend for LinkRuns<B> {
    type Error = B::Error;

    fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        let cells: Vec<(u16, u16, &Cell)> = content.collect();
        let sent = coalesce_links(&cells);
        self.inner
            .draw(sent.iter().map(|(x, y, cell)| (*x, *y, cell)))
    }

    fn append_lines(&mut self, n: u16) -> Result<(), Self::Error> {
        self.inner.append_lines(n)
    }

    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.hide_cursor()
    }

    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.show_cursor()
    }

    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.inner.get_cursor_position()
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.inner.set_cursor_position(position)
    }

    fn clear(&mut self) -> Result<(), Self::Error> {
        self.inner.clear()
    }

    fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
        self.inner.clear_region(clear_type)
    }

    fn size(&self) -> Result<Size, Self::Error> {
        self.inner.size()
    }

    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        self.inner.window_size()
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        self.inner.flush()
    }
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::{Arc, Mutex};

    use ratatui::backend::{CrosstermBackend, TestBackend};
    use ratatui::style::Color;
    use ratatui::text::Span;
    use ratatui::{Terminal, TerminalOptions, Viewport};

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// One drawn row, so a case reads as the rows it expects rather than as cell offsets.
    fn drawn_row(terminal: &Terminal<TestBackend>, y: u16, width: u16) -> String {
        let buffer = terminal.backend().buffer();
        (0..width).map(|x| buffer[(x, y)].symbol()).collect()
    }

    /// The text a pane row holds inside its rule: the two columns of rule and padding at each side
    /// taken off, so a case reads as the words the row draws.
    fn inner_row(terminal: &Terminal<TestBackend>, y: u16, width: u16) -> String {
        let row: Vec<String> = {
            let buffer = terminal.backend().buffer();
            (0..width)
                .map(|x| buffer[(x, y)].symbol().to_string())
                .collect()
        };
        row[2..usize::from(width) - 2].concat().trim().to_string()
    }

    /// A body with no caption draws a bare rule around its rows, and its first row stands on the
    /// first row inside the rule.
    #[test]
    fn a_body_with_no_caption_starts_its_list_on_the_first_row() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let mut terminal = Terminal::new(TestBackend::new(20, 5)).expect("the test terminal opens");
        let body = Body {
            title: Line::from(""),
            lines: vec![Line::from("first"), Line::from("second")],
            detail: Vec::new(),
            kind: PaneKind::List,
        };
        terminal
            .draw(|frame| {
                paint(
                    frame,
                    Rect::new(0, 0, 20, 5),
                    &look,
                    body,
                    None,
                    false,
                    true,
                );
            })
            .expect("the frame draws");
        assert_eq!(
            drawn_row(&terminal, 0, 20),
            format!("\u{256d}{}\u{256e}", "\u{2500}".repeat(18))
        );
        assert_eq!(inner_row(&terminal, 1, 20), "first");
        assert_eq!(inner_row(&terminal, 2, 20), "second");
        assert_eq!(
            drawn_row(&terminal, 4, 20),
            format!("\u{2570}{}\u{256f}", "\u{2500}".repeat(18))
        );
    }

    /// A body with a caption carries it on the rule's top edge, so the list keeps every row inside.
    #[test]
    fn a_body_with_a_caption_keeps_the_title_and_its_gap() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let mut terminal = Terminal::new(TestBackend::new(20, 4)).expect("the test terminal opens");
        let body = Body {
            title: Line::from("Activity"),
            lines: vec![Line::from("first")],
            detail: Vec::new(),
            kind: PaneKind::List,
        };
        terminal
            .draw(|frame| {
                paint(
                    frame,
                    Rect::new(0, 0, 20, 4),
                    &look,
                    body,
                    None,
                    false,
                    true,
                );
            })
            .expect("the frame draws");
        assert!(
            drawn_row(&terminal, 0, 20).starts_with("\u{256d}\u{2500} Activity \u{2500}"),
            "{}",
            drawn_row(&terminal, 0, 20)
        );
        assert_eq!(inner_row(&terminal, 1, 20), "first");
    }

    /// A body with a composer gives the list every row inside the rule the composer leaves.
    #[test]
    fn a_body_with_no_caption_keeps_every_row_above_the_composer() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let mut terminal = Terminal::new(TestBackend::new(20, 6)).expect("the test terminal opens");
        let body = Body {
            title: Line::from(""),
            lines: vec![
                Line::from("one"),
                Line::from("two"),
                Line::from("three"),
                Line::from("four"),
            ],
            detail: Vec::new(),
            kind: PaneKind::List,
        };
        let composer = Composer {
            top: None,
            lines: vec![Line::from("draft")],
            caret_row: 0,
            caret: 0,
            bottom: None,
            status: None,
        };
        terminal
            .draw(|frame| {
                paint(
                    frame,
                    Rect::new(0, 0, 20, 6),
                    &look,
                    body,
                    Some(composer),
                    false,
                    true,
                );
            })
            .expect("the frame draws");
        assert_eq!(inner_row(&terminal, 1, 20), "one");
        assert_eq!(inner_row(&terminal, 2, 20), "two");
        assert_eq!(inner_row(&terminal, 3, 20), "three");
        assert_eq!(inner_row(&terminal, 4, 20), "draft");
    }

    /// A composer with more rows than its pane holds draws only the rows that fit, ending on the
    /// caret's row, so nothing lands outside the pane's rule and the caret stays drawn.
    #[test]
    fn a_composer_taller_than_its_pane_keeps_the_caret_row_inside_the_pane() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let mut terminal = Terminal::new(TestBackend::new(20, 7)).expect("the test terminal opens");
        let body = Body {
            title: Line::from(""),
            lines: Vec::new(),
            detail: Vec::new(),
            kind: PaneKind::Chat,
        };
        let composer = Composer {
            top: Some(Line::from("top rule")),
            lines: (0..4).map(|at| Line::from(format!("row {at}"))).collect(),
            caret_row: 3,
            caret: 5,
            bottom: Some(Line::from("bottom rule")),
            status: None,
        };
        terminal
            .draw(|frame| {
                paint(
                    frame,
                    Rect::new(0, 2, 20, 4),
                    &look,
                    body,
                    Some(composer),
                    true,
                    true,
                );
            })
            .expect("the frame draws");
        assert_eq!(drawn_row(&terminal, 0, 20).trim(), "");
        assert_eq!(drawn_row(&terminal, 1, 20).trim(), "");
        assert_eq!(inner_row(&terminal, 3, 20), "row 2");
        assert_eq!(inner_row(&terminal, 4, 20), "row 3");
        assert_eq!(drawn_row(&terminal, 6, 20).trim(), "");
        let backend = terminal.backend();
        assert!(backend.cursor_visible(), "the caret is hidden");
        let at = backend.cursor_position();
        assert_eq!(at.y, 4, "the caret left its row");
    }

    /// A narrow and tall list body draws its detail in the dock under a rule inside the pane, and
    /// the list keeps every row above that rule, so the facts a phone reader came for stand under
    /// the row they belong to rather than in a column the body never had.
    #[test]
    fn a_narrow_tall_body_docks_its_detail_under_a_rule() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let rule = look.glyph(|glyphs| glyphs.rule);
        let body = || Body {
            title: Line::from(""),
            lines: (0..27).map(|at| Line::from(format!("line {at}"))).collect(),
            detail: vec![
                Line::from("first fact"),
                Line::from("second fact"),
                Line::from("third fact"),
                Line::from("fourth fact"),
            ],
            kind: PaneKind::List,
        };
        let mut terminal =
            Terminal::new(TestBackend::new(20, 30)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                paint(
                    frame,
                    Rect::new(0, 0, 20, 30),
                    &look,
                    body(),
                    None,
                    false,
                    true,
                );
            })
            .expect("the frame draws");
        assert_eq!(inner_row(&terminal, 22, 20), "line 21");
        assert_eq!(inner_row(&terminal, 23, 20), rule.repeat(16));
        assert_eq!(inner_row(&terminal, 24, 20), "first fact");
        assert_eq!(inner_row(&terminal, 25, 20), "second fact");
        assert_eq!(inner_row(&terminal, 26, 20), "third fact");
        assert_eq!(inner_row(&terminal, 27, 20), "fourth fact");
        assert_eq!(inner_row(&terminal, 28, 20), "");

        // One row short of the dock height the same body draws no dock rule and no fact, and the
        // list keeps the rows the dock would have taken.
        let mut terminal =
            Terminal::new(TestBackend::new(20, 27)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                paint(
                    frame,
                    Rect::new(0, 0, 20, 27),
                    &look,
                    body(),
                    None,
                    false,
                    true,
                );
            })
            .expect("the frame draws");
        assert_eq!(inner_row(&terminal, 25, 20), "line 24");
        for y in 1..26 {
            assert!(
                !inner_row(&terminal, y, 20).contains(rule),
                "row {y} holds a dock rule below the dock height"
            );
            assert!(
                !inner_row(&terminal, y, 20).contains("fact"),
                "row {y} holds a docked fact below the dock height"
            );
        }
    }

    /// A detail page drawn over the whole body names the bot on its own rule, as the detail pane
    /// beside a list does, so its first text row opens on the item's own words.
    #[test]
    fn a_detail_page_lifts_its_first_line_onto_the_rule() {
        let body = Body::detail_page(Rect::new(0, 0, 80, 20), false, |_| {
            vec![
                Line::from("hello · 1 needs you"),
                Line::from(""),
                Line::from("Ship the release?"),
            ]
        });
        let title: String = body
            .title
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect();
        assert_eq!(title, "hello · 1 needs you");
        assert_eq!(body.lines.len(), 1);
        assert_eq!(body.lines[0].to_string(), "Ship the release?");
    }

    /// A detail pane lifts the page's first line onto its rule as the title, and the blank line
    /// that set that line off goes with it, so the page's first block stands on the first text
    /// row inside the rule.
    #[test]
    fn a_lifted_detail_title_takes_its_blank_line_with_it() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let body = Body {
            title: Line::from("List"),
            lines: vec![Line::from("row")],
            detail: vec![
                Line::from("hello"),
                Line::from(""),
                Line::from("Ship the release?"),
            ],
            kind: PaneKind::List,
        };
        let mut terminal =
            Terminal::new(TestBackend::new(100, 10)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                paint(
                    frame,
                    Rect::new(0, 0, 100, 10),
                    &look,
                    body,
                    None,
                    false,
                    true,
                );
            })
            .expect("the frame draws");
        let top = drawn_row(&terminal, 0, 100);
        assert!(top.contains(" hello "), "{top}");
        let first = drawn_row(&terminal, 1, 100);
        assert!(first.contains("Ship the release?"), "{first}");
    }

    /// A row on the selection fill is banded across the list's whole width, so the row reads as one
    /// band rather than as runs under its glyphs, and a look that draws no surface bands nothing.
    #[test]
    fn a_line_on_the_selection_fill_is_banded_across_the_list() {
        let look = Look::new(&SHEET, Tier::Rgb, false, false);
        let fill = look
            .fill(Surface::Selection)
            .expect("the selection draws a fill at Rgb");
        let area = Rect::new(0, 0, 20, 4);
        let body = |look: &Look| Body {
            title: Line::from(""),
            lines: vec![
                Line::from("first"),
                Line::from(Span::styled(
                    "selected",
                    look.on(Surface::Selection).role(|roles| roles.row_band),
                )),
                Line::from("third"),
            ],
            detail: Vec::new(),
            kind: PaneKind::List,
        };
        let mut terminal = Terminal::new(TestBackend::new(20, 4)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                paint(frame, area, &look, body(&look), None, false, true);
            })
            .expect("the frame draws");
        let list = list_rect(area, PaneKind::List, false);
        let buffer = terminal.backend().buffer();
        for y in list.y..list.bottom() {
            for x in list.x..list.right() {
                let bg = buffer[(x, y)].bg;
                if y == list.y.saturating_add(1) {
                    assert_eq!(bg, fill, "the banded cell at {x},{y}");
                } else {
                    assert_ne!(bg, fill, "a cell off the band at {x},{y}");
                }
            }
        }

        // Mono keeps no background at all, so the selected row carries its weight alone.
        let mono = Look::new(&SHEET, Tier::Rgb, true, false);
        let mut terminal = Terminal::new(TestBackend::new(20, 4)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                paint(frame, area, &mono, body(&mono), None, false, true);
            })
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                assert_eq!(
                    buffer[(x, y)].bg,
                    Color::Reset,
                    "the body holds a background under mono at {x},{y}"
                );
            }
        }
    }

    /// An ask line in the detail pane fills its own rectangle from the padding column after the
    /// pane's rule to the one before its far edge, so the ask reads as its own block and the rule
    /// stays on the page.
    #[test]
    fn an_ask_line_in_the_column_is_filled_one_column_in() {
        let look = Look::new(&SHEET, Tier::Rgb, false, false);
        let fill = look
            .fill(Surface::Ask)
            .expect("the ask draws a fill at Rgb");
        let area = Rect::new(0, 0, 120, 7);
        let body = |look: &Look| Body {
            title: Line::from(""),
            lines: vec![Line::from("first")],
            detail: vec![
                Line::from("hello"),
                Line::from("plain"),
                Line::from(Span::styled(
                    "Approve the send?",
                    look.asking().role(|roles| roles.row),
                )),
                Line::from(Span::styled(
                    "And stop asking for it?",
                    look.asking().role(|roles| roles.row),
                )),
                Line::from("plain"),
            ],
            kind: PaneKind::List,
        };
        let mut terminal =
            Terminal::new(TestBackend::new(120, 7)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                paint(frame, area, &look, body(&look), None, false, true);
            })
            .expect("the frame draws");
        let rect = geometry(area, PaneKind::List)
            .detail
            .expect("the body holds a detail pane");
        let ask_row = |y: u16| y == rect.y.saturating_add(1) || y == rect.y.saturating_add(2);
        let buffer = terminal.backend().buffer();
        for y in area.y..area.bottom() {
            if ask_row(y) {
                for x in rect.x.saturating_sub(1)..rect.right().saturating_add(1) {
                    assert_eq!(buffer[(x, y)].bg, fill, "the ask cell at {x},{y}");
                }
                assert_ne!(
                    buffer[(rect.x.saturating_sub(2), y)].bg,
                    fill,
                    "the rule before the ask at {y}"
                );
                assert_ne!(
                    buffer[(rect.right().saturating_add(1), y)].bg,
                    fill,
                    "the rule after the ask at {y}"
                );
            } else {
                for x in area.x..area.right() {
                    assert_ne!(buffer[(x, y)].bg, fill, "a cell off the ask at {x},{y}");
                }
            }
        }
    }

    /// A web link in a reply carries a whole OSC 8 pair in every one of its cells, so a click or a
    /// tap opens its target however much of the link a redraw paints, and a look the terminal never
    /// told about links draws every cell as plain text.
    #[test]
    fn a_web_link_is_wrapped_in_one_osc8_pair() {
        let area = Rect::new(0, 0, 40, 3);
        let body = || Body {
            title: Line::from(""),
            lines: vec![Line::from("see https://a.b/c now")],
            detail: Vec::new(),
            kind: PaneKind::Chat,
        };
        let linked = Look::new(&SHEET, Tier::Rgb, false, false).linked(true);
        let mut terminal = Terminal::new(TestBackend::new(40, 3)).expect("the test terminal opens");
        terminal
            .draw(|frame| {
                paint(frame, area, &linked, body(), None, false, true);
            })
            .expect("the frame draws");
        let list = list_rect(area, PaneKind::Chat, false);
        // The link opens four cells into the line and its last character sits sixteen in.
        let first = list.x.saturating_add(4);
        let last = list.x.saturating_add(16);
        let buffer = terminal.backend().buffer();
        let open = &buffer[(first, list.y)];
        assert_eq!(open.symbol(), "\x1b]8;;https://a.b/c\x1b\\h\x1b]8;;\x1b\\");
        let close = &buffer[(last, list.y)];
        assert_eq!(close.symbol(), "\x1b]8;;https://a.b/c\x1b\\c\x1b]8;;\x1b\\");
        for (column, cell) in [(first, open), (last, close)] {
            assert_eq!(
                cell.diff_option,
                CellDiffOption::ForcedWidth(NonZeroU16::MIN),
                "the link's cell at {column}"
            );
        }
        // Every cell between carries its own whole pair around its own character, so a redraw that
        // paints one of them alone leaves the terminal on the link's target.
        let between: String = (first.saturating_add(1)..last)
            .map(|column| buffer[(column, list.y)].symbol())
            .collect();
        let wanted: String = "ttps://a.b/"
            .chars()
            .map(|ch| format!("\x1b]8;;https://a.b/c\x1b\\{ch}\x1b]8;;\x1b\\"))
            .collect();
        assert_eq!(between, wanted);

        // A look the terminal never told about links keeps every cell plain, and so does a mono
        // frame, which draws its meanings in words and glyphs alone.
        for plain in [
            Look::new(&SHEET, Tier::Rgb, false, false),
            Look::new(&SHEET, Tier::Rgb, true, false).linked(true),
        ] {
            let mut terminal =
                Terminal::new(TestBackend::new(40, 3)).expect("the test terminal opens");
            terminal
                .draw(|frame| {
                    paint(frame, area, &plain, body(), None, false, true);
                })
                .expect("the frame draws");
            let buffer = terminal.backend().buffer();
            for row in area.y..area.bottom() {
                for column in area.x..area.right() {
                    assert!(
                        !buffer[(column, row)].symbol().contains('\x1b'),
                        "the cell at {column},{row} holds a link under a look without links"
                    );
                }
            }
        }
    }

    /// A writer that keeps every byte the backend paints, so a case reads what a terminal would
    /// receive rather than what the buffer holds.
    struct Sink(Arc<Mutex<Vec<u8>>>);

    impl std::io::Write for Sink {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0
                .lock()
                .expect("the sink lock is not poisoned")
                .extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// Every byte a sink holds, as text.
    fn written(bytes: &Arc<Mutex<Vec<u8>>>) -> String {
        let held = bytes.lock().expect("the sink lock is not poisoned").clone();
        String::from_utf8(held).expect("the painted bytes are text")
    }

    /// The bytes one full frame of `lines` costs on the backend the screen draws with.
    fn frame_bytes(look: &Look, area: Rect, lines: &[String]) -> String {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let mut terminal = Terminal::with_options(
            LinkRuns::new(CrosstermBackend::new(Sink(Arc::clone(&bytes)))),
            TerminalOptions {
                viewport: Viewport::Fixed(area),
            },
        )
        .expect("the test terminal opens");
        terminal
            .draw(|frame| {
                let body = Body {
                    title: Line::from(""),
                    lines: lines.iter().cloned().map(Line::from).collect(),
                    detail: Vec::new(),
                    kind: PaneKind::Chat,
                };
                paint(frame, area, look, body, None, false, true);
            })
            .expect("the frame draws");
        written(&bytes)
    }

    /// A long link costs one open and one close per row it fills, so a full redraw grows with the
    /// link's length once, not once per cell of it.
    #[test]
    fn dl_11_a_long_link_costs_one_pair_per_row() {
        let area = Rect::new(0, 0, 120, 40);
        let url = format!("https://example.com/{}", "a".repeat(80));
        let lines: Vec<String> = (0..40).map(|_| url.clone()).collect();
        let plain = Look::new(&SHEET, Tier::Rgb, false, false);
        let linked = plain.linked(true);
        let plain_bytes = frame_bytes(&plain, area, &lines).len();
        let sent = frame_bytes(&linked, area, &lines);
        let opens = sent.matches("\x1b]8;;https").count();
        let rows = lines.len();
        assert!(opens > 0, "the frame carried no link at all");
        assert!(opens <= rows, "{opens} opens for {rows} linked rows");
        // Each row pays one open naming the target and one close, and nothing per cell.
        let pair = format!("\x1b]8;;{url}\x1b\\").len() + "\x1b]8;;\x1b\\".len();
        let bound = plain_bytes + rows * pair;
        assert!(
            sent.len() <= bound,
            "a linked frame cost {} bytes against {plain_bytes} plain, over the bound {bound}",
            sent.len()
        );
        assert_eq!(
            opens,
            sent.matches("\x1b]8;;\x1b\\").count(),
            "opens and closes differ"
        );
    }

    /// A link redrawn with another target sends a whole pair in every cell the diff paints, so the
    /// terminal never holds an open whose close a later redraw dropped.
    #[test]
    fn dl_11_a_redrawn_link_closes_every_open() {
        let area = Rect::new(0, 0, 40, 3);
        let bytes = Arc::new(Mutex::new(Vec::new()));
        // A fixed viewport names the area, so the backend is never asked how big its terminal is.
        let mut terminal = Terminal::with_options(
            LinkRuns::new(CrosstermBackend::new(Sink(Arc::clone(&bytes)))),
            TerminalOptions {
                viewport: Viewport::Fixed(area),
            },
        )
        .expect("the test terminal opens");
        let linked = Look::new(&SHEET, Tier::Rgb, false, false).linked(true);
        let body = |line: &'static str| Body {
            title: Line::from(""),
            lines: vec![Line::from(line)],
            detail: Vec::new(),
            kind: PaneKind::Chat,
        };
        terminal
            .draw(|frame| {
                paint(
                    frame,
                    area,
                    &linked,
                    body("see https://x.com/a now"),
                    None,
                    false,
                    true,
                );
            })
            .expect("the first frame draws");
        // Only the second frame's bytes are read, so the pair it sends stands alone.
        bytes.lock().expect("the sink lock is not poisoned").clear();
        terminal
            .draw(|frame| {
                paint(
                    frame,
                    area,
                    &linked,
                    body("see https://y.com/a now"),
                    None,
                    false,
                    true,
                );
            })
            .expect("the second frame draws");
        let sent = written(&bytes);
        let opens = sent.matches("\x1b]8;;https").count();
        let closes = sent.matches("\x1b]8;;\x1b\\").count();
        assert!(opens >= 1, "the redrawn row sent no link at all");
        assert_eq!(
            opens, closes,
            "the redrawn row sent {opens} opens and {closes} closes"
        );
        let last = sent
            .rfind("\x1b]8;;\x1b\\")
            .expect("the redrawn row closes a link");
        assert!(
            !sent[last..].contains("\x1b]8;;https"),
            "an open stands after the last close"
        );
    }
}
