// ───────────────────────────────────────────────────────────────────
// MODULE: Whole-Cell Golden Test
// ───────────────────────────────────────────────────────────────────

//! Records every drawn cell and the cursor of a fixed list of frames in text files and compares
//! against them, so a later move of code proves nothing drawn moved with it.
//! Later work appends entries to the four lists below rather than changing the recording.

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

use bots_tui::ids::{BotId, ItemId, Surface, Tab};
use bots_tui::keys::Key;
use bots_tui::model::{
    parse_utc, ActivityGroup, ActivityRow, ConversationSummary, Grant, InboxItem, ItemState,
    LastRun, ListenerRow, Message, Role, Routine, RunState, Start, StatusPayload, StatusRow,
    Transcript,
};
use bots_tui::screens;
use bots_tui::state::{
    AnswerError, AnsweredRow, ChatError, ChatMode, ChatSending, FailKind, Msg, Outcome, Overlay,
    Palette, Payload, Phase, Read, ReadError, Remote, Scope, Size, Source, State, StatusLine,
};
use bots_tui::style::look::{Colour, Ground, Polarity, Surface as Plane, Tier};
use bots_tui::style::sheet::SHEET;
use bots_tui::style::Theme;
use bots_tui::update::answers::on_answered;
use bots_tui::update::reads::on_fetched;
use bots_tui::update::update;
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

/// The one wide shot most list states are recorded at.
const WIDE: &[(u16, u16, Mode)] = &[(120, 40, Mode::Color)];

/// The one mockup-size shot most list states are recorded at.
const NARROW: &[(u16, u16, Mode)] = &[(80, 24, Mode::Color)];

/// The five sizes between the size floor and the mockup size, so no frame part hides at any of them.
const FIVE: &[(u16, u16, Mode)] = &[
    (24, 8, Mode::Color),
    (30, 10, Mode::Color),
    (40, 12, Mode::Color),
    (60, 16, Mode::Color),
    (80, 24, Mode::Color),
];

/// The two sizes the ascii sweep draws every whole frame at.
const SWEPT: &[(u16, u16, Mode)] = &[(80, 24, Mode::Ascii), (24, 8, Mode::Ascii)];

/// The seven band sizes, each in both glyph sets, so a band is proven at every size the view's
/// own tests name rather than at the one size a shell happens to be recorded at.
const BANDS: &[(u16, u16, Mode)] = &[
    (80, 24, Mode::Color),
    (80, 24, Mode::Ascii),
    (120, 40, Mode::Color),
    (120, 40, Mode::Ascii),
    (23, 8, Mode::Color),
    (23, 8, Mode::Ascii),
    (24, 7, Mode::Color),
    (24, 7, Mode::Ascii),
    (30, 7, Mode::Color),
    (30, 7, Mode::Ascii),
    (5, 3, Mode::Color),
    (5, 3, Mode::Ascii),
    (1, 1, Mode::Color),
    (1, 1, Mode::Ascii),
];

/// The two shots the theme test draws: the colour frame and the mono frame over one state, which
/// must hold the same symbols.
const SYSTEM_AND_MONO: &[(u16, u16, Mode)] = &[(80, 24, Mode::Color), (80, 24, Mode::Mono)];

/// The four composer sizes, each in both glyph sets, so the rules and the bare row both land.
const COMPOSER: &[(u16, u16, Mode)] = &[
    (80, 24, Mode::Color),
    (80, 24, Mode::Ascii),
    (24, 8, Mode::Color),
    (24, 8, Mode::Ascii),
    (80, 12, Mode::Color),
    (80, 12, Mode::Ascii),
    (80, 13, Mode::Color),
    (80, 13, Mode::Ascii),
];

/// The two sizes the picker window test draws: the tall list and a body of one row.
const PICKER_SIZES: &[(u16, u16, Mode)] = &[(80, 16, Mode::Color), (24, 8, Mode::Color)];

/// The four heights the flow tests draw the transcript fixture at, so the window the pane gives it
/// is proven at each height those tests name.
const CHAT_HEIGHTS: &[(u16, u16, Mode)] = &[
    (80, 24, Mode::Color),
    (80, 15, Mode::Color),
    (80, 16, Mode::Color),
    (80, 17, Mode::Color),
];

/// The instant the answer panel's own tests draw against, 2026-11-25T21:14:04Z.
const PANEL_NOW: i64 = 1_795_641_244_000;

/// The five shots every answer panel state is recorded at: the two mockup sizes, the shortest body
/// and the mockup size in the other two glyph modes.
const PANEL_SHOTS: &[(u16, u16, Mode)] = &[
    (80, 24, Mode::Color),
    (120, 40, Mode::Color),
    (80, 12, Mode::Color),
    (80, 24, Mode::Mono),
    (80, 24, Mode::Ascii),
];

/// The three shots the answer flow's panel is recorded at: the mockup size in each glyph mode.
const FLOW_SHOTS: &[(u16, u16, Mode)] = &[
    (80, 24, Mode::Color),
    (80, 24, Mode::Mono),
    (80, 24, Mode::Ascii),
];

/// The four shots a narrow answer is recorded at: the mockup size, the 60x14 the flow resizes to
/// and the mockup size in the other two glyph modes.
const NARROW_SHOTS: &[(u16, u16, Mode)] = &[
    (80, 24, Mode::Color),
    (60, 14, Mode::Color),
    (80, 24, Mode::Mono),
    (80, 24, Mode::Ascii),
];

/// The eleven shots the command menu is recorded at: five sizes in colour and in ascii plus the
/// mockup size in mono, so the panel is proven at every shape its own test names.
const MENU_SHOTS: &[(u16, u16, Mode)] = &[
    (80, 24, Mode::Color),
    (120, 40, Mode::Color),
    (30, 7, Mode::Color),
    (24, 7, Mode::Color),
    (23, 8, Mode::Color),
    (80, 24, Mode::Ascii),
    (120, 40, Mode::Ascii),
    (30, 7, Mode::Ascii),
    (24, 7, Mode::Ascii),
    (23, 8, Mode::Ascii),
    (80, 24, Mode::Mono),
];

/// The six sizes a tier state is recorded at, each at the 256-colour and the truecolor tier, so a
/// background fill that the 16-colour golden cannot show is pinned at every shape a terminal takes.
const TIER_SIZES: &[(u16, u16, Mode)] = &[
    (80, 24, Mode::C256),
    (120, 40, Mode::C256),
    (140, 40, Mode::C256),
    (46, 36, Mode::C256),
    (92, 12, Mode::C256),
    (24, 8, Mode::C256),
    (80, 24, Mode::Rgb),
    (120, 40, Mode::Rgb),
    (140, 40, Mode::Rgb),
    (46, 36, Mode::Rgb),
    (92, 12, Mode::Rgb),
    (24, 8, Mode::Rgb),
];

/// The two mockup sizes a tier state is recorded at, each in both colour tiers, so the fill and the
/// draw around it are pinned at the shapes most shells open at.
const TIER_PAIR: &[(u16, u16, Mode)] = &[
    (80, 24, Mode::C256),
    (120, 40, Mode::C256),
    (80, 24, Mode::Rgb),
    (120, 40, Mode::Rgb),
];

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
    /// The 256-colour tier, so a background fill the 16-colour tier cannot show is drawn and pinned.
    C256,
    /// The truecolor tier, so a 24-bit background fill is drawn and pinned.
    Rgb,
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
            Mode::C256 => "c256",
            Mode::Rgb => "rgb",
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
            Mode::C256 => Options {
                tier: Tier::C256,
                ..Options::default()
            },
            Mode::Rgb => Options {
                tier: Tier::Rgb,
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
        (120, 40, Mode::Mono),
        (120, 40, Mode::Ascii),
    ]
}

/// Every size from one cell to the largest the too-small test sweeps, so the resize line and the
/// floor are pinned at every shape an operator can shrink the terminal to.
fn small_sizes() -> Vec<(u16, u16, Mode)> {
    (1..=40u16)
        .flat_map(|cols| (1..=10u16).map(move |rows| (cols, rows, Mode::Color)))
        .collect()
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

/// The pane entries: every mockup heading the pane tests draw, then the palette over them, then
/// the list states the pane tests build inline.
fn lists_entries() -> Vec<Entry> {
    let mut headings = pane_support::PANE_FRAMES.to_vec();
    headings.push("Palette and help, filtered");
    let mut entries: Vec<Entry> = headings.into_iter().map(pane_entry).collect();
    entries.extend(state_entries());
    entries
}

/// The chat entries: every mockup heading the chat tests draw, then the states the chat tests build
/// inline.
fn chat_entries() -> Vec<Entry> {
    let mut entries: Vec<Entry> = chat_support::CHAT_FRAMES
        .to_vec()
        .into_iter()
        .map(chat_entry)
        .collect();
    entries.extend(chat_state_entries());
    entries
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

/// The recorded text of the key table: the preamble, then one line per row in the order the screen
/// reads the rows, so a row that moves or reorders fails even when its own fields stay the same.
fn key_table_text() -> String {
    let mut text = String::new();
    push(&mut text, PREAMBLE);
    for (index, row) in bots_tui::keys::rows().enumerate() {
        push(
            &mut text,
            &format!(
                "{index}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}",
                row.context, row.key, row.when, row.action, row.label, row.line, row.description
            ),
        );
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
        .draw(|frame| screens::draw(frame, &state, &mode.options()))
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

/// The state names a golden file records: every block header without its size and drawing mode.
fn recorded_states(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(header) = line.strip_prefix("=== ") else {
            continue;
        };
        // A header ends in the size and the mode, so the name is everything before the last two words.
        let Some(name) = header.rsplitn(3, ' ').nth(2) else {
            continue;
        };
        if !names.iter().any(|seen| seen == name) {
            names.push(name.to_string());
        }
    }
    names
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

    compare_or_write(file_name, &drawn);
}

/// Compares one recorded text against its golden file, or rewrites that file in write mode.
fn compare_or_write(file_name: &str, drawn: &str) {
    let path = Path::new(FOLDER).join(file_name);
    if matches!(std::env::var(WRITE).as_deref(), Ok("1")) {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).expect("the golden folder is writable");
        }
        std::fs::write(&path, drawn).expect("the golden file is writable");
        return;
    }

    let golden = match std::fs::read_to_string(&path) {
        Ok(golden) => golden,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            panic!("{} is missing\n{REWRITE_HINT}", path.display())
        }
        Err(error) => panic!("{} did not read: {error}", path.display()),
    };
    if let Some(index) = first_difference(&golden, drawn) {
        panic!("{}", difference(&path, &golden, drawn, index));
    }
}

// ───────────────────────────────────────────────────────────────────
// 6. STATE BUILDERS
// ───────────────────────────────────────────────────────────────────

// The pane tests build most of their list states inline. Each builder here copies the state's own
// lines from the test that draws it, so the golden records the state the test asserts over.

/// The activity fixture with an empty group inserted, which the pane leaves out of its rows.
fn activity_with_empty_group(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    let mut groups = pane_support::activity_fixture();
    groups.insert(
        1,
        ActivityGroup {
            id: "empty".to_string(),
            title: "Empty".to_string(),
            rows: Vec::new(),
        },
    );
    pane_support::land(&mut state, Payload::Activity(groups));
    state
}

/// The mockup activity frame with the mark one row down and the detail column following it.
fn activity_marked_down(cols: u16, rows: u16) -> State {
    let mut state = pane_support::frame_state("Shell, Activity tab, rows", cols, rows);
    update(&mut state, Msg::Key(Key::Down));
    state
}

/// One row of the large activity payload, named by its index.
fn budget_row(index: usize) -> ActivityRow {
    ActivityRow {
        bot_id: format!("b{index}"),
        identity: "x".to_string(),
        state: RunState::Done,
        at: pane_support::NOW.to_string(),
        actor: None,
        run_id: Some(format!("r{index}")),
        schedule: None,
        ..ActivityRow::default()
    }
}

/// One group of the large activity payload, holding a count of rows from a first index on.
fn budget_group(id: String, title: String, first: usize, count: usize) -> ActivityGroup {
    ActivityGroup {
        id,
        title,
        rows: (first..first + count).map(budget_row).collect(),
    }
}

/// The activity tab with two thousand rows in one group.
fn activity_one_group(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    let group = budget_group("done".to_string(), "Done".to_string(), 0, 2_000);
    pane_support::land(&mut state, Payload::Activity(vec![group]));
    state
}

/// The activity tab with two thousand rows over two hundred groups of ten.
fn activity_many_groups(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    let groups = (0..200)
        .map(|n| budget_group(format!("g{n}"), format!("g{n}"), n * 10, 10))
        .collect();
    pane_support::land(&mut state, Payload::Activity(groups));
    state
}

/// The chat tab with the transcript fixture landed for the bot the pane chose.
fn chat_transcript(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Chat);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    pane_support::land(&mut state, Payload::Chat(pane_support::chat_fixture()));
    state
}

