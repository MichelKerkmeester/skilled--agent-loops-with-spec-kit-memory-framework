// ───────────────────────────────────────────────────────────────────
// MODULE: Whole-Cell Golden Test
// ───────────────────────────────────────────────────────────────────

//! Records every drawn cell and the cursor of a fixed list of frames in text files and compares
//! against them, so a later move of code proves nothing drawn moved with it.
//! Later work appends entries to the two lists below rather than changing the recording.

// ───────────────────────────────────────────────────────────────────
// 1. MODULES
// ───────────────────────────────────────────────────────────────────

// The pane and chat tests each own a support module that builds their states. Both reach the
// shared helpers through `super`, so this file loads them as its own modules and sits beside
// `common` as their crate root.
#[path = "chat/support.rs"]
mod chat_support;
mod common;
#[path = "panes/support.rs"]
mod pane_support;

// ───────────────────────────────────────────────────────────────────
// 2. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::io::ErrorKind;
use std::path::Path;

use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::style::{Color, Modifier};
use ratatui::Terminal;

use bots_tui::state::State;
use bots_tui::view;
use bots_tui::Options;

// ───────────────────────────────────────────────────────────────────
// 3. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The line every golden file starts with, so no reader edits one by hand.
const PREAMBLE: &str =
    "# Whole-cell golden of bots-ui. Rewrite it with BOTS_GOLDEN_WRITE=1, never by hand.";

/// The variable that turns the comparison into a rewrite of the golden files.
const WRITE: &str = "BOTS_GOLDEN_WRITE";

/// The hint every golden failure ends with, because a golden file only moves on purpose.
const REWRITE_HINT: &str = "run with BOTS_GOLDEN_WRITE=1 only when a drawn change is intended";

/// The folder the golden files sit in, beside the target that reads them.
const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/");

/// The style fields of a cell no draw has touched, so a run of these carries no style line.
const DEFAULT_FIELDS: Fields = (Color::Reset, Color::Reset, Modifier::empty());

// ───────────────────────────────────────────────────────────────────
// 4. TYPES
// ───────────────────────────────────────────────────────────────────

/// The three style fields one run of cells holds equal.
type Fields = (Color, Color, Modifier);

/// One drawing mode a frame is recorded in.
#[derive(Clone, Copy, Debug)]
enum Mode {
    /// Colour, the mode the screen draws in unless a flag says otherwise.
    Color,
    /// No colour, so every styled run lands on the one foreground.
    Mono,
    /// ASCII glyphs only, so no drawn byte reaches 0x80.
    Ascii,
}

/// One named state and the sizes and modes it is recorded at.
struct Entry {
    /// The name the block header carries.
    name: String,
    /// The state one shot draws, built at that shot's size so the layout fits it.
    build: Box<dyn Fn(u16, u16) -> State>,
    /// Every size and mode this state is recorded at.
    shots: Vec<(u16, u16, Mode)>,
}

// ───────────────────────────────────────────────────────────────────
// 5. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Mode {
    /// The word the block header carries for this mode.
    fn word(self) -> &'static str {
        match self {
            Mode::Color => "color",
            Mode::Mono => "mono",
            Mode::Ascii => "ascii",
        }
    }

    /// The drawing flags this mode draws with.
    fn options(self) -> Options {
        match self {
            Mode::Color => Options::default(),
            Mode::Mono => Options {
                mono: true,
                ..Options::default()
            },
            Mode::Ascii => Options {
                ascii: true,
                ..Options::default()
            },
        }
    }
}

/// The shots every entry of this part is recorded at, so one state is proven at each size and
/// each mode a runtime flag can ask for.
fn shots() -> Vec<(u16, u16, Mode)> {
    vec![
        (80, 24, Mode::Color),
        (120, 40, Mode::Color),
        (24, 8, Mode::Color),
        (80, 24, Mode::Mono),
        (80, 24, Mode::Ascii),
    ]
}

/// One pane entry, its state built at each shot's size so the frames follow the size they draw at.
fn pane_entry(heading: &'static str) -> Entry {
    Entry {
        name: heading.to_string(),
        build: Box::new(move |cols, rows| pane_support::frame_state(heading, cols, rows)),
        shots: shots(),
    }
}

/// One chat entry, its state built at each shot's size so the frames follow the size they draw at.
fn chat_entry(heading: &'static str) -> Entry {
    Entry {
        name: heading.to_string(),
        build: Box::new(move |cols, rows| chat_support::frame_state(heading, cols, rows)),
        shots: shots(),
    }
}

/// The pane entries: every mockup heading the pane tests draw, then the palette over them.
fn lists_entries() -> Vec<Entry> {
    let mut headings = pane_support::PANE_FRAMES.to_vec();
    headings.push("Palette and help, filtered");
    headings.into_iter().map(pane_entry).collect()
}

/// The chat entries: every mockup heading the chat tests draw.
fn chat_entries() -> Vec<Entry> {
    chat_support::CHAT_FRAMES
        .to_vec()
        .into_iter()
        .map(chat_entry)
        .collect()
}

/// The recorded text of every entry: the preamble, then one block per shot.
fn golden_text(entries: &[Entry]) -> String {
    let mut text = String::from(PREAMBLE);
    text.push('\n');
    for entry in entries {
        for &(cols, rows, mode) in &entry.shots {
            record(&mut text, entry, cols, rows, mode);
        }
    }
    text
}

