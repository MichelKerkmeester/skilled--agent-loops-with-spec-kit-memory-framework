// ───────────────────────────────────────────────────────────────────
// MODULE: State Chip Tests
// ───────────────────────────────────────────────────────────────────

//! The needs-you and failed glyphs draw in their state's ink with no chip behind them, in a list
//! row as in the detail, the dock and the sidebar, and a screen that keeps no fill draws the same.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::Tab;
use bots_tui::keys::Key;
use bots_tui::layout::frame::{bands, body_rect, split_body};
use bots_tui::layout::pane::{geometry, Geometry, PaneKind};
use bots_tui::model::ItemState;
use bots_tui::state::{Payload, State};
use bots_tui::style::look::Tier;
use bots_tui::Options;

/// The fill and ink a needs-you glyph draws on at the truecolor tier.
const QUESTION_CHIP: Color = Color::Rgb(0xd7, 0x77, 0x57);
const QUESTION_INK: Color = Color::Rgb(0, 0, 0);

/// The fill and ink a failed glyph draws on at the truecolor tier.
const FAILED_CHIP: Color = Color::Rgb(0xff, 0x6b, 0x80);
const FAILED_INK: Color = Color::Rgb(0xff, 0xff, 0xff);

/// The glyphs a chip carries, the done glyph beside them and the mark a selected row opens with.
const NEEDS_YOU: char = '\u{25cf}';
const FAILED: char = '\u{2717}';
const DONE: char = '\u{2713}';
const FOCUS: char = '\u{276f}';

/// The two bodies a list row is read at: the split list and the narrow one with a docked detail.
const SIZES: [(u16, u16); 2] = [(120, 40), (46, 36)];

// ───────────────────────────────────────────────────────────────────
// 1. THE DRAW
// ───────────────────────────────────────────────────────────────────

/// The options a chip is read at: the richest tier, where every surface draws its fill.
fn colour() -> Options {
    Options {
        tier: Tier::Rgb,
        ..Options::default()
    }
}

/// The 16-colour tier, whose pair leaves every chip to the terminal's own background.
fn c16() -> Options {
    Options {
        tier: Tier::C16,
        ..Options::default()
    }
}

/// A screen drawn with no colour at all.
fn mono() -> Options {
    Options {
        mono: true,
        tier: Tier::Rgb,
        ..Options::default()
    }
}

/// A screen drawn with the ASCII glyph set.
fn ascii() -> Options {
    Options {
        ascii: true,
        tier: Tier::Rgb,
        ..Options::default()
    }
}

/// Draws the whole shell at the state's own size with the given options and returns its cells.
fn shell(state: &State, options: &Options) -> Buffer {
    let (cols, rows) = (state.size.cols, state.size.rows);
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, state, options))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// A state on one tab with the inbox read and then the activity read landed, so a needs-you row
/// draws the question it waits on and the sidebar names every bot's state.
fn reading(cols: u16, rows: u16, tab: Tab) -> State {
    let mut state = base(cols, rows, tab);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    land(&mut state, Payload::Activity(activity_fixture()));
    state
}

/// The geometry a list tab draws its rows and its detail in at the body the shell gives it.
fn list_geometry(state: &State) -> Geometry {
    let kind = if state.sidebar() {
        PaneKind::SidebarList
    } else {
        PaneKind::List
    };
    geometry(body_rect(state), kind)
}

/// The column of bots, present where the body is wide enough to spare it and has read one.
fn sidebar_of(size: &str, state: &State) -> Rect {
    let body = bands(Rect::new(0, 0, state.size.cols, state.size.rows)).body;
    split_body(body, state.column_width())
        .sidebar
        .unwrap_or_else(|| panic!("{size} draws no sidebar column"))
}

// ───────────────────────────────────────────────────────────────────
// 2. THE CHIP CELLS
// ───────────────────────────────────────────────────────────────────

/// The cells of a rectangle that draw one of the glyphs, in reading order.
fn glyph_cells(cells: &Buffer, rect: Rect, glyphs: &[char]) -> Vec<(u16, u16)> {
    let mut found = Vec::new();
    for y in rect.top()..rect.bottom() {
        for x in rect.left()..rect.right() {
            if glyphs
                .iter()
                .any(|glyph| cells[(x, y)].symbol() == glyph.to_string())
            {
                found.push((x, y));
            }
        }
    }
    found
}