/// A question of the given length, then the rocket, then a combining mark and a tail.
fn clip_question(asked: usize) -> String {
    let mut text = "a".repeat(asked);
    text.push('\u{1f680}');
    text.push('e');
    text.push('\u{301}');
    text.push_str("tail");
    text
}

/// The inbox tab holding one open item that asks this question and no other row.
fn clip_state(cols: u16, rows: u16, asked: &str) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Inbox);
    pane_support::land(
        &mut state,
        Payload::Inbox(vec![InboxItem {
            id: ItemId("i1".to_string()),
            bot_id: "hello".to_string(),
            question: asked.to_string(),
            state: ItemState::Open,
            at: pane_support::NOW.to_string(),
            expires_at: pane_support::NOW.to_string(),
            ..InboxItem::default()
        }]),
    );
    state
}

/// One activity group whose two rows name the bot ids a filter has to tell apart.
fn filter_rows() -> Vec<ActivityGroup> {
    vec![ActivityGroup {
        id: "today".to_string(),
        title: "Today".to_string(),
        rows: vec![
            ActivityRow {
                bot_id: "pb-alpha".to_string(),
                identity: "skilled-scratch/pb-alpha".to_string(),
                at: pane_support::NOW.to_string(),
                run_id: Some("20261125T211404Z-aaaa1111".to_string()),
                ..ActivityRow::default()
            },
            ActivityRow {
                bot_id: "digest".to_string(),
                identity: "skilled-scratch/digest".to_string(),
                at: pane_support::NOW.to_string(),
                run_id: Some("20261125T211404Z-bbbb2222".to_string()),
                ..ActivityRow::default()
            },
        ],
    }]
}

/// Opens the command menu, types the whole command line and runs it with Enter.
fn run_command(state: &mut State, line: &str) {
    pane_support::press(state, Key::Ctrl('p'));
    for c in line.chars() {
        pane_support::press(state, Key::Char(c));
    }
    pane_support::press(state, Key::Enter);
}

/// The activity tab with the two-row group landed and every command line run over it.
fn filtered_activity(cols: u16, rows: u16, lines: &[&str]) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    pane_support::land(&mut state, Payload::Activity(filter_rows()));
    for line in lines {
        run_command(&mut state, line);
    }
    state
}

/// A state on one tab whose status read landed and names no bot.
fn first_run_state(cols: u16, rows: u16, tab: Tab) -> State {
    let mut state = State {
        size: Size { cols, rows },
        now: pane_support::now(),
        active_tab: tab,
        ..State::default()
    };
    pane_support::land(&mut state, Payload::Status(StatusPayload::default()));
    state
}

/// The activity tab with a bot listed, so the check page never draws.
fn repository_with_a_bot(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    pane_support::land(
        &mut state,
        Payload::Activity(pane_support::activity_fixture()),
    );
    state
}

/// The check page over a repository whose index names the time it was built.
fn index_built(cols: u16, rows: u16) -> State {
    let mut state = first_run_state(cols, rows, Tab::Activity);
    pane_support::land(
        &mut state,
        Payload::Status(StatusPayload {
            built_at: Some("2026-11-25T21:13:52.000Z".to_string()),
            ..StatusPayload::default()
        }),
    );
    state
}

/// The activity tab before any status read has landed, where no check page draws.
fn no_status_read(cols: u16, rows: u16) -> State {
    State {
        size: Size { cols, rows },
        now: pane_support::now(),
        active_tab: Tab::Activity,
        ..State::default()
    }
}

/// The mockup inbox frame with the mark moved onto the expired row.
fn inbox_expired_selected(cols: u16, rows: u16) -> State {
    let heading = "Shell, Inbox tab, open and expired items";
    let mut state = pane_support::frame_state(heading, cols, rows);
    update(&mut state, Msg::Key(Key::Down));
    update(&mut state, Msg::Key(Key::Down));
    state
}

/// The mockup answered-row frame, its first item answered once.
fn inbox_answered(cols: u16, rows: u16) -> State {
    pane_support::frame_state("Inbox, answered row", cols, rows)
}

/// The inbox tab with one open item whose state word this build does not know.
fn inbox_unknown_state(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Inbox);
    pane_support::land(
        &mut state,
        Payload::Inbox(vec![InboxItem {
            id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
            bot_id: "hello".to_string(),
            question: "What now?".to_string(),
            state: ItemState::from_raw("some-new-state"),
            at: pane_support::NOW.to_string(),
            expires_at: pane_support::NOW.to_string(),
            ..InboxItem::default()
        }]),
    );
    state
}

/// One group per state word, each holding one row, so every marker lands on its own line.
fn marker_groups(raws: &[&str]) -> Vec<ActivityGroup> {
    raws.iter()
        .enumerate()
        .map(|(i, raw)| ActivityGroup {
            id: format!("g{i}"),
            title: format!("Group {i}"),
            rows: vec![ActivityRow {
                bot_id: format!("b{i}"),
                identity: "x".to_string(),
                state: RunState::from_raw(raw),
                at: pane_support::NOW.to_string(),
                ..ActivityRow::default()
            }],
        })
        .collect()
}

/// The activity tab with one single-row group per state word named.
fn marked_activity(cols: u16, rows: u16, raws: &[&str]) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    pane_support::land(&mut state, Payload::Activity(marker_groups(raws)));
    state
}

/// The activity fixture with its working row moved into the done group and that group gone.
fn moved_activity() -> Vec<ActivityGroup> {
    let mut kept = Vec::new();
    let mut moved = None;
    for mut group in pane_support::activity_fixture() {
        if group.id == "working" {
            moved = group.rows.pop();
        } else {
            kept.push(group);
        }
    }
    let mut row = moved.expect("the fixture holds a working row");
    row.state = RunState::Done;
    let done = kept
        .iter_mut()
        .find(|group| group.id == "done")
        .expect("the fixture holds a done group");
    done.rows.insert(0, row);
    kept
}

/// The activity tab with the marked run's row moved into another group.
fn activity_reordered(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    pane_support::land(
        &mut state,
        Payload::Activity(pane_support::activity_fixture()),
    );
    update(&mut state, Msg::Key(Key::Down));
    update(&mut state, Msg::Key(Key::Down));
    pane_support::land(&mut state, Payload::Activity(moved_activity()));
    state
}

/// The first fixture routine on its own, so a count of one is drawn.
fn first_routine() -> Vec<Routine> {
    let mut routines = pane_support::routines_fixture();
    routines.truncate(1);
    routines
}

/// One routine whose only start carries an expression and no summary, and which never ends.
fn expression_routine() -> Routine {
    Routine {
        bot_id: BotId("nightly-report".to_string()),
        what: "the nightly report".to_string(),
        starts: vec![Start {
            kind: "cron".to_string(),
            expression: Some("0 2 * * *".to_string()),
            ..Start::default()
        }],
        does: "act".to_string(),
        until: None,
        failure_streak: 1,
        switch: "enabled".to_string(),
        ..Routine::default()
    }
}

/// One routine that no start triggers.
fn startless_routine() -> Routine {
    Routine {
        bot_id: BotId("digest".to_string()),
        what: "the morning digest".to_string(),
        does: "tell".to_string(),
        switch: "enabled".to_string(),
        ..Routine::default()
    }
}

/// One routine whose only start is an event, so it carries no next fire.
fn event_routine() -> Routine {
    Routine {
        bot_id: BotId("ticket-triage".to_string()),
        what: "the ticket triage".to_string(),
        starts: vec![Start {
            kind: "event".to_string(),
            summary: Some("on clickup taskCreated".to_string()),
            ..Start::default()
        }],
        does: "tell".to_string(),
        switch: "enabled".to_string(),
        next_fire_at: None,
        last_run: Some(LastRun {
            run_id: "20261130T120000Z-triage".into(),
            at: "2026-11-30T12:00:00.000Z".into(),
            outcome: "completed".into(),
            ..LastRun::default()
        }),
        ..Routine::default()
    }
}

/// The routines tab with these routines landed in the payload's order.
fn routines_state(cols: u16, rows: u16, routines: Vec<Routine>) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Routines);
    pane_support::land(&mut state, Payload::Routines(routines));
    state
}

/// One activity group whose title and row carry control characters.
fn evil_activity() -> Vec<ActivityGroup> {
    vec![ActivityGroup {
        id: "done".to_string(),
        title: "Done\u{7}".to_string(),
        rows: vec![ActivityRow {
            bot_id: "evil\u{1b}[2J".to_string(),
            identity: "x\u{0}y".to_string(),
            state: RunState::Done,
            at: pane_support::NOW.to_string(),
            actor: Some("a\u{9b}b".to_string()),
            run_id: Some("r1".to_string()),
            ..ActivityRow::default()
        }],
    }]
}

/// One open inbox item whose bot id and question carry control characters.
fn evil_inbox() -> Vec<InboxItem> {
    vec![InboxItem {
        id: ItemId("i1".to_string()),
        bot_id: "evil\u{1b}[2J".to_string(),
        question: "Ship\u{0}it\u{7f}now\u{9b}\u{202e}".to_string(),
        state: ItemState::Open,
        at: pane_support::NOW.to_string(),
        expires_at: pane_support::NOW.to_string(),
        ..InboxItem::default()
    }]
}

/// The activity tab with a group whose title and row carry control characters.
fn activity_with_controls(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    pane_support::land(&mut state, Payload::Activity(evil_activity()));
    state
}

/// The inbox tab with an item whose bot id and question carry control characters.
fn inbox_with_controls(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Inbox);
    pane_support::land(&mut state, Payload::Inbox(evil_inbox()));
    state
}

/// The activity tab with the fixture landed and the next read failed, so the rows stay and age.
fn activity_gone_stale(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    pane_support::land(
        &mut state,
        Payload::Activity(pane_support::activity_fixture()),
    );
    state.now = pane_support::now() + 150_000;
    pane_support::fail(&mut state, Surface::Activity);
    state
}

/// The inbox tab with the fixture landed and the next read failed, so the items stay and age.
fn inbox_gone_stale(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Inbox);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    state.now = pane_support::now() + 150_000;
    pane_support::fail(&mut state, Surface::Inbox);
    state
}

/// One open inbox item that carries a standing grant.
fn granted_item() -> InboxItem {
    InboxItem {
        id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
        bot_id: "hello".to_string(),
        question: "Ship the release?".to_string(),
        state: ItemState::Open,
        at: pane_support::NOW.to_string(),
        expires_at: pane_support::NOW.to_string(),
        grants: Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        }),
        ..InboxItem::default()
    }
}

/// The inbox tab at a wide body with one item whose detail column names its grant.
fn inbox_granted(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Inbox);
    pane_support::land(&mut state, Payload::Inbox(vec![granted_item()]));
    state
}

/// The same item with no grant, so its detail column draws no grant line.
fn inbox_ungranted(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Inbox);
    pane_support::land(
        &mut state,
        Payload::Inbox(vec![InboxItem {
            grants: None,
            ..granted_item()
        }]),
    );
    state
}

/// The activity tab with both fixtures landed.
fn sweep_activity(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    pane_support::land(
        &mut state,
        Payload::Activity(pane_support::activity_fixture()),
    );
    state
}

/// The inbox tab with its fixture landed.
fn sweep_inbox(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Inbox);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    state
}

/// The routines tab with both fixtures landed.
fn sweep_routines(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Routines);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    pane_support::land(
        &mut state,
        Payload::Routines(pane_support::routines_fixture()),
    );
    state
}

/// The chat tab showing a message that is not ascii, the bytes a payload may always carry.
fn sweep_chat(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Chat);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    pane_support::land(&mut state, Payload::Chat(pane_support::chat_fixture()));
    state.chat.rows.messages[0].text = "caf\u{e9} \u{1f680}".to_string();
    state
}

/// The same transcript with a draft of the same bytes in the composer.
fn sweep_chat_typing(cols: u16, rows: u16) -> State {
    let mut state = sweep_chat(cols, rows);
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "caf\u{e9} \u{1f680}".to_string();
    state
}

/// The activity tab with the command menu open over its rows.
fn sweep_palette(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    pane_support::land(
        &mut state,
        Payload::Activity(pane_support::activity_fixture()),
    );
    state.palette = Some(Palette::default());
    state
}

/// The inbox tab with the approval prompt open on its first item.
fn sweep_prompt(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Inbox);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    let item = pane_support::inbox_fixture()
        .into_iter()
        .next()
        .expect("the inbox fixture holds an item");
    state.overlay = Some(Overlay {
        item_id: item.id.clone(),
        options: item.options.clone(),
        item,
        phase: Phase::Idle,
        buffer: String::new(),
        caret: 0,
        rerun: None,
    });
    state
}

/// The activity tab with its status read failed, so the header row carries the flag.
fn failed_status(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Activity);
    pane_support::fail(&mut state, Surface::Status);
    state
}

