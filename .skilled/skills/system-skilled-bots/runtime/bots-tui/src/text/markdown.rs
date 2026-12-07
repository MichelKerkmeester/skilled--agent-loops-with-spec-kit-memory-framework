// ───────────────────────────────────────────────────────────────────
// MODULE: Markdown
// ───────────────────────────────────────────────────────────────────

//! The markdown subset a reply draws as structure: the meaning of each run along a line and the
//! display lines that meaning wraps into at a width.
//! Nothing here draws a cell and nothing here names a look, so a caller can measure a reply
//! before it knows the frame the reply lands in.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use unicode_width::UnicodeWidthChar;

use crate::text::highlight::{lang, tokens, Token};
use crate::text::printable;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// What a run of text means, so the drawing side picks its look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Text with no structure around it.
    Plain,
    /// Text a `**` or `__` pair set apart.
    Bold,
    /// Text a single `*` or `_` set apart.
    Italic,
    /// Text a backtick pair kept verbatim.
    Code,
    /// The text of a heading line, drawn with the heading look.
    Heading,
    /// The marker a bullet item starts with.
    Bullet,
    /// A run of a fenced block, kept verbatim, with the kind of code its whole source line gave
    /// it. A block whose tag names no language the tokenizer knows is plain throughout.
    Block(Token),
    /// The bar a block quote's line starts with, one cell.
    QuoteBar,
    /// The cells of a horizontal rule: a thematic break, or the line under a table's header.
    Rule,
    /// The mark a checked task item starts with, one cell.
    TaskDone,
    /// The mark an open task item starts with, one cell.
    TaskOpen,
}

/// A run of text with one meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seg {
    /// The characters of the run, in the order they draw.
    pub text: String,
    /// What the run means.
    pub mark: Mark,
}

/// How a display line joins the line above it in the text it was wrapped from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Join {
    /// The line starts a line of its own text.
    #[default]
    Line,
    /// The wrap broke the text at a space, which it dropped.
    Space,
    /// The wrap cut a word that had no space to break at.
    Cut,
}

/// One display line of a rendered reply.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MdLine {
    /// The runs of the line, left to right, never two neighbours with the same mark and never an empty run.
    pub segs: Vec<Seg>,
    /// The tag of the fenced block this line belongs to, lowercased, empty for an untagged block, None outside a block.
    pub code: Option<String>,
    /// How the line joins the one above it, so a copy can undo the wrap.
    pub join: Join,
}

/// A fence line: the character it is drawn in, how many of them, its indent and its tag.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Fence {
    /// A backtick or a tilde.
    ch: char,
    /// The run of fence characters, three or more.
    len: usize,
    /// The spaces before the run.
    indent: usize,
    /// The tag after the run, lowercased, empty when there is none.
    tag: String,
}

/// One character and the meaning it draws, the unit a wrap moves around.
type Glyph = (char, Mark);

/// One wrapped row of glyphs, before neighbours of one meaning merge back into runs.
type Row = Vec<Glyph>;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl MdLine {
    /// The line's text with every run joined.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for seg in &self.segs {
            out.push_str(&seg.text);
        }
        out
    }
}

/// Renders a reply's markdown into display lines no wider than `width` cells.
///
/// A width of zero reads as one, so a caller never guards the narrowest frame. A marker whose
/// partner is missing stays as the character it was, so no reply loses text to a stray backtick
/// or a lone star.
pub fn render(text: &str, width: usize) -> Vec<MdLine> {
    let width = width.max(1);
    let mut lines: Vec<MdLine> = Vec::new();
    let mut block: Option<Fence> = None;
    // The columns the open list items' text starts at, outermost first, so a line that steps
    // out of a nested item still sits inside its parent.
    let mut items: Vec<usize> = Vec::new();
    let sources: Vec<&str> = text
        .split('\n')
        .map(|source| source.strip_suffix('\r').unwrap_or(source))
        .collect();
    let mut at = 0;
    while at < sources.len() {
        let source = sources[at];
        at += 1;
        if let Some(open) = block.take() {
            // Only a fence of the same character and at least the same length closes a block,
            // so a shorter fence inside a longer one is a line of the block.
            let closes = fence_at(source, open.indent + 3)
                .is_some_and(|close| close.ch == open.ch && close.len >= open.len);
            if closes {
                continue;
            }
            lines.extend(block_lines(
                strip_indent(source, open.indent),
                &open.tag,
                width,
            ));
            block = Some(open);
            continue;
        }
        // A fence under a list item may stand as deep as the item's text plus three.
        let reach = items.last().map_or(3, |column| column + 3);
        if let Some(open) = fence_at(source, reach) {
            block = Some(open);
            continue;
        }
        // A table is a pipe row with a separator row under it, and it runs while lines start with
        // a pipe.
        if table_row(source) && sources.get(at).is_some_and(|next| table_separator(next)) {
            let mut end = at + 1;
            while sources.get(end).is_some_and(|next| table_row(next)) {
                end += 1;
            }
            let mut rows = vec![source];
            rows.extend(sources[at..end].iter().copied());
            lines.extend(table_lines(&rows, width));
            at = end;
            continue;
        }
        if let Some(column) = item_column(source) {
            // A new item closes its siblings and anything nested deeper than its own mark.
            let indent = indent_of(source);
            while items.last().is_some_and(|open| *open > indent) {
                items.pop();
            }
            items.push(column);
        } else if !source.trim().is_empty() {
            let indent = indent_of(source);
            while items.last().is_some_and(|open| indent < *open) {
                items.pop();
            }
        }
        lines.extend(inline_lines(source, width));
    }
    lines
}

/// The fence a line opens or closes, or None when the line is not one.
///
/// A fence is three or more backticks or tildes, standing at most `reach` spaces deep, so a
/// fence indented deeper than its list allows is text a reader wrote rather than a block that
/// runs to the end of the reply.
fn fence_at(line: &str, reach: usize) -> Option<Fence> {
    let indent = indent_of(line);
    if indent > reach {
        return None;
    }
    let rest = &line[indent..];
    let ch = rest.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let len = rest.chars().take_while(|c| *c == ch).count();
    if len < 3 {
        return None;
    }
    // The fence character is one byte, so its count is also the offset of the tag.
    let tag = rest[len..]
        .split_whitespace()
        .next()
        .map(str::to_lowercase)
        .unwrap_or_default();
    Some(Fence {
        ch,
        len,
        indent,
        tag,
    })
}

