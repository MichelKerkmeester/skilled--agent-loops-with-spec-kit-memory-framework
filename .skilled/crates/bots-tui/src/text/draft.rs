// ───────────────────────────────────────────────────────────────────
// MODULE: Draft
// ───────────────────────────────────────────────────────────────────

//! The draft's rows, caret, line edges and paste chips, as pure functions over strings.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The most lines a paste may hold and still land in the draft as its text rather than a chip.
pub(crate) const PASTE_CHIP_LINES: usize = 10;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// One row of the caret walk: the characters the wrap keeps for it, with their indexes.
pub(crate) struct DraftRow {
    /// The index of the row's first kept character, or where its line begins when it keeps none.
    pub(crate) start: usize,
    /// Every kept character with its index in the draft.
    pub(crate) kept: Vec<(usize, char)>,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The byte index of a character index in a string, its end past the last character.
pub(crate) fn byte_at(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(at, _)| at)
}

/// The draft with every chip it still holds replaced by the paste it stands for.
pub(crate) fn expand_pastes(draft: &str, pastes: &[(String, String)]) -> String {
    // A put back can hold one chip twice, and each copy sends the paste. The chips are found in
    // the draft alone and filled in one pass, so a paste whose own text quotes another chip's
    // label reaches the bot as it was pasted.
    let mut found: Vec<(usize, usize, &str)> = pastes
        .iter()
        .flat_map(|(chip, text)| {
            draft
                .match_indices(chip.as_str())
                .map(|(at, _)| (at, at + chip.len(), text.as_str()))
        })
        .collect();
    found.sort_unstable_by_key(|(at, _, _)| *at);
    let mut full = String::with_capacity(draft.len());
    let mut from = 0;
    for (at, end, text) in found {
        if at < from {
            continue;
        }
        full.push_str(&draft[from..at]);
        full.push_str(text);
        from = end;
    }
    full.push_str(&draft[from..]);
    full
}

/// The character spans of every chip the draft holds, in the order they stand.
pub(crate) fn chip_spans(draft: &str, pastes: &[(String, String)]) -> Vec<(usize, usize)> {
    let mut spans: Vec<(usize, usize)> = pastes
        .iter()
        .flat_map(|(chip, _)| {
            draft.match_indices(chip.as_str()).map(|(at, _)| {
                let start = draft[..at].chars().count();
                (start, start + chip.chars().count())
            })
        })
        .collect();
    spans.sort_unstable();
    spans
}

/// Wraps a draft at a display width, breaking at each line feed and at the last space that fits.
///
/// A space at a break is dropped, so no row starts with one. A word wider than the width is broken
/// hard at the column, and a wide cell is never split across two rows.
pub fn wrap_draft(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut rows = Vec::new();
    let last = text.split('\n').count() - 1;
    for (number, piece) in text.split('\n').enumerate() {
        let piece = piece.strip_suffix('\r').unwrap_or(piece);
        let mut row = String::new();
        let mut used = 0usize;
        let mut space: Option<usize> = None;
        for c in piece.chars() {
            let step = UnicodeWidthChar::width(c).unwrap_or(0);
            if used.saturating_add(step) > width && !row.is_empty() {
                match space {
                    Some(at) => {
                        let rest = row[at + 1..].to_string();
                        row.truncate(at);
                        rows.push(std::mem::take(&mut row));
                        row = rest;
                    }
                    None => rows.push(std::mem::take(&mut row)),
                }
                used = UnicodeWidthStr::width(row.as_str());
                space = row.rfind(' ');
            }
            if c == ' ' && row.is_empty() {
                continue;
            }
            row.push(c);
            used = used.saturating_add(step);
            if c == ' ' {
                space = Some(row.len() - 1);
            }
        }
        // A full last row gets an empty row after it, as `draft_rows` gives the caret one.
        let full = used >= width && number == last;
        rows.push(row);
        if full {
            rows.push(String::new());
        }
    }
    rows
}

/// The byte offset of the character at this index of the draft, or its length past the last one.
pub(crate) fn draft_byte(draft: &str, index: usize) -> usize {
    draft
        .char_indices()
        .nth(index)
        .map_or(draft.len(), |(at, _)| at)
}

/// The index just after the nearest line feed before this caret, or 0 when its line is the first.
pub(crate) fn line_start(draft: &str, caret: usize) -> usize {
    let mut start = 0;
    for (at, c) in draft.chars().take(caret).enumerate() {
        if c == '\n' {
            start = at + 1;
        }
    }
    start
}

