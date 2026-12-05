// ───────────────────────────────────────────────────────────────────
// MODULE: Raised Panel Rectangle Tests
// ───────────────────────────────────────────────────────────────────

//! A docked panel stands on the raised surface and keeps its rule on the page, so the panel reads
//! as a sheet lifted off the page while a mono screen draws the words alone.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::{BotId, ItemId, Tab};
use bots_tui::keys::Key;
use bots_tui::layout::frame::{bands, split_body};
use bots_tui::layout::overlay::{rule_rows, split};
use bots_tui::layout::palette;
use bots_tui::model::{InboxItem, ItemState, Routine};
use bots_tui::state::{Overlay, Palette, Payload, Phase, Size, State};
use bots_tui::style::look::Tier;
use bots_tui::Options;

/// The fill the raised surface draws at the truecolor tier on the fixed dark pairs.
const RAISED: Color = Color::Rgb(0x26, 0x26, 0x26);

/// The clock the answer panel is built against, so its facts carry a fixed age.
const PANEL_NOW: i64 = 1_795_641_244_000;

/// The two sizes every panel is read at: the wide body and the portrait one.
const SIZES: [(u16, u16); 2] = [(140, 40), (46, 36)];

// ───────────────────────────────────────────────────────────────────
// 1. STATE BUILDERS
// ───────────────────────────────────────────────────────────────────

/// The decision item the answer panel opens: one question and no replies of its own.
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

/// The answer panel on the decision item, its shortcuts live.
fn answer_panel(cols: u16, rows: u16) -> State {
    let item = hello_item();
    State {
        size: Size { cols, rows },
        now: PANEL_NOW,
        active_tab: Tab::Inbox,
        overlay: Some(Overlay {
            item_id: item.id.clone(),
            options: item.options.clone(),
            item,
            phase: Phase::Idle,
            buffer: String::new(),
            caret: 0,
            rerun: None,
        }),
        ..State::default()
    }
}

/// The command menu open on a filter that keeps the routines tab's verbs.
fn menu_panel(cols: u16, rows: u16) -> State {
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

/// The help panel open over a landed activity read.
fn help_panel(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Activity);
    press(&mut state, Key::Char('?'));
    state
}

/// The theme list open over the hello conversation, on the theme the screen opened with.
fn theme_list_panel(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Chat);
    state.chat_view.bot = Some(BotId("hello".to_string()));
    land(&mut state, Payload::Chat(chat_fixture()));
    press(&mut state, Key::Alt('t'));
    state
}

// ───────────────────────────────────────────────────────────────────
// 2. THE PANEL'S PLACE
// ───────────────────────────────────────────────────────────────────

/// The docked panel a case reads, so one placement finds the rectangle the screen gives it.
#[derive(Clone, Copy)]
enum Docked {
    /// The answer panel, which docks under the list it opens over.
    Answer,
    /// The command menu.
    Menu,
    /// The help panel.
    Help,
    /// The theme list.
    Themes,
}

impl Docked {
    /// The panel's name, so a failure says which one broke.
    fn name(self) -> &'static str {
        match self {
            Docked::Answer => "the answer panel",
            Docked::Menu => "the command menu",
            Docked::Help => "the help panel",
            Docked::Themes => "the theme list",
        }
    }
}

/// The panel's own rectangle and the rule rows its top takes, placed the way the frame places
/// them: the body's main pane, then the panel the layout gives that pane.
fn place(state: &State, docked: Docked) -> (Rect, u16) {
    let body = bands(Rect::new(0, 0, state.size.cols, state.size.rows)).body;
    let main = split_body(body, state.column_width()).main;
    if let Docked::Answer = docked {
        // The answer panel splits the pane itself rather than docking into it, so its own rule
        // count is the one the pane reads.
        let (_, panel) = split(main, state);
        return (panel, rule_rows(main));
    }
    // The menu and the help panel dock into the rectangle the Chat input leaves them, so that
    // rectangle is the one their rule count is read at.
    let body = palette::panels_main(state, main);
    let panel = match docked {
        Docked::Menu => palette::menu(state, body).panel,
        Docked::Help => palette::help(state, body).panel,
        Docked::Themes => palette::themes(state, body),
        Docked::Answer => unreachable!("the answer panel is placed above"),
    };
    (panel, rule_rows(body))
}

