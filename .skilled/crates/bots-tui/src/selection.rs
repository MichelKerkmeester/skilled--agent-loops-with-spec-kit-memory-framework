// ───────────────────────────────────────────────────────────────────
// MODULE: In-App Selection
// ───────────────────────────────────────────────────────────────────

//! The text a drag, a double-click or a triple-click selects in the body, read from the frame the
//! screen draws.
//!
//! A selection is a run of cells in reading order, as a terminal's own selection is, held inside
//! the body so the tab bar, the status row and the footer never join it. Its text is read from the
//! cells the screen draws, so a selection copies what the operator sees, wrapped rows included.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::Terminal;
use unicode_width::UnicodeWidthStr;

use crate::state::State;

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
        let (start, end) = self.ends();
        let mut rows = Vec::new();
        for row in start.1..=end.1 {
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
                if self.covers(column, row) {
                    line.push_str(symbol);
                }
            }
            rows.push(line.trim_end().to_string());
        }
        rows.join("\n")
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
    if !region.contains(Position::new(column, row)) || !word_cell(symbol(buffer, column, row)) {
        return None;
    }
    let mut left = column;
    while left > region.x && word_cell(symbol(buffer, left - 1, row)) {
        left -= 1;
    }
    let mut right = column;
    while right + 1 < region.right() && word_cell(symbol(buffer, right + 1, row)) {
        right += 1;
    }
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
pub fn url_at(buffer: &Buffer, region: Rect, column: u16, row: u16) -> Option<String> {
    let word = word_at(buffer, region, column, row)?;
    let text = word.text(buffer);
    (text.starts_with("https://") || text.starts_with("http://")).then_some(text)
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
        assert_eq!(
            url_at(&drawn, region, 25, 0).as_deref(),
            Some("https://example.com/a?b=1")
        );
        assert_eq!(url_at(&drawn, region, 6, 0), None);
    }
}
