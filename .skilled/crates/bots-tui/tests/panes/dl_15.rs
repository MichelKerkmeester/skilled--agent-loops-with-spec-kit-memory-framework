// ───────────────────────────────────────────────────────────────────
// MODULE: Composer Sheet Tests
// ───────────────────────────────────────────────────────────────────

//! The chat composer stands on the raised sheet, its two rules and every input row read as one
//! surface across the body's width, while a mono screen keeps no fill at all and the bot picker,
//! which keeps no composer, raises nothing.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::{BotId, Tab};
use bots_tui::layout::frame::{bands, body_rect};
use bots_tui::screens::chat::chat_pane;
use bots_tui::state::{ChatMode, Payload, State};
use bots_tui::style::look::Tier;
use bots_tui::style::Theme;
use bots_tui::Options;

/// The fill the raised sheet draws at the truecolor tier on the fixed dark pairs.
const RAISED: Color = Color::Rgb(0x26, 0x26, 0x26);

/// The glyph every look of the input opens with.
const PROMPT: &str = "\u{276f}";

/// The two frames the composer is read at: the tall body that frames it with two rules and the
/// short one that gives it a bare row.
const SIZES: [(u16, u16); 2] = [(80, 24), (92, 12)];

/// A draft of as many rows as the composer grows to at the eighty-column body, each row short
/// enough to take one.
const FIVE_ROWS: &str = "the release notes are ready\nthe three merges are on main\nthe checks have passed\nthe changelog is written\nthe tag waits for you";

/// The failure line a held input reads its reason off, as the runtime prints a refusal under
/// `--json`.
const HELD_LINE: &str =
    r#"bots: chat --transcript --json exited 1: {"reason":"bot-unknown","detail":"ghost"}"#;

// ───────────────────────────────────────────────────────────────────
// 1. TYPES
// ───────────────────────────────────────────────────────────────────

/// The four looks the composer's input draws.
#[derive(Clone, Copy)]
enum Input {
    /// The muted hint of a composer no key is in.
    Resting,
    /// A typed draft, with the prompt in the accent ink and the caret after its text.
    Focused,
    /// The reason the chosen bot's read gave, in place of a draft no typed line can fix.
    Held,
    /// The same resting input under the welcome block an empty conversation draws above it.
    Welcome,
}

impl Input {
    /// The word a failure message names the look by.
    fn name(self) -> &'static str {
        match self {
            Input::Resting => "resting",
            Input::Focused => "focused",
            Input::Held => "held",
            Input::Welcome => "welcome",
        }
    }
}

/// The rows one frame's composer takes: its own input and, where the body frames it, the two
/// rules around them.
#[derive(Clone, Copy)]
struct Rows {
    /// The first row the composer's input draws on.
    first: u16,
    /// The last row the composer's input draws on.
    last: u16,
    /// The rule above the input, absent where the body draws none.
    top: Option<u16>,
    /// The rule below the input, absent where the body draws none.
    bottom: Option<u16>,
}

impl Rows {
    /// Every row the composer stands on, the rules included.
    fn all(self) -> std::ops::RangeInclusive<u16> {
        self.top.unwrap_or(self.first)..=self.bottom.unwrap_or(self.last)
    }

    /// The row above the composer, which is the input's own row where the body draws no rule.
    fn above(self) -> u16 {
        self.top.unwrap_or(self.first).saturating_sub(1)
    }
}

