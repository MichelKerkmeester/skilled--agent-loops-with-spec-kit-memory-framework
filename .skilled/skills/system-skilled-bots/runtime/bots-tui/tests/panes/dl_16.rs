// ───────────────────────────────────────────────────────────────────
// MODULE: Raised Exchange Tests
// ───────────────────────────────────────────────────────────────────

//! Each exchange of the chat transcript stands on the raised sheet across the body's width, its
//! blank rows included, while the air between two exchanges, the markers, the caption and the
//! blank row above the composer keep the page. A failed reply keeps its block and its mark alone
//! takes the failed chip, and a mono screen keeps no fill at all.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::{BotId, Tab};
use bots_tui::layout::chat::chat_captioned;
use bots_tui::layout::frame::body_rect;
use bots_tui::screens::chat::chat_pane;
use bots_tui::state::{Payload, State};
use bots_tui::style::look::Tier;
use bots_tui::style::Theme;
use bots_tui::Options;

/// The fill the raised sheet draws at the truecolor tier on the fixed dark pairs.
const RAISED: Color = Color::Rgb(0x26, 0x26, 0x26);

/// The glyph every operator turn opens with.
const PROMPT: &str = "\u{276f}";

/// The two frames the exchanges are read at: the tall body that captions its transcript and the
/// short one that keeps the newest rows above a bare composer row.
const SIZES: [(u16, u16); 2] = [(80, 24), (92, 12)];

/// The words the fixture's last reply fails with when a case sets them before the transcript lands.
const FAILED: &str = "failed: the cache key is gone";

// ───────────────────────────────────────────────────────────────────
// 1. TYPES
// ───────────────────────────────────────────────────────────────────

/// What one transcript row draws, read from a frame that keeps no fill.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A scroll marker, which names the turns the window left out.
    Marker,
    /// A row of spaces, which is the air inside an exchange or the air around a marker.
    Blank,
    /// A line of a turn, which is its text or the facts under it.
    Turn,
}

/// The composer's rows as far as a case reads them: its input and the rule that closes the
/// transcript above it.
#[derive(Clone, Copy)]
struct Rows {
    /// The first row the composer's input draws on.
    first: u16,
    /// The rule above the input, absent where the body draws none.
    top: Option<u16>,
}

