// ───────────────────────────────────────────────────────────────────
// MODULE: In-App Selection
// ───────────────────────────────────────────────────────────────────

//! The text a drag, a double-click or a triple-click selects in the body, read from the frame the
//! screen draws.
//!
//! A selection is a run of cells in reading order, as a terminal's own selection is, held inside
//! the body so the tab bar, the status row and the footer never join it. Its text is read from the
//! cells the screen draws, and in the transcript a copy undoes the wrap, as Claude Code's own
//! selection does: a wrapped line joins back into one, and the turns' marks and facts lines stay
//! out, so a copied message pastes as it reads on screen, its markdown rendered rather than its
//! source, and a copied link pastes whole.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::Terminal;
use unicode_width::UnicodeWidthStr;

use crate::state::State;
use crate::text::markdown::Join;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// One selection: the cell the drag began on, the cell it reached, and the body it stays in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    /// The cell the selection began on, column then row.
    pub anchor: (u16, u16),
    /// The cell the selection reached, column then row.
    pub head: (u16, u16),
    /// The body the selection stays inside.
    pub region: Rect,
}

/// What one drawn row of the body holds, so a copy and a link read the text it was drawn from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Row {
    /// A row a copy keeps as it is drawn.
    #[default]
    Drawn,
    /// A row of a message's text: the column its text starts on, after the turn's mark, and how
    /// it joins the row above in the message.
    Text {
        /// The first column of the message's text.
        from: u16,
        /// How the row joins the row above it.
        join: Join,
    },
    /// A row a copy leaves out, such as a turn's facts line or a scroll marker.
    Skip,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Selection {
    /// The first and the last cell in reading order.
    fn ends(&self) -> ((u16, u16), (u16, u16)) {
        let (a, h) = (self.anchor, self.head);
        if (a.1, a.0) <= (h.1, h.0) {
            (a, h)
        } else {
            (h, a)
        }
    }

    /// Whether the selection covers this cell.
    pub fn covers(&self, column: u16, row: u16) -> bool {
        if !self.region.contains(Position::new(column, row)) {
            return false;
        }
        let (start, end) = self.ends();
        if row < start.1 || row > end.1 {
            return false;
        }
        let left = if row == start.1 {
            start.0
        } else {
            self.region.x
        };
        let right = if row == end.1 {
            end.0
        } else {
            self.region.right().saturating_sub(1)
        };
        column >= left && column <= right
    }

    /// The selected text: each row's covered cells with its trailing blanks dropped, rows joined
    /// by a line feed.
    pub fn text(&self, buffer: &Buffer) -> String {
        self.text_in(buffer, &|_| Row::Drawn)
    }

    /// The selected text as the message it was drawn from reads, with `rows` naming what each
    /// drawn row holds: a row the wrap continued joins the row above with the space the wrap
    /// dropped, or with nothing where it cut a word, and without its indent; a text row leaves out
    /// the turn's mark in front of its text; a skipped row adds nothing. Every other row joins by
    /// a line feed.
    pub fn text_in(&self, buffer: &Buffer, rows: &dyn Fn(u16) -> Row) -> String {
        let (start, end) = self.ends();
        let mut out = String::new();
        let mut first = true;
        for row in start.1..=end.1 {
            let kind = rows(row);
            let from = match kind {
                Row::Skip => continue,
                Row::Text { from, .. } => from,
                Row::Drawn => self.region.x,
            };
            let mut line = String::new();
            let mut skip = 0usize;
            for column in self.region.x..self.region.right() {
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                let symbol = symbol(buffer, column, row);
                // A wide character's second cell belongs to the character, so it adds nothing.
                skip = UnicodeWidthStr::width(symbol).saturating_sub(1);
                if column >= from && self.covers(column, row) {
                    line.push_str(symbol);
                }
            }
            let line = line.trim_end();
            match kind {
                Row::Text {
                    join: join @ (Join::Space | Join::Cut),
                    ..
                } if !first => {
                    if join == Join::Space {
                        out.push(' ');
                    }
                    out.push_str(line.trim_start());
                }
                _ => {
                    if !first {
                        out.push('\n');
                    }
                    out.push_str(line);
                }
            }
            first = false;
        }
        out
    }
}

/// The frame the screen draws for this state, read cell by cell.
pub fn frame(state: &State) -> Buffer {
    let (cols, rows) = (state.size.cols.max(1), state.size.rows.max(1));
    let opts = crate::Options {
        mouse: state.mouse,
        select: state.select,
        ..crate::Options::default()
    };
    match Terminal::new(TestBackend::new(cols, rows)) {
        Ok(mut terminal) => {
            let _ = terminal.draw(|frame| crate::screens::draw(frame, state, &opts));
            terminal.backend().buffer().clone()
        }
        Err(_) => Buffer::empty(Rect::new(0, 0, cols, rows)),
    }
}

/// The symbol one cell draws, a blank off the buffer.
fn symbol(buffer: &Buffer, column: u16, row: u16) -> &str {
    buffer
        .cell(Position::new(column, row))
        .map_or(" ", |cell| cell.symbol())
}