/// Appends one shot's block: its header, its rows, its styled runs and its cursor.
///
/// A block keeps every row to its drawn width and then names each run of styled cells, so a
/// change in colour or in a modifier fails even when the symbols stay the same.
fn record(text: &mut String, entry: &Entry, cols: u16, rows: u16, mode: Mode) {
    let state = (entry.build)(cols, rows);
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the golden terminal opens");
    terminal
        .draw(|frame| view::draw(frame, &state, &mode.options()))
        .expect("the golden frame draws");
    let backend = terminal.backend();
    let buffer = backend.buffer();

    push(
        text,
        &format!("=== {} {cols}x{rows} {}", entry.name, mode.word()),
    );
    for y in 0..rows {
        let row: String = (0..cols).map(|x| buffer[(x, y)].symbol()).collect();
        push(text, row.trim_end_matches(' '));
    }
    for y in 0..rows {
        runs(text, buffer, y, cols);
    }
    if backend.cursor_visible() {
        let cursor = backend.cursor_position();
        push(text, &format!("cursor {},{}", cursor.x, cursor.y));
    }
    text.push('\n');
}

/// Appends one line and the newline that ends it.
fn push(text: &mut String, line: &str) {
    text.push_str(line);
    text.push('\n');
}

/// The style fields of one cell.
fn fields(cell: &Cell) -> Fields {
    (cell.fg, cell.bg, cell.modifier)
}

/// Appends one line per run of cells in a row whose style is not the default.
///
/// A run is the longest stretch of neighbouring cells that shares one foreground, background and
/// modifier, so the number of runs follows the drawing rather than the number of cells.
fn runs(text: &mut String, buffer: &Buffer, y: u16, cols: u16) {
    let mut x = 0u16;
    while x < cols {
        let start = x;
        let first = fields(&buffer[(x, y)]);
        while x < cols && fields(&buffer[(x, y)]) == first {
            x += 1;
        }
        if first != DEFAULT_FIELDS {
            push(
                text,
                &format!(
                    "style {y}:{start}-{} fg={:?} bg={:?} mod={:?}",
                    x - 1,
                    first.0,
                    first.1,
                    first.2
                ),
            );
        }
    }
}

/// The line two texts first differ at, counting from zero.
fn first_difference(left: &str, right: &str) -> Option<usize> {
    let mut left_lines = left.lines();
    let mut right_lines = right.lines();
    let mut index = 0usize;
    loop {
        match (left_lines.next(), right_lines.next()) {
            (None, None) => return None,
            (Some(left), Some(right)) if left == right => index += 1,
            _ => return Some(index),
        }
    }
}

/// One line of a text, counting from zero, or the empty line past its end.
fn line_at(text: &str, index: usize) -> &str {
    text.lines().nth(index).unwrap_or_default()
}

/// The last block header at or above a line, so a failure names the frame that moved.
fn header_at(text: &str, index: usize) -> Option<&str> {
    let mut found = None;
    for (at, line) in text.lines().enumerate() {
        if at > index {
            break;
        }
        if line.starts_with("=== ") {
            found = Some(line);
        }
    }
    found
}

/// One line that no longer matches its golden file, named with the block it sits under.
fn difference(path: &Path, golden: &str, drawn: &str, index: usize) -> String {
    let header = header_at(drawn, index)
        .or_else(|| header_at(golden, index))
        .unwrap_or("the file head");
    format!(
        "{} line {}, under {header}\n  golden: {:?}\n  drawn:  {:?}\n{REWRITE_HINT}",
        path.display(),
        index + 1,
        line_at(golden, index),
        line_at(drawn, index),
    )
}

/// Compares one golden file against every entry's drawn frames, or rewrites it in write mode.
///
/// The text is recorded twice first, because a frame that cannot draw the same way twice would
/// otherwise be pinned to whichever run wrote the file.
fn check(file_name: &str, entries: &[Entry]) {
    let drawn = golden_text(entries);
    let again = golden_text(entries);
    if let Some(index) = first_difference(&drawn, &again) {
        panic!(
            "{file_name} line {} draws differently on a second recording, so the state is not fixed\n  first:  {:?}\n  second: {:?}",
            index + 1,
            line_at(&drawn, index),
            line_at(&again, index),
        );
    }

    let path = Path::new(FOLDER).join(file_name);
    if matches!(std::env::var(WRITE).as_deref(), Ok("1")) {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).expect("the golden folder is writable");
        }
        std::fs::write(&path, &drawn).expect("the golden file is writable");
        return;
    }

    let golden = match std::fs::read_to_string(&path) {
        Ok(golden) => golden,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            panic!("{} is missing\n{REWRITE_HINT}", path.display())
        }
        Err(error) => panic!("{} did not read: {error}", path.display()),
    };
    if let Some(index) = first_difference(&golden, &drawn) {
        panic!("{}", difference(&path, &golden, &drawn, index));
    }
}

// ───────────────────────────────────────────────────────────────────
// 6. TESTS
// ───────────────────────────────────────────────────────────────────

/// Every pane frame draws cell for cell as the golden file records it.
#[test]
fn golden_lists() {
    check("lists.txt", &lists_entries());
}

/// Every chat frame draws cell for cell as the golden file records it.
#[test]
fn golden_chat() {
    check("chat.txt", &chat_entries());
}