/// The chat state the composer draws: a chosen bot, its transcript and a typed line.
fn composer_state(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Chat);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    pane_support::land(&mut state, Payload::Chat(pane_support::chat_fixture()));
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "zq7".to_string();
    state
}

/// The chat tab before any typing, on a body of one row the composer fills alone.
fn one_row_chat(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Chat);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    state.chat_view.bot = Some(BotId("hello".to_string()));
    pane_support::land(&mut state, Payload::Chat(pane_support::chat_fixture()));
    state
}

/// The same one-row body after the conversation read failed, so the composer row names an age.
fn one_row_chat_stale(cols: u16, rows: u16) -> State {
    let mut state = one_row_chat(cols, rows);
    pane_support::land_stale(&mut state, Payload::Chat(pane_support::chat_fixture()));
    state
}

// The chat tests build their states inline as well. The helpers and builders below copy those
// lines, so each frame records the state the test asserts over, including the key presses the test
// reduces through `update` to reach it.

/// A status payload listing one bot row per id, in the order given.
fn status_listing(bots: &[&str]) -> StatusPayload {
    StatusPayload {
        rows: bots
            .iter()
            .map(|bot_id| StatusRow {
                kind: "bot".to_string(),
                bot_id: (*bot_id).to_string(),
                ..StatusRow::default()
            })
            .collect(),
        ..StatusPayload::default()
    }
}

/// A state on the chat tab with no bot chosen, so the picker opens on the first listed bot.
fn chat_three_bots(cols: u16, rows: u16) -> State {
    let mut state = State {
        size: Size { cols, rows },
        now: chat_support::now(),
        active_tab: Tab::Chat,
        ..State::default()
    };
    chat_support::land(
        &mut state,
        Surface::Status,
        Payload::Status(status_listing(&["alpha", "charlie", "delta"])),
    );
    state
}

/// The chat tab with the transcript fixture landed and an empty draft being typed.
fn chat_empty_draft(cols: u16, rows: u16) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = String::new();
    state
}

/// The same empty draft after one typed character, which takes the hint away.
fn chat_one_character(cols: u16, rows: u16) -> State {
    let mut state = chat_empty_draft(cols, rows);
    update(&mut state, Msg::Key(Key::Char('x')));
    state
}

/// The same transcript with an empty draft and a send in flight, so the hint stays away.
fn chat_sending_empty_draft(cols: u16, rows: u16) -> State {
    let mut state = chat_empty_draft(cols, rows);
    state.chat_view.sending = Some(ChatSending {
        bot: chat_support::hello(),
        text: "is the release ready?".to_string(),
        removed: 0,
        started_at: chat_support::now(),
    });
    state
}

/// The chat tab on a twelve-bot index with the picker open on its last bot.
fn chat_twelve_bot_picker(cols: u16, rows: u16) -> State {
    let mut state = State {
        size: Size { cols, rows },
        now: chat_support::now(),
        active_tab: Tab::Chat,
        ..State::default()
    };
    let bots: Vec<String> = (1..=12).map(|n| format!("bot{n:02}")).collect();
    let listed: Vec<&str> = bots.iter().map(String::as_str).collect();
    chat_support::land(
        &mut state,
        Surface::Status,
        Payload::Status(status_listing(&listed)),
    );
    update(&mut state, Msg::Key(Key::Char('b')));
    for _ in 0..11 {
        update(&mut state, Msg::Key(Key::Down));
    }
    state
}

/// The transcript fixture with zq7 in the composer, so the caret sits after it.
fn chat_typing_zq7(cols: u16, rows: u16) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "zq7".to_string();
    state.chat_view.caret = state.chat_view.draft.chars().count();
    state
}

/// The transcript fixture with hi in the composer, which is where the cursor test starts.
fn chat_typing_hi(cols: u16, rows: u16) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land_chat(&mut state, "chat-transcript.json");
    state.chat_view.mode = ChatMode::Typing;
    state.chat_view.draft = "hi".to_string();
    state.chat_view.caret = state.chat_view.draft.chars().count();
    state
}

/// The same draft after Esc, which leaves typing and keeps the line.
fn chat_typing_left(cols: u16, rows: u16) -> State {
    let mut state = chat_typing_hi(cols, rows);
    update(&mut state, Msg::Key(Key::Esc));
    state
}

/// The same draft being typed under an open palette, where the cursor is hidden.
fn chat_typing_under_palette(cols: u16, rows: u16) -> State {
    let mut state = chat_typing_left(cols, rows);
    state.chat_view.mode = ChatMode::Typing;
    state.palette = Some(Palette::default());
    state
}

/// The same draft being typed on the activity tab, where the chat composer is not drawn.
fn chat_typing_on_another_tab(cols: u16, rows: u16) -> State {
    let mut state = chat_typing_left(cols, rows);
    state.chat_view.mode = ChatMode::Typing;
    state.active_tab = Tab::Activity;
    state
}

/// A chat tab state whose status lists the bots digest and hello, with no bot chosen.
fn two_bot_state(cols: u16, rows: u16) -> State {
    let mut state = State {
        size: Size { cols, rows },
        now: chat_support::now(),
        active_tab: Tab::Chat,
        ..State::default()
    };
    chat_support::land(
        &mut state,
        Surface::Status,
        Payload::Status(status_listing(&["digest", "hello"])),
    );
    state
}

/// One conversation of the last list read, with its name and the time it was last written to.
fn conversation(name: &str, at: &str) -> ConversationSummary {
    ConversationSummary {
        conversation_id: name.to_string(),
        last_message_at: at.to_string(),
        ..ConversationSummary::default()
    }
}

/// Lands one bot's conversation list as that bot's newest good read, as the worker's reply does.
fn land_conversations(state: &mut State, bot: &BotId, conversations: Vec<ConversationSummary>) {
    update(
        state,
        Msg::ConversationsListed {
            bot: bot.clone(),
            outcome: Ok(Read {
                payload: Payload::Conversations(conversations),
                warning: None,
            }),
        },
    );
}

/// The chat tab on the two-bot index with the picker open under the hello bot's conversations.
fn chat_picker_conversations(cols: u16, rows: u16) -> State {
    let mut state = two_bot_state(cols, rows);
    state.chat_view.bot = Some(chat_support::hello());
    update(&mut state, Msg::Key(Key::Char('b')));
    land_conversations(
        &mut state,
        &chat_support::hello(),
        vec![
            conversation("standup", "2026-11-25T21:10:00.000Z"),
            conversation("hello", "2026-11-25T21:04:00.000Z"),
        ],
    );
    state
}

/// The same picker over an empty conversation list, where the bot rows draw alone.
fn chat_picker_empty_list(cols: u16, rows: u16) -> State {
    let mut state = two_bot_state(cols, rows);
    state.chat_view.bot = Some(chat_support::hello());
    update(&mut state, Msg::Key(Key::Char('b')));
    land_conversations(&mut state, &chat_support::hello(), Vec::new());
    state
}

/// The picker on the hello bot's own row after Up left the conversation row above it.
fn chat_picker_on_bot_row(cols: u16, rows: u16) -> State {
    let mut state = two_bot_state(cols, rows);
    state.chat_view.bot = Some(chat_support::hello());
    state.chat_view.conversation = Some("standup".to_string());
    land_conversations(
        &mut state,
        &chat_support::hello(),
        vec![conversation("standup", "2026-11-25T21:10:00.000Z")],
    );
    update(&mut state, Msg::Key(Key::Char('b')));
    update(&mut state, Msg::Key(Key::Up));
    state
}

/// A state at one size on the chat tab with the transcript fixture landed.
fn chat_state(cols: u16, rows: u16) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land_chat(&mut state, "chat-transcript.json");
    state
}

/// The chat the mockups draw at their main size: a send at work under the transcript, the next
/// line typed in the input and the checkout on `main`, so the frame shows every part the chat
/// draws at once.
fn mockup_main_chat(cols: u16, rows: u16) -> State {
    let mut state = chat_support::frame_state("Chat, sending", cols, rows);
    state.chat_view.draft = "and which of those threads block the release?".to_string();
    state.chat_view.caret = state.chat_view.draft.chars().count();
    state.branch = Some("main".to_string());
    state
}

/// The chat the mockups draw for a refused send: the operator typed a line and sent it, the CLI
/// refused it, and the text came back into the input while its failed turn stands at the foot of
/// the transcript. The state is reached through the reducer, as the operator would reach it.
fn mockup_refused_send(cols: u16, rows: u16) -> State {
    let mut state = chat_support::frame_state("Chat, loaded", cols, rows);
    state.branch = Some("main".to_string());
    let text = "@digest summarize the open review threads";
    update(&mut state, Msg::Key(Key::Enter));
    for c in text.chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    update(&mut state, Msg::Key(Key::Enter));
    update(
        &mut state,
        Msg::ChatSent {
            bot: BotId("hello".to_string()),
            conversation: None,
            text: text.to_string(),
            outcome: Err(ChatError {
                kind: FailKind::Exit(4),
                line: "Not sent: the bots listener is not running".to_string(),
            }),
        },
    );
    state
}

/// The transcript fixture read in the full-screen viewer `Ctrl+O` opens.
fn chat_viewer(cols: u16, rows: u16) -> State {
    let mut state = chat_state(cols, rows);
    pane_support::press(&mut state, Key::Ctrl('o'));
    assert!(state.viewer.is_some(), "Ctrl+O opened no viewer");
    state
}

/// A reply drawn as markdown: a heading, a list with bold and italic, a highlighted rust block,
/// a diff block and inline code.
fn chat_rendered_reply(cols: u16, rows: u16) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land(
        &mut state,
        Surface::Chat,
        Payload::Chat(transcript_of(&[
            (Role::Human, "what is the **plan**?"),
            (
                Role::Bot,
                "# The plan\n- **first** step\n- second *step*\n```rust\nfn main() {\n    let s = \"hi\"; // greet\n}\n```\n```diff\n-old\n+new\n```\nDone with `ci.yml`.",
            ),
        ])),
    );
    state
}

/// The transcript fixture with the theme list open and the cursor moved to preview Light.
fn chat_theme_list_on_light(cols: u16, rows: u16) -> State {
    let mut state = chat_state(cols, rows);
    update(&mut state, Msg::Key(Key::Alt('t')));
    update(&mut state, Msg::Key(Key::Down));
    update(&mut state, Msg::Key(Key::Down));
    state
}

/// The transcript fixture with this line typed at the composer, so the caret ends past it.
fn typing_state(cols: u16, rows: u16, text: &str) -> State {
    let mut state = chat_state(cols, rows);
    state.chat_view.mode = ChatMode::Typing;
    for c in text.chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    state
}

/// The transcript fixture after a short line was sent and three ticks counted under it.
fn chat_after_a_send(cols: u16, rows: u16) -> State {
    let mut state = chat_state(cols, rows);
    let started = state.now;
    state.chat_view.mode = ChatMode::Typing;
    for c in "ping".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    update(&mut state, Msg::Key(Key::Enter));
    for step in 1..=3 {
        update(
            &mut state,
            Msg::Tick {
                now: started + step * 1_000,
            },
        );
    }
    state
}

/// A transcript of ten messages, alternating human and bot, each with its own short text.
fn ten_messages() -> Transcript {
    let messages = (1..=10)
        .map(|index| Message {
            id: format!("m{index}"),
            bot_id: chat_support::HELLO.to_string(),
            role: if index % 2 == 1 {
                Role::Human
            } else {
                Role::Bot
            },
            text: format!("msg-{index:02}"),
            at: chat_support::NOW.to_string(),
            run_id: None,
            by: if index % 2 == 1 {
                "ada".to_string()
            } else {
                "bot".to_string()
            },
        })
        .collect();
    Transcript {
        version: 1,
        conversation_id: chat_support::HELLO.to_string(),
        messages,
    }
}

/// A conversation of the given messages, in file order, so a test reads the history it sets.
fn transcript_of(messages: &[(Role, &str)]) -> Transcript {
    Transcript {
        version: 1,
        conversation_id: chat_support::HELLO.to_string(),
        messages: messages
            .iter()
            .enumerate()
            .map(|(index, (role, text))| Message {
                id: format!("m{index}"),
                bot_id: chat_support::HELLO.to_string(),
                role: role.clone(),
                text: (*text).to_string(),
                at: chat_support::NOW.to_string(),
                run_id: None,
                by: if *role == Role::Human {
                    "ada".to_string()
                } else {
                    "bot".to_string()
                },
            })
            .collect(),
    }
}

/// The chat tab with ten numbered messages landed, alternating human and bot.
fn ten_message_chat(cols: u16, rows: u16) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land(&mut state, Surface::Chat, Payload::Chat(ten_messages()));
    state
}

/// The chat tab with the three-message conversation a fresh history is filled from.
fn three_line_chat(cols: u16, rows: u16) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land(
        &mut state,
        Surface::Chat,
        Payload::Chat(transcript_of(&[
            (Role::Human, "first line"),
            (Role::Bot, "reply"),
            (Role::Human, "second line"),
        ])),
    );
    state
}