/// One drawn frame: every cell, and whether the frame put the terminal's cursor on a cell.
struct Drawn {
    cells: Buffer,
    caret: bool,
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

/// Draws the whole shell at the state's own size with the given options.
fn shell(state: &State, options: &Options) -> Drawn {
    let (cols, rows) = (state.size.cols, state.size.rows);
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, state, options))
        .expect("the frame draws");
    let backend = terminal.backend();
    Drawn {
        cells: backend.buffer().clone(),
        caret: backend.cursor_visible(),
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. THE STATE
// ───────────────────────────────────────────────────────────────────

/// The chat tab at one size with the fixture's bot chosen and its transcript landed, drawn in one
/// of the four looks its input takes.
fn chat_state(cols: u16, rows: u16, input: Input) -> State {
    let mut state = base(cols, rows, Tab::Chat);
    let mut transcript = chat_fixture();
    // The block draws only over a conversation that holds no turn, so the fixture's own turns are
    // cleared before it lands.
    if matches!(input, Input::Welcome) {
        transcript.messages.clear();
    }
    state.chat_view.bot = Some(BotId(transcript.conversation_id.clone()));
    land(&mut state, Payload::Chat(transcript));
    match input {
        Input::Resting | Input::Welcome => {}
        Input::Focused => {
            state.chat_view.mode = ChatMode::Typing;
            state.chat_view.draft = "is the release ready?".to_string();
            state.chat_view.caret = state.chat_view.draft.chars().count();
        }
        // A refusal no typed line can fix holds the input, so the row gives the reason where a
        // composer at rest gives the hint.
        Input::Held => state.chat.error = Some(HELD_LINE.to_string()),
    }
    state
}

// ───────────────────────────────────────────────────────────────────
// 4. THE ROWS AND THE FILLS
// ───────────────────────────────────────────────────────────────────

/// The rows the composer takes in one frame, read off the block the pane hands the frame and the
/// height that block is drawn at, so a case reads the rows the paint fills.
fn composer_rows(size: &str, input: Input, state: &State, body: Rect) -> Rows {
    let look = Theme::new(&colour()).look();
    let (_, block) = chat_pane(state, &look, body);
    let block =
        block.unwrap_or_else(|| panic!("{size} {} input keeps no composer to read", input.name()));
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
        last,
        top: framed.then(|| first.saturating_sub(1)),
        bottom: framed.then(|| last.saturating_add(1)),
    }
}

/// The cell the composer's prompt stands in, read off the drawn frame as the lowest body row that
/// carries it, so a case proves where the input starts rather than where the block says it does.
fn prompt_cell(size: &str, input: Input, body: Rect, cells: &Buffer) -> (u16, u16) {
    (body.top()..body.bottom())
        .rev()
        .find_map(|y| {
            (body.left()..body.right())
                .find(|&x| cells[(x, y)].symbol() == PROMPT)
                .map(|x| (x, y))
        })
        .unwrap_or_else(|| {
            panic!(
                "{size} {} input draws no {PROMPT:?} in the body",
                input.name()
            )
        })
}

/// Asserts every cell of the composer's rows stands on the raised fill and every glyph on them
/// keeps an ink of its own, so no word of the input vanishes into the sheet it was lifted onto.
fn assert_sheet(size: &str, input: Input, body: Rect, cells: &Buffer, rows: Rows) {
    for y in rows.all() {
        for x in body.left()..body.right() {
            let cell = &cells[(x, y)];
            assert_eq!(
                cell.bg,
                RAISED,
                "{size} {} input ({x},{y}) draws {:?} off the raised fill",
                input.name(),
                cell.symbol()
            );
            if cell.symbol() != " " {
                assert_ne!(
                    cell.fg,
                    Color::Reset,
                    "{size} {} input ({x},{y}) draws {:?} in the page's ink",
                    input.name(),
                    cell.symbol()
                );
            }
        }
    }
}

/// Asserts the blank page row the composer stands under keeps the page, so the sheet is the only
/// filled surface the pane draws there.
fn assert_page_above(size: &str, input: Input, body: Rect, cells: &Buffer, rows: Rows) {
    let above = rows.above();
    if above < body.top() || above >= body.bottom() {
        return;
    }
    if (body.left()..body.right()).any(|x| cells[(x, above)].symbol() != " ") {
        return;
    }
    for x in body.left()..body.right() {
        assert_ne!(
            cells[(x, above)].bg,
            RAISED,
            "{size} {} input ({x},{above}) raises the blank page row above the composer",
            input.name()
        );
    }
}