/// Asserts a cell draws its glyph in its state's ink on no chip: on the page in the state's own
/// colour, which is the colour the chip once filled with, and on a band in an ink the band keeps.
fn assert_on_chip(
    size: &str,
    case: &str,
    cells: &Buffer,
    x: u16,
    y: u16,
    fill: Color,
    _ink: Color,
) {
    assert_off_chip(size, case, cells, x, y);
    let drawn = &cells[(x, y)];
    if drawn.bg == Color::Reset {
        assert_eq!(
            drawn.fg,
            fill,
            "{case} at {size} ({x},{y}) draws {:?} in {:?}, not its state's ink {fill:?}",
            drawn.symbol(),
            drawn.fg
        );
    } else {
        assert_ne!(
            drawn.fg,
            Color::Reset,
            "{case} at {size} ({x},{y}) draws {:?} on a band in the page's ink",
            drawn.symbol()
        );
    }
}

/// Asserts a cell stands on neither chip's fill.
fn assert_off_chip(size: &str, case: &str, cells: &Buffer, x: u16, y: u16) {
    let drawn = &cells[(x, y)];
    for fill in [QUESTION_CHIP, FAILED_CHIP] {
        assert_ne!(
            drawn.bg,
            fill,
            "{case} at {size} ({x},{y}) draws {:?} on the chip fill {fill:?}",
            drawn.symbol()
        );
    }
}

/// Asserts a glyph stands on its chip while the cells on either side keep the page, so the chip is
/// exactly the glyph's own cell.
#[allow(clippy::too_many_arguments)]
fn assert_chip_alone(
    size: &str,
    case: &str,
    cells: &Buffer,
    list: Rect,
    x: u16,
    y: u16,
    glyph: char,
    fill: Color,
    ink: Color,
) {
    assert_on_chip(size, case, cells, x, y, fill, ink);
    assert!(
        x > list.left() && x.saturating_add(1) < list.right(),
        "{case} at {size} ({x},{y}) draws {glyph:?} against the list's edge, so neither side can be read"
    );
    assert_off_chip(size, case, cells, x.saturating_sub(1), y);
    assert_off_chip(size, case, cells, x.saturating_add(1), y);
}

/// Asserts every glyph of one state in a list stands on its chip with a page cell at each side.
fn assert_list_chip(
    size: &str,
    case: &str,
    cells: &Buffer,
    list: Rect,
    glyph: char,
    fill: Color,
    ink: Color,
) {
    let found = glyph_cells(cells, list, &[glyph]);
    assert!(
        !found.is_empty(),
        "{case} at {size} draws no {glyph:?} in the list {list:?}"
    );
    for (x, y) in found {
        assert_chip_alone(size, case, cells, list, x, y, glyph, fill, ink);
    }
}

/// The cell a selected row opens with, so a case reads the glyph on its own line.
fn focus_cell(size: &str, case: &str, cells: &Buffer, list: Rect) -> (u16, u16) {
    glyph_cells(cells, list, &[FOCUS])
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("{case} at {size} draws no {FOCUS:?} in the list {list:?}"))
}

// ───────────────────────────────────────────────────────────────────
// 3. THE TEST
// ───────────────────────────────────────────────────────────────────