/// The same conversation after a fourth human line landed.
fn four_line_chat(cols: u16, rows: u16) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land(
        &mut state,
        Surface::Chat,
        Payload::Chat(transcript_of(&[
            (Role::Human, "first line"),
            (Role::Bot, "reply"),
            (Role::Human, "second line"),
            (Role::Human, "third line"),
        ])),
    );
    state
}

/// A four-message conversation that fits its window whole, so no row counts what is above it.
fn fitting_chat(cols: u16, rows: u16) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land(
        &mut state,
        Surface::Chat,
        Payload::Chat(transcript_of(&[
            (Role::Human, "first line"),
            (Role::Bot, "reply"),
            (Role::Human, "second line"),
            (Role::Bot, "second reply"),
        ])),
    );
    state
}

/// A draft of exactly `len` characters: `first`, numbered words and `last`, one space between.
fn draft_of(len: usize, first: &str, last: &str) -> String {
    let mut words: Vec<String> = vec![first.to_string()];
    let mut index = 0;
    loop {
        let mut candidate = words.clone();
        candidate.push(format!("w{index:04}"));
        candidate.push(last.to_string());
        let width: usize = candidate.iter().map(String::len).sum::<usize>() + candidate.len() - 1;
        if width > len {
            break;
        }
        words.push(format!("w{index:04}"));
        index += 1;
        if width == len {
            break;
        }
    }
    words.push(last.to_string());
    let mut draft = words.join(" ");
    if draft.len() < len {
        // The numbered words leave a remainder, so the last of them grows to the exact length.
        let grow = len - draft.len();
        let at = words.len().saturating_sub(2);
        words[at].push_str(&"z".repeat(grow));
        draft = words.join(" ");
    }
    assert_eq!(draft.len(), len, "{draft:?}");
    draft
}

/// The alternate human and bot messages the window sweep builds, numbered from one.
fn numbered_messages(count: usize) -> Vec<(Role, String)> {
    (1..=count)
        .map(|index| {
            let role = if index % 2 == 1 {
                Role::Human
            } else {
                Role::Bot
            };
            (role, format!("msg-{index:02}"))
        })
        .collect()
}

/// The chat tab with this many numbered messages landed.
fn numbered_chat(cols: u16, rows: u16, count: usize) -> State {
    let messages = numbered_messages(count);
    let pairs: Vec<(Role, &str)> = messages
        .iter()
        .map(|(role, text)| (role.clone(), text.as_str()))
        .collect();
    let mut state = chat_support::base(cols, rows);
    chat_support::land(
        &mut state,
        Surface::Chat,
        Payload::Chat(transcript_of(&pairs)),
    );
    state
}

/// The chat tab with three messages, the middle one long enough to wrap over the window.
fn long_message_chat(cols: u16, rows: u16) -> State {
    let long = draft_of(200, "alphaword", "omegaword");
    let mut state = chat_support::base(cols, rows);
    chat_support::land(
        &mut state,
        Surface::Chat,
        Payload::Chat(transcript_of(&[
            (Role::Human, "msg-01"),
            (Role::Bot, long.as_str()),
            (Role::Human, "msg-03"),
        ])),
    );
    state
}

// The shell render tests and the view's own unit tests build their states inline as well. The
// helpers and builders below copy those lines, so each frame records the state its test asserts
// over. A test that draws one part alone is recorded here as the whole frame of that state, which
// is how the tab bar and the banner row land in a file the shell draws.

/// The instant a test names, parsed so a bad literal fails loudly.
fn at(text: &str) -> i64 {
    parse_utc(text).expect("the instant parses")
}

/// A status payload with this many bot rows and one needs-you row.
fn bots(n: usize) -> StatusPayload {
    let mut rows: Vec<StatusRow> = (0..n)
        .map(|_| StatusRow {
            kind: "bot".to_string(),
            ..StatusRow::default()
        })
        .collect();
    rows.push(StatusRow {
        kind: "needs-you".to_string(),
        ..StatusRow::default()
    });
    StatusPayload {
        updated_at: Some("2026-11-25T21:13:52.000Z".to_string()),
        stale: false,
        rows,
        ..StatusPayload::default()
    }
}

/// A state that has seen one resize, with a status read that landed twelve seconds ago.
fn shell(cols: u16, rows: u16) -> State {
    let now = at("2026-11-25T21:14:04.000Z");
    State {
        size: Size { cols, rows },
        now,
        active_tab: Tab::Activity,
        status: Remote {
            rows: bots(4),
            last_ok_at: Some(now),
            ..Remote::default()
        },
        inbox: Remote {
            last_ok_at: Some(now),
            ..Remote::default()
        },
        ..State::default()
    }
}

/// The shell on the Chat tab with no bot chosen, so the pane draws its own empty form.
fn shell_on_chat(cols: u16, rows: u16) -> State {
    State {
        active_tab: Tab::Chat,
        ..shell(cols, rows)
    }
}

/// The shell on the Inbox tab, where the open key and the list keys are bound.
fn shell_on_inbox(cols: u16, rows: u16) -> State {
    State {
        active_tab: Tab::Inbox,
        ..shell(cols, rows)
    }
}

/// The Chat tab with the `hello` bot chosen, which both footer lines name.
fn chat_with_bot(cols: u16, rows: u16) -> State {
    let mut state = shell_on_chat(cols, rows);
    state.chat_view.bot = Some(BotId("hello".to_string()));
    state
}

/// The same tab in typing mode, where the footer trades the tab keys for the draft keys.
fn chat_typing(cols: u16, rows: u16) -> State {
    let mut state = chat_with_bot(cols, rows);
    state.chat_view.mode = ChatMode::Typing;
    state
}

/// The same tab with the picker open, where the footer holds the three picker keys alone.
fn chat_picking(cols: u16, rows: u16) -> State {
    let mut state = chat_with_bot(cols, rows);
    state.chat_view.mode = ChatMode::Picking;
    state
}

/// A send in flight fourteen seconds in, whose run reached the tool step, so the working line names
/// the step beside the seconds and the stop key.
fn chat_sending_at_a_step(cols: u16, rows: u16) -> State {
    let mut state = chat_sending_empty_draft(cols, rows);
    if let Some(sending) = state.chat_view.sending.as_mut() {
        sending.started_at = state.now - 14_000;
    }
    state.chat_view.send_step = Some("using a tool".to_string());
    state
}

/// The transcript with its last reply the one a run the operator stopped appends, which draws as
/// stopped by you behind the stopped mark rather than as a failure.
fn chat_stopped_by_you(cols: u16, rows: u16) -> State {
    let mut state = chat_empty_draft(cols, rows);
    if let Some(last) = state
        .chat
        .rows
        .messages
        .iter_mut()
        .rfind(|message| message.role == Role::Bot)
    {
        last.text = "failed: stopped-by-operator".to_string();
    }
    state
}

/// The same tab with a line in flight, where the footer drops the send key until the send lands.
fn chat_sending(cols: u16, rows: u16) -> State {
    let mut state = chat_typing(cols, rows);
    state.chat_view.sending = Some(ChatSending {
        bot: BotId("hello".to_string()),
        text: "hi".to_string(),
        removed: 0,
        started_at: state.now,
    });
    state
}

/// The shell with the approval prompt open on an item whose choices and phase the caller names.
fn prompt_state(cols: u16, rows: u16, options: Vec<String>, phase: Phase) -> State {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(cols, rows)
    };
    state.overlay = Some(Overlay {
        item_id: ItemId("x".to_string()),
        options,
        item: InboxItem::default(),
        phase,
        buffer: String::new(),
        caret: 0,
        rerun: None,
    });
    state
}

/// The shell at a size below the floor, where the resize line is the only row the frame draws.
fn below_the_floor(cols: u16, rows: u16) -> State {
    let mut state = shell(80, 24);
    state.size = Size { cols, rows };
    state
}

/// The shell with three bots landed, so the header counts the bot rows and not the needs-you row.
fn header_three_bots(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    state.status.rows = bots(3);
    state
}

/// The shell with three bots behind a stale index, so the header draws the age twice.
fn header_stale_index(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    state.status.rows = bots(3);
    state.status.rows.stale = true;
    state.now = at("2026-11-25T21:15:52.000Z");
    state
}

/// The shell with one listener up and three down, so the header names each channel that is down.
fn header_listener_down(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    state.status.rows.listeners = vec![
        ListenerRow {
            identity: "skilled-scratch/hello".to_string(),
            channel: "telegram".to_string(),
            state: "up".to_string(),
            since: Some("2026-11-25T08:00:00.000Z".to_string()),
        },
        ListenerRow {
            identity: "skilled-scratch/hello".to_string(),
            channel: "slack".to_string(),
            state: "down".to_string(),
            since: None,
        },
        ListenerRow {
            identity: "skilled-scratch/hello".to_string(),
            channel: "signal".to_string(),
            state: "down".to_string(),
            since: None,
        },
        ListenerRow {
            identity: "skilled-scratch/other".to_string(),
            channel: "telegram".to_string(),
            state: "down".to_string(),
            since: None,
        },
    ];
    state
}

/// The shell with a stale index over one down listener, where the stale label wins the row.
fn header_stale_over_a_listener(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    state.status.rows.listeners = vec![ListenerRow {
        identity: "skilled-scratch/hello".to_string(),
        channel: "slack".to_string(),
        state: "down".to_string(),
        since: None,
    }];
    state.status.rows.stale = true;
    state.now = at("2026-11-25T21:15:52.000Z");
    state
}

/// The shell with a landed count behind a failed status read, so the row keeps the count and flags
/// the failure beside it.
fn header_failed_status(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    state.status = Remote {
        generation: 1,
        ..Remote::default()
    };
    on_fetched(
        &mut state,
        Surface::Status,
        1,
        Ok(Read {
            payload: Payload::Status(bots(3)),
            warning: None,
        }),
    );
    state.status.generation = 2;
    on_fetched(
        &mut state,
        Surface::Status,
        2,
        Err(ReadError {
            kind: FailKind::Exit(1),
            line: "bots: index locked".to_string(),
        }),
    );
    state
}

/// The shell with a two-line failure recorded, so the status row has to keep the first line alone.
fn status_row_first_line(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    state.last_error = Some(StatusLine {
        source: Source::Read(Surface::Inbox),
        text: "bots: index locked\nsecond line".to_string(),
    });
    state
}

/// The shell with a failure carrying an escape sequence, which the status row has to replace.
fn status_row_controls(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    state.last_error = Some(StatusLine {
        source: Source::Read(Surface::Inbox),
        text: "bots: bad\u{1b}[2Jvalue".to_string(),
    });
    state
}

/// The shell with two working rows behind a read thirty-eight seconds old, so the status row
/// counts them and names the age of the read it came from. Each working row carries the dispatch
/// instant the runtime sends, so the rows draw how long their runs have worked.
fn status_row_working(cols: u16, rows: u16) -> State {
    let read_at = at("2026-11-25T21:14:04.000Z");
    let mut state = shell(cols, rows);
    state.now = read_at + 38_000;
    state.activity = Remote {
        rows: vec![ActivityGroup {
            id: "today".to_string(),
            title: "Today".to_string(),
            rows: vec![
                ActivityRow {
                    bot_id: "hello".to_string(),
                    state: RunState::Working,
                    at: "2026-11-25T21:11:04.000Z".to_string(),
                    ..ActivityRow::default()
                },
                ActivityRow {
                    bot_id: "digest".to_string(),
                    state: RunState::Working,
                    at: "2026-11-25T21:14:00.000Z".to_string(),
                    ..ActivityRow::default()
                },
                ActivityRow {
                    bot_id: "archive".to_string(),
                    state: RunState::Done,
                    ..ActivityRow::default()
                },
            ],
        }],
        last_ok_at: Some(read_at),
        ..Remote::default()
    };
    state
}

/// The same working count under a failed activity read, where the failure line takes the row.
fn status_row_failure_over_working(cols: u16, rows: u16) -> State {
    let mut state = status_row_working(cols, rows);
    state.last_error = Some(StatusLine {
        source: Source::Read(Surface::Activity),
        text: "bots: activity failed".to_string(),
    });
    state
}

/// One inbox item in the given state, for the banner's count.
fn banner_item(id: &str, state: ItemState) -> InboxItem {
    InboxItem {
        id: ItemId(id.to_string()),
        state,
        ..InboxItem::default()
    }
}

/// A state whose inbox read landed these items at the epoch, which is the banner test's fixture.
fn banner_state(cols: u16, rows: u16, items: Vec<InboxItem>) -> State {
    State {
        size: Size { cols, rows },
        inbox: Remote {
            rows: items,
            last_ok_at: Some(0),
            ..Remote::default()
        },
        ..State::default()
    }
}

