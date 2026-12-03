// ───────────────────────────────────────────────────────────────────
// MODULE: Design Frame Loader
// ───────────────────────────────────────────────────────────────────

//! Loads one frame out of a design document, padded to its declared width.
//! A test compares what the screen draws against the frame the design fixes.

use std::ops::Range;
use std::sync::Mutex;

use unicode_width::UnicodeWidthStr;

/// The crate's design folder, which holds every document a frame is loaded from.
const DESIGN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/design/");

/// Loads one frame out of the mockups document by its heading and its size.
pub fn load_frame(heading: &str, size: &str) -> Vec<String> {
    load_frame_in("mockups.md", heading, size)
}

/// Loads one frame out of a named design document by its heading and its size,
/// padded to the declared width.
///
/// The document trims trailing blanks, so every line comes back padded on the
/// right to exactly the frame's column count. A caller can then compare a
/// drawn line against a frame line without trimming either side.
pub fn load_frame_in(doc: &str, heading: &str, size: &str) -> Vec<String> {
    let path = format!("{DESIGN}{doc}");
    let (cols, rows) = parse_size(doc, heading, size);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("{doc}: {heading} at {size}: {path} did not read: {error}"),
    };
    let lines: Vec<&str> = text.lines().collect();
    let block = frame_lines(&lines, doc, heading, size);

    assert_eq!(
        block.len(),
        rows,
        "{doc}: {heading} at {size} draws {} lines, not {rows}",
        block.len()
    );

    block
        .iter()
        .map(|line| {
            let width = line.width();
            assert!(
                width <= cols,
                "{doc}: {heading} at {size} draws a {width}-cell line, wider than {cols}: {line:?}"
            );
            let mut padded = String::from(*line);
            padded.push_str(&" ".repeat(cols - width));
            padded
        })
        .collect()
}

/// The variable that turns a frame comparison into a rewrite of its design document.
const WRITE: &str = "BOTS_FRAMES_WRITE";

/// One writer at a time, so two test threads never interleave inside one document.
///
/// A document is read, edited and renamed back into place, so an interleaved pair of
/// writers would each hold a copy that lacks the other's rows.
static WRITE_LOCK: Mutex<()> = Mutex::new(());

/// Puts the rows a test just drew into a design document, when a run asks for it.
///
/// The writer stays off unless `BOTS_FRAMES_WRITE` reads `1`, so a plain run compares
/// against the documents and never edits them. With the variable set the same comparisons
/// regenerate them, which turns an intended glyph or column change into one run instead of
/// an edit of every frame by hand.
///
/// `rows` names exactly the rows the caller is about to compare. A row a test skips, or one
/// a correction replaces, is left out, because the document keeps the line the design draws
/// there. A row outside the frame, or outside what the caller drew, is a stale index and
/// stops the run rather than writing the wrong line.
pub fn write_rows(doc: &str, heading: &str, size: &str, drawn: &[String], rows: &[usize]) {
    if !matches!(std::env::var(WRITE).as_deref(), Ok("1")) {
        return;
    }
    let _writing = WRITE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    let path = format!("{DESIGN}{doc}");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("{doc}: {heading} at {size}: {path} did not read: {error}"),
    };
    let body = text.strip_suffix('\n').unwrap_or(&text);
    let lines: Vec<&str> = body.lines().collect();
    let span = frame_span(&lines, doc, heading, size);
    let count = span.end - span.start;

    let mut written: Vec<String> = lines.iter().map(|line| (*line).to_string()).collect();
    let mut changed = false;
    for row in rows {
        assert!(
            *row < count && *row < drawn.len(),
            "{doc}: {heading} at {size}: row {row} is outside the frame"
        );
        let line = drawn[*row].trim_end();
        let at = span.start + *row;
        if written[at].trim_end() != line {
            written[at] = line.to_string();
            changed = true;
        }
    }
    if !changed {
        return;
    }

    let mut result = written.join("\n");
    if text.ends_with('\n') {
        result.push('\n');
    }
    // The rename is what publishes the new rows, so a reader never sees half an edit.
    let temporary = format!("{path}.{}.tmp", std::process::id());
    if let Err(error) = std::fs::write(&temporary, &result) {
        panic!("{doc}: {heading} at {size}: {temporary} did not write: {error}");
    }
    if let Err(error) = std::fs::rename(&temporary, &path) {
        panic!("{doc}: {heading} at {size}: {temporary} did not rename to {path}: {error}");
    }
}

/// The lines between the fences of one frame, found inside its heading's section.
fn frame_lines<'a>(lines: &'a [&'a str], doc: &str, heading: &str, size: &str) -> &'a [&'a str] {
    &lines[frame_span(lines, doc, heading, size)]
}

/// The line range one frame's ```text block fills, its fences excluded.
///
/// The search stops at the next heading, so a size that a section does not draw
/// is reported against that section rather than against a later one.
fn frame_span(lines: &[&str], doc: &str, heading: &str, size: &str) -> Range<usize> {
    let heading_line = format!("### {heading}");
    let start = match lines.iter().position(|line| *line == heading_line) {
        Some(index) => index,
        None => panic!("{doc}: {heading} at {size}: no line reads {heading_line}"),
    };
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with("### "))
        .map_or(lines.len(), |offset| start + 1 + offset);

    let size_line = format!("**{size}**");
    let size_at = match lines[start..end].iter().position(|line| *line == size_line) {
        Some(offset) => start + offset,
        None => panic!("{doc}: {heading} at {size}: no line reads {size_line}"),
    };

    let open_at = match lines[size_at..end]
        .iter()
        .position(|line| *line == "```text")
    {
        Some(offset) => size_at + offset,
        None => panic!("{doc}: {heading} at {size}: no ```text line follows {size_line}"),
    };

    let close_at = match lines[open_at + 1..end]
        .iter()
        .position(|line| *line == "```")
    {
        Some(offset) => open_at + 1 + offset,
        None => panic!("{doc}: {heading} at {size}: the ```text block never closes"),
    };

    open_at + 1..close_at
}

/// Splits `<cols>x<rows>` into its two numbers.
fn parse_size(doc: &str, heading: &str, size: &str) -> (usize, usize) {
    let (cols, rows) = match size.split_once('x') {
        Some(pair) => pair,
        None => panic!("{doc}: {heading} at {size}: the size is not <cols>x<rows>"),
    };
    match (cols.parse::<usize>(), rows.parse::<usize>()) {
        (Ok(cols), Ok(rows)) => (cols, rows),
        _ => panic!("{doc}: {heading} at {size}: the size is not <cols>x<rows>"),
    }
}