/// Whether a cell's symbol belongs to a word, a file path or a URL: anything but a blank, a
/// bracket, a quote or a frame line.
fn word_cell(symbol: &str) -> bool {
    let Some(c) = symbol.chars().next() else {
        return false;
    };
    !(c.is_whitespace()
        || matches!(
            c,
            '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | '"' | '\'' | '`' | '│' | '─' | '|'
        ))
}

/// The word, file path or URL under a cell, as the selection a double-click makes, with the
/// punctuation that ends a sentence dropped from its end. Absent on a blank.
pub fn word_at(buffer: &Buffer, region: Rect, column: u16, row: u16) -> Option<Selection> {
    let (left, mut right) = run_at(buffer, region, column, row)?;
    while right > left
        && matches!(
            symbol(buffer, right, row),
            "." | "," | ";" | ":" | "!" | "?"
        )
    {
        right -= 1;
    }
    Some(Selection {
        anchor: (left, row),
        head: (right, row),
        region,
    })
}

/// The first and the last column of the unbroken run of word cells under a cell, absent on a blank.
fn run_at(buffer: &Buffer, region: Rect, column: u16, row: u16) -> Option<(u16, u16)> {
    let in_word = |column: u16| in_word(buffer, region, column, row);
    if !region.contains(Position::new(column, row)) || !in_word(column) {
        return None;
    }
    let mut left = column;
    while left > region.x && in_word(left - 1) {
        left -= 1;
    }
    let mut right = column;
    while right + 1 < region.right() && in_word(right + 1) {
        right += 1;
    }
    Some((left, right))
}

/// Whether a cell belongs to a word. The blank cell after a wide character is the character's own
/// second cell, so it reads as the character does rather than as a break.
fn in_word(buffer: &Buffer, region: Rect, column: u16, row: u16) -> bool {
    if column > region.x {
        let left = symbol(buffer, column - 1, row);
        if UnicodeWidthStr::width(left) > 1 {
            return word_cell(left);
        }
    }
    word_cell(symbol(buffer, column, row))
}

/// The text of the cells from `left` to `right` on one row.
fn cells(buffer: &Buffer, region: Rect, row: u16, left: u16, right: u16) -> String {
    Selection {
        anchor: (left, row),
        head: (right, row),
        region,
    }
    .text(buffer)
}

/// The first drawn cell of a row at or after `from`, and the last drawn cell of the row.
fn drawn_ends(buffer: &Buffer, region: Rect, row: u16, from: u16) -> Option<(u16, u16)> {
    let drawn = |column: &u16| !symbol(buffer, *column, row).trim().is_empty();
    let first = (from.max(region.x)..region.right()).find(drawn)?;
    let last = (region.x..region.right()).rev().find(drawn)?;
    Some((first, last))
}

/// The drawn text of one row, as the selection a triple-click makes. Absent on a blank row.
pub fn line_at(buffer: &Buffer, region: Rect, row: u16) -> Option<Selection> {
    if row < region.y || row >= region.bottom() {
        return None;
    }
    let drawn = |column: u16| !symbol(buffer, column, row).trim().is_empty();
    let left = (region.x..region.right()).find(|column| drawn(*column))?;
    let right = (region.x..region.right())
        .rev()
        .find(|column| drawn(*column))?;
    Some(Selection {
        anchor: (left, row),
        head: (right, row),
        region,
    })
}