/// One open item, so the banner counts one pending approval.
fn banner_one_open(cols: u16, rows: u16) -> State {
    banner_state(cols, rows, vec![banner_item("a", ItemState::Open)])
}

/// Two open items beside an expired one the count leaves out.
fn banner_two_open(cols: u16, rows: u16) -> State {
    banner_state(
        cols,
        rows,
        vec![
            banner_item("a", ItemState::Open),
            banner_item("b", ItemState::Open),
            banner_item("c", ItemState::Expired),
        ],
    )
}

/// The two open items with the first marked answered, so the count drops back to one.
fn banner_answered(cols: u16, rows: u16) -> State {
    State {
        answered: vec![AnsweredRow {
            id: ItemId("a".to_string()),
            outcome: Outcome::Approved,
            inbox_generation: 0,
        }],
        ..banner_two_open(cols, rows)
    }
}

/// A state that has seen one resize and landed no read, so every band draws its empty form.
fn sized(cols: u16, rows: u16) -> State {
    State {
        size: Size { cols, rows },
        ..State::default()
    }
}

/// The same empty state on the given tab, so the tab bar's one mark is what the tab adds.
fn tab_state(cols: u16, rows: u16, tab: Tab) -> State {
    State {
        active_tab: tab,
        ..sized(cols, rows)
    }
}

/// The state the theme test draws: a stale two-bot index and one failed status line, so every band
/// the shell owns is drawn and mono has something to strip.
fn stale_index_state(cols: u16, rows: u16) -> State {
    State {
        size: Size { cols, rows },
        active_tab: Tab::Activity,
        status: Remote {
            rows: StatusPayload {
                updated_at: Some("2026-11-25T21:13:52.000Z".to_string()),
                stale: true,
                rows: vec![
                    StatusRow {
                        kind: "bot".to_string(),
                        ..StatusRow::default()
                    },
                    StatusRow {
                        kind: "bot".to_string(),
                        ..StatusRow::default()
                    },
                ],
                ..StatusPayload::default()
            },
            ..Remote::default()
        },
        now: at("2026-11-25T21:15:52.000Z"),
        last_error: Some(StatusLine {
            source: Source::Read(Surface::Status),
            text: "bots: index locked".to_string(),
        }),
        ..State::default()
    }
}

// The answer panel, the command menu and the help panel draw over the body. The builders below copy
// the state lines of the tests that draw them, so each frame records the state its test asserts over.

/// The decision item the answer panel's tests open: one question and no options.
fn hello_item() -> InboxItem {
    InboxItem {
        id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
        bot_id: "hello".to_string(),
        question: "Ship the release?".to_string(),
        state: ItemState::Open,
        at: "2026-11-25T21:12:04.000Z".to_string(),
        expires_at: "2026-11-26T21:12:04.000Z".to_string(),
        options: Vec::new(),
        ..InboxItem::default()
    }
}

/// The choice item the answer panel's tests open: one question and two options.
fn digest_item() -> InboxItem {
    InboxItem {
        id: ItemId("20261125T210504Z-3f9d2b11".to_string()),
        bot_id: "digest".to_string(),
        question: "Which channel?".to_string(),
        state: ItemState::Open,
        at: "2026-11-25T21:05:04.000Z".to_string(),
        expires_at: "2026-11-26T21:05:04.000Z".to_string(),
        options: vec!["email".to_string(), "chat".to_string()],
        ..InboxItem::default()
    }
}

/// The decision item with the standing grant its prompt offers as a second row.
fn granted_hello_item() -> InboxItem {
    let mut item = hello_item();
    item.grants = Some(Grant {
        kind: "send".to_string(),
        rung: "kind".to_string(),
    });
    item
}

/// A state at the shot's size with this item open in this phase, the panel tests' own builder.
fn panel_state(item: InboxItem, phase: Phase, buffer: &str, cols: u16, rows: u16) -> State {
    State {
        size: Size { cols, rows },
        now: PANEL_NOW,
        active_tab: Tab::Inbox,
        overlay: Some(Overlay {
            item_id: item.id.clone(),
            options: item.options.clone(),
            item,
            phase,
            buffer: buffer.to_string(),
            caret: buffer.chars().count(),
            rerun: None,
        }),
        ..State::default()
    }
}

/// The same overlay on the shell the answer flow draws, with its status read landed.
fn flow_state(item: InboxItem, phase: Phase, buffer: &str, cols: u16, rows: u16) -> State {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(cols, rows)
    };
    state.overlay = Some(Overlay {
        item_id: item.id.clone(),
        options: item.options.clone(),
        item,
        phase,
        buffer: buffer.to_string(),
        caret: buffer.chars().count(),
        rerun: None,
    });
    state
}

/// The answer panel on a decision item, its shortcuts live.
fn panel_decision(cols: u16, rows: u16) -> State {
    panel_state(hello_item(), Phase::Idle, "", cols, rows)
}

/// The answer panel on a choice item, its options numbered.
fn panel_choice(cols: u16, rows: u16) -> State {
    panel_state(digest_item(), Phase::Idle, "", cols, rows)
}

/// The answer panel on a typed line, the caret after the whole of it.
fn panel_typing(cols: u16, rows: u16) -> State {
    panel_state(
        hello_item(),
        Phase::Typing,
        "ship it after the freeze",
        cols,
        rows,
    )
}

/// The answer panel while a send is in flight, every shortcut but close locked.
fn panel_sending(cols: u16, rows: u16) -> State {
    panel_state(hello_item(), Phase::Sending, "", cols, rows)
}

/// The answer panel after a refusal, the stderr line drawn under the panel.
fn panel_refused(cols: u16, rows: u16) -> State {
    let line = "bots: answer-not-approver";
    let mut state = panel_state(
        hello_item(),
        Phase::Refused(line.to_string()),
        "",
        cols,
        rows,
    );
    state.last_error = Some(StatusLine {
        source: Source::Answer,
        text: line.to_string(),
    });
    state
}

/// The answer panel on an item that is no longer open.
fn panel_gone(cols: u16, rows: u16) -> State {
    panel_state(hello_item(), Phase::Gone, "", cols, rows)
}

/// The answer panel on a decision item that carries a standing grant.
fn panel_grant(cols: u16, rows: u16) -> State {
    panel_state(granted_hello_item(), Phase::Idle, "", cols, rows)
}

/// The answer panel with the grant row's confirm line open.
fn panel_grant_confirm(cols: u16, rows: u16) -> State {
    let mut state = panel_state(granted_hello_item(), Phase::Idle, "", cols, rows);
    state.overlay_view.confirm = true;
    state
}

/// The answer panel on a question long enough to scroll, after one page down.
fn panel_scrolled(cols: u16, rows: u16) -> State {
    let words: Vec<String> = (0..58).map(|index| format!("word{index:02}")).collect();
    let mut item = hello_item();
    item.question = words.join(" ");
    item.options = (1..=12).map(|index| format!("option {index}")).collect();
    let mut state = panel_state(item, Phase::Idle, "", cols, rows);
    update(&mut state, Msg::Key(Key::PageDown));
    state
}

/// The answer panel the flow opens on a decision item.
fn flow_decision(cols: u16, rows: u16) -> State {
    flow_state(hello_item(), Phase::Idle, "", cols, rows)
}

/// The answer panel the flow opens on a choice item.
fn flow_choice(cols: u16, rows: u16) -> State {
    flow_state(digest_item(), Phase::Idle, "", cols, rows)
}

/// The answer panel after the flow typed three characters.
fn flow_typing(cols: u16, rows: u16) -> State {
    flow_state(hello_item(), Phase::Typing, "abc", cols, rows)
}

/// The answer panel while the flow's send is in flight.
fn flow_sending(cols: u16, rows: u16) -> State {
    flow_state(hello_item(), Phase::Sending, "", cols, rows)
}

/// The answer panel after the flow's write was refused.
fn flow_refused(cols: u16, rows: u16) -> State {
    let line = "bots: answer-not-approver";
    let mut state = flow_state(
        hello_item(),
        Phase::Refused(line.to_string()),
        "",
        cols,
        rows,
    );
    state.last_error = Some(StatusLine {
        source: Source::Answer,
        text: line.to_string(),
    });
    state
}

/// The answer panel the flow opens on an expired item, which draws gone.
fn flow_expired(cols: u16, rows: u16) -> State {
    let item = InboxItem {
        id: ItemId("20261124T201404Z-c8f3a6e2".to_string()),
        bot_id: "archive".to_string(),
        question: "Delete the old runs?".to_string(),
        state: ItemState::Expired,
        at: "2026-11-24T20:14:04.000Z".to_string(),
        expires_at: "2026-11-25T20:14:04.000Z".to_string(),
        ..InboxItem::default()
    };
    flow_state(item, Phase::Gone, "", cols, rows)
}

/// The answer panel the flow draws with the standing grant on its second row.
fn flow_grant(cols: u16, rows: u16) -> State {
    flow_state(granted_hello_item(), Phase::Idle, "", cols, rows)
}

/// The answer panel while the flow waits on the grant's confirm line.
fn flow_grant_confirm(cols: u16, rows: u16) -> State {
    let mut state = flow_state(granted_hello_item(), Phase::Idle, "", cols, rows);
    state.overlay_view.confirm = true;
    state
}

/// The answer panel on a write that timed out, with the command that re-runs it.
fn timed_out_state(cols: u16, rows: u16) -> State {
    let repo = "/Users/ada/code/the-long-checkout-path-x";
    let id = "20261124T090000Z-0badf00d";
    let command = format!("bots answer --scope once --repo {repo} -- {id} approve");
    let item = InboxItem {
        id: ItemId(id.to_string()),
        bot_id: "hello".to_string(),
        question: "Ship the release?".to_string(),
        state: ItemState::Open,
        at: "2026-11-24T09:00:00.000Z".to_string(),
        expires_at: "2026-11-25T09:00:00.000Z".to_string(),
        ..InboxItem::default()
    };
    let mut state = State {
        size: Size { cols, rows },
        active_tab: Tab::Inbox,
        ..State::default()
    };
    state.inbox.rows = vec![item.clone()];
    state.overlay = Some(Overlay {
        item_id: item.id.clone(),
        options: Vec::new(),
        item,
        phase: Phase::Sending,
        buffer: String::new(),
        caret: 0,
        rerun: None,
    });
    on_answered(
        &mut state,
        ItemId(id.to_string()),
        "approve".to_string(),
        Scope::Once,
        Err(AnswerError {
            kind: FailKind::Timeout,
            refusal: None,
            rerun: Some(command),
            line: "bots-ui: answer timed out after 1s, it may have landed".to_string(),
        }),
    );
    state
}

/// The same panel after a typed line was added under the re-run command.
fn timed_out_typing(cols: u16, rows: u16) -> State {
    let mut state = timed_out_state(cols, rows);
    update(&mut state, Msg::Key(Key::Char('t')));
    for c in "hold".chars() {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    state
}

/// The routines tab with one landed routine selected, so the menu names its bot.
fn palette_routines_state(cols: u16, rows: u16) -> State {
    let mut state = State {
        active_tab: Tab::Routines,
        ..shell(cols, rows)
    };
    state.routines.rows = vec![Routine {
        bot_id: BotId("digest".to_string()),
        ..Routine::default()
    }];
    state.routines.last_ok_at = Some(state.now);
    state.routines_view.selected = Some(BotId("digest".to_string()));
    state
}

/// The same routines state with the status bot row the menu's bot command reads.
fn palette_with_bot_row(cols: u16, rows: u16) -> State {
    let mut state = palette_routines_state(cols, rows);
    state.status.rows.rows.push(StatusRow {
        kind: "bot".to_string(),
        bot_id: "digest".to_string(),
        ..StatusRow::default()
    });
    state
}

/// The command menu open over the routines tab, every command that runs there listed.
fn palette_menu(cols: u16, rows: u16) -> State {
    let mut state = palette_with_bot_row(cols, rows);
    update(&mut state, Msg::Key(Key::Ctrl('p')));
    state
}

/// The same menu narrowed by a filter that matches no command.
fn palette_no_match(cols: u16, rows: u16) -> State {
    let mut state = palette_menu(cols, rows);
    for c in ['z', 'z', 'z'] {
        update(&mut state, Msg::Key(Key::Char(c)));
    }
    state
}

/// The menu the view's own test draws: a filter that keeps three commands on the routines tab.
fn palette_filtered(cols: u16, rows: u16) -> State {
    let mut state = State {
        size: Size { cols, rows },
        ..State::default()
    };
    state.active_tab = Tab::Routines;
    state.routines.rows = vec![Routine {
        bot_id: BotId("digest".to_string()),
        ..Routine::default()
    }];
    state.routines_view.selected = Some(BotId("digest".to_string()));
    state.palette = Some(Palette {
        filter: "r".to_string(),
        ..Palette::default()
    });
    state
}

/// The inbox tab with one item landed and the menu open, so the body beside the panel draws blank.
fn palette_over_inbox(cols: u16, rows: u16) -> State {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(cols, rows)
    };
    on_fetched(
        &mut state,
        Surface::Inbox,
        0,
        Ok(Read {
            payload: Payload::Inbox(vec![InboxItem {
                id: ItemId("hello".to_string()),
                bot_id: "hello".to_string(),
                question: "Ship the release?".to_string(),
                state: ItemState::Open,
                ..InboxItem::default()
            }]),
            warning: None,
        }),
    );
    update(&mut state, Msg::Key(Key::Ctrl('p')));
    state
}