// ───────────────────────────────────────────────────────────────────
// 3. THE ASSERTION
// ───────────────────────────────────────────────────────────────────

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

/// Asserts every cell of the panel's rectangle under its rule stands on the raised fill and that
/// the rule row keeps the page, then that a mono draw of the same state keeps no fill and moves no
/// glyph.
///
/// Catches a panel that never raises its rows, a paint that runs under the rule and leaves the
/// panel with no edge, a word drawn in the page's ink on a fill it would vanish into and a mono
/// screen that keeps a fill or draws another word than the colour frame does.
fn assert_rectangle_raised(docked: Docked, state: &State) {
    let (cols, rows) = (state.size.cols, state.size.rows);
    let size = format!("{cols}x{rows}");
    let name = docked.name();
    let (rect, rule) = place(state, docked);
    assert!(
        rect.width > 0 && rect.height > 0,
        "{name} at {size} draws no rectangle"
    );
    let colour = shell(
        state,
        &Options {
            tier: Tier::Rgb,
            ..Options::default()
        },
    );
    let mono = shell(
        state,
        &Options {
            mono: true,
            tier: Tier::Rgb,
            ..Options::default()
        },
    );
    let raised_from = rect.y.saturating_add(rule);
    for y in rect.y..rect.bottom() {
        for x in rect.x..rect.right() {
            let cell = format!("({x},{y})");
            let drawn = &colour[(x, y)];
            if y < raised_from {
                assert_eq!(
                    drawn.bg,
                    Color::Reset,
                    "{name} at {size} {cell} leaves its rule off the page: {:?}",
                    drawn.symbol()
                );
            } else {
                // The command menu's armed entry stands on the selection band, which runs across
                // the panel's whole row, so that row is checked as banded rather than raised.
                let armed = matches!(docked, Docked::Menu)
                    && (rect.x..rect.right()).any(|column| colour[(column, y)].symbol() == "❯");
                if armed {
                    assert_ne!(
                        drawn.bg, RAISED,
                        "{name} at {size} {cell} leaves the armed entry unbanded"
                    );
                    assert_ne!(
                        drawn.bg,
                        Color::Reset,
                        "{name} at {size} {cell} on the page"
                    );
                    continue;
                }
                assert_eq!(
                    drawn.bg,
                    RAISED,
                    "{name} at {size} {cell} does not raise this cell: {:?}",
                    drawn.symbol()
                );
                if drawn.symbol() != " " {
                    assert_ne!(
                        drawn.fg,
                        Color::Reset,
                        "{name} at {size} {cell} draws {:?} in the page's ink",
                        drawn.symbol()
                    );
                }
            }
            assert_eq!(
                mono[(x, y)].bg,
                Color::Reset,
                "{name} at {size} {cell} keeps a fill under mono"
            );
            assert_eq!(
                mono[(x, y)].symbol(),
                drawn.symbol(),
                "{name} at {size} {cell} draws {:?} under mono where the colour frame draws {:?}",
                mono[(x, y)].symbol(),
                drawn.symbol()
            );
        }
    }
}

/// The answer panel, the command menu, the help panel and the theme list each stand on the raised
/// surface under one rule, at the wide body and the portrait one.
#[test]
fn dl_06_open_panel_rectangle_is_raised() {
    for (cols, rows) in SIZES {
        for (docked, state) in [
            (Docked::Answer, answer_panel(cols, rows)),
            (Docked::Menu, menu_panel(cols, rows)),
            (Docked::Help, help_panel(cols, rows)),
            (Docked::Themes, theme_list_panel(cols, rows)),
        ] {
            assert_rectangle_raised(docked, &state);
        }
    }
}