/// The needs-you and failed glyphs of a list row draw in their state's ink on no chip, the same
/// row on the selection band keeps an ink of its own, and the inbox detail, the sidebar and every
/// screen that keeps no fill draw the bare glyph.
#[test]
fn dl_09_needs_you_and_failed_glyphs_sit_on_a_chip() {
    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");

        // The three states a list draws side by side, each glyph read where the list paints it.
        let state = reading(cols, rows, Tab::Activity);
        let cells = shell(&state, &colour());
        let list = list_geometry(&state).list;
        assert_list_chip(
            &size,
            "the needs-you row",
            &cells,
            list,
            NEEDS_YOU,
            QUESTION_CHIP,
            QUESTION_INK,
        );
        assert_list_chip(
            &size,
            "the failed row",
            &cells,
            list,
            FAILED,
            FAILED_CHIP,
            FAILED_INK,
        );
        // The Done group draws folded until the selection opens it, so its row is read with the
        // heading selected.
        let mut opened = reading(cols, rows, Tab::Activity);
        opened.activity_view.selected = Some(bots_tui::state::ActivityKey::Heading {
            group: "done".to_string(),
        });
        let cells = shell(&opened, &colour());
        let list = list_geometry(&opened).list;
        let done = glyph_cells(&cells, list, &[DONE]);
        assert!(
            !done.is_empty(),
            "the done row at {size} draws no {DONE:?} in the list {list:?}"
        );
        for (x, y) in done {
            assert_off_chip(&size, "the done row", &cells, x, y);
        }

        // The selected needs-you row stands on the band, and its chip keeps the pair it has on the
        // page rather than taking the fill the cells around it wear.
        let mut state = reading(cols, rows, Tab::Activity);
        press(&mut state, Key::Down);
        let cells = shell(&state, &colour());
        let list = list_geometry(&state).list;
        let (focus_x, focus_y) = focus_cell(&size, "the selected needs-you row", &cells, list);
        assert_ne!(
            cells[(focus_x, focus_y)].bg,
            Color::Reset,
            "the selected needs-you row at {size} ({focus_x},{focus_y}) stands on no band"
        );
        let at = (list.left()..list.right())
            .find(|x| cells[(*x, focus_y)].symbol() == NEEDS_YOU.to_string())
            .unwrap_or_else(|| {
                panic!(
                    "the selected needs-you row at {size} draws no {NEEDS_YOU:?} under its focus mark at ({focus_x},{focus_y})"
                )
            });
        assert_chip_alone(
            &size,
            "the selected needs-you row",
            &cells,
            list,
            at,
            focus_y,
            NEEDS_YOU,
            QUESTION_CHIP,
            QUESTION_INK,
        );
    }

    // The inbox chips its open rows, and the detail column beside the list keeps the bare glyph.
    let (cols, rows) = (120u16, 40u16);
    let size = format!("{cols}x{rows}");
    let mut state = reading(cols, rows, Tab::Inbox);
    let open = inbox_fixture()
        .into_iter()
        .find(|item| item.state == ItemState::Open)
        .expect("the inbox fixture lists an open item");
    state.inbox_view.selected = Some(open.id.clone());
    let cells = shell(&state, &colour());
    let g = list_geometry(&state);
    let found = glyph_cells(&cells, g.list, &[NEEDS_YOU]);
    assert!(
        !found.is_empty(),
        "the open inbox rows at {size} draw no {NEEDS_YOU:?} in the list {:?}",
        g.list
    );
    for (x, y) in found {
        assert_on_chip(
            &size,
            "the open inbox row",
            &cells,
            x,
            y,
            QUESTION_CHIP,
            QUESTION_INK,
        );
    }
    let detail = g
        .detail
        .unwrap_or_else(|| panic!("the inbox at {size} draws no detail column"));
    for (x, y) in glyph_cells(&cells, detail, &[NEEDS_YOU, FAILED]) {
        assert_off_chip(&size, "the inbox detail", &cells, x, y);
    }

    // The sidebar names a bot's state with the bare glyph, so no cell of the column carries a chip.
    let (cols, rows) = (140u16, 40u16);
    let size = format!("{cols}x{rows}");
    let mut state = base(cols, rows, Tab::Activity);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    assert!(state.sidebar(), "{size} reads no bot to draw the sidebar");
    let cells = shell(&state, &colour());
    let sidebar = sidebar_of(&size, &state);
    for (glyph, case) in [
        (NEEDS_YOU, "the sidebar's needs-you bot"),
        (FAILED, "the sidebar's failed bot"),
    ] {
        let found = glyph_cells(&cells, sidebar, &[glyph]);
        assert!(
            !found.is_empty(),
            "{case} at {size} draws no {glyph:?} in the sidebar {sidebar:?}"
        );
        for (x, y) in found {
            assert_off_chip(&size, case, &cells, x, y);
        }
    }

    // A screen that keeps no fill draws the bare glyph, so no cell of the frame carries a chip.
    for (case, options) in [
        ("the 16-colour tier", c16()),
        ("mono", mono()),
        ("the ASCII frame", ascii()),
    ] {
        for (cols, rows) in SIZES {
            let size = format!("{cols}x{rows}");
            let state = reading(cols, rows, Tab::Activity);
            let cells = shell(&state, &options);
            for y in 0..rows {
                for x in 0..cols {
                    assert_off_chip(&size, case, &cells, x, y);
                }
            }
        }
    }
}