/// Opens the menu with the pause verb typed, then arms its confirm line with Enter.
fn confirm_pause(state: &mut State) {
    update(state, Msg::Key(Key::Char('/')));
    for c in "pause".chars() {
        update(state, Msg::Key(Key::Char(c)));
    }
    update(state, Msg::Key(Key::Enter));
}

/// The routines menu with the pause verb's confirm line armed.
fn palette_confirm(cols: u16, rows: u16) -> State {
    let mut state = palette_routines_state(cols, rows);
    confirm_pause(&mut state);
    state
}

/// The same confirm line over a bot id too long for the panel to hold on one row.
fn palette_long_confirm(cols: u16, rows: u16) -> State {
    let mut state = palette_routines_state(cols, rows);
    let bot = BotId("a".repeat(60));
    state.routines.rows = vec![Routine {
        bot_id: bot.clone(),
        ..Routine::default()
    }];
    state.routines_view.selected = Some(bot);
    confirm_pause(&mut state);
    state
}

/// The help panel the shell opens on the chat tab.
fn help_on_chat(cols: u16, rows: u16) -> State {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(cols, rows)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    update(&mut state, Msg::Key(Key::Char('?')));
    state
}

/// The Chat tab with `hello` chosen and its empty transcript read, then the keys pressed.
fn chat_with(cols: u16, rows: u16, keys: &[Key]) -> State {
    let mut state = State {
        active_tab: Tab::Chat,
        ..shell(cols, rows)
    };
    state.chat_view.bot = Some(BotId("hello".to_string()));
    state.chat.last_ok_at = Some(state.now);
    for key in keys {
        update(&mut state, Msg::Key(*key));
    }
    state
}

/// The Chat tab's fields panel open: docked under the input on a tall body and above it on a
/// short one.
fn chat_fields_open(cols: u16, rows: u16) -> State {
    chat_with(cols, rows, &[Key::Char('d')])
}

/// The command menu on the Chat tab, docked above the input where it would cover it.
fn chat_menu_open(cols: u16, rows: u16) -> State {
    chat_with(cols, rows, &[Key::Char('/')])
}

/// Help on the Chat tab, docked above the input where it would cover it.
fn chat_help_open(cols: u16, rows: u16) -> State {
    chat_with(cols, rows, &[Key::Char('?')])
}

/// The help panel the shell opens on the activity tab.
fn help_on_activity(cols: u16, rows: u16) -> State {
    let mut state = shell(cols, rows);
    update(&mut state, Msg::Key(Key::Char('?')));
    state
}

/// The help panel on the inbox tab at a body too short to hold every row.
fn help_on_short_inbox(cols: u16, rows: u16) -> State {
    let mut state = State {
        active_tab: Tab::Inbox,
        ..shell(cols, rows)
    };
    update(&mut state, Msg::Key(Key::Char('?')));
    state
}

// ───────────────────────────────────────────────────────────────────
// 7. LIST STATE ENTRIES
// ───────────────────────────────────────────────────────────────────

/// One named state entry, recorded at every shot its list names.
fn state_entry(
    name: &str,
    shots: &[(u16, u16, Mode)],
    build: impl Fn(u16, u16) -> State + 'static,
) -> Entry {
    Entry {
        name: name.to_string(),
        build: Box::new(build),
        shots: shots.to_vec(),
    }
}

/// The list states the pane tests build inline, appended after the mockup frames in test order.
fn state_entries() -> Vec<Entry> {
    vec![
        state_entry(
            "activity: an empty group left out",
            WIDE,
            activity_with_empty_group,
        ),
        state_entry(
            "activity: the mark one row down",
            WIDE,
            activity_marked_down,
        ),
        state_entry("activity: two hundred groups", WIDE, activity_many_groups),
        state_entry("activity: two thousand rows", WIDE, activity_one_group),
        state_entry(
            "chat: the transcript's first message",
            &[(80, 24, Mode::Color), (120, 40, Mode::Color)],
            chat_transcript,
        ),
        state_entry(
            "clip: a 37-cell question",
            &[(80, 24, Mode::Color), (80, 24, Mode::Ascii)],
            |cols, rows| clip_state(cols, rows, &clip_question(37)),
        ),
        state_entry("clip: a 36-cell question", NARROW, |cols, rows| {
            clip_state(cols, rows, &clip_question(36))
        }),
        state_entry(
            "filter: activity keeps the matching bot",
            NARROW,
            |cols, rows| filtered_activity(cols, rows, &["filter pb-"]),
        ),
        state_entry(
            "filter: the bare command clears it",
            NARROW,
            |cols, rows| filtered_activity(cols, rows, &["filter pb-", "filter"]),
        ),
        state_entry("filter: nothing matches zzz", NARROW, |cols, rows| {
            filtered_activity(cols, rows, &["filter zzz"])
        }),
        state_entry(
            "first run: activity",
            &[(80, 24, Mode::Color), (80, 24, Mode::Ascii)],
            |cols, rows| first_run_state(cols, rows, Tab::Activity),
        ),
        state_entry("first run: inbox", NARROW, |cols, rows| {
            first_run_state(cols, rows, Tab::Inbox)
        }),
        state_entry("first run: routines", NARROW, |cols, rows| {
            first_run_state(cols, rows, Tab::Routines)
        }),
        state_entry(
            "first run: a repository with a bot",
            NARROW,
            repository_with_a_bot,
        ),
        state_entry("first run: the index line says built", NARROW, index_built),
        state_entry("first run: no status read yet", NARROW, no_status_read),
        state_entry(
            "inbox: the expired row selected",
            WIDE,
            inbox_expired_selected,
        ),
        state_entry("inbox: the answered row", WIDE, inbox_answered),
        state_entry("inbox: an unknown state word", WIDE, inbox_unknown_state),
        state_entry(
            "markers: eight run states",
            &[(80, 40, Mode::Ascii)],
            |cols, rows| {
                marked_activity(
                    cols,
                    rows,
                    &[
                        "working",
                        "done",
                        "failed",
                        "needs_you",
                        "stopped",
                        "scheduled",
                        "recurring",
                        "some-new-state",
                    ],
                )
            },
        ),
        state_entry(
            "markers: scheduled, recurring and an empty state",
            NARROW,
            |cols, rows| {
                marked_activity(
                    cols,
                    rows,
                    &["scheduled", "recurring", "some-new-state", ""],
                )
            },
        ),
        state_entry(
            "reorder: the marked run follows its group",
            NARROW,
            activity_reordered,
        ),
        state_entry(
            "routines: the first fixture routine",
            NARROW,
            |cols, rows| routines_state(cols, rows, first_routine()),
        ),
        state_entry(
            "routines: a cron expression and no until",
            NARROW,
            |cols, rows| routines_state(cols, rows, vec![expression_routine()]),
        ),
        state_entry("routines: a routine with no start", NARROW, |cols, rows| {
            routines_state(cols, rows, vec![startless_routine()])
        }),
        state_entry(
            "sanitize: control characters in activity",
            WIDE,
            activity_with_controls,
        ),
        state_entry(
            "sanitize: control characters in the inbox",
            WIDE,
            inbox_with_controls,
        ),
        state_entry(
            "stale: activity keeps its rows",
            NARROW,
            activity_gone_stale,
        ),
        state_entry("stale: the inbox keeps its items", NARROW, inbox_gone_stale),
        state_entry("wide: an item with a grant", WIDE, inbox_granted),
        state_entry("wide: an item with no grant", WIDE, inbox_ungranted),
        state_entry("sweep: activity", SWEPT, sweep_activity),
        state_entry("sweep: inbox", SWEPT, sweep_inbox),
        state_entry("sweep: routines", SWEPT, sweep_routines),
        state_entry("sweep: chat with a non-ascii message", SWEPT, sweep_chat),
        state_entry(
            "sweep: chat typing a non-ascii draft",
            SWEPT,
            sweep_chat_typing,
        ),
        state_entry("sweep: the palette over activity", SWEPT, sweep_palette),
        state_entry("sweep: the approval prompt", SWEPT, sweep_prompt),
        state_entry(
            "sweep: a frame one column under the floor",
            &[(23, 8, Mode::Ascii)],
            |cols, rows| pane_support::base(cols, rows, Tab::Activity),
        ),
        state_entry("sizes: the activity tab", FIVE, |cols, rows| {
            pane_support::base(cols, rows, Tab::Activity)
        }),
        state_entry("sizes: the inbox tab", FIVE, |cols, rows| {
            pane_support::base(cols, rows, Tab::Inbox)
        }),
        state_entry("sizes: the routines tab", FIVE, |cols, rows| {
            pane_support::base(cols, rows, Tab::Routines)
        }),
        state_entry("sizes: the chat tab", FIVE, |cols, rows| {
            pane_support::base(cols, rows, Tab::Chat)
        }),
        state_entry("sizes: a failed status read", FIVE, failed_status),
        state_entry("sizes: the chat composer", FIVE, composer_state),
        state_entry(
            "composer: the rules at the six-row threshold",
            COMPOSER,
            composer_state,
        ),
        state_entry(
            "one row body: the pane title gives way",
            &[(24, 8, Mode::Color)],
            one_row_chat,
        ),
        state_entry(
            "one row body: a stale chat keeps its age",
            &[(80, 8, Mode::Color)],
            one_row_chat_stale,
        ),
        state_entry(
            "routines: next fire and last run",
            &[(120, 40, Mode::Color), (80, 24, Mode::Color)],
            |cols, rows| routines_state(cols, rows, pane_support::routines_fixture()),
        ),
        state_entry(
            "routines: an event start with no next fire",
            &[(80, 24, Mode::Color), (120, 40, Mode::Color)],
            |cols, rows| routines_state(cols, rows, vec![event_routine()]),
        ),
        // The shell, the header, the footer, the banner, the status row and the too-small screen, as
        // the shell render tests and the view's own unit tests build them. One state the tests build
        // twice in different files lands once here, because a frame pinned twice proves nothing.
        state_entry("keys: the shell on activity", NARROW, shell),
        state_entry("keys: the shell on inbox", NARROW, shell_on_inbox),
        state_entry(
            "keys: the shell on chat",
            &[(80, 24, Mode::Color), (120, 40, Mode::Color)],
            shell_on_chat,
        ),
        state_entry("keys: the chat tab with a bot", NARROW, chat_with_bot),
        state_entry("keys: the chat footer in typing", NARROW, chat_typing),
        state_entry("keys: the chat footer in picking", NARROW, chat_picking),
        state_entry(
            "keys: the chat footer with a send in flight",
            NARROW,
            chat_sending,
        ),
        state_entry("keys: the prompt with no choice", NARROW, |cols, rows| {
            prompt_state(cols, rows, Vec::new(), Phase::Idle)
        }),
        state_entry("keys: the prompt with choices", NARROW, |cols, rows| {
            prompt_state(
                cols,
                rows,
                vec!["a".to_string(), "b".to_string()],
                Phase::Idle,
            )
        }),
        state_entry("keys: the prompt typing an answer", NARROW, |cols, rows| {
            prompt_state(cols, rows, Vec::new(), Phase::Typing)
        }),
        state_entry(
            "keys: the prompt typing over choices",
            NARROW,
            |cols, rows| {
                prompt_state(
                    cols,
                    rows,
                    vec!["a".to_string(), "b".to_string()],
                    Phase::Typing,
                )
            },
        ),
        state_entry("keys: header bot count", NARROW, header_three_bots),
        state_entry("keys: header stale age", NARROW, header_stale_index),
        state_entry("keys: header listener down", NARROW, header_listener_down),
        state_entry(
            "keys: header stale over a listener down",
            NARROW,
            header_stale_over_a_listener,
        ),
        state_entry(
            "keys: header on a failed status read",
            NARROW,
            header_failed_status,
        ),
        state_entry("keys: status row first line", NARROW, status_row_first_line),
        state_entry(
            "keys: status row control characters",
            NARROW,
            status_row_controls,
        ),
        state_entry("keys: status row working count", NARROW, status_row_working),
        state_entry(
            "keys: status row failure over the working count",
            NARROW,
            status_row_failure_over_working,
        ),
        state_entry(
            "keys: every size from 1x1 to 40x10",
            &small_sizes(),
            below_the_floor,
        ),
        state_entry("banner: one pending approval", NARROW, banner_one_open),
        state_entry("banner: two pending approvals", NARROW, banner_two_open),
        state_entry(
            "banner: the answered item left out",
            NARROW,
            banner_answered,
        ),
        state_entry("tabs: the mark on inbox", NARROW, |cols, rows| {
            tab_state(cols, rows, Tab::Inbox)
        }),
        state_entry("tabs: the mark on routines", NARROW, |cols, rows| {
            tab_state(cols, rows, Tab::Routines)
        }),
        state_entry("tabs: the mark on chat", NARROW, |cols, rows| {
            tab_state(cols, rows, Tab::Chat)
        }),
        state_entry("bands: every size with no read landed", BANDS, sized),
        state_entry(
            "theme: the mono frame draws the same symbols",
            SYSTEM_AND_MONO,
            stale_index_state,
        ),
        state_entry("app: no resize draws an empty frame", NARROW, |_, _| {
            State::default()
        }),
    ]
}

