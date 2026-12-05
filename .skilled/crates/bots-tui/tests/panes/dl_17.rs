// ───────────────────────────────────────────────────────────────────
// MODULE: Raised Welcome Tests
// ───────────────────────────────────────────────────────────────────

//! The welcome block the chat pane centres while the chosen bot's conversation holds no turn
//! stands on the raised sheet across the body's whole width, its blank row and its key lines
//! included, while the caption above it, the rows that centre it, the rows under it and the status
//! row keep the page. A mono screen keeps no fill, so the words alone carry the block.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::{BotId, Tab};
use bots_tui::layout::chat::chat_captioned;
use bots_tui::layout::frame::{bands, body_rect};
use bots_tui::screens::chat::chat_pane;
use bots_tui::state::{Payload, State};
use bots_tui::style::look::Tier;
use bots_tui::style::Theme;
use bots_tui::Options;

/// The fill the raised sheet draws at the truecolor tier on the fixed dark pairs.
const RAISED: Color = Color::Rgb(0x26, 0x26, 0x26);

/// The two frames the block is read at: the tall body that captions the pane and the short one
/// that gives the block a bare composer row under it.
const SIZES: [(u16, u16); 2] = [(80, 24), (92, 12)];

// ───────────────────────────────────────────────────────────────────
// 1. TYPES
// ───────────────────────────────────────────────────────────────────

/// The composer's rows as far as a case reads them: its input and the rule that closes the block
/// above it.
#[derive(Clone, Copy)]
struct Rows {
    /// The first row the composer's input draws on.
    first: u16,
    /// The rule above the input, absent where the body draws none.
    top: Option<u16>,
}

impl Rows {
    /// The first row the composer draws on, which is its rule where the body frames it.
    fn start(self) -> u16 {
        self.top.unwrap_or(self.first)
    }

    /// The row above the composer, which is the input's own row where the body draws no rule.
    fn above(self) -> u16 {
        self.start().saturating_sub(1)
    }
}

// ───────────────────────────────────────────────────────────────────
// 2. THE DRAW
// ───────────────────────────────────────────────────────────────────

/// The options a fill is read at: the richest tier, where every surface draws its fill.
fn colour() -> Options {
    Options {
        tier: Tier::Rgb,
        ..Options::default()
    }
}

/// The same frame drawn with no colour at all, where no surface draws a fill.
fn mono() -> Options {
    Options {
        mono: true,
        tier: Tier::Rgb,
        ..Options::default()
    }
}

/// Draws the whole shell at the state's own size with the given options and returns every cell it
/// painted, so a case reads the glyphs and the styles of one frame.
fn shell(state: &State, options: &Options) -> Buffer {
    let (cols, rows) = (state.size.cols, state.size.rows);
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, state, options))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

// ───────────────────────────────────────────────────────────────────
// 3. THE STATE
// ───────────────────────────────────────────────────────────────────

/// The chat tab at one size with the fixture's bot chosen and its conversation emptied before it
/// lands, so the pane draws the ready welcome block in place of the transcript.
fn welcome_state(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Chat);
    let mut transcript = chat_fixture();
    // The block stands only while the chosen bot's conversation holds no turn, so the fixture's
    // turns are cleared before the read lands rather than after it draws.
    transcript.messages.clear();
    state.chat_view.bot = Some(BotId(transcript.conversation_id.clone()));
    land(&mut state, Payload::Chat(transcript));
    state
}

// ───────────────────────────────────────────────────────────────────
// 4. THE ROWS AND THE FILLS
// ───────────────────────────────────────────────────────────────────

/// The rows the composer takes in one frame, read off the block the pane hands the frame and the
/// height that block is drawn at, so a case reads the rows the paint fills.
fn composer_rows(size: &str, state: &State, body: Rect) -> Rows {
    let look = Theme::new(&colour()).look();
    let (_, block) = chat_pane(state, &look, body);
    let block = block.unwrap_or_else(|| panic!("{size} keeps no composer to read"));
    let lines = block.lines.len().max(1);
    let framed = block.top.is_some() && usize::from(body.height) >= lines + 2;
    let height = u16::try_from(lines)
        .unwrap_or(u16::MAX)
        .min(body.height.max(1));
    let last = body
        .y
        .saturating_add(body.height)
        .saturating_sub(1)
        .saturating_sub(u16::from(framed));
    let first = last.saturating_sub(height.saturating_sub(1));
    Rows {
        first,
        top: framed.then(|| first.saturating_sub(1)),
    }
}

/// The words one frame row draws, read from the body's first column to its last.
fn row_text(cells: &Buffer, y: u16, body: Rect) -> String {
    (body.left()..body.right())
        .map(|x| cells[(x, y)].symbol())
        .collect()
}