/// A line without up to `spaces` of its leading spaces, the indent its block's fence stood at.
fn strip_indent(line: &str, spaces: usize) -> &str {
    let drop = indent_of(line).min(spaces);
    &line[drop..]
}

/// The display lines of one line of a fenced block, wrapped hard at the width.
///
/// A tab becomes four spaces and the indentation is kept, because the shape of a block is part
/// of what it shows. The source line is tokenized once, before the wrap, and each character
/// carries its kind across a break, so a string or a comment the pane splits keeps its colour on
/// the next row. The walk breaks between any two characters, so a wide character still lands
/// whole on one line.
fn block_lines(line: &str, tag: &str, width: usize) -> Vec<MdLine> {
    let mut spaced = String::with_capacity(line.len());
    for c in line.chars() {
        if c == '\t' {
            spaced.push_str("    ");
        } else {
            spaced.push(c);
        }
    }
    let text = printable(&spaced);
    let code = Some(tag.to_string());
    if text.is_empty() {
        return vec![MdLine {
            segs: Vec::new(),
            code,
            join: Join::Line,
        }];
    }
    let mut glyphs: Vec<Glyph> = Vec::with_capacity(text.len());
    match lang(tag) {
        Some(lang) => {
            for (run, token) in tokens(lang, &text) {
                for c in run.chars() {
                    glyphs.push((c, Mark::Block(token)));
                }
            }
        }
        None => {
            for c in text.chars() {
                glyphs.push((c, Mark::Block(Token::Plain)));
            }
        }
    }
    let mut lines = Vec::new();
    let mut row: Row = Vec::new();
    let mut used = 0usize;
    let mut join = Join::Line;
    for glyph in glyphs {
        let step = UnicodeWidthChar::width(glyph.0).unwrap_or(0);
        if used.saturating_add(step) > width && !row.is_empty() {
            lines.push(MdLine {
                segs: segs_of(&std::mem::take(&mut row)),
                code: code.clone(),
                join,
            });
            join = Join::Cut;
            used = 0;
        }
        row.push(glyph);
        used = used.saturating_add(step);
    }
    lines.push(MdLine {
        segs: segs_of(&row),
        code,
        join,
    });
    lines
}

/// The display lines of a source line that stands outside a block.
///
/// A heading and a bullet are read before the plain form, since each one is a line a reader
/// meant as structure and the markers themselves draw nothing.
fn inline_lines(line: &str, width: usize) -> Vec<MdLine> {
    let text = printable(line);
    if text.is_empty() {
        return vec![MdLine::default()];
    }
    if is_rule(&text) {
        return vec![MdLine {
            segs: vec![Seg {
                text: "-".repeat(width),
                mark: Mark::Rule,
            }],
            code: None,
            join: Join::Line,
        }];
    }
    if let Some(body) = quote_body(&text) {
        // The quote's text wraps two cells narrower, and every row it takes carries the bar.
        let inner = width.saturating_sub(2).max(1);
        return inline_lines(body, inner)
            .into_iter()
            .map(|line| {
                let mut segs = vec![
                    Seg {
                        text: ">".to_string(),
                        mark: Mark::QuoteBar,
                    },
                    Seg {
                        text: " ".to_string(),
                        mark: Mark::Plain,
                    },
                ];
                segs.extend(line.segs);
                MdLine { segs, ..line }
            })
            .collect();
    }
    if let Some(body) = heading_body(&text) {
        return row_lines(&flatten(&heading_marks(inline(body))), width, None);
    }
    if let Some((indent, item)) = bullet_parts(&text) {
        let mut segs = Vec::new();
        push_seg(&mut segs, indent, Mark::Plain);
        // A task item draws its state as its mark, in place of the bullet and the brackets.
        let (mark, item) = match task_parts(item) {
            Some((true, rest)) => (Mark::TaskDone, rest),
            Some((false, rest)) => (Mark::TaskOpen, rest),
            None => (Mark::Bullet, item),
        };
        push_seg(&mut segs, "-", mark);
        push_seg(&mut segs, " ", Mark::Plain);
        segs.extend(inline(item));
        let hang = format!("{indent}  ");
        return row_lines(&flatten(&segs), width, Some(&hang));
    }
    let indent = indent_of(&text);
    let mut segs = Vec::new();
    push_seg(&mut segs, &text[..indent], Mark::Plain);
    segs.extend(inline(&text[indent..]));
    row_lines(&flatten(&segs), width, None)
}

/// Whether a line is a thematic break: three or more of one of `-`, `*` or `_`, with only spaces
/// between them.
fn is_rule(text: &str) -> bool {
    let marks: Vec<char> = text.chars().filter(|c| *c != ' ').collect();
    indent_of(text) <= 3
        && marks.len() >= 3
        && matches!(marks[0], '-' | '*' | '_')
        && marks.iter().all(|c| *c == marks[0])
}