/// The chat states the chat tests build inline, appended after the mockup frames in test order.
fn chat_state_entries() -> Vec<Entry> {
    vec![
        state_entry(
            "chat: three bots and no bot chosen",
            NARROW,
            chat_three_bots,
        ),
        state_entry("chat: the empty draft hint", NARROW, chat_empty_draft),
        state_entry(
            "chat: the draft after one character",
            NARROW,
            chat_one_character,
        ),
        state_entry(
            "chat: a send in flight with no draft",
            NARROW,
            chat_sending_empty_draft,
        ),
        state_entry(
            "chat: a send at the tool step",
            NARROW,
            chat_sending_at_a_step,
        ),
        state_entry("chat: a run stopped by you", NARROW, chat_stopped_by_you),
        state_entry(
            "chat: the picker on twelve bots",
            PICKER_SIZES,
            chat_twelve_bot_picker,
        ),
        state_entry("chat: typing zq7", NARROW, chat_typing_zq7),
        state_entry("chat: typing hi", NARROW, chat_typing_hi),
        state_entry("chat: typing left with hi kept", NARROW, chat_typing_left),
        state_entry(
            "chat: typing under the palette",
            NARROW,
            chat_typing_under_palette,
        ),
        state_entry(
            "chat: typing on another tab",
            NARROW,
            chat_typing_on_another_tab,
        ),
        state_entry(
            "chat: the picker lists conversations",
            NARROW,
            chat_picker_conversations,
        ),
        state_entry(
            "chat: the picker over an empty list",
            NARROW,
            chat_picker_empty_list,
        ),
        state_entry(
            "chat: the picker on the bot row",
            NARROW,
            chat_picker_on_bot_row,
        ),
        state_entry("chat: the transcript fixture", CHAT_HEIGHTS, chat_state),
        state_entry(
            "chat: the transcript viewer",
            &[
                (80, 24, Mode::Color),
                (120, 40, Mode::Color),
                (24, 8, Mode::Color),
                (80, 24, Mode::Mono),
                (80, 24, Mode::Ascii),
            ],
            chat_viewer,
        ),
        state_entry(
            "chat: a rendered reply with a highlighted block",
            SYSTEM_AND_MONO,
            chat_rendered_reply,
        ),
        state_entry(
            "chat: the theme list open on a Light preview",
            NARROW,
            chat_theme_list_on_light,
        ),
        state_entry("chat: typing an empty draft", NARROW, |cols, rows| {
            typing_state(cols, rows, "")
        }),
        state_entry("chat: typing ac", NARROW, |cols, rows| {
            typing_state(cols, rows, "ac")
        }),
        state_entry("chat: typing abc", NARROW, |cols, rows| {
            typing_state(cols, rows, "abc")
        }),
        state_entry("chat: typing hello", NARROW, |cols, rows| {
            typing_state(cols, rows, "hello")
        }),
        state_entry(
            "chat: the working line three seconds in",
            &[(80, 24, Mode::Ascii)],
            chat_after_a_send,
        ),
        state_entry(
            "chat: the main chat at the mockup size",
            &[
                (132, 30, Mode::Color),
                (80, 24, Mode::Color),
                (132, 30, Mode::Ascii),
            ],
            mockup_main_chat,
        ),
        state_entry(
            "chat: a refused send at the mockup size",
            &[
                (132, 30, Mode::Color),
                (80, 24, Mode::Color),
                (132, 30, Mode::Ascii),
            ],
            mockup_refused_send,
        ),
        state_entry("chat: ten messages", NARROW, ten_message_chat),
        state_entry("chat: a three line transcript", NARROW, three_line_chat),
        state_entry(
            "chat: a transcript with a fourth line",
            NARROW,
            four_line_chat,
        ),
        state_entry(
            "chat: a four line transcript that fits",
            NARROW,
            fitting_chat,
        ),
        state_entry("chat: one numbered message", NARROW, |cols, rows| {
            numbered_chat(cols, rows, 1)
        }),
        state_entry("chat: two numbered messages", NARROW, |cols, rows| {
            numbered_chat(cols, rows, 2)
        }),
        state_entry("chat: three numbered messages", NARROW, |cols, rows| {
            numbered_chat(cols, rows, 3)
        }),
        state_entry("chat: four numbered messages", NARROW, |cols, rows| {
            numbered_chat(cols, rows, 4)
        }),
        state_entry("chat: five numbered messages", NARROW, |cols, rows| {
            numbered_chat(cols, rows, 5)
        }),
        state_entry("chat: six numbered messages", NARROW, |cols, rows| {
            numbered_chat(cols, rows, 6)
        }),
        state_entry(
            "chat: a long message among three",
            NARROW,
            long_message_chat,
        ),
    ]
}

/// The panel entries: the answer panel at every state its own tests and the answer flow draw, then
/// the command menu and the help panel the shell draws over the body.
fn panels_entries() -> Vec<Entry> {
    vec![
        state_entry("panel: the decision prompt", PANEL_SHOTS, panel_decision),
        state_entry("panel: the choice prompt", PANEL_SHOTS, panel_choice),
        state_entry("panel: the typed answer", PANEL_SHOTS, panel_typing),
        state_entry("panel: a sending answer", PANEL_SHOTS, panel_sending),
        state_entry("panel: a refused answer", PANEL_SHOTS, panel_refused),
        state_entry("panel: a gone answer", PANEL_SHOTS, panel_gone),
        state_entry("panel: an item with a grant", PANEL_SHOTS, panel_grant),
        state_entry(
            "panel: the grant confirm line",
            PANEL_SHOTS,
            panel_grant_confirm,
        ),
        state_entry(
            "panel: a long question scrolled",
            PANEL_SHOTS,
            panel_scrolled,
        ),
        state_entry("answer: the decision prompt", FLOW_SHOTS, flow_decision),
        state_entry("answer: the choice prompt", FLOW_SHOTS, flow_choice),
        state_entry("answer: the typed line", FLOW_SHOTS, flow_typing),
        state_entry("answer: a send in flight", FLOW_SHOTS, flow_sending),
        state_entry("answer: a refusal keeps the item", FLOW_SHOTS, flow_refused),
        state_entry("answer: an expired item", FLOW_SHOTS, flow_expired),
        state_entry("answer: the standing grant", FLOW_SHOTS, flow_grant),
        state_entry(
            "answer: the standing grant confirm",
            FLOW_SHOTS,
            flow_grant_confirm,
        ),
        state_entry(
            "answer: the command to re-run",
            PANEL_SHOTS,
            timed_out_state,
        ),
        state_entry(
            "answer: the typed line under a re-run",
            NARROW_SHOTS,
            timed_out_typing,
        ),
        state_entry("palette: the filtered menu", MENU_SHOTS, palette_filtered),
        state_entry("help: the keys on chat", FLOW_SHOTS, help_on_chat),
        state_entry("help: the keys on activity", FLOW_SHOTS, help_on_activity),
        state_entry(
            "chat: the fields panel leaves the input its rows",
            &[
                (80, 24, Mode::Color),
                (92, 12, Mode::Color),
                (80, 10, Mode::Color),
                (80, 24, Mode::Ascii),
            ],
            chat_fields_open,
        ),
        state_entry(
            "chat: the menu docks above the input on a short body",
            &[(92, 12, Mode::Color), (80, 10, Mode::Color)],
            chat_menu_open,
        ),
        state_entry(
            "chat: help docks above the input on a short body",
            &[(92, 12, Mode::Color), (80, 10, Mode::Color)],
            chat_help_open,
        ),
        state_entry(
            "help: the keys on a short inbox",
            &[
                (80, 12, Mode::Color),
                (80, 24, Mode::Mono),
                (80, 24, Mode::Ascii),
            ],
            help_on_short_inbox,
        ),
        state_entry("palette: the routines menu", FLOW_SHOTS, palette_menu),
        state_entry(
            "palette: a filter that matches nothing",
            FLOW_SHOTS,
            palette_no_match,
        ),
        state_entry(
            "palette: the body draws blank beside it",
            FLOW_SHOTS,
            palette_over_inbox,
        ),
        state_entry(
            "palette: the confirm line waits",
            FLOW_SHOTS,
            palette_confirm,
        ),
        state_entry(
            "palette: a short panel gives the confirm line the view",
            &[
                (24, 8, Mode::Color),
                (80, 24, Mode::Mono),
                (80, 24, Mode::Ascii),
            ],
            palette_confirm,
        ),
        state_entry(
            "palette: a long bot id wraps in the confirm line",
            FLOW_SHOTS,
            palette_long_confirm,
        ),
        state_entry(
            "palette: a confirm line the view cannot hold",
            &[
                (24, 8, Mode::Color),
                (80, 24, Mode::Mono),
                (80, 24, Mode::Ascii),
            ],
            palette_long_confirm,
        ),
    ]
}

/// The tier entries: the states a background fill would reach, drawn at the 256-colour and the
/// truecolor tier because every other golden file draws at 16 colours where a fill is invisible.
fn tiers_entries() -> Vec<Entry> {
    vec![
        state_entry("tiers: activity", TIER_SIZES, |cols, rows| {
            pane_support::frame_state("Shell, Activity tab, rows", cols, rows)
        }),
        state_entry("tiers: inbox", TIER_SIZES, |cols, rows| {
            pane_support::frame_state("Shell, Inbox tab, open and expired items", cols, rows)
        }),
        state_entry("tiers: routines", TIER_SIZES, |cols, rows| {
            pane_support::frame_state("Shell, Routines tab, rows", cols, rows)
        }),
        state_entry("tiers: chat", TIER_SIZES, |cols, rows| {
            chat_support::frame_state("Chat, loaded", cols, rows)
        }),
        state_entry("tiers: chat composing", TIER_PAIR, |cols, rows| {
            chat_support::frame_state("Chat, composing", cols, rows)
        }),
        state_entry("tiers: bot picker", TIER_PAIR, |cols, rows| {
            chat_support::frame_state("Chat, bot picker", cols, rows)
        }),
        state_entry("tiers: answer panel", TIER_PAIR, panel_decision),
        state_entry("tiers: command menu", TIER_PAIR, palette_filtered),
        state_entry("tiers: help", TIER_PAIR, help_on_activity),
        state_entry("tiers: theme list", TIER_PAIR, chat_theme_list_on_light),
        state_entry("tiers: transcript viewer", TIER_PAIR, chat_viewer),
        state_entry("tiers: composer", TIER_PAIR, composer_state),
        state_entry(
            "tiers: detail page",
            &[(80, 24, Mode::C256), (80, 24, Mode::Rgb)],
            |cols, rows| {
                let mut state = pane_support::frame_state("Shell, Activity tab, rows", cols, rows);
                state.detail = true;
                state
            },
        ),
    ]
}

/// The four golden files, each with the entries that record it.
fn golden_files() -> Vec<(&'static str, Vec<Entry>)> {
    vec![
        ("lists.txt", lists_entries()),
        ("chat.txt", chat_entries()),
        ("panels.txt", panels_entries()),
        ("tiers.txt", tiers_entries()),
    ]
}

// ───────────────────────────────────────────────────────────────────
// 8. TESTS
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

/// Every answer panel, command menu and help panel draws cell for cell as the golden file records it.
#[test]
fn golden_panels() {
    check("panels.txt", &panels_entries());
}

/// Every frame at the 256-colour and truecolor tiers draws as recorded, because the other golden
/// files draw only at 16 colours and would not show a background fill.
#[test]
fn golden_tiers() {
    check("tiers.txt", &tiers_entries());
}

