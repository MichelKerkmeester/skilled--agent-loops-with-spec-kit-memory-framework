// ───────────────────────────────────────────────────────────────────
// MODULE: Raised Detail Tests
// ───────────────────────────────────────────────────────────────────

//! The selected row's facts stand on the raised surface beside a wide list or in the dock under a
//! narrow one, while the list they were read from keeps the page and a mono screen draws no fill.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::Tab;
use bots_tui::keys::Key;
use bots_tui::layout::frame::body_rect;
use bots_tui::layout::pane::{geometry, Geometry, PaneKind};
use bots_tui::screens::activity::activity_row_at;
use bots_tui::state::{Payload, State};
use bots_tui::style::look::Tier;
use bots_tui::style::Theme;
use bots_tui::Options;

/// The fill the raised surface draws at the truecolor tier on the fixed dark pairs.
const RAISED: Color = Color::Rgb(0x26, 0x26, 0x26);

/// The cells the detail's first line gives to the bot's tile, which stands on its own pair.
const TILE_CELLS: u16 = 3;

/// The four frames the raised detail is read at, with the pane kind the activity tab draws and
/// where its detail stands: a column beside a list from the split width up, a dock under a narrow
/// and tall list or neither in a short body.
const SIZES: [(u16, u16, PaneKind, Placement); 4] = [
    (120, 40, PaneKind::List, Placement::Column),
    (140, 40, PaneKind::SidebarList, Placement::Column),
    (46, 36, PaneKind::List, Placement::Dock),
    (92, 12, PaneKind::List, Placement::Neither),
];

// ───────────────────────────────────────────────────────────────────
// 1. TYPES
// ───────────────────────────────────────────────────────────────────

/// Where the body has room to stand the selected row's facts.
#[derive(Clone, Copy)]
enum Placement {
    /// The raised column beside a list wide enough to split.
    Column,
    /// The raised rows under the dock's rule in a narrow and tall list.
    Dock,
    /// Neither: the body is too narrow for the column and too short for the dock.
    Neither,
}

// ───────────────────────────────────────────────────────────────────
// 2. THE DRAW
// ───────────────────────────────────────────────────────────────────

/// The two state chips' fills: a needs-you or failed glyph keeps its own one-cell chip wherever it
/// stands, so a cell carrying one is the glyph's and not the surface's.
const CHIPS: [Color; 2] = [Color::Rgb(0xea, 0x58, 0x0c), Color::Rgb(0xe4, 0x00, 0x14)];

/// Draws the whole shell at the state's own size with the given options and returns its buffer.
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
// 3. THE ASSERTIONS
// ───────────────────────────────────────────────────────────────────

/// The cells the detail's first line gives to the bot's tile, which keeps its own pair on the
/// sheet and its bracketed stand-in where the tier draws no fill.
fn tile_rect(g: &Geometry) -> Option<Rect> {
    g.detail
        .map(|detail| Rect::new(detail.x, detail.y, TILE_CELLS, 1))
}

/// Whether a cell lies inside a part that keeps its own pair.
fn on_part(part: Option<Rect>, x: u16, y: u16) -> bool {
    part.is_some_and(|part| {
        x >= part.left() && x < part.right() && y >= part.top() && y < part.bottom()
    })
}

/// Asserts the detail's raised rectangle stands on the fill on every cell but the tile's own, and
/// that every word on it keeps an ink of its own, so no word vanishes into the sheet it was lifted
/// onto.
fn assert_column(size: &str, body: Rect, g: &Geometry, cells: &Buffer) {
    let detail = g
        .detail
        .unwrap_or_else(|| panic!("{size} draws no detail column"));
    // The sheet covers the column and the blank column before it, out to the pane's right edge.
    let left = detail.x.saturating_sub(1);
    let raised = Rect::new(left, body.y, body.right().saturating_sub(left), body.height);
    // The first line opens with the bot's tile, a part that names its own pair and is drawn over
    // the sheet rather than on it, so its cells are the one place the fill gives way.
    let tile = tile_rect(g);
    for y in raised.top()..raised.bottom() {
        for x in raised.left()..raised.right() {
            let drawn = &cells[(x, y)];
            if !on_part(tile, x, y) {
                assert_eq!(
                    drawn.bg,
                    RAISED,
                    "{size} column ({x},{y}) draws {:?} off the raised fill",
                    drawn.symbol()
                );
            }
            if drawn.symbol() != " " {
                assert_ne!(
                    drawn.fg,
                    Color::Reset,
                    "{size} column ({x},{y}) draws {:?} in the page's ink",
                    drawn.symbol()
                );
            }
        }
    }
}