/// The text of a block quote line after its `>` and the one space that may follow, or None when
/// the line is not one.
fn quote_body(text: &str) -> Option<&str> {
    let indent = indent_of(text);
    if indent > 3 {
        return None;
    }
    let rest = text[indent..].strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

/// Whether a task item is checked and the text after its brackets, or None when the item is a
/// plain one.
fn task_parts(item: &str) -> Option<(bool, &str)> {
    if let Some(rest) = item.strip_prefix("[ ] ") {
        return Some((false, rest));
    }
    item.strip_prefix("[x] ")
        .or_else(|| item.strip_prefix("[X] "))
        .map(|rest| (true, rest))
}

/// Whether a line is a row of a pipe table.
fn table_row(line: &str) -> bool {
    let text = line.trim();
    text.starts_with('|') && text.len() > 1
}

/// The cells of a pipe table row, each trimmed, with the outer pipes dropped.
fn table_cells(line: &str) -> Vec<String> {
    let text = line.trim();
    let text = text.strip_prefix('|').unwrap_or(text);
    let text = text.strip_suffix('|').unwrap_or(text);
    text.split('|').map(|cell| printable(cell.trim())).collect()
}

/// Whether a line is the row under a table's header: every cell dashes with an optional colon
/// at either end.
fn table_separator(line: &str) -> bool {
    table_row(line)
        && table_cells(line).iter().all(|cell| {
            let dashes = cell.trim_start_matches(':').trim_end_matches(':');
            !dashes.is_empty() && dashes.chars().all(|c| c == '-')
        })
}

/// The display lines of a pipe table: the header in bold, a rule under it the width of the
/// columns and each row with its cells padded to their column, two spaces apart.
///
/// A table wider than the text keeps each source row as it was typed, wrapped like any line, so
/// no cell is cut where a reader cannot see the rest of it.
fn table_lines(rows: &[&str], width: usize) -> Vec<MdLine> {
    const GAP: usize = 2;
    let header = table_cells(rows[0]);
    let body: Vec<Vec<String>> = rows[2..].iter().map(|row| table_cells(row)).collect();
    let columns = header.len();
    let cells_of = |row: &[String]| -> Vec<Vec<Glyph>> {
        (0..columns)
            .map(|index| flatten(&inline(row.get(index).map_or("", String::as_str))))
            .collect()
    };
    let head = cells_of(&header);
    let rest: Vec<Vec<Vec<Glyph>>> = body.iter().map(|row| cells_of(row)).collect();
    let mut widths: Vec<usize> = head.iter().map(|cell| width_of(cell)).collect();
    for row in &rest {
        for (index, cell) in row.iter().enumerate() {
            widths[index] = widths[index].max(width_of(cell));
        }
    }
    let total = widths.iter().sum::<usize>() + GAP * columns.saturating_sub(1);
    if total > width {
        return rows
            .iter()
            .flat_map(|row| inline_lines(row, width))
            .collect();
    }
    let line_of = |cells: &[Vec<Glyph>], bold: bool| -> MdLine {
        let mut glyphs: Vec<Glyph> = Vec::new();
        for (index, cell) in cells.iter().enumerate() {
            for &(c, mark) in cell {
                let mark = if bold && mark == Mark::Plain {
                    Mark::Bold
                } else {
                    mark
                };
                glyphs.push((c, mark));
            }
            if index + 1 < cells.len() {
                let pad = widths[index] - width_of(cell) + GAP;
                glyphs.extend(std::iter::repeat_n((' ', Mark::Plain), pad));
            }
        }
        MdLine {
            segs: segs_of(&glyphs),
            code: None,
            join: Join::Line,
        }
    };
    let mut lines = vec![
        line_of(&head, true),
        MdLine {
            segs: vec![Seg {
                text: "-".repeat(total),
                mark: Mark::Rule,
            }],
            code: None,
            join: Join::Line,
        },
    ];
    lines.extend(rest.iter().map(|row| line_of(row, false)));
    lines
}

/// The byte offset just past the spaces a line starts with.
///
/// A space is one byte, so the offset is also the index the rest of the line starts at.
fn indent_of(text: &str) -> usize {
    text.len() - text.trim_start_matches(' ').len()
}

/// The text of a heading line, or None when the line is not one.
fn heading_body(text: &str) -> Option<&str> {
    let indent = indent_of(text);
    if indent > 3 {
        return None;
    }
    let rest = &text[indent..];
    let hashes = rest.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let after = &rest[hashes..];
    match after.chars().next() {
        None => Some(""),
        Some(' ') => Some(without_closing_hashes(after.trim_start_matches(' '))),
        Some(_) => None,
    }
}

/// A heading's text without the run of hashes that may close it.
///
/// The closing run counts only after a space, so a hash glued to a word such as `C#` is text.
fn without_closing_hashes(body: &str) -> &str {
    let trimmed = body.trim_end_matches(' ');
    let bare = trimmed.trim_end_matches('#');
    if bare.len() == trimmed.len() {
        return body;
    }
    if bare.is_empty() || bare.ends_with(' ') {
        return bare.trim_end_matches(' ');
    }
    body
}

/// The indent of a bullet line and the text of its item, or None when the line is not one.
fn bullet_parts(text: &str) -> Option<(&str, &str)> {
    let indent = indent_of(text);
    let rest = &text[indent..];
    let mut chars = rest.chars();
    let marker = chars.next()?;
    if !matches!(marker, '-' | '*' | '+') {
        return None;
    }
    if chars.next()? != ' ' {
        return None;
    }
    Some((&text[..indent], &rest[2..]))
}

/// The column a list item's text starts at, or None when the line opens no item.
///
/// A bullet and a numbered item both count, a number being up to nine digits and a `.` or a
/// `)`, so a fence under either may stand as deep as the item's text.
fn item_column(text: &str) -> Option<usize> {
    if let Some((indent, _)) = bullet_parts(text) {
        return Some(indent.len() + 2);
    }
    let indent = indent_of(text);
    let rest = &text[indent..];
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 || digits > 9 {
        return None;
    }
    // Digits are one byte each, so their count is also the offset of the delimiter.
    let mut after = rest[digits..].chars();
    if !matches!(after.next(), Some('.' | ')')) || after.next() != Some(' ') {
        return None;
    }
    Some(indent + digits + 2)
}

/// Re-marks a heading's runs, keeping the code runs it holds apart.
///
/// Code inside a heading is still code, so it keeps the verbatim look the backticks asked for.
fn heading_marks(segs: Vec<Seg>) -> Vec<Seg> {
    let mut out = Vec::with_capacity(segs.len());
    for seg in segs {
        let mark = match seg.mark {
            Mark::Code => Mark::Code,
            _ => Mark::Heading,
        };
        out.push(Seg {
            text: seg.text,
            mark,
        });
    }
    out
}

/// Every character of the runs with the meaning it draws, the form a wrap moves around.
fn flatten(segs: &[Seg]) -> Vec<Glyph> {
    let mut glyphs = Vec::new();
    for seg in segs {
        for c in seg.text.chars() {
            glyphs.push((c, seg.mark));
        }
    }
    glyphs
}

/// Wraps glyphs into display lines, hanging each row after the first under `hang`.
///
/// A hang that leaves no room for text is dropped, so a hung row never draws past the width.
fn row_lines(glyphs: &[Glyph], width: usize, hang: Option<&str>) -> Vec<MdLine> {
    let hang_width = hang.map_or(0, |hang| hang.chars().count());
    let hang = hang.filter(|_| hang_width < width);
    let rest = if hang.is_some() {
        width - hang_width
    } else {
        width
    };
    let rows = wrap_glyphs(glyphs, width, rest);
    let mut lines = Vec::with_capacity(rows.len());
    for (at, (row, join)) in rows.iter().enumerate() {
        let mut segs = Vec::new();
        let hang = if at == 0 { None } else { hang };
        if let Some(hang) = hang {
            push_seg(&mut segs, hang, Mark::Plain);
        }
        segs.extend(segs_of(row));
        lines.push(MdLine {
            segs,
            code: None,
            join: *join,
        });
    }
    lines
}

/// Breaks glyphs at a display width, at the last space that fits and hard when there is none.
///
/// The walk breaks at the same column a draft breaks at, so a reply and the draft beside it read
/// as one column. Each glyph keeps its meaning across a break. The first row takes `first` cells
/// and every row after it `rest`, so a row that is hung later still fits the width. A wide
/// character on a row of one cell is the one glyph that still overflows, since it cannot split.
fn wrap_glyphs(glyphs: &[Glyph], first: usize, rest: usize) -> Vec<(Row, Join)> {
    let mut rows: Vec<(Row, Join)> = Vec::new();
    let mut join = Join::Line;
    let mut row: Row = Vec::new();
    let mut used = 0usize;
    for &(c, mark) in glyphs {
        let step = UnicodeWidthChar::width(c).unwrap_or(0);
        // The row is read again after a carry, since the tail carried onto a hung row can
        // already fill that narrower row on its own.
        loop {
            let width = if rows.is_empty() { first } else { rest };
            if used.saturating_add(step) <= width || row.is_empty() {
                break;
            }
            // A space in the indent or right after a list mark breaks nothing, so a long first
            // word breaks hard rather than leave a row of bare spaces or a mark alone.
            let lead = row
                .iter()
                .position(|(c, mark)| *c != ' ' && *mark != Mark::Bullet)
                .unwrap_or(row.len());
            match row
                .iter()
                .rposition(|(c, _)| *c == ' ')
                .filter(|at| *at > lead)
            {
                Some(at) => {
                    // The space is dropped and what follows it carries over to the next row.
                    let rest = row.split_off(at + 1);
                    row.truncate(at);
                    rows.push((std::mem::take(&mut row), join));
                    join = Join::Space;
                    row = rest;
                    used = width_of(&row);
                }
                None => {
                    // A row with no text yet gives up a space of its indent instead, so a deep
                    // item keeps its mark with its first character rather than end a row on it.
                    let bare = lead == row.len()
                        && row
                            .first()
                            .is_some_and(|(c, mark)| *c == ' ' && *mark != Mark::Bullet);
                    if bare {
                        row.remove(0);
                        used = used.saturating_sub(1);
                        continue;
                    }
                    rows.push((std::mem::take(&mut row), join));
                    join = Join::Cut;
                    used = 0;
                }
            }
        }
        row.push((c, mark));
        used = used.saturating_add(step);
    }
    rows.push((row, join));
    rows
}

/// The display width of a row, so the space a break freed is counted before the next character.
fn width_of(row: &[Glyph]) -> usize {
    let mut used = 0usize;
    for &(c, _) in row {
        used = used.saturating_add(UnicodeWidthChar::width(c).unwrap_or(0));
    }
    used
}

/// The runs of one wrapped row, neighbours of one meaning joined and no empty run.
fn segs_of(row: &[Glyph]) -> Vec<Seg> {
    let mut segs: Vec<Seg> = Vec::new();
    for &(c, mark) in row {
        match segs.last_mut() {
            Some(last) if last.mark == mark => last.text.push(c),
            _ => segs.push(Seg {
                text: c.to_string(),
                mark,
            }),
        }
    }
    segs
}

/// Adds a run when it holds something, since an empty run draws nothing.
fn push_seg(segs: &mut Vec<Seg>, text: &str, mark: Mark) {
    if !text.is_empty() {
        segs.push(Seg {
            text: text.to_string(),
            mark,
        });
    }
}

/// The runs of a line with no block around it, read left to right.
///
/// A pair is read before a single character so bold wins over italic, and a backtick is read
/// before both so code keeps its insides verbatim. The body of a bold or an italic run is read
/// again, so code or the other emphasis inside it keeps its own mark and draws no marker.
fn inline(text: &str) -> Vec<Seg> {
    let chars: Vec<char> = text.chars().collect();
    let mut segs: Vec<Seg> = Vec::new();
    let mut plain = String::new();
    let mut at = 0usize;
    while at < chars.len() {
        let c = chars[at];
        if c == '`' {
            if let Some(end) = closer(&chars, at + 1, c) {
                push_seg(&mut segs, &std::mem::take(&mut plain), Mark::Plain);
                push_seg(
                    &mut segs,
                    &chars[at + 1..end].iter().collect::<String>(),
                    Mark::Code,
                );
                at = end + 1;
                continue;
            }
            plain.push(c);
            at += 1;
            continue;
        }
        // A link draws its text and then its target in brackets, so the reader sees where it goes
        // and the target is a run a click can open. An image keeps its raw text.
        if c == '[' && !plain.ends_with('!') {
            if let Some((end, close)) = link_at(&chars, at) {
                let label: String = chars[at + 1..end].iter().collect();
                let target: String = chars[end + 2..close].iter().collect();
                push_seg(&mut segs, &std::mem::take(&mut plain), Mark::Plain);
                if label.trim().is_empty() || label == target {
                    push_seg(&mut segs, &target, Mark::Plain);
                } else {
                    push_body(&mut segs, &chars[at + 1..end], Mark::Plain);
                    push_seg(&mut segs, &format!(" ({target})"), Mark::Plain);
                }
                at = close + 1;
                continue;
            }
        }
        if matches!(c, '*' | '_') && chars.get(at + 1) == Some(&c) {
            // A pair before a space opens nothing, so an operator such as `2 ** 3` stays text.
            let opens = matches!(chars.get(at + 2), Some(next) if *next != ' ');
            if let Some(end) = pair_closer(&chars, at + 2, c).filter(|_| opens) {
                push_seg(&mut segs, &std::mem::take(&mut plain), Mark::Plain);
                push_body(&mut segs, &chars[at + 2..end], Mark::Bold);
                at = end + 2;
                continue;
            }
            // A pair with no partner stays as the two characters it was.
            plain.push(c);
            plain.push(c);
            at += 2;
            continue;
        }
        if matches!(c, '*' | '_') && opens_italic(&chars, at) {
            if let Some(end) = italic_closer(&chars, at, c) {
                push_seg(&mut segs, &std::mem::take(&mut plain), Mark::Plain);
                push_body(&mut segs, &chars[at + 1..end], Mark::Italic);
                at = end + 1;
                continue;
            }
        }
        plain.push(c);
        at += 1;
    }
    push_seg(&mut segs, &plain, Mark::Plain);
    segs
}

/// Adds the runs of a bold or an italic body, its plain text taking the outer mark.
fn push_body(segs: &mut Vec<Seg>, body: &[char], outer: Mark) {
    let text: String = body.iter().collect();
    for seg in inline(&text) {
        let mark = if seg.mark == Mark::Plain {
            outer
        } else {
            seg.mark
        };
        push_seg(segs, &seg.text, mark);
    }
}

/// The closing bracket and the closing parenthesis of a link that opens at `at`, when the bracket
/// pair is followed at once by a target in parentheses that is not empty and holds no space.
fn link_at(chars: &[char], at: usize) -> Option<(usize, usize)> {
    let end = closer(chars, at + 1, ']')?;
    if chars.get(end + 1) != Some(&'(') {
        return None;
    }
    let close = closer(chars, end + 2, ')')?;
    let target = &chars[end + 2..close];
    if target.is_empty() || target.iter().any(|c| c.is_whitespace()) {
        return None;
    }
    Some((end, close))
}

/// The index of the next `c` at or after `start`.
fn closer(chars: &[char], start: usize, c: char) -> Option<usize> {
    let mut at = start;
    while at < chars.len() {
        if chars[at] == c {
            return Some(at);
        }
        at += 1;
    }
    None
}

/// The index of the next pair of `c` at or after `start` that follows a character other than a
/// space.
///
/// In a closing run of three the pair is its last two, so the first closes the italic run the
/// body holds, as in `**bold *it***`.
fn pair_closer(chars: &[char], start: usize, c: char) -> Option<usize> {
    let mut at = start;
    while at + 1 < chars.len() {
        if chars[at] == c && chars[at + 1] == c && chars[at - 1] != ' ' {
            if chars.get(at + 2) == Some(&c) && chars.get(at + 3) != Some(&c) {
                return Some(at + 1);
            }
            return Some(at);
        }
        at += 1;
    }
    None
}

/// Whether the single `c` at `at` opens italic.
///
/// An underscore inside a word opens nothing, so a name a tag uses keeps its underscores. The
/// other character has no such rule, since a star in a word is rare enough to read as a marker.
fn opens_italic(chars: &[char], at: usize) -> bool {
    let c = chars[at];
    if !matches!(chars.get(at + 1), Some(next) if *next != ' ') {
        return false;
    }
    if c == '_' && at > 0 && chars[at - 1].is_alphanumeric() {
        return false;
    }
    true
}

/// The index of the single `c` that closes italic, following the opener at `at`.
///
/// A closer must follow a character that is not a space, so a star used as an operator or a
/// bullet stays as text, and must not be half of a pair, so a bold run inside closes nothing. An underscore closer must not lead into a word either, so the two
/// halves of a name never pair up across it.
fn italic_closer(chars: &[char], at: usize, c: char) -> Option<usize> {
    for (end, found) in chars.iter().enumerate().skip(at + 1) {
        if *found != c || chars[end - 1] == ' ' {
            continue;
        }
        // A marker beside another of its kind is half of a pair, which a body read again owns,
        // except the last of a closing run of three, whose first two close the bold run inside.
        let ends_three = end >= 3
            && chars[end - 1] == c
            && chars[end - 2] == c
            && chars[end - 3] != c
            && chars.get(end + 1) != Some(&c);
        if !ends_three && (chars[end - 1] == c || chars.get(end + 1) == Some(&c)) {
            continue;
        }
        if c == '_' && matches!(chars.get(end + 1), Some(after) if after.is_alphanumeric()) {
            continue;
        }
        return Some(end);
    }
    None
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_width::UnicodeWidthStr;

    /// The marks of a line's runs, so a case reads the structure it wants in one name.
    fn marks(line: &MdLine) -> Vec<Mark> {
        line.segs.iter().map(|seg| seg.mark).collect()
    }

    /// The text of every line, so a case reads a whole render in one name.
    fn texts(lines: &[MdLine]) -> Vec<String> {
        lines.iter().map(MdLine::text).collect()
    }

    /// Three wide characters twice over, so a case reads where a double-width line breaks.
    const WIDE: &str = "\u{6f22}\u{5b57}\u{6f22}\u{5b57}\u{6f22}\u{5b57}";

    /// A heading, a bullet list and a fenced block, each read as the structure it names.
    #[test]
    fn tx_04_a_heading_bullets_and_a_fence_render_as_structure() {
        let reply = "## Plan\n- one\n- two\n```rust\nfn main() {\n    let x = 1;\n}\n```\nafter";
        let lines = render(reply, 40);

        for line in &lines {
            let drawn = line.text();
            assert!(!drawn.contains('#'), "{drawn:?}");
            assert!(!drawn.contains('*'), "{drawn:?}");
            assert!(!drawn.contains('`'), "{drawn:?}");
        }

        assert_eq!(lines[0].code, None);
        assert_eq!(lines[0].text(), "Plan");
        assert_eq!(marks(&lines[0]), vec![Mark::Heading]);

        assert_eq!(lines[1].text(), "- one");
        assert_eq!(lines[1].segs[0].text, "-");
        assert_eq!(lines[1].segs[0].mark, Mark::Bullet);
        assert_eq!(lines[2].text(), "- two");
        assert_eq!(lines[2].segs[0].mark, Mark::Bullet);

        let block: Vec<&MdLine> = lines.iter().filter(|line| line.code.is_some()).collect();
        assert_eq!(block.len(), 3);
        for line in &block {
            assert_eq!(line.code.as_deref(), Some("rust"));
            assert!(
                marks(line)
                    .iter()
                    .all(|mark| matches!(mark, Mark::Block(_))),
                "{line:?}"
            );
        }
        assert_eq!(
            block.iter().map(|line| line.text()).collect::<Vec<_>>(),
            vec![
                "fn main() {".to_string(),
                "    let x = 1;".to_string(),
                "}".to_string(),
            ]
        );
        assert_eq!(lines[6].text(), "after");
        assert_eq!(lines[6].code, None);
    }

    /// Each marker pair gives its own run, and a name a tag uses keeps its underscores.
    #[test]
    fn tx_04_inline_markers_give_their_own_marks() {
        let bold = render("a **bold** word", 40);
        assert_eq!(texts(&bold), vec!["a bold word".to_string()]);
        assert_eq!(marks(&bold[0]), vec![Mark::Plain, Mark::Bold, Mark::Plain]);

        let italic = render("*italic* and _also italic_", 40);
        assert_eq!(texts(&italic), vec!["italic and also italic".to_string()]);
        assert_eq!(
            marks(&italic[0]),
            vec![Mark::Italic, Mark::Plain, Mark::Italic]
        );

        let code = render("run `cargo test` now", 40);
        assert_eq!(texts(&code), vec!["run cargo test now".to_string()]);
        assert_eq!(marks(&code[0]), vec![Mark::Plain, Mark::Code, Mark::Plain]);

        let snake = render("snake_case_name", 40);
        assert_eq!(texts(&snake), vec!["snake_case_name".to_string()]);
        assert_eq!(snake[0].segs[0].text, "snake_case_name");
        assert_eq!(marks(&snake[0]), vec![Mark::Plain]);
    }

    /// A marker with no partner stays as the character it was, so no reply loses text.
    #[test]
    fn tx_04_an_unclosed_marker_stays_plain() {
        let bold = render("2 ** 3 is a power", 40);
        assert_eq!(texts(&bold), vec!["2 ** 3 is a power".to_string()]);
        assert_eq!(marks(&bold[0]), vec![Mark::Plain]);

        let code = render("a ` backtick", 40);
        assert_eq!(texts(&code), vec!["a ` backtick".to_string()]);
        assert_eq!(marks(&code[0]), vec![Mark::Plain]);

        let star = render("a *starry night", 40);
        assert_eq!(texts(&star), vec!["a *starry night".to_string()]);
        assert_eq!(marks(&star[0]), vec![Mark::Plain]);

        let lone = render("a * star", 40);
        assert_eq!(texts(&lone), vec!["a * star".to_string()]);
        assert_eq!(marks(&lone[0]), vec![Mark::Plain]);
    }

    /// A fence that never closes keeps every later line inside the block.
    #[test]
    fn tx_04_an_unclosed_fence_keeps_the_rest_of_the_reply() {
        let lines = render("intro\n```sh\ncargo test\n# not a heading", 40);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].code, None);
        assert_eq!(lines[0].text(), "intro");
        assert_eq!(lines[1].code.as_deref(), Some("sh"));
        assert_eq!(lines[1].text(), "cargo test");
        assert_eq!(lines[2].code.as_deref(), Some("sh"));
        assert_eq!(lines[2].text(), "# not a heading");
        assert_eq!(marks(&lines[2]), vec![Mark::Block(Token::Comment)]);
    }

    /// A block line breaks hard at the column and a wide character is never split.
    #[test]
    fn tx_04_a_long_block_line_wraps_hard() {
        let lines = render("```\nabcdefghij\n```", 4);
        assert_eq!(
            texts(&lines),
            vec!["abcd".to_string(), "efgh".to_string(), "ij".to_string()]
        );
        for line in &lines {
            assert_eq!(line.code.as_deref(), Some(""));
            assert!(UnicodeWidthStr::width(line.text().as_str()) <= 4);
        }

        let wide = render(WIDE, 5);
        assert_eq!(
            texts(&wide),
            vec![
                "\u{6f22}\u{5b57}".to_string(),
                "\u{6f22}\u{5b57}".to_string(),
                "\u{6f22}\u{5b57}".to_string(),
            ]
        );
        for line in &wide {
            let drawn = line.text();
            assert!(
                UnicodeWidthStr::width(drawn.as_str()) <= 5,
                "{drawn:?} drew wider than the width"
            );
        }
    }

    /// A bullet's wrapped lines hang under the item text, so the marker stands on its own.
    #[test]
    fn tx_04_a_long_bullet_hangs_its_continuation_lines() {
        let lines = render("  - one two three four five six seven", 12);
        assert!(lines.len() > 1);
        assert_eq!(lines[0].text(), "  - one two");
        assert_eq!(
            marks(&lines[0]),
            vec![Mark::Plain, Mark::Bullet, Mark::Plain]
        );
        assert_eq!(lines[0].segs[0].text, "  ");
        assert_eq!(lines[0].segs[1].text, "-");
        for line in &lines[1..] {
            let drawn = line.text();
            assert!(drawn.starts_with("    "), "{drawn:?}");
            assert!(!drawn.starts_with("     "), "{drawn:?}");
        }
        assert_eq!(
            texts(&lines[1..]),
            vec!["    three", "    four", "    five", "    six", "    seven"]
        );
        for line in &lines {
            let drawn = line.text();
            assert!(
                unicode_width::UnicodeWidthStr::width(drawn.as_str()) <= 12,
                "{drawn:?} is wider than the pane"
            );
        }
    }

    /// A list item that is one word wider than the column keeps every character, and no line of
    /// it draws past the width, for a narrow word and for a wide one.
    #[test]
    fn tx_04_a_one_word_list_item_wraps_whole_within_the_width() {
        let link = "https://github.com/example-org/example-repo/pull/1234/files";
        let cjk: String = "\u{6f22}".repeat(40);
        for (item, width) in [(link.to_string(), 40), (link.to_string(), 50), (cjk, 40)] {
            let lines = render(&format!("- {item}"), width);
            for line in &lines {
                let drawn = line.text();
                assert!(
                    UnicodeWidthStr::width(drawn.as_str()) <= width,
                    "{drawn:?} is wider than {width}"
                );
            }
            let joined: String = texts(&lines)
                .concat()
                .chars()
                .filter(|c| *c != ' ')
                .collect();
            assert_eq!(joined, format!("-{item}"), "the item lost text at {width}");
        }
    }

    /// Inline code inside a bold or an italic run keeps its own mark and draws no backtick.
    #[test]
    fn tx_04_code_inside_bold_or_italic_draws_no_backtick() {
        let bold = render("**`src/app.rs`**: the loop", 40);
        assert_eq!(texts(&bold), vec!["src/app.rs: the loop".to_string()]);
        assert_eq!(marks(&bold[0]), vec![Mark::Code, Mark::Plain]);

        let italic = render("*see `x` here*", 40);
        assert_eq!(texts(&italic), vec!["see x here".to_string()]);
        assert_eq!(
            marks(&italic[0]),
            vec![Mark::Italic, Mark::Code, Mark::Italic]
        );
    }

    /// A bold run inside an italic one draws without a star and keeps the bold mark.
    #[test]
    fn tx_04_bold_inside_italic_draws_no_star() {
        let lines = render("*see **this** now*", 40);
        assert_eq!(texts(&lines), vec!["see this now".to_string()]);
        assert_eq!(
            marks(&lines[0]),
            vec![Mark::Italic, Mark::Bold, Mark::Italic]
        );
    }

    /// A run of three stars opens or closes a bold and an italic run together, so a bold-italic
    /// word draws no star, and a pair with a space on both sides is text, as in a power.
    #[test]
    fn tx_04_three_star_runs_draw_no_star_and_a_spaced_pair_is_text() {
        let both = render("***both***", 40);
        assert_eq!(texts(&both), vec!["both".to_string()]);
        let inner = render("*note: **important***", 40);
        assert_eq!(texts(&inner), vec!["note: important".to_string()]);
        assert_eq!(marks(&inner[0]), vec![Mark::Italic, Mark::Bold]);
        let outer = render("**bold *it***", 40);
        assert_eq!(texts(&outer), vec!["bold it".to_string()]);
        assert_eq!(marks(&outer[0]), vec![Mark::Bold, Mark::Italic]);
        let code = render("***`x`***", 40);
        assert_eq!(texts(&code), vec!["x".to_string()]);
        assert_eq!(marks(&code[0]), vec![Mark::Code]);
        let power = render("2 ** 3 ** 2", 40);
        assert_eq!(texts(&power), vec!["2 ** 3 ** 2".to_string()]);
        assert_eq!(marks(&power[0]), vec![Mark::Plain]);
        // Each guard alone: a pair before a space opens nothing, and a pair after one closes
        // nothing.
        for spaced in ["a** b**", "**a **"] {
            let line = render(spaced, 40);
            assert_eq!(texts(&line), vec![spaced.to_string()], "{spaced}");
            assert_eq!(marks(&line[0]), vec![Mark::Plain], "{spaced}");
        }
    }

    /// A heading's closing hashes draw nothing, and a hash glued to a word is kept.
    #[test]
    fn tx_04_a_heading_drops_its_closing_hashes() {
        assert_eq!(texts(&render("## Title ##", 40)), vec!["Title".to_string()]);
        assert_eq!(texts(&render("# Notes #  ", 40)), vec!["Notes".to_string()]);
        assert_eq!(
            texts(&render("# Learn C#", 40)),
            vec!["Learn C#".to_string()]
        );
    }

    /// A tilde fence opens a block whose lines are read as code, not as markdown.
    #[test]
    fn tx_04_a_tilde_fence_opens_a_block() {
        let lines = render("~~~sh\n- not a list\n~~~\nafter", 40);
        assert_eq!(
            texts(&lines),
            vec!["- not a list".to_string(), "after".to_string()]
        );
        assert_eq!(lines[0].code.as_deref(), Some("sh"));
        assert_eq!(lines[1].code, None);

        // A fence of the other character is a line of the block, not its end.
        let mixed = render("```sh\n~~~\necho hi\n```\nafter", 40);
        assert_eq!(
            texts(&mixed),
            vec![
                "~~~".to_string(),
                "echo hi".to_string(),
                "after".to_string()
            ]
        );
        assert_eq!(mixed[1].code.as_deref(), Some("sh"));
        assert_eq!(mixed[2].code, None);
    }

    /// A fence indented under a list item opens a block at that item's indent, and its code
    /// lines lose the indent the fence stood at.
    #[test]
    fn tx_04_a_fence_under_a_list_item_opens_a_block() {
        let reply = "- step\n  - nested\n    ```bash\n    - x\n    ```\nafter";
        let lines = render(reply, 40);
        let block: Vec<&MdLine> = lines.iter().filter(|line| line.code.is_some()).collect();
        assert_eq!(block.len(), 1, "{:?}", texts(&lines));
        assert_eq!(block[0].code.as_deref(), Some("bash"));
        assert_eq!(block[0].text(), "- x");
        for line in &lines {
            assert!(!line.text().contains('`'), "{:?}", line.text());
        }
        assert_eq!(lines.last().map(MdLine::text), Some("after".to_string()));
    }

    /// A fence under a numbered item may stand as deep as the item's text plus three, as under a
    /// bullet, whatever the number's width.
    #[test]
    fn tx_04_a_fence_under_a_numbered_item_opens_a_block() {
        for reply in [
            "10. step
    ```sh
    echo hi
    ```
after",
            "1. step
    ```sh
    echo hi
    ```
after",
            "2) step
      ```sh
      echo hi
      ```
after",
        ] {
            let lines = render(reply, 40);
            let block: Vec<&MdLine> = lines.iter().filter(|line| line.code.is_some()).collect();
            assert_eq!(block.len(), 1, "{reply:?} drew {:?}", texts(&lines));
            assert_eq!(block[0].text(), "echo hi");
            assert_eq!(block[0].code.as_deref(), Some("sh"));
        }
    }

    /// A line that steps back out of a nested item still sits in its parent, so a fence under
    /// the parent's text opens a block.
    #[test]
    fn tx_04_a_fence_after_leaving_a_nested_item_opens_under_its_parent() {
        let reply = "- a\n  - b\n  tail\n    ```rust\n    let x = 1;\n    ```\nafter";
        let lines = render(reply, 40);
        let block: Vec<&MdLine> = lines.iter().filter(|line| line.code.is_some()).collect();
        assert_eq!(block.len(), 1, "{:?}", texts(&lines));
        assert_eq!(block[0].text(), "let x = 1;");
        assert_eq!(lines.last().map(MdLine::text), Some("after".to_string()));
    }

    /// A fence of four backticks is closed only by a fence at least as long, so a shorter fence
    /// inside it is a line of the block.
    #[test]
    fn tx_04_a_longer_fence_is_not_closed_by_a_shorter_one() {
        let reply = "````md\n```rust\nlet x = 1;\n```\n````\nafter";
        let lines = render(reply, 40);
        assert_eq!(
            texts(&lines),
            vec![
                "```rust".to_string(),
                "let x = 1;".to_string(),
                "```".to_string(),
                "after".to_string(),
            ]
        );
        for line in &lines[..3] {
            assert_eq!(line.code.as_deref(), Some("md"));
        }
        assert_eq!(lines[3].code, None);
    }

    /// A long word after an indent or a list mark breaks hard on its first row, so no row of bare
    /// spaces and no mark alone on its row is drawn above it.
    #[test]
    fn tx_04_a_long_word_breaks_hard_after_an_indent_or_a_mark() {
        let indented = render("    abcdefghijklmnop", 10);
        assert_eq!(texts(&indented)[0], "    abcdef");
        let item = render("- abcdefghijklmnop", 10);
        assert_eq!(texts(&item)[0], "- abcdefgh");
        assert_eq!(texts(&item)[1], "  ijklmnop");
    }

    /// A deep item on a narrow row gives up indent before it leaves its mark alone at the end of
    /// a row, so the mark and the item's first character share the first row.
    #[test]
    fn tx_04_a_deep_item_on_a_narrow_row_keeps_its_mark_with_its_text() {
        let lines = render("        - x", 10);
        let first = texts(&lines)[0].clone();
        assert!(!first.ends_with("- "), "{first:?} ends with a bare mark");
        assert!(first.trim_start().starts_with("- x"), "{:?}", texts(&lines));
        for line in &lines {
            let drawn = line.text();
            assert!(UnicodeWidthStr::width(drawn.as_str()) <= 10, "{drawn:?}");
        }
    }

    /// Inline code inside a heading keeps the code mark, the rest of the line the heading one.
    #[test]
    fn tx_04_code_in_a_heading_keeps_its_own_mark() {
        let lines = render("# Run `cargo test` now", 40);
        assert_eq!(texts(&lines), vec!["Run cargo test now".to_string()]);
        assert_eq!(
            marks(&lines[0]),
            vec![Mark::Heading, Mark::Code, Mark::Heading]
        );
    }

    /// Outside a list a fence keeps to three leading spaces, so one indented four is text and
    /// opens no block.
    #[test]
    fn tx_04_a_fence_four_deep_outside_a_list_is_text() {
        let lines = render("    ```sh\n    echo hi\n    ```\nafter", 40);
        for line in &lines {
            assert_eq!(line.code, None, "{:?} opened a block", line.text());
        }
        let three = render("   ```sh\n   echo hi\n   ```", 40);
        assert_eq!(three.len(), 1);
        assert_eq!(three[0].code.as_deref(), Some("sh"));

        // Once a line steps out of the list, the item's reach ends and the deep fence is text.
        let after = render("- step\nplain\n    ```sh\n    echo hi\n    ```", 40);
        for line in &after {
            assert_eq!(line.code, None, "{:?} opened a block", line.text());
        }
    }

    /// A list item indented as deep as the width drops its hang, so no hung row draws past it.
    #[test]
    fn tx_04_a_hang_with_no_room_is_dropped() {
        let width = 4;
        let lines = render("      - ab cd ef gh", width);
        assert!(lines.len() > 1, "the item wraps");
        for line in &lines {
            let drawn = line.text();
            assert!(
                UnicodeWidthStr::width(drawn.as_str()) <= width,
                "{drawn:?} is wider than {width}"
            );
        }
    }

    /// A reply with nothing to read as structure comes back as its own text.
    #[test]
    fn tx_04_a_plain_reply_comes_back_as_its_text() {
        let lines = render("first line\nsecond line", 40);
        assert_eq!(
            texts(&lines),
            vec!["first line".to_string(), "second line".to_string()]
        );
        for line in &lines {
            assert_eq!(marks(line), vec![Mark::Plain]);
            assert_eq!(line.code, None);
        }
    }

    /// A link draws its text and then its target in brackets, so the target stays readable and a
    /// click on it opens it, and a link whose text is its target draws the target once.
    #[test]
    fn a_link_draws_its_text_then_its_target() {
        let lines = render("See [the **handbook**](https://example.com/docs) now", 80);
        assert_eq!(
            texts(&lines),
            vec!["See the handbook (https://example.com/docs) now".to_string()]
        );
        assert!(marks(&lines[0]).contains(&Mark::Bold));

        let same = render("[https://example.com](https://example.com)", 80);
        assert_eq!(texts(&same), vec!["https://example.com".to_string()]);

        // A bracket pair with no target after it, an image and a target with a space stay text.
        for raw in [
            "[x] done",
            "![logo](https://example.com/a.png)",
            "[a](b c)",
            "[a]()",
        ] {
            assert_eq!(texts(&render(raw, 80)), vec![raw.to_string()], "{raw}");
        }
    }

    /// A width of zero reads as one, so the narrowest frame still draws every line.
    #[test]
    fn tx_04_a_width_of_zero_does_not_panic() {
        let bullet = render("## Plan\n- one two\n```\nabc\n```\nplain", 0);
        assert!(!bullet.is_empty());

        // The hang of a bullet is added after the wrap, so the width of one is read on the
        // forms that carry no hang.
        let lines = render("## Plan\nabcdef\n```\nabc\n```\nplain", 0);
        for line in &lines {
            let drawn = line.text();
            assert!(
                UnicodeWidthStr::width(drawn.as_str()) <= 1,
                "{drawn:?} drew wider than the width"
            );
        }
    }

    /// A table wider than the text keeps its rows as typed, and a pipe line with no separator under
    /// it is a line of text, so neither loses a cell.
    #[test]
    fn a_table_too_wide_or_without_a_separator_stays_as_typed() {
        let table = "| a | bbbbbbbbbb |\n| - | - |\n| c | d |";
        assert_eq!(texts(&render(table, 8))[0..1], ["| a |".to_string()]);
        assert_eq!(
            texts(&render("| a | b |\nplain", 80)),
            vec!["| a | b |".to_string(), "plain".to_string()]
        );
        let fits = render(table, 80);
        assert_eq!(fits[1].segs[0].mark, Mark::Rule);
        assert_eq!(texts(&fits)[2], "c  d");
    }

    /// Every row a long quote wraps to starts with the bar, and `* * *` is a rule while a bullet
    /// with text is not.
    #[test]
    fn a_wrapped_quote_keeps_its_bar_and_spaced_stars_make_a_rule() {
        let quote = render("> one two three four", 10);
        assert!(quote.len() > 1);
        for line in &quote {
            assert_eq!(line.segs[0].mark, Mark::QuoteBar, "{line:?}");
        }
        assert_eq!(render("* * *", 5)[0].segs[0].mark, Mark::Rule);
        assert_eq!(render("* one", 5)[0].segs[0].mark, Mark::Bullet);
    }
}