/// The first and the last row the welcome block draws on, read from the text of a frame that keeps
/// no fill, so a case reads the rows the block fills rather than the rows a paint claims.
fn block_rows(size: &str, state: &State, body: Rect, taken: Rows, cells: &Buffer) -> (u16, u16) {
    let first = body.top() + u16::from(chat_captioned(state)) * 2;
    let last = taken.above();
    assert!(
        first <= last,
        "{size} row {first} leaves no row above the composer at row {last}"
    );
    let drawn = |y: u16| !row_text(cells, y, body).trim().is_empty();
    let top = (first..=last).find(|y| drawn(*y)).unwrap_or_else(|| {
        panic!("{size} draws no welcome row between row {first} and row {last}")
    });
    let bottom = (top..=last).rev().find(|y| drawn(*y)).unwrap_or(top);
    (top, bottom)
}

/// Asserts one block row stands on the raised fill across the body's width and every glyph on it
/// keeps an ink of its own, so no word of the block vanishes into the sheet it was lifted onto.
fn assert_raised(size: &str, body: Rect, cells: &Buffer, y: u16) {
    for x in body.left()..body.right() {
        let cell = &cells[(x, y)];
        assert_eq!(
            cell.bg,
            RAISED,
            "{size} row {y} cell ({x},{y}) draws {:?} off the raised fill",
            cell.symbol()
        );
        if cell.symbol() != " " {
            assert_ne!(
                cell.fg,
                Color::Reset,
                "{size} row {y} cell ({x},{y}) draws {:?} in the page's ink",
                cell.symbol()
            );
        }
    }
}

/// Asserts one page row keeps the page, so the fill never reaches the caption, the rows that
/// centre the block or the rows between the block and the composer.
fn assert_page(size: &str, body: Rect, cells: &Buffer, y: u16) {
    for x in body.left()..body.right() {
        assert_ne!(
            cells[(x, y)].bg,
            RAISED,
            "{size} row {y} cell ({x},{y}) raises {:?} on a page row",
            cells[(x, y)].symbol()
        );
    }
}

/// Asserts the status row under the body keeps the page, so the fill never reaches a row the pane
/// does not own.
fn assert_status(size: &str, status: Rect, cells: &Buffer) {
    for y in status.top()..status.bottom() {
        for x in status.left()..status.right() {
            assert_ne!(
                cells[(x, y)].bg,
                RAISED,
                "{size} row {y} cell ({x},{y}) raises the status row: {:?}",
                cells[(x, y)].symbol()
            );
        }
    }
}

/// Asserts a mono screen keeps no fill over the whole frame, draws the symbols the colour frame
/// draws and keeps its size, so the fill alone carries the block.
fn assert_mono(size: &str, state: &State, colour: &Buffer) {
    let plain = shell(state, &mono());
    assert_eq!(
        plain.area, colour.area,
        "{size} draws a frame of another size under mono"
    );
    for y in 0..state.size.rows {
        for x in 0..state.size.cols {
            assert_eq!(
                plain[(x, y)].bg,
                Color::Reset,
                "{size} row {y} cell ({x},{y}) keeps a fill under mono"
            );
            assert_eq!(
                plain[(x, y)].symbol(),
                colour[(x, y)].symbol(),
                "{size} row {y} cell ({x},{y}) draws {:?} under mono where the colour frame draws {:?}",
                plain[(x, y)].symbol(),
                colour[(x, y)].symbol()
            );
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. THE TEST
// ───────────────────────────────────────────────────────────────────

/// The welcome block reads as one raised sheet across the body's whole width, from its first word
/// to its last key line and the blank row between them, while the caption, the rows that centre
/// it, the rows under it and the status row keep the page. A mono screen keeps no fill and adds no
/// row, so the block alone carries its words.
#[test]
fn dl_17_welcome_block_stands_on_the_raised_pair() {
    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");
        let state = welcome_state(cols, rows);
        let body = body_rect(&state);
        let status = bands(Rect::new(0, 0, cols, rows)).status;
        let drawn = shell(&state, &colour());
        let plain = shell(&state, &mono());
        let taken = composer_rows(&size, &state, body);
        // The rows are read from a frame that keeps no fill, so the glyphs alone say which rows the
        // block draws on and a blank row inside it is still one of them.
        let (first, last) = block_rows(&size, &state, body, taken, &plain);
        for y in first..=last {
            assert_raised(&size, body, &drawn, y);
        }
        for y in body.top()..taken.start() {
            if (first..=last).contains(&y) {
                continue;
            }
            assert_page(&size, body, &drawn, y);
        }
        assert_status(&size, status, &drawn);
        assert_mono(&size, &state, &drawn);
    }
}
