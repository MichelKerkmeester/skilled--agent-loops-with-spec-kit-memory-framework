// ───────────────────────────────────────────────────────────────────
// MODULE: Selection Band Tests
// ───────────────────────────────────────────────────────────────────

//! A selected row reads as one band from the list's first column to its last on every line of the
//! row, and the band is never the only thing that says which row it is: the focus mark and the
//! bold name stay, and a screen that keeps no fill draws the very same words.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::Terminal;

use super::support::*;
use bots_tui::components::pane_frame::list_rect;
use bots_tui::ids::{BotId, Tab};
use bots_tui::keys::Key;
use bots_tui::layout::frame::{bands, body_rect, split_body};
use bots_tui::layout::overlay::split;
use bots_tui::layout::palette;
use bots_tui::layout::pane::PaneKind;
use bots_tui::model::ItemState;
use bots_tui::state::{
    chat_bots, palette_armed, ActivityKey, ChatMode, Help, Overlay, Palette, Payload, Phase, State,
};
use bots_tui::style::look::Tier;
use bots_tui::Options;

/// The fill the raised surface draws at the truecolor tier, which the band is never.
const RAISED: Color = Color::Rgb(0x26, 0x26, 0x26);

/// The fill a bot's tile draws on, which the bracketed stand-in replaces where a look keeps none.
const TILE: Color = Color::Rgb(0x50, 0x50, 0x50);

/// The glyph a selected row and an armed menu entry open with.
const FOCUS: char = '\u{276f}';

/// The two mockup bodies and the floor, so a band is read at the widest list, the split one and
/// the narrowest the shell draws.
const SIZES: [(u16, u16); 3] = [(140, 40), (120, 40), (24, 8)];

// ───────────────────────────────────────────────────────────────────
// 1. THE DRAW
// ───────────────────────────────────────────────────────────────────

/// The two state chips' fills: a needs-you or failed glyph keeps its own one-cell chip wherever it
/// stands, so a cell carrying one is the glyph's and not the surface's.
const CHIPS: [Color; 2] = [Color::Rgb(0xd7, 0x77, 0x57), Color::Rgb(0xff, 0x6b, 0x80)];

/// The options a band is read at: the richest tier, where every surface draws its fill.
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

// ───────────────────────────────────────────────────────────────────
// 2. THE RECTANGLES
// ───────────────────────────────────────────────────────────────────

/// The rows the main pane keeps while a panel is open, read the way the shell reads them.
fn pane_of(state: &State) -> Rect {
    let (kept, _) = split(body_rect(state), state);
    palette::pane(state, kept)
}

/// The rectangle a list draws its lines into, so the band's two ends are the list's own.
///
/// A panel takes the bottom of the pane, so the rectangle is read inside the rows the pane keeps.
fn list_of(state: &State) -> Rect {
    let kind = match state.active_tab {
        Tab::Chat if state.sidebar() => PaneKind::SidebarPage,
        Tab::Chat => PaneKind::Chat,
        _ if state.sidebar() => PaneKind::SidebarList,
        _ => PaneKind::List,
    };
    // The chat names itself on the body's first row and a list draws its caption as its own first
    // line, so only the chat gives the caption and the blank row under it up.
    list_rect(pane_of(state), kind, state.active_tab == Tab::Chat)
}

/// The column of bots, present where the body is wide enough to spare it and has read one.
fn sidebar_of(state: &State) -> Option<Rect> {
    let body = bands(Rect::new(0, 0, state.size.cols, state.size.rows)).body;
    split_body(body, state.column_width()).sidebar
}

/// The rectangle a docked panel draws in: the answer panel's own split, or the menu's and the help
/// panel's dock under the pane.
fn panel_of(state: &State) -> Rect {
    let main = body_rect(state);
    if state.overlay.is_some() {
        let (_, panel) = split(main, state);
        return panel;
    }
    let body = palette::panels_main(state, main);
    if state.palette.is_some() {
        return palette::menu(state, body).panel;
    }
    palette::help(state, body).panel
}

// ───────────────────────────────────────────────────────────────────
// 3. THE ASSERTIONS
// ───────────────────────────────────────────────────────────────────