/// The `http` or `https` link under a cell, absent on any other word.
///
/// A link may follow text with no space between them, as Chinese and Japanese text writes it, so
/// the link starts at the last `http://` or `https://` that begins at or before the clicked cell,
/// and a click on the text before it opens nothing.
///
/// A link the wrap cut over two or more rows is read whole from either part: the run carries on
/// into a row that `rows` says continues the one above it with a cut word, as long as the run
/// reaches the end of the row it is on and the start of the row it carries into.
pub fn url_at(
    buffer: &Buffer,
    region: Rect,
    column: u16,
    row: u16,
    rows: &dyn Fn(u16) -> Row,
) -> Option<String> {
    let (left, right) = run_at(buffer, region, column, row)?;
    let mut text = cells(buffer, region, row, left, right);
    // The bytes of the run up to the end of the clicked cell, moved on as rows are put in front.
    let mut clicked = cells(buffer, region, row, left, column).len();
    let (mut top, mut start) = (row, left);
    while let Row::Text {
        from,
        join: Join::Cut,
    } = rows(top)
    {
        if top <= region.y
            || drawn_ends(buffer, region, top, from).map(|ends| ends.0) != Some(start)
        {
            break;
        }
        let above = top - 1;
        let Some((_, end)) = drawn_ends(buffer, region, above, region.x) else {
            break;
        };
        let Some((head, tail)) = run_at(buffer, region, end, above) else {
            break;
        };
        let before = cells(buffer, region, above, head, tail);
        clicked += before.len();
        text.insert_str(0, &before);
        (top, start) = (above, head);
    }
    let (mut bottom, mut end) = (row, right);
    while bottom + 1 < region.bottom() {
        let below = bottom + 1;
        let Row::Text {
            from,
            join: Join::Cut,
        } = rows(below)
        else {
            break;
        };
        if drawn_ends(buffer, region, bottom, region.x).map(|ends| ends.1) != Some(end) {
            break;
        }
        let Some((first, _)) = drawn_ends(buffer, region, below, from) else {
            break;
        };
        let Some((head, tail)) = run_at(buffer, region, first, below) else {
            break;
        };
        if head != first {
            break;
        }
        text.push_str(&cells(buffer, region, below, head, tail));
        (bottom, end) = (below, tail);
    }
    let begins = ["https://", "http://"]
        .iter()
        .flat_map(|scheme| text.match_indices(scheme).map(|(at, _)| at))
        .filter(|at| *at < clicked)
        .max()?;
    let text = text[begins..]
        .trim_end_matches(['.', ',', ';', ':', '!', '?'])
        .to_string();
    Some(text)
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn buffer(rows: &[&str]) -> Buffer {
        let width = rows
            .iter()
            .map(|row| row.chars().count())
            .max()
            .unwrap_or(1) as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, width, rows.len() as u16));
        for (y, row) in rows.iter().enumerate() {
            buffer.set_string(0, y as u16, row, ratatui::style::Style::new());
        }
        buffer
    }

    #[test]
    fn tx_26_a_selection_reads_its_cells_in_reading_order() {
        let drawn = buffer(&["one two   ", "three four"]);
        let region = Rect::new(0, 0, 10, 2);
        let backwards = Selection {
            anchor: (4, 1),
            head: (4, 0),
            region,
        };
        assert_eq!(backwards.text(&drawn), "two\nthree");
        let word = word_at(&drawn, region, 1, 0).expect("a word under the cell");
        assert_eq!(word.text(&drawn), "one");
        assert_eq!(word_at(&drawn, region, 3, 0), None);
        let line = line_at(&drawn, region, 1).expect("a drawn row");
        assert_eq!(line.text(&drawn), "three four");
    }

    #[test]
    fn tx_26_a_double_click_takes_a_path_or_a_url_whole() {
        let drawn = buffer(&["see src/app.rs, then (https://example.com/a?b=1)."]);
        let region = Rect::new(0, 0, 50, 1);
        let path = word_at(&drawn, region, 6, 0).expect("a path");
        assert_eq!(path.text(&drawn), "src/app.rs");
        let url = word_at(&drawn, region, 25, 0).expect("a url");
        assert_eq!(url.text(&drawn), "https://example.com/a?b=1");
        let plain = |_: u16| Row::Drawn;
        assert_eq!(
            url_at(&drawn, region, 25, 0, &plain).as_deref(),
            Some("https://example.com/a?b=1")
        );
        assert_eq!(url_at(&drawn, region, 6, 0, &plain), None);
    }

    /// A link glued to CJK text with no space before it opens from any of its own cells, and a
    /// click on the text before it opens nothing.
    #[test]
    fn tx_26_a_link_glued_to_wide_text_opens_from_its_own_cells() {
        let plain = |_: u16| Row::Drawn;
        let region = Rect::new(0, 0, 50, 1);
        for (text, prefix) in [
            ("请看https://example.com/x/y", 4u16),
            ("链接：https://example.com/x/y", 6),
        ] {
            let mut drawn = Buffer::empty(region);
            drawn.set_string(0, 0, text, ratatui::style::Style::new());
            for column in [prefix, prefix + 10, prefix + 22] {
                assert_eq!(
                    url_at(&drawn, region, column, 0, &plain).as_deref(),
                    Some("https://example.com/x/y"),
                    "{text:?} at column {column}"
                );
            }
            assert_eq!(url_at(&drawn, region, 0, 0, &plain), None, "{text:?}");
        }
    }

    /// A wide character's blank second cell is part of the character, so a double-click takes a
    /// word or a path of wide text whole and a copy of it adds no blank.
    #[test]
    fn tx_26_a_word_of_wide_text_is_taken_whole() {
        let mut drawn = Buffer::empty(Rect::new(0, 0, 40, 1));
        drawn.set_string(
            0,
            0,
            "中文字符 and path/中文.md.",
            ratatui::style::Style::new(),
        );
        let region = Rect::new(0, 0, 40, 1);
        let word = word_at(&drawn, region, 0, 0).expect("a wide word");
        assert_eq!(word.text(&drawn), "中文字符");
        let word = word_at(&drawn, region, 5, 0).expect("a wide word from its second cell");
        assert_eq!(word.text(&drawn), "中文字符");
        let path = word_at(&drawn, region, 15, 0).expect("a path");
        assert_eq!(path.text(&drawn), "path/中文.md");
        let all = Selection {
            anchor: (0, 0),
            head: (39, 0),
            region,
        };
        assert_eq!(all.text(&drawn), "中文字符 and path/中文.md.");
    }
}