/// Asserts the welcome block stands over the composer: some body row of it draws a glyph, so the
/// block really is there, and the row just over the composer stands with the block, on the raised
/// sheet while one of its rows still draws and on the page once its rows have ended.
fn assert_welcome_above(size: &str, input: Input, body: Rect, cells: &Buffer, rows: Rows) {
    let above = rows.above();
    let last = above.min(body.bottom().saturating_sub(1));
    let drawn = (body.top()..=last)
        .any(|y| (body.left()..body.right()).any(|x| cells[(x, y)].symbol() != " "));
    assert!(
        drawn,
        "{size} {} input draws no welcome glyph on a body row above the composer",
        input.name()
    );
    let blank = (body.left()..body.right()).all(|x| cells[(x, above)].symbol() == " ");
    for x in body.left()..body.right() {
        let cell = &cells[(x, above)];
        if blank {
            assert_ne!(
                cell.bg,
                RAISED,
                "{size} {} input ({x},{above}) raises the page row the welcome ends on",
                input.name()
            );
        } else {
            assert_eq!(
                cell.bg,
                RAISED,
                "{size} {} input ({x},{above}) draws {:?} off the raised sheet the welcome stands on",
                input.name(),
                cell.symbol()
            );
        }
    }
}

/// Asserts the status row under the body keeps the page, so the sheet never reaches a row the
/// composer does not own.
fn assert_status_on_page(size: &str, input: Input, status: Rect, cells: &Buffer) {
    for y in status.top()..status.bottom() {
        for x in status.left()..status.right() {
            assert_ne!(
                cells[(x, y)].bg,
                RAISED,
                "{size} {} input ({x},{y}) raises the status row: {:?}",
                input.name(),
                cells[(x, y)].symbol()
            );
        }
    }
}

/// Asserts the prompt of a typed draft draws in the typing weight, so the input reads as focused
/// even where the fill cannot be drawn.
fn assert_prompt_bold(size: &str, input: Input, x: u16, y: u16, cells: &Buffer) {
    assert_eq!(
        cells[(x, y)].symbol(),
        PROMPT,
        "{size} {} input ({x},{y}) does not open on the prompt",
        input.name()
    );
    assert!(
        cells[(x, y)].modifier.contains(Modifier::BOLD),
        "{size} {} input ({x},{y}) draws the prompt {:?} in no weight",
        input.name(),
        cells[(x, y)].symbol()
    );
}

/// Asserts a mono screen keeps no fill over the whole frame, draws the symbols the colour frame
/// draws and stands the composer's prompt on the same row, so the sheet alone carries the input.
fn assert_mono(size: &str, input: Input, state: &State, colour: &Drawn) {
    let plain = shell(state, &mono());
    assert_eq!(
        plain.cells.area,
        colour.cells.area,
        "{size} {} input draws a frame of another size under mono",
        input.name()
    );
    for y in 0..state.size.rows {
        for x in 0..state.size.cols {
            assert_eq!(
                plain.cells[(x, y)].bg,
                Color::Reset,
                "{size} {} input ({x},{y}) keeps a fill under mono",
                input.name()
            );
            assert_eq!(
                plain.cells[(x, y)].symbol(),
                colour.cells[(x, y)].symbol(),
                "{size} {} input ({x},{y}) draws {:?} under mono where the colour frame draws {:?}",
                input.name(),
                plain.cells[(x, y)].symbol(),
                colour.cells[(x, y)].symbol()
            );
        }
    }
    let body = body_rect(state);
    let drawn = prompt_cell(size, input, body, &colour.cells);
    let bare = prompt_cell(size, input, body, &plain.cells);
    assert_eq!(
        bare,
        drawn,
        "{size} {} input stands its prompt at {bare:?} under mono where the colour frame stands it at {drawn:?}",
        input.name()
    );
}

// ───────────────────────────────────────────────────────────────────
// 5. THE TEST
// ───────────────────────────────────────────────────────────────────

