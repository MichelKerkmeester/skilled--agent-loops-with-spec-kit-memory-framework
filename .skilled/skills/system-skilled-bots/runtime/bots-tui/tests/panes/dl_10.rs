// ───────────────────────────────────────────────────────────────────
// MODULE: Open Ask Tests
// ───────────────────────────────────────────────────────────────────

//! An open ask fills its own block of the detail column, every line the question and the words
//! under it wrap to, one column in from the raised sheet's edges and with no border. The dock,
//! the whole detail page and a closed item draw no ask fill, and a mono screen keeps none.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::Terminal;

use super::support::*;
use bots_tui::components::inbox_row::is_open;
use bots_tui::ids::{ItemId, Tab};
use bots_tui::keys::Key;
use bots_tui::layout::frame::body_rect;
use bots_tui::layout::pane::{geometry, Geometry, PaneKind};
use bots_tui::model::{InboxItem, ItemState};
use bots_tui::state::{ActivityKey, AnswerOk, Payload, Scope, State};
use bots_tui::style::look::Tier;
use bots_tui::update::answers::on_answered;
use bots_tui::Options;

/// The fill the raised sheet draws at the truecolor tier on the fixed dark pairs.
const RAISED: Color = Color::Rgb(0x26, 0x26, 0x26);

/// The fill a bot's tile draws on, which the bracketed stand-in replaces where a look keeps none.
const TILE: Color = Color::Rgb(0xd7, 0xd7, 0xff);

/// The glyph a selected row opens with, whose cell carries the selection band's fill.
const FOCUS: char = '\u{276f}';

/// The two frames the detail column is read at: the split list and the same list beside the bots
/// sidebar.
const SIZES: [(u16, u16); 2] = [(120, 40), (140, 40)];

/// The options the inbox case offers, four of them so every option takes one row of the ask.
const OPTIONS: [&str; 4] = ["ship it", "hold it", "ask later", "drop it"];

/// A question that wraps to three lines in the column, so the ask proves it fills every line its
/// words take rather than only the line its first word stands on.
const LONG_QUESTION: &str = "Roll the staging release out to every host in the smoke fleet then hand the same build to production after the checks pass";

// ───────────────────────────────────────────────────────────────────
// 1. THE DRAW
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
// 2. THE STATE
// ───────────────────────────────────────────────────────────────────

/// The activity tab with a needs-you row selected, its bot's open item landed beside it, so the
/// column draws the ask the selected row waits on.
fn needs_you(cols: u16, rows: u16) -> State {
    let mut state = base(cols, rows, Tab::Activity);
    land(&mut state, Payload::Inbox(inbox_fixture()));
    land(&mut state, Payload::Activity(activity_fixture()));
    press(&mut state, Key::Down);
    assert!(
        state.activity_view.selected.is_some(),
        "the activity list at {cols}x{rows} selects no row to draw an ask for"
    );
    state
}

/// The bot the selected activity row names.
fn selected_bot(size: &str, case: &str, state: &State) -> String {
    match state.activity_view.selected.as_ref() {
        Some(ActivityKey::Run { bot_id, .. } | ActivityKey::Slot { bot_id, .. }) => bot_id.clone(),
        Some(ActivityKey::Heading { .. }) | None => {
            panic!("{case} at {size} selects no activity row to read the ask off")
        }
    }
}

/// The open item the selected row's bot waits on, which the column draws as the ask.
fn open_item_of(size: &str, case: &str, state: &State) -> InboxItem {
    let bot = selected_bot(size, case, state);
    state
        .inbox
        .rows
        .iter()
        .find(|item| item.bot_id == bot && is_open(state, item))
        .cloned()
        .unwrap_or_else(|| panic!("{case} at {size} waits on no open item for {bot:?}"))
}