/// One row of a rectangle as its cells read.
fn row_of(cells: &Buffer, rect: Rect, row: u16) -> String {
    (rect.left()..rect.right())
        .map(|x| cells[(x, row)].symbol())
        .collect()
}

/// The cell a mark is drawn in inside a rectangle, absent where the rectangle draws none.
fn mark_cell(cells: &Buffer, rect: Rect, mark: char) -> Option<(u16, u16)> {
    for row in rect.top()..rect.bottom() {
        for x in rect.left()..rect.right() {
            if cells[(x, row)].symbol() == mark.to_string() {
                return Some((x, row));
            }
        }
    }
    None
}

/// The cell a mark stands in and the fill behind it, read off the drawn buffer.
///
/// The fill is read from the frame and never from the sheet, so a case proves what the screen
/// draws. The page and the raised surface are refused, because a mark on either says the band was
/// not painted under it.
fn band_at(size: &str, case: &str, cells: &Buffer, rect: Rect, mark: char) -> (u16, u16, Color) {
    let (x, row) = mark_cell(cells, rect, mark).unwrap_or_else(|| {
        panic!(
            "{case} at {size} draws no {mark:?} in {rect:?}: {}",
            row_of(cells, rect, rect.top())
        )
    });
    let fill = cells[(x, row)].bg;
    assert_ne!(
        fill,
        Color::Reset,
        "{case} at {size} ({x},{row}) draws {mark:?} on the page"
    );
    assert_ne!(
        fill, RAISED,
        "{case} at {size} ({x},{row}) draws {mark:?} on the raised fill"
    );
    (x, row, fill)
}

/// The fill the band draws in a frame whose list keeps no mark, read off the sidebar's shown bot,
/// which keeps its band while a panel holds the keys.
fn shown_bot_fill(size: &str, case: &str, state: &State, cells: &Buffer) -> Color {
    let sidebar = sidebar_of(state)
        .unwrap_or_else(|| panic!("{case} at {size} draws no sidebar to read the band's fill off"));
    // The shown bot's lines stand on the band, the one fill the column draws.
    (sidebar.top()..sidebar.bottom())
        .flat_map(|y| (sidebar.left()..sidebar.right()).map(move |x| (x, y)))
        .map(|(x, y)| cells[(x, y)].bg)
        .find(|fill| *fill != Color::Reset && *fill != RAISED)
        .unwrap_or_else(|| panic!("{case} at {size} bands no bot in the column {sidebar:?}"))
}

/// Asserts every cell of one row of a rectangle stands on the band and every glyph on it keeps an
/// ink of its own, so no word vanishes into the fill it was lifted onto.
fn assert_banded(size: &str, case: &str, cells: &Buffer, rect: Rect, row: u16, fill: Color) {
    for x in rect.left()..rect.right() {
        let cell = &cells[(x, row)];
        if CHIPS.contains(&cell.bg) {
            continue;
        }
        assert_eq!(
            cell.bg,
            fill,
            "{case} at {size} ({x},{row}) draws {:?} off the band",
            cell.symbol()
        );
        // A cell the row leaves blank carries no ink, so only a drawn glyph is asked for one.
        if cell.symbol() != " " {
            assert_ne!(
                cell.fg,
                Color::Reset,
                "{case} at {size} ({x},{row}) draws {:?} in the page's ink",
                cell.symbol()
            );
        }
    }
}

/// Asserts no cell of a rectangle stands on the band, but for one row a case allows.
fn assert_no_band(
    size: &str,
    case: &str,
    cells: &Buffer,
    rect: Rect,
    fill: Color,
    except: Option<u16>,
) {
    for row in rect.top()..rect.bottom() {
        if Some(row) == except {
            continue;
        }
        for x in rect.left()..rect.right() {
            let cell = &cells[(x, row)];
            assert_ne!(
                cell.bg,
                fill,
                "{case} at {size} ({x},{row}) draws {:?} on the band",
                cell.symbol()
            );
        }
    }
}