/// The composer reads as one raised input: its rule above, every row of a draft, its rule below
/// and the four looks the input takes all stand on the sheet across the body's width, the status
/// row under it stays on the page, the row above it keeps the page where the welcome block has
/// ended and stands on the same sheet where the block still draws, a mono screen keeps no fill
/// and the bot picker, which keeps no composer, raises nothing.
#[test]
fn dl_15_composer_stands_on_the_raised_pair() {
    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");
        for input in [Input::Resting, Input::Focused, Input::Held, Input::Welcome] {
            let state = chat_state(cols, rows, input);
            let body = body_rect(&state);
            let status = bands(Rect::new(0, 0, cols, rows)).status;
            let drawn = shell(&state, &colour());
            let taken = composer_rows(&size, input, &state, body);
            // The prompt stands on the first row the pane gives the input, so the rows a case
            // fills are the rows the input draws on rather than one beside them.
            let (x, y) = prompt_cell(&size, input, body, &drawn.cells);
            assert_eq!(
                y,
                taken.first,
                "{size} {} input stands its prompt at row {y}, and the pane gives it rows {}..={}",
                input.name(),
                taken.first,
                taken.last
            );
            assert_sheet(&size, input, body, &drawn.cells, taken);
            match input {
                // The welcome block draws over the composer, so the row just above it stands with
                // the block rather than with the page every other look leaves there.
                Input::Welcome => assert_welcome_above(&size, input, body, &drawn.cells, taken),
                Input::Resting | Input::Focused | Input::Held => {
                    assert_page_above(&size, input, body, &drawn.cells, taken)
                }
            }
            assert_status_on_page(&size, input, status, &drawn.cells);
            match input {
                Input::Focused => {
                    assert!(
                        drawn.caret,
                        "{size} focused input hides the caret of the draft it draws"
                    );
                    assert_prompt_bold(&size, input, x, y, &drawn.cells);
                }
                // A hint row, a refusal and the welcome's keys read alone, so none puts the caret
                // on a cell no key types into.
                Input::Resting | Input::Held | Input::Welcome => assert!(
                    !drawn.caret,
                    "{size} {} input shows a caret on a row no key types into",
                    input.name()
                ),
            }
            assert_mono(&size, input, &state, &drawn);
        }
    }

    // A draft that takes five rows keeps every one of them on the sheet, so the input grows inside
    // the surface it was lifted onto rather than above or below it.
    let size = "80x24";
    let mut state = chat_state(80, 24, Input::Focused);
    state.chat_view.draft = FIVE_ROWS.to_string();
    state.chat_view.caret = state.chat_view.draft.chars().count();
    let body = body_rect(&state);
    let drawn = shell(&state, &colour());
    let taken = composer_rows(size, Input::Focused, &state, body);
    assert_eq!(
        taken.last - taken.first + 1,
        5,
        "the five-row draft at {size} draws {} input row(s)",
        taken.last - taken.first + 1
    );
    assert_sheet(size, Input::Focused, body, &drawn.cells, taken);
    assert_page_above(size, Input::Focused, body, &drawn.cells, taken);

    // The bot picker holds no composer, so no row of its body stands on the sheet at all.
    let mut picker = base(80, 24, Tab::Chat);
    picker.chat_view.mode = ChatMode::Picking;
    picker.chat_view.bot = None;
    picker.chat_view.picker_selected = Some(BotId("digest".to_string()));
    let body = body_rect(&picker);
    let look = Theme::new(&colour()).look();
    assert!(
        chat_pane(&picker, &look, body).1.is_none(),
        "the picker at {size} keeps a composer"
    );
    let drawn = shell(&picker, &colour());
    for y in body.top()..body.bottom() {
        for x in body.left()..body.right() {
            assert_ne!(
                drawn.cells[(x, y)].bg,
                RAISED,
                "the picker at {size} ({x},{y}) raises a cell with no composer: {:?}",
                drawn.cells[(x, y)].symbol()
            );
        }
    }
}