impl Rows {
    /// The row above the composer, which is the input's own row where the body draws no rule.
    fn above(self) -> u16 {
        self.top.unwrap_or(self.first).saturating_sub(1)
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

/// The chat tab at one size with the fixture's bot chosen and its transcript landed, which holds
/// two exchanges of an operator turn and the reply that answers it.
fn chat_state(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Chat);
    let transcript = chat_fixture();
    state.chat_view.bot = Some(BotId(transcript.conversation_id.clone()));
    land(&mut state, Payload::Chat(transcript));
    state
}

/// The same state at one size with the fixture's last reply failing, so its mark has a chip to
/// stand on inside the exchange around it.
fn failed_state(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Chat);
    let mut transcript = chat_fixture();
    let last = transcript
        .messages
        .last_mut()
        .expect("the fixture transcript holds a last message");
    last.text = FAILED.to_string();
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

/// What one row draws: a scroll marker, the air around it or a line of a turn.
fn kind(text: &str) -> Kind {
    // A marker counts the turns the window left out and names the key that walks back to them, so
    // it always holds one of these phrases and no turn holds any.
    if ["earlier message", "Jump to bottom", " newer"]
        .iter()
        .any(|marker| text.contains(*marker))
    {
        Kind::Marker
    } else if text.trim().is_empty() {
        Kind::Blank
    } else {
        Kind::Turn
    }
}

/// What each row of the transcript draws, top first, so a case can tell a turn from the air around
/// it.
fn row_kinds(texts: &[String]) -> Vec<Kind> {
    texts.iter().map(|text| kind(text)).collect()
}

/// Whether each row stands on the raised fill: every turn row and the blank row inside an
/// exchange, which is the blank whose row below opens no operator turn.
fn raised_rows(kinds: &[Kind], texts: &[String]) -> Vec<bool> {
    kinds
        .iter()
        .enumerate()
        .map(|(at, kind)| match kind {
            Kind::Turn => true,
            Kind::Marker => false,
            // A blank row between two exchanges keeps the page, because the row below it opens
            // the next exchange on the operator's own prompt.
            Kind::Blank => {
                at > 0
                    && at + 1 < kinds.len()
                    && kinds[at - 1] == Kind::Turn
                    && kinds[at + 1] == Kind::Turn
                    && !texts[at + 1].trim_start().starts_with(PROMPT)
            }
        })
        .collect()
}

/// The fill the operator's band draws at the truecolor tier, which a block keeps inside it.
fn band() -> Option<Color> {
    Theme::new(&colour())
        .look()
        .role(|roles| roles.turn_band)
        .bg
}

/// Asserts one raised row stands on the sheet across the body's width and every glyph on it keeps
/// an ink of its own, the failed mark's chip aside, so no word of an exchange vanishes into it.
fn assert_raised(size: &str, body: Rect, cells: &Buffer, y: u16, except: Option<(u16, u16)>) {
    for x in body.left()..body.right() {
        if except == Some((x, y)) {
            continue;
        }
        let cell = &cells[(x, y)];
        // The operator's turn keeps its own band inside the block, so its cells stand on the band.
        if Some(cell.bg) == band() {
            continue;
        }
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

/// Asserts one page row keeps the page, so no exchange reaches the air around it, a marker or the
/// caption above it.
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

/// Asserts a mono screen keeps no fill over the whole frame, draws the symbols the colour frame
/// draws and keeps its size, so the fill alone carries the exchanges.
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

/// Each exchange reads as one raised block, an operator turn and the replies that answer it on a
/// single sheet across the body's width, while the blank row between two exchanges, the markers,
/// the caption and the blank row above the composer keep the page. A failed reply keeps its rows
/// on the sheet and its mark alone takes the failed chip, and a mono screen keeps no fill.
#[test]
fn dl_16_each_exchange_is_one_raised_block() {
    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");
        let state = chat_state(cols, rows);
        let body = body_rect(&state);
        let drawn = shell(&state, &colour());
        let plain = shell(&state, &mono());
        let taken = composer_rows(&size, &state, body);
        let first = body.top() + u16::from(chat_captioned(&state)) * 2;
        let last = taken.above();
        assert!(
            first <= last,
            "{size} row {first} leaves no transcript row above the composer at row {last}"
        );
        // The rows are classified from a frame that keeps no fill, so the glyphs alone decide
        // what each row draws.
        let texts: Vec<String> = (first..=last).map(|y| row_text(&plain, y, body)).collect();
        let kinds = row_kinds(&texts);
        let raised = raised_rows(&kinds, &texts);
        // The caption names the conversation and heads the transcript, so it never stands on a
        // turn of it.
        for y in body.top()..first {
            assert_page(&size, body, &drawn, y);
        }
        let mut count = 0usize;
        for (at, stands) in raised.iter().enumerate() {
            let y = first + u16::try_from(at).expect("a body holds fewer than 65536 rows");
            if *stands {
                count += 1;
                assert_raised(&size, body, &drawn, y, None);
            } else {
                assert_page(&size, body, &drawn, y);
            }
        }
        // The tall frame shows every exchange the fixture holds, so it is the one that can prove
        // the air between two of them keeps the page.
        if (cols, rows) == SIZES[0] {
            assert!(
                count >= 2,
                "{size} raises {count} row(s) of the exchanges it draws"
            );
            let between = (1..kinds.len().saturating_sub(1))
                .filter(|&at| {
                    kinds[at] == Kind::Blank
                        && kinds[at - 1] == Kind::Turn
                        && kinds[at + 1] == Kind::Turn
                        && !raised[at]
                })
                .count();
            assert!(
                between >= 1,
                "{size} keeps no blank row between two exchanges on the page"
            );
        } else {
            assert!(count >= 1, "{size} raises no row of the exchange it draws");
        }
        assert_mono(&size, &state, &drawn);
    }

    // The fixture's last reply fails, so its mark stands on the failed chip while the exchange
    // around it keeps the sheet.
    let size = "80x24";
    let state = failed_state(80, 24);
    let body = body_rect(&state);
    let drawn = shell(&state, &colour());
    let plain = shell(&state, &mono());
    let taken = composer_rows(size, &state, body);
    let first = body.top() + u16::from(chat_captioned(&state)) * 2;
    let last = taken.above();
    let texts: Vec<String> = (first..=last).map(|y| row_text(&plain, y, body)).collect();
    let kinds = row_kinds(&texts);
    let raised = raised_rows(&kinds, &texts);
    let reply = first
        + u16::try_from(
            texts
                .iter()
                .position(|text| text.contains(FAILED))
                .unwrap_or_else(|| panic!("{size} draws no row holding {FAILED:?}")),
        )
        .expect("a body holds fewer than 65536 rows");
    // The reply's first row opens on its mark, which is the one cell of the frame the chip fills.
    let mark = (body.left()..body.right())
        .find(|&x| drawn[(x, reply)].symbol() != " ")
        .unwrap_or_else(|| panic!("{size} row {reply} opens the failed reply on no mark"));
    let chip = Theme::new(&colour())
        .look()
        .role(|roles| roles.chip_failed)
        .bg
        .expect("the failed chip draws a fill at the truecolor tier");
    assert_eq!(
        drawn[(mark, reply)].bg,
        chip,
        "{size} row {reply} cell ({mark},{reply}) draws the failed mark {:?} off its chip",
        drawn[(mark, reply)].symbol()
    );
    for (at, stands) in raised.iter().enumerate() {
        let y = first + u16::try_from(at).expect("a body holds fewer than 65536 rows");
        if *stands {
            assert_raised(size, body, &drawn, y, Some((mark, reply)));
        } else {
            assert_page(size, body, &drawn, y);
        }
    }
    for y in 0..state.size.rows {
        for x in 0..state.size.cols {
            if (x, y) == (mark, reply) {
                continue;
            }
            assert_ne!(
                drawn[(x, y)].bg,
                chip,
                "{size} row {y} cell ({x},{y}) draws the failed chip away from the mark"
            );
        }
    }
    assert_mono(size, &state, &drawn);
}