/// Asserts the band stands on one row of the list and on no other row of the body, but for the
/// sidebar's shown bot, whose own mark keeps its band where the list's mark goes.
fn assert_band_only_here(
    size: &str,
    case: &str,
    state: &State,
    cells: &Buffer,
    list: Rect,
    row: u16,
    fill: Color,
) {
    let (cols, rows) = (state.size.cols, state.size.rows);
    let sidebar = sidebar_of(state);
    // The active tab's chip shares the band's fill on a light page, so the rows the band may stray
    // onto are the body's, under the strip.
    for y in 1..rows {
        for x in 0..cols {
            if cells[(x, y)].bg != fill {
                continue;
            }
            let selected = y == row && x >= list.left() && x < list.right();
            let shown = sidebar.is_some_and(|rect| {
                x >= rect.left() && x < rect.right() && y >= rect.top() && y < rect.bottom()
            });
            assert!(
                selected || shown,
                "{case} at {size} ({x},{y}) draws {:?} on the band off its selected row",
                cells[(x, y)].symbol()
            );
        }
    }
}

/// The bot the selected activity row names, so a case reads the name the band weights.
fn selected_bot(state: &State) -> String {
    match state
        .activity_view
        .selected
        .as_ref()
        .expect("the activity list holds a selected row")
    {
        ActivityKey::Run { bot_id, .. } | ActivityKey::Slot { bot_id, .. } => bot_id.clone(),
        ActivityKey::Heading { group } => panic!("the selection stands on the {group} heading"),
    }
}

/// Asserts the selected row's name draws in the band's weight, so the row still reads as chosen
/// where the fill cannot be drawn.
fn assert_name_bold(size: &str, case: &str, cells: &Buffer, rect: Rect, row: u16, bot: &str) {
    let drawn = row_of(cells, rect, row);
    let at = drawn.find(bot).unwrap_or_else(|| {
        panic!("{case} at {size} row {row} draws no {bot:?} on the band: {drawn:?}")
    });
    let x = rect.left()
        + u16::try_from(drawn[..at].chars().count())
            .expect("a frame row holds fewer than 65536 columns");
    assert!(
        cells[(x, row)].modifier.contains(Modifier::BOLD),
        "{case} at {size} ({x},{row}) draws the name {:?} in no weight",
        cells[(x, row)].symbol()
    );
}