/// The index of the nearest line feed at or after this caret, or the draft's length when its line
/// is the last.
pub(crate) fn line_end(draft: &str, caret: usize) -> usize {
    let mut end = draft.chars().count();
    for (at, c) in draft.chars().enumerate().skip(caret) {
        if c == '\n' {
            end = at;
            break;
        }
    }
    end
}

/// The row and the column a caret index sits at in the wrapped draft, measured as `wrap_draft`
/// breaks the text.
///
/// The caret's row is the last row that starts at or before it, and its column is the width of
/// that row's kept characters below the caret, so the composer can draw the cell the caret holds.
pub fn draft_caret(text: &str, width: usize, caret: usize) -> (usize, usize) {
    let rows = draft_rows(text, width);
    let row = rows.iter().rposition(|row| row.start <= caret).unwrap_or(0);
    let column = rows[row]
        .kept
        .iter()
        .filter(|(index, _)| *index < caret)
        .map(|(_, c)| UnicodeWidthChar::width(*c).unwrap_or(0))
        .sum::<usize>();
    // Only the last line has an empty row after a full row, so a caret at the end of an earlier
    // full line stands on that line's last cell, as a terminal's pending wrap shows it.
    (row, column.min(width.max(1) - 1))
}

/// The caret index on one row of the wrapped draft at a display column, or the row's end when the
/// row is shorter.
///
/// The row is walked as `draft_caret` walks it, so the index is the first kept character whose own
/// column is at or past the given one, and a column past the row's last character gives the index
/// just after it. An empty row gives its start index.
pub fn draft_index_at(text: &str, width: usize, row: usize, column: usize) -> usize {
    let rows = draft_rows(text, width);
    let Some(row) = rows.get(row) else {
        return text.chars().count();
    };
    let mut used = 0usize;
    for (index, c) in &row.kept {
        if used >= column {
            return *index;
        }
        used = used.saturating_add(UnicodeWidthChar::width(*c).unwrap_or(0));
    }
    row.kept.last().map_or(row.start, |(index, _)| index + 1)
}

/// The draft's rows with the index of every character kept, breaking exactly as `wrap_draft` does.
pub(crate) fn draft_rows(text: &str, width: usize) -> Vec<DraftRow> {
    let width = width.max(1);
    let mut rows: Vec<DraftRow> = Vec::new();
    let mut line = 0usize;
    let last = text.split('\n').count() - 1;
    for (number, piece) in text.split('\n').enumerate() {
        // A trailing carriage return belongs to a stored line ending rather than to the draft, so
        // it is dropped.
        let piece = piece.strip_suffix('\r').unwrap_or(piece);
        let mut row: Vec<(usize, char)> = Vec::new();
        // An empty row names the index its line begins at, and its first kept character replaces it.
        let mut start = line;
        let mut used = 0usize;
        let mut space: Option<usize> = None;
        for (offset, c) in piece.chars().enumerate() {
            let index = line + offset;
            let step = UnicodeWidthChar::width(c).unwrap_or(0);
            if used.saturating_add(step) > width && !row.is_empty() {
                match space {
                    Some(at) => {
                        let rest = row.split_off(at + 1);
                        row.truncate(at);
                        rows.push(DraftRow {
                            start,
                            kept: std::mem::take(&mut row),
                        });
                        row = rest;
                    }
                    None => rows.push(DraftRow {
                        start,
                        kept: std::mem::take(&mut row),
                    }),
                }
                // The row that the break leaves begins at its first kept character, or at the
                // start of the line when it keeps none.
                start = row.first().map_or(line, |(at, _)| *at);
                let row_text: String = row.iter().map(|(_, ch)| *ch).collect();
                used = UnicodeWidthStr::width(row_text.as_str());
                space = row.iter().rposition(|(_, ch)| *ch == ' ');
            }
            if c == ' ' && row.is_empty() {
                continue;
            }
            if row.is_empty() {
                start = index;
            }
            row.push((index, c));
            used = used.saturating_add(step);
            if c == ' ' {
                space = Some(row.len() - 1);
            }
        }
        let full = used >= width && number == last;
        rows.push(DraftRow { start, kept: row });
        // The last row the width fills leaves the caret after it no cell, so the caret wraps to an
        // empty row that starts where the line ends. An earlier full line already has the next
        // line's row after it, where its line-ending caret stands.
        if full {
            rows.push(DraftRow {
                start: line + piece.chars().count(),
                kept: Vec::new(),
            });
        }
        line += piece.chars().count() + 1;
    }
    rows
}