/// Whatever a later change puts on a surface, the text over it must stay readable and no glyph may
/// move, so every state a golden file records is drawn under each terminal a fill has to hold on and
/// compared cell for cell against the same state drawn with no surface at all. A word on a fill
/// draws only an ink the surface holds or the sheet's own art ink, since an ink picked for the page
/// is the one colour nothing measured against that fill. No cell left on the page may draw an ink
/// the pairs chose against a fill, because nothing on the page picked it. The surface-free frame
/// holds the same glyphs as the 16 colour golden draw of the same state, so a fill can colour a cell
/// and never move one.
#[test]
fn dl_sweep_every_recorded_state_keeps_its_cells() {
    let [(dark, dark_opts), (light, light_opts), (c256, c256_opts), (off, off_opts)] =
        option_sets();
    assert!(
        Theme::new(&off_opts).look().fill(Plane::Raised).is_none(),
        "{off} draws a raised fill, so no frame of the sweep is the surface-free one"
    );

    let mut entries: Vec<Entry> = lists_entries();
    entries.extend(panels_entries());
    entries.extend(chat_entries());

    for entry in &entries {
        // A shot's mode names the flags one golden block draws with, so a state recorded at one size
        // in several modes is swept once at that size.
        let mut sizes: Vec<(u16, u16)> = Vec::new();
        for &(cols, rows, _) in &entry.shots {
            if sizes.contains(&(cols, rows)) {
                continue;
            }
            sizes.push((cols, rows));
            let state = (entry.build)(cols, rows);
            let plain = drawn_frame(&state, cols, rows, &off_opts);
            // The colour block draws at the default tier, which is the 16 colour drawing every other
            // golden file records, so its glyphs are the ones a fill may never move.
            let colour = drawn_frame(&state, cols, rows, &Mode::Color.options());
            check_plain_glyphs(&entry.name, &plain, &colour);
            for (set, opts) in [(dark, dark_opts), (light, light_opts), (c256, c256_opts)] {
                let look = Theme::new(&opts).look();
                let fills: Vec<Color> =
                    [Plane::Chrome, Plane::Raised, Plane::Selection, Plane::Ask]
                        .into_iter()
                        .filter_map(|plane| look.fill(plane))
                        .collect();
                let pair_only = pair_only_inks(opts.tier);
                let surface = surface_inks(opts.tier);
                let drawn = drawn_frame(&state, cols, rows, &opts);
                check_frame(
                    &entry.name,
                    set,
                    &fills,
                    &pair_only,
                    &surface,
                    &drawn,
                    &plain,
                );
            }
        }
    }
}

/// The four option sets the sweep draws under: a truecolor terminal that reported no page, one that
/// reported a light page, the fixed 256-colour table and a mid-grey page the contrast guard refuses
/// so its draw carries no surface at all.
///
/// A surface is a fill and the inks chosen against it, so each set names one background a reader can
/// meet, and the refused page gives the sweep the surface-free frame it reads every glyph against.
fn option_sets() -> [(&'static str, Options); 4] {
    [
        (
            "dark",
            Options {
                tier: Tier::Rgb,
                ..Options::default()
            },
        ),
        (
            "light",
            Options {
                tier: Tier::Rgb,
                ground: Ground {
                    polarity: Polarity::Light,
                    page: Some((0xfa, 0xfa, 0xfa)),
                },
                ..Options::default()
            },
        ),
        (
            "c256",
            Options {
                tier: Tier::C256,
                ..Options::default()
            },
        ),
        (
            "off",
            Options {
                tier: Tier::Rgb,
                ground: Ground {
                    polarity: Polarity::Dark,
                    page: Some((0x77, 0x77, 0x77)),
                },
                ..Options::default()
            },
        ),
    ]
}

/// One state drawn at one size under one option set, through the terminal and the draw call the
/// golden recording makes, so the sweep reads exactly the cells a golden file holds.
fn drawn_frame(state: &State, cols: u16, rows: u16, opts: &Options) -> Buffer {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the sweep terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, opts))
        .expect("the sweep frame draws");
    terminal.backend().buffer().clone()
}

/// The two debts a drawn cell owes a fill it sits on: an ink the surface chose and the glyph the
/// surface-free draw put in the same cell.
///
/// A fill may paint the cells under a glyph and may never move one, and a word on a fill may draw only
/// an ink the pair holds or the art ink the sheet keeps whatever lies under it. The terminal's own
/// ink and the inks a page role picked against the page are neither, which on a graded plane makes
/// them the colours nothing chose against that fill. A space over a fill is the fill itself, so it
/// owes no ink.
fn check_frame(
    name: &str,
    set: &str,
    fills: &[Color],
    pair_only: &[Color],
    surface: &[Color],
    drawn: &Buffer,
    plain: &Buffer,
) {
    // The drawn frame carries its own size, so the cells are read off it.
    let (cols, rows) = (drawn.area.width, drawn.area.height);
    for y in 0..rows {
        for x in 0..cols {
            let cell = &drawn[(x, y)];
            if fills.contains(&cell.bg) && cell.symbol() != " " && !surface.contains(&cell.fg) {
                panic!(
                    "{name} {cols}x{rows} {set} ({x}, {y}) draws {:?} in {:?} on a fill, and no ink a surface chose is that colour",
                    cell.symbol(),
                    cell.fg
                );
            }
            if cell.bg == Color::Reset && cell.symbol() != " " && pair_only.contains(&cell.fg) {
                panic!(
                    "{name} {cols}x{rows} {set} ({x}, {y}) draws {:?} in a pair ink on the page",
                    cell.symbol()
                );
            }
            let want = plain[(x, y)].symbol();
            if cell.symbol() != want {
                panic!(
                    "{name} {cols}x{rows} {set} ({x}, {y}) draws {:?} where the surface-free draw has {want:?}",
                    cell.symbol()
                );
            }
        }
    }
}

/// Every glyph the surface-free draw holds, which the 16 colour draw of the same state must hold
/// too.
///
/// A fill may change the ink under a word and never the word, so a glyph that reads differently on
/// the page from the same glyph at the default tier is a fill that moved it. The tile is the one
/// glyph the drawing tier picks: a tier that holds a band draws a bot's letter with air at each
/// side, and a tier without one brackets it. A refused page drops the band and keeps the tier, so
/// its tile keeps the banded form where the 16 colour draw holds the bracketed one.
fn check_plain_glyphs(name: &str, plain: &Buffer, colour: &Buffer) {
    let (cols, rows) = (plain.area.width, plain.area.height);
    for y in 0..rows {
        for x in 0..cols {
            let want = colour[(x, y)].symbol();
            let got = plain[(x, y)].symbol();
            let bracketed =
                got == " " && matches!(want, "[" | "]") && plain[(x, y)].bg != Color::Reset;
            if got != want && !bracketed {
                panic!(
                    "{name} {cols}x{rows} ({x}, {y}) draws {got:?} with no surface where the 16 colour draw has {want:?}"
                );
            }
        }
    }
}

/// The colours the surface pairs hold that no page role uses, at one tier.
///
/// A pair ink was chosen against its fill, so on the terminal's own background it is a colour whose
/// contrast nothing measured, which is why a page cell may not draw one.
fn pair_only_inks(tier: Tier) -> Vec<Color> {
    let inks = SHEET.colors;
    let page: Vec<Color> = [
        inks.text,
        inks.dim,
        inks.accent,
        inks.stale,
        inks.error,
        inks.needs_you,
        inks.working,
        inks.scheduled,
        inks.done,
        inks.stopped,
        inks.failed,
        inks.recurring,
        inks.unknown,
        inks.tile_ink,
        inks.tile_band,
        inks.code,
        inks.keyword,
        inks.literal,
        inks.added,
        inks.tab_ink,
        inks.tab_fill,
    ]
    .into_iter()
    .map(|colour| ink_at(tier, colour))
    .collect();
    let mut pair_only: Vec<Color> = Vec::new();
    for set in [SHEET.surfaces.dark, SHEET.surfaces.light] {
        for pair in [set.chrome, set.raised, set.selection] {
            for colour in [
                pair.text,
                pair.muted,
                pair.question,
                pair.working,
                pair.failed,
            ] {
                let colour = ink_at(tier, colour);
                if !page.contains(&colour) && !pair_only.contains(&colour) {
                    pair_only.push(colour);
                }
            }
        }
    }
    pair_only
}

/// The inks a role may draw on a fill at one tier.
///
/// A role takes its ink on a surface either from the pair that surface holds, so a state keeps its
/// contrast on any fill, or from the sheet's own art inks, which keep their colour wherever they
/// land. A page ink the pairs replace is in neither, so a cell on a fill may draw one of these and
/// nothing else.
fn surface_inks(tier: Tier) -> Vec<Color> {
    let inks = SHEET.colors;
    let mut surface: Vec<Color> = [
        inks.tile_ink,
        inks.tile_band,
        inks.code,
        inks.keyword,
        inks.literal,
        inks.added,
        inks.accent,
        inks.tab_ink,
        inks.tab_fill,
    ]
    .into_iter()
    .map(|colour| ink_at(tier, colour))
    .collect();
    // A theme sheet carries its own accent and tab pair, which the keys on the status bar and the
    // active tab's chip draw whichever theme is shown or previewed.
    for sheet in [
        &bots_tui::style::sheet::DARK,
        &bots_tui::style::sheet::LIGHT,
    ] {
        for colour in [
            sheet.colors.accent,
            sheet.colors.tab_ink,
            sheet.colors.tab_fill,
        ] {
            let colour = ink_at(tier, colour);
            if !surface.contains(&colour) {
                surface.push(colour);
            }
        }
    }
    for set in [SHEET.surfaces.dark, SHEET.surfaces.light] {
        for pair in [set.chrome, set.raised, set.selection] {
            for colour in [
                pair.text,
                pair.muted,
                pair.question,
                pair.working,
                pair.failed,
            ] {
                let colour = ink_at(tier, colour);
                if !surface.contains(&colour) {
                    surface.push(colour);
                }
            }
        }
    }
    surface
}

/// The value a tier takes out of a colour, which the sheet's own resolver keeps private.
fn ink_at(tier: Tier, colour: Colour) -> Color {
    match tier {
        Tier::C16 => colour.c16,
        Tier::C256 => colour.c256,
        Tier::Rgb => colour.rgb,
    }
}

/// The key table's rows in the one order the screen reads them, which is the order that decides
/// which key wins and where a label lands on a footer line, so the dump keeps that order.
#[test]
fn golden_key_table() {
    compare_or_write("keys.txt", &key_table_text());
}

/// Every state an entry list names is recorded in its golden file and every recorded state is named
/// by its list, so a state can never drop out of the table unnoticed. No two lists share a name.
#[test]
fn state_table_is_complete() {
    // The write pass replaces the files under the other tests' feet, so the comparison waits it out.
    if matches!(std::env::var(WRITE).as_deref(), Ok("1")) {
        return;
    }
    let mut listed: Vec<String> = Vec::new();
    for (file_name, entries) in golden_files() {
        for entry in &entries {
            if listed.contains(&entry.name) {
                panic!(
                    "{file_name} lists the state {:?} twice, so one name would carry two frames",
                    entry.name
                );
            }
            listed.push(entry.name.clone());
        }
        let path = Path::new(FOLDER).join(file_name);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => panic!("{} did not read: {error}", path.display()),
        };
        let recorded = recorded_states(&text);
        for entry in &entries {
            if !recorded.iter().any(|state| state == &entry.name) {
                panic!(
                    "{file_name} records no block for {:?}\n{REWRITE_HINT}",
                    entry.name
                );
            }
        }
        for state in &recorded {
            if !entries.iter().any(|entry| &entry.name == state) {
                panic!("{file_name} records {state:?}, which no entry builds\n{REWRITE_HINT}");
            }
        }
    }
}

/// A mono frame holds the same symbols as the colour frame of the same state and size, because
/// mono may drop the colour and nothing else.
#[test]
fn mono_draws_the_same_symbols() {
    // The recorded block opens with its header and then holds one line per row, so the symbol rows
    // are the line per row that follows the header and sits above the styled runs.
    let symbols = |entry: &Entry, cols: u16, rows: u16, mode: Mode| {
        let mut text = String::new();
        record(&mut text, entry, cols, rows, mode);
        text.lines()
            .skip(1)
            .take(usize::from(rows))
            .collect::<Vec<&str>>()
            .join("\n")
    };

    let mut entries: Vec<Entry> = lists_entries();
    entries.extend(chat_entries());
    entries.extend(panels_entries());
    let mut compared = 0usize;
    for entry in &entries {
        for &(cols, rows, mode) in &entry.shots {
            if !matches!(mode, Mode::Mono) {
                continue;
            }
            let colour = entry
                .shots
                .iter()
                .any(|&(c, r, m)| c == cols && r == rows && matches!(m, Mode::Color));
            if !colour {
                continue;
            }
            let mono = symbols(entry, cols, rows, Mode::Mono);
            let drawn = symbols(entry, cols, rows, Mode::Color);
            if let Some(row) = first_difference(&mono, &drawn) {
                panic!(
                    "{} draws row {row} differently at {cols}x{rows} under mono\n  mono:   {:?}\n  colour: {:?}",
                    entry.name,
                    line_at(&mono, row),
                    line_at(&drawn, row)
                );
            }
            compared += 1;
        }
    }
    assert!(
        compared > 0,
        "no state is recorded at one size in both mono and colour, so nothing was compared"
    );
}