/// Asserts a mono draw of one state keeps no fill at all and moves no glyph, but for the bot's
/// tile, whose bracketed stand-in is the one word a fill spells differently.
fn assert_mono(size: &str, case: &str, state: &State) {
    let (cols, rows) = (state.size.cols, state.size.rows);
    let drawn = shell(state, &colour());
    let plain = shell(state, &mono());
    for y in 0..rows {
        for x in 0..cols {
            let cell = &drawn[(x, y)];
            let bare = &plain[(x, y)];
            assert_eq!(
                bare.bg,
                Color::Reset,
                "{case} at {size} ({x},{y}) keeps a fill under mono"
            );
            if cell.bg == TILE {
                continue;
            }
            assert_eq!(
                bare.symbol(),
                cell.symbol(),
                "{case} at {size} ({x},{y}) draws {:?} under mono where the colour frame draws {:?}",
                bare.symbol(),
                cell.symbol()
            );
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 4. THE TEST
// ───────────────────────────────────────────────────────────────────

/// The selected row of a list stands on the selection band from the list's first column to its
/// last on every line of the row, and the band is not what carries the meaning: the focus mark and
/// the bold name stay, a panel that takes the keys takes the band with the mark, and a mono screen
/// draws the same words on the page.
#[test]
fn dl_08_selected_row_is_banded_edge_to_edge() {
    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");

        // The activity list's selected row, one line of a row that waits on no answer.
        let mut state = base(cols, rows, Tab::Activity);
        land(&mut state, Payload::Activity(activity_fixture()));
        press(&mut state, Key::Down);
        let cells = shell(&state, &colour());
        let list = list_of(&state);
        let (_, row, fill) = band_at(&size, "the activity row", &cells, list, FOCUS);
        assert_banded(&size, "the activity row", &cells, list, row, fill);
        assert_name_bold(
            &size,
            "the activity row",
            &cells,
            list,
            row,
            &selected_bot(&state),
        );
        assert_band_only_here(&size, "the activity row", &state, &cells, list, row, fill);
        assert_mono(&size, "the activity row", &state);

        // A row that waits on an answer draws its question under its name, and the question is
        // part of the row, so both of its lines carry the band.
        let mut state = base(cols, rows, Tab::Activity);
        land(&mut state, Payload::Inbox(inbox_fixture()));
        land(&mut state, Payload::Activity(activity_fixture()));
        press(&mut state, Key::Down);
        let bot = selected_bot(&state);
        let question = state
            .inbox
            .rows
            .iter()
            .find(|item| item.state == ItemState::Open && item.bot_id == bot)
            .map(|item| item.question.clone())
            .unwrap_or_else(|| {
                panic!("{bot:?} at {size} waits on no open item to draw under its name")
            });
        let cells = shell(&state, &colour());
        let list = list_of(&state);
        let (_, row, fill) = band_at(&size, "the needs-you row", &cells, list, FOCUS);
        assert_banded(&size, "the needs-you row", &cells, list, row, fill);
        let under = row + 1;
        let drawn = row_of(&cells, list, under);
        assert!(
            drawn.contains(&question),
            "the needs-you row at {size} ({}, {under}) draws no {question:?} under its name: {drawn:?}",
            list.left()
        );
        assert_banded(
            &size,
            "the needs-you row's question",
            &cells,
            list,
            under,
            fill,
        );
        assert_mono(&size, "the needs-you row", &state);
    }

    // A panel that holds the keys takes the focus mark out of the list, and the band follows the
    // mark, so neither the pane above the panel nor the panel's own rows stands on it. The
    // sidebar's shown bot keeps its band, because the mark beside it stays.
    let (cols, rows) = (140u16, 40u16);
    let size = format!("{cols}x{rows}");
    let item = inbox_fixture()
        .into_iter()
        .next()
        .expect("the inbox fixture lists an item");

    let mut answered = base(cols, rows, Tab::Inbox);
    land(&mut answered, Payload::Inbox(inbox_fixture()));
    answered.inbox_view.selected = Some(item.id.clone());
    answered.overlay = Some(Overlay {
        item_id: item.id.clone(),
        options: item.options.clone(),
        item: item.clone(),
        phase: Phase::Idle,
        buffer: String::new(),
        caret: 0,
        rerun: None,
    });

    let mut helped = base(cols, rows, Tab::Activity);
    land(&mut helped, Payload::Activity(activity_fixture()));
    press(&mut helped, Key::Down);
    helped.help = Some(Help::default());

    let mut menued = base(cols, rows, Tab::Routines);
    land(&mut menued, Payload::Routines(routines_fixture()));
    menued.routines_view.selected = routines_fixture()
        .first()
        .map(|routine| routine.bot_id.clone());
    menued.palette = Some(Palette::default());

    for (case, state, arms) in [
        ("the answer panel", &answered, false),
        ("the help panel", &helped, false),
        ("the command menu", &menued, true),
    ] {
        let cells = shell(state, &colour());
        let fill = shown_bot_fill(&size, case, state, &cells);
        let pane = pane_of(state);
        assert!(
            mark_cell(&cells, pane, FOCUS).is_none(),
            "{case} at {size} leaves the list's focus mark in the pane {pane:?}, and the band follows the mark"
        );
        assert_no_band(&size, case, &cells, pane, fill, None);
        let panel = panel_of(state);
        // The entry Enter runs is the one row a panel may band, and it is the menu's own mark.
        let armed = arms.then(|| band_at(&size, case, &cells, panel, FOCUS).1);
        assert_no_band(&size, case, &cells, panel, fill, armed);
        assert_mono(&size, case, state);
    }

    // The command menu bands the row Enter runs. An empty filter names nothing to narrow, so the
    // top row is the one Enter runs and its band runs the panel's whole width.
    assert!(
        palette_armed(&menued),
        "an empty filter at {size} arms no row, and the top row is the one Enter runs"
    );
    let cells = shell(&menued, &colour());
    let panel = panel_of(&menued);
    let (_, row, fill) = band_at(&size, "the armed entry", &cells, panel, FOCUS);
    assert_banded(&size, "the armed entry", &cells, panel, row, fill);

    // A typed word that names a command arms its entry, and the letters the filter matched keep
    // the menu's weight.
    let mut typed = base(cols, rows, Tab::Routines);
    land(&mut typed, Payload::Routines(routines_fixture()));
    typed.routines_view.selected = routines_fixture()
        .first()
        .map(|routine| routine.bot_id.clone());
    typed.palette = Some(Palette {
        filter: "run".to_string(),
        ..Palette::default()
    });
    assert!(
        palette_armed(&typed),
        "a typed word that names a command arms no row at {size}"
    );
    let cells = shell(&typed, &colour());
    let panel = panel_of(&typed);
    let (x, row, fill) = band_at(&size, "the typed entry", &cells, panel, FOCUS);
    assert_banded(&size, "the typed entry", &cells, panel, row, fill);
    let drawn = row_of(&cells, panel, row);
    assert!(
        drawn.starts_with(&format!("{FOCUS} run")),
        "the typed entry at {size} row {row} draws no command the filter names: {drawn:?}"
    );
    // The name follows the mark and its space, and the three letters the filter matched carry the
    // menu's weight.
    for step in 0..3 {
        let at = x + 2 + step;
        assert!(
            cells[(at, row)].modifier.contains(Modifier::BOLD),
            "the typed entry at {size} ({at},{row}) draws the matched letter {:?} in no weight",
            cells[(at, row)].symbol()
        );
    }
    assert_mono(&size, "the typed entry", &typed);

    // A filter whose matches all land inside a word arms no row, so the menu draws no mark and no
    // band at all.
    let mut unarmed = base(cols, rows, Tab::Routines);
    land(&mut unarmed, Payload::Routines(routines_fixture()));
    unarmed.routines_view.selected = routines_fixture()
        .first()
        .map(|routine| routine.bot_id.clone());
    unarmed.palette = Some(Palette {
        filter: "able".to_string(),
        ..Palette::default()
    });
    assert!(
        !palette_armed(&unarmed),
        "a match inside a word arms a row at {size}"
    );
    let cells = shell(&unarmed, &colour());
    let panel = panel_of(&unarmed);
    assert!(
        mark_cell(&cells, panel, FOCUS).is_none(),
        "the unarmed menu at {size} draws a focus mark in {panel:?}"
    );
    let fill = shown_bot_fill(&size, "the unarmed menu", &unarmed, &cells);
    assert_no_band(&size, "the unarmed menu", &cells, panel, fill, None);
    assert_no_band(
        &size,
        "the unarmed menu",
        &cells,
        pane_of(&unarmed),
        fill,
        None,
    );
    assert_mono(&size, "the unarmed menu", &unarmed);

    // The Chat bot picker marks the bot Enter picks with the focus mark, so its row is banded
    // across the picker's own list.
    let (cols, rows) = (80u16, 24u16);
    let size = format!("{cols}x{rows}");
    let mut state = base(cols, rows, Tab::Chat);
    state.chat_view.mode = ChatMode::Picking;
    state.chat_view.bot = None;
    state.chat_view.picker_selected = Some(BotId("digest".to_string()));
    let listed = chat_bots(&state);
    assert!(
        listed.len() >= 2,
        "the picker at {size} lists {} bot(s), and a picker shows two or more",
        listed.len()
    );
    let cells = shell(&state, &colour());
    let list = list_of(&state);
    let (x, row, fill) = band_at(&size, "the picker", &cells, list, FOCUS);
    assert_banded(&size, "the picker", &cells, list, row, fill);
    let drawn = row_of(&cells, list, row);
    assert!(
        drawn.contains("digest"),
        "the picker at {size} row {row} marks no highlighted bot: {drawn:?}"
    );
    assert!(
        cells[(x + 2, row)].modifier.contains(Modifier::BOLD),
        "the picker at {size} ({}, {row}) draws the bot {:?} in no weight",
        x + 2,
        cells[(x + 2, row)].symbol()
    );
    assert_band_only_here(&size, "the picker", &state, &cells, list, row, fill);
    assert_mono(&size, "the picker", &state);
}