/// The kind of body a list tab draws, read the way the shell reads it, so a case lays its
/// geometry out in the rectangle the paint used.
fn kind_of(state: &State) -> PaneKind {
    if state.sidebar() {
        PaneKind::SidebarList
    } else {
        PaneKind::List
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. THE RECTANGLES AND THE FILLS
// ───────────────────────────────────────────────────────────────────

/// One row of a rectangle as its cells read.
fn row_of(cells: &Buffer, rect: Rect, row: u16) -> String {
    (rect.left()..rect.right())
        .map(|x| cells[(x, row)].symbol())
        .collect()
}

/// The rectangle the raised sheet covers: one column left of the detail column, out to the
/// pane's right edge, over every row of the body.
fn raised_rect(size: &str, case: &str, body: Rect, g: &Geometry) -> Rect {
    let detail = g
        .detail
        .unwrap_or_else(|| panic!("{case} at {size} draws no detail column"));
    // The ask fills the detail pane inside its rule, the padding column on each side included.
    let left = detail.x.saturating_sub(1);
    Rect::new(left, body.y, detail.width.saturating_add(2), body.height)
}

/// The row of the detail column that holds a needle, so a case reads the row it names.
fn detail_row(size: &str, case: &str, g: &Geometry, cells: &Buffer, needle: &str) -> u16 {
    let detail = g
        .detail
        .unwrap_or_else(|| panic!("{case} at {size} draws no detail column"));
    (detail.top()..detail.bottom())
        .find(|&y| row_of(cells, detail, y).contains(needle))
        .unwrap_or_else(|| panic!("{case} at {size} draws no {needle:?} in the detail column"))
}

/// The fill the selection band draws, read off the cell the list's focus mark stands in. The page
/// and the raised sheet are refused, because a mark on either says no band was painted under it.
fn band_fill(size: &str, case: &str, g: &Geometry, cells: &Buffer) -> Color {
    let (x, y) = (g.list.top()..g.list.bottom())
        .find_map(|y| {
            (g.list.left()..g.list.right())
                .find(|&x| cells[(x, y)].symbol() == FOCUS.to_string())
                .map(|x| (x, y))
        })
        .unwrap_or_else(|| panic!("{case} at {size} draws no focus mark in the list"));
    let fill = cells[(x, y)].bg;
    assert_ne!(
        fill,
        Color::Reset,
        "{case} at {size} ({x},{y}) draws the focus mark on the page"
    );
    assert_ne!(
        fill, RAISED,
        "{case} at {size} ({x},{y}) draws the focus mark on the raised fill"
    );
    fill
}

/// The fill an open ask draws on, read at the first glyph of its question's first line in the
/// column, so a case proves what the screen draws rather than what the sheet says.
fn ask_fill(size: &str, case: &str, g: &Geometry, cells: &Buffer, question: &str) -> Color {
    let detail = g
        .detail
        .unwrap_or_else(|| panic!("{case} at {size} draws no detail column"));
    let first = question.split_whitespace().next().unwrap_or(question);
    let row = detail_row(size, case, g, cells, first);
    let x = (detail.left()..detail.right())
        .find(|&x| cells[(x, row)].symbol() != " ")
        .unwrap_or_else(|| panic!("{case} at {size} row {row} draws no glyph of the question"));
    let fill = cells[(x, row)].bg;
    assert_ne!(
        fill,
        Color::Reset,
        "{case} at {size} ({x},{row}) draws the ask on the page"
    );
    assert_ne!(
        fill, RAISED,
        "{case} at {size} ({x},{row}) draws the ask on the raised fill"
    );
    let band = band_fill(size, case, g, cells);
    assert_ne!(
        fill, band,
        "{case} at {size} ({x},{row}) draws the ask on the selection band"
    );
    fill
}

// ───────────────────────────────────────────────────────────────────
// 4. THE ASSERTIONS
// ───────────────────────────────────────────────────────────────────

/// Whether a glyph is one of the box-drawing characters a border is drawn with.
fn is_border(glyph: &str) -> bool {
    glyph.chars().any(|c| matches!(c, '\u{2500}'..='\u{257f}'))
}

/// The rows of the sheet whose cells carry the ask fill.
fn ask_rows(raised: Rect, cells: &Buffer, fill: Color) -> Vec<u16> {
    (raised.top()..raised.bottom())
        .filter(|&y| (raised.left()..raised.right()).any(|x| cells[(x, y)].bg == fill))
        .collect()
}

/// Whether a drawn row holds one of the question's own words, which tells the question's rows
/// from the line that names the ask under them.
fn holds_question(text: &str, question: &str) -> bool {
    let drawn: Vec<&str> = text.split_whitespace().collect();
    question
        .split_whitespace()
        .any(|word| drawn.contains(&word))
}

/// Asserts the ask fills its block of the sheet from one column in to one column short of the
/// far edge, every line the question and the words under it take, and that no cell of it draws a
/// border the mono frame does not.
fn assert_ask_block(
    size: &str,
    case: &str,
    raised: Rect,
    cells: &Buffer,
    plain: &Buffer,
    fill: Color,
) -> Vec<u16> {
    let rows = ask_rows(raised, cells, fill);
    assert!(
        rows.len() >= 2,
        "{case} at {size} fills {} row(s), and the question and the words under it take two",
        rows.len()
    );
    for pair in rows.windows(2) {
        assert_eq!(
            pair[1],
            pair[0] + 1,
            "{case} at {size} fills rows {} and {} with a gap between them",
            pair[0],
            pair[1]
        );
    }
    for &y in &rows {
        for x in raised.left()..raised.right() {
            assert_eq!(
                cells[(x, y)].bg,
                fill,
                "{case} at {size} ({x},{y}) draws {:?} off the ask fill",
                cells[(x, y)].symbol()
            );
        }
        // The pane's rule on each side stands on the page, so the ask's fill stops inside it.
        for x in [raised.left().saturating_sub(1), raised.right()] {
            assert_eq!(
                cells[(x, y)].bg,
                Color::Reset,
                "{case} at {size} ({x},{y}) draws {:?} off the page at the pane's rule",
                cells[(x, y)].symbol()
            );
        }
        for x in raised.left()..raised.right() {
            let cell = &cells[(x, y)];
            if cell.symbol() != " " {
                assert_ne!(
                    cell.fg,
                    Color::Reset,
                    "{case} at {size} ({x},{y}) draws {:?} in the page's ink",
                    cell.symbol()
                );
            }
            if is_border(cell.symbol()) {
                assert_eq!(
                    plain[(x, y)].symbol(),
                    cell.symbol(),
                    "{case} at {size} ({x},{y}) draws the border {:?} that the mono frame does not",
                    cell.symbol()
                );
            }
        }
    }
    rows
}

/// Asserts no cell of the body stands on the ask fill, so a closed ask, a dock and the whole page
/// draw it without the sheet's block.
fn assert_no_ask(size: &str, case: &str, body: Rect, cells: &Buffer, fill: Color) {
    for y in body.top()..body.bottom() {
        for x in body.left()..body.right() {
            assert_ne!(
                cells[(x, y)].bg,
                fill,
                "{case} at {size} ({x},{y}) draws {:?} on the ask fill",
                cells[(x, y)].symbol()
            );
        }
    }
}

/// Asserts a mono frame keeps no fill at all and draws the words the colour frame draws, but for
/// the bot's tile, whose bracketed stand-in is the one word a fill spells differently.
fn assert_mono(size: &str, case: &str, state: &State) {
    let (cols, rows) = (state.size.cols, state.size.rows);
    let drawn = shell(state, &colour());
    let plain = shell(state, &mono());
    for y in 0..rows {
        for x in 0..cols {
            let cell = &drawn[(x, y)];
            assert_eq!(
                plain[(x, y)].bg,
                Color::Reset,
                "{case} at {size} ({x},{y}) keeps a fill under mono"
            );
            if cell.bg == TILE {
                continue;
            }
            assert_eq!(
                plain[(x, y)].symbol(),
                cell.symbol(),
                "{case} at {size} ({x},{y}) draws {:?} under mono where the colour frame draws {:?}",
                plain[(x, y)].symbol(),
                cell.symbol()
            );
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. THE TEST
// ───────────────────────────────────────────────────────────────────

/// An open ask fills its own block of the raised sheet on every line it takes and draws no
/// border, while the dock, the whole page and an item that takes no answer leave every cell off
/// the ask fill and a mono screen keeps no fill at all.
#[test]
fn dl_10_open_ask_is_filled_with_no_border() {
    // The column beside the list, at the split width and beside the bots sidebar.
    let mut column_fill = None;
    for (cols, rows) in SIZES {
        let size = format!("{cols}x{rows}");
        let state = needs_you(cols, rows);
        let body = body_rect(&state);
        let g = geometry(body, kind_of(&state));
        let cells = shell(&state, &colour());
        let plain = shell(&state, &mono());
        let item = open_item_of(&size, "the activity ask", &state);
        let fill = ask_fill(&size, "the activity ask", &g, &cells, &item.question);
        let raised = raised_rect(&size, "the activity ask", body, &g);
        let asked = assert_ask_block(&size, "the activity ask", raised, &cells, &plain, fill);
        // The ask block opens with the question, so its own row is the block's first.
        let question = detail_row(&size, "the activity ask", &g, &cells, &item.question);
        assert_eq!(
            asked.first().copied(),
            Some(question),
            "the activity ask at {size} fills {asked:?}, and its question stands at {question}"
        );
        if cols == 120 {
            column_fill = Some(fill);
        }
    }
    let fill = column_fill.expect("the 120x40 column reads the ask fill");

    // A question long enough to wrap fills every line it takes, not only the first.
    let size = "120x40";
    let mut state = base(120, 40, Tab::Activity);
    land(&mut state, Payload::Activity(activity_fixture()));
    press(&mut state, Key::Down);
    let long = InboxItem {
        id: ItemId("long-ask".to_string()),
        bot_id: selected_bot(size, "the wrapped ask", &state),
        question: LONG_QUESTION.to_string(),
        state: ItemState::Open,
        at: NOW.to_string(),
        expires_at: "2026-11-26T21:12:04.000Z".to_string(),
        ..InboxItem::default()
    };
    land(&mut state, Payload::Inbox(vec![long]));
    let body = body_rect(&state);
    let g = geometry(body, kind_of(&state));
    let cells = shell(&state, &colour());
    let plain = shell(&state, &mono());
    let wrapped = ask_fill(size, "the wrapped ask", &g, &cells, LONG_QUESTION);
    assert_eq!(
        wrapped, fill,
        "the wrapped ask at {size} draws {wrapped:?} where the activity ask draws {fill:?}"
    );
    let raised = raised_rect(size, "the wrapped ask", body, &g);
    let asked = assert_ask_block(size, "the wrapped ask", raised, &cells, &plain, wrapped);
    let detail = g
        .detail
        .unwrap_or_else(|| panic!("the wrapped ask at {size} draws no detail column"));
    let question_rows = asked
        .iter()
        .filter(|&&y| holds_question(&row_of(&cells, detail, y), LONG_QUESTION))
        .count();
    assert!(
        question_rows >= 3,
        "the wrapped ask at {size} fills {question_rows} question row(s) of {asked:?}, and the question wraps to three"
    );

    // The inbox detail draws the question and every option it offers on the ask, and an item a
    // reply or a close has taken out of the open state draws the same block with no fill.
    let size = "120x40";
    let item = InboxItem {
        id: ItemId("pick".to_string()),
        bot_id: "digest".to_string(),
        question: "Which channel?".to_string(),
        state: ItemState::Open,
        at: NOW.to_string(),
        options: OPTIONS.iter().map(|option| (*option).to_string()).collect(),
        expires_at: "2026-11-26T21:12:04.000Z".to_string(),
        ..InboxItem::default()
    };
    let inbox = |item: InboxItem| {
        let mut state = base(120, 40, Tab::Inbox);
        land(&mut state, Payload::Inbox(vec![item.clone()]));
        state.inbox_view.selected = Some(item.id.clone());
        state
    };
    let open = inbox(item.clone());
    let body = body_rect(&open);
    let g = geometry(body, kind_of(&open));
    let cells = shell(&open, &colour());
    let plain = shell(&open, &mono());
    let asking = ask_fill(size, "the inbox ask", &g, &cells, &item.question);
    assert_eq!(
        asking, fill,
        "the inbox ask at {size} draws {asking:?} where the activity ask draws {fill:?}"
    );
    let raised = raised_rect(size, "the inbox ask", body, &g);
    let asked = assert_ask_block(size, "the inbox ask", raised, &cells, &plain, asking);
    let mut named = vec![detail_row(
        size,
        "the inbox ask",
        &g,
        &cells,
        &item.question,
    )];
    for (index, option) in OPTIONS.iter().enumerate() {
        let needle = format!("{}. {option}", index + 1);
        named.push(detail_row(size, "the inbox ask", &g, &cells, &needle));
    }
    for row in named {
        assert!(
            asked.contains(&row),
            "the inbox ask at {size} leaves row {row} of {asked:?} off the ask fill"
        );
    }

    let mut answered = open.clone();
    on_answered(
        &mut answered,
        item.id.clone(),
        "approve".to_string(),
        Scope::Once,
        Ok(AnswerOk { warning: None }),
    );
    let closed = inbox(InboxItem {
        state: ItemState::Answered,
        ..item.clone()
    });
    for (case, state) in [("the answered ask", &answered), ("the closed ask", &closed)] {
        let body = body_rect(state);
        let cells = shell(state, &colour());
        assert_no_ask(size, case, body, &cells, asking);
    }

    // A body too narrow for the column docks its detail, and the dock draws the ask in its own
    // four lines rather than as a block, while the page drawn over the body is a detail pane of
    // its own and fills the ask as the column does.
    let size = "46x36";
    let docked = needs_you(46, 36);
    let body = body_rect(&docked);
    let g = geometry(body, kind_of(&docked));
    assert!(
        g.dock.is_some(),
        "the dock at {size} draws no dock under the list"
    );
    assert!(
        g.detail.is_none(),
        "the dock at {size} draws a detail column it has no width for"
    );
    let cells = shell(&docked, &colour());
    assert_no_ask(size, "the dock", body, &cells, fill);

    let mut page = docked.clone();
    press(&mut page, Key::Char('d'));
    assert!(
        page.detail,
        "the page at {size} opens no detail page over the body"
    );
    let body = body_rect(&page);
    let cells = shell(&page, &colour());
    assert!(
        (body.top()..body.bottom())
            .any(|y| (body.left()..body.right()).any(|x| cells[(x, y)].bg == fill)),
        "the page at {size} draws no ask block"
    );

    // A mono screen keeps no fill at all and draws the colour frame's words.
    let state = needs_you(120, 40);
    assert_mono("120x40", "the activity ask", &state);
}