/// Asserts the list keeps the page on every cell outside the selected row, so the raised sheet
/// beside it is the only filled surface the pane draws.
fn assert_list_on_page(
    size: &str,
    state: &State,
    body: Rect,
    g: &Geometry,
    cells: &Buffer,
    options: &Options,
) {
    let look = Theme::new(options).look();
    let selected = state.activity_view.selected.as_ref();
    for y in g.list.top()..g.list.bottom() {
        // The selected row may draw a band of its own, so its cells are the one place the page
        // may give way.
        let on_selected = selected.is_some_and(|key| {
            activity_row_at(state, &look, body, g.list.x, y) == Some(key.clone())
        });
        if on_selected {
            continue;
        }
        for x in g.list.left()..g.list.right() {
            let drawn = &cells[(x, y)];
            if CHIPS.contains(&drawn.bg) {
                continue;
            }
            assert_eq!(
                drawn.bg,
                Color::Reset,
                "{size} list ({x},{y}) draws {:?} off the page",
                drawn.symbol()
            );
        }
    }
}

/// Asserts the dock keeps its rule on the page and raises every row under it, so the docked facts
/// read as a sheet below the list rather than as a band of the page.
fn assert_dock(size: &str, g: &Geometry, cells: &Buffer) {
    let dock = g.dock.unwrap_or_else(|| panic!("{size} draws no dock"));
    for x in dock.left()..dock.right() {
        let drawn = &cells[(x, dock.y)];
        assert_eq!(
            drawn.bg,
            Color::Reset,
            "{size} dock rule ({x},{}) draws {:?} off the page",
            dock.y,
            drawn.symbol()
        );
    }
    for y in dock.y.saturating_add(1)..dock.bottom() {
        for x in dock.left()..dock.right() {
            let drawn = &cells[(x, y)];
            assert_eq!(
                drawn.bg,
                RAISED,
                "{size} dock ({x},{y}) does not raise this cell: {:?}",
                drawn.symbol()
            );
        }
    }
}

/// Asserts a body with no room for the detail draws no raised cell at all, so the fill never
/// reaches a pane that holds no sheet.
fn assert_neither(size: &str, body: Rect, g: &Geometry, cells: &Buffer) {
    assert!(
        g.detail.is_none(),
        "{size} draws a detail column it has no width for"
    );
    assert!(g.dock.is_none(), "{size} docks a detail it has no rows for");
    for y in body.top()..body.bottom() {
        for x in body.left()..body.right() {
            let drawn = &cells[(x, y)];
            assert_ne!(
                drawn.bg,
                RAISED,
                "{size} body ({x},{y}) raises a cell with no detail: {:?}",
                drawn.symbol()
            );
        }
    }
}

/// Asserts a mono screen holds no fill over the whole pane body and draws the words the colour
/// frame draws, so the facts read without the sheet carrying them. The bot's tile is the one part
/// that spells itself differently without a fill, by its bracketed stand-in.
fn assert_mono(size: &str, body: Rect, g: &Geometry, colour: &Buffer, mono: &Buffer) {
    let tile = tile_rect(g);
    for y in body.top()..body.bottom() {
        for x in body.left()..body.right() {
            assert_eq!(
                mono[(x, y)].bg,
                Color::Reset,
                "{size} mono ({x},{y}) keeps a fill"
            );
            if on_part(tile, x, y) {
                continue;
            }
            assert_eq!(
                mono[(x, y)].symbol(),
                colour[(x, y)].symbol(),
                "{size} mono ({x},{y}) draws {:?} where the colour frame draws {:?}",
                mono[(x, y)].symbol(),
                colour[(x, y)].symbol()
            );
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 4. THE TEST
// ───────────────────────────────────────────────────────────────────

/// The selected row's facts stand on the raised surface beside a wide list or in the dock under a
/// narrow one, the list beside a column stays on the page and a body with no room for either
/// raises nothing. A mono screen keeps no fill and draws the words the colour frame draws apart
/// from the tile's bracketed stand-in.
#[test]
fn dl_07_detail_is_raised_and_the_list_is_not() {
    for (cols, rows, kind, placement) in SIZES {
        let size = format!("{cols}x{rows}");
        let mut state = base(cols, rows, Tab::Activity);
        land(&mut state, Payload::Activity(activity_fixture()));
        press(&mut state, Key::Down);
        assert!(
            state.activity_view.selected.is_some(),
            "{size} selects no activity row to read"
        );
        // The pane is laid out in the body the frame splits for it, so the geometry a case reads
        // is the one the paint used.
        let body = body_rect(&state);
        let g = geometry(body, kind);
        let colour_options = Options {
            tier: Tier::Rgb,
            ..Options::default()
        };
        let mono_options = Options {
            mono: true,
            tier: Tier::Rgb,
            ..Options::default()
        };
        let colour = shell(&state, &colour_options);
        let mono = shell(&state, &mono_options);

        match placement {
            Placement::Column => {
                assert_column(&size, body, &g, &colour);
                assert_list_on_page(&size, &state, body, &g, &colour, &colour_options);
            }
            Placement::Dock => assert_dock(&size, &g, &colour),
            Placement::Neither => assert_neither(&size, body, &g, &colour),
        }
        assert_mono(&size, body, &g, &colour, &mono);
    }
}
