// ───────────────────────────────────────────────────────────────────
// MODULE: Panel Gallery Entries
// ───────────────────────────────────────────────────────────────────

//! The panels over the body: `panel`, `overlay_panel`, `palette_panel`, `palette_confirm`,
//! `help_panel`, `theme_list` and `health_page`.
//! The overlay and the help panel measure their own rectangle from the state's size, so every
//! entry sizes its state for the frame its area comes from and draws into that frame's body band.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use bots_tui::components::{
    health_page, help_panel, overlay_panel, palette_confirm, palette_panel, panel, theme_list,
};
use bots_tui::ids::{BotId, ItemId, Tab};
use bots_tui::model::{Grant, InboxItem, ItemState};
use bots_tui::state::{
    palette_listed, Help, Overlay, OverlayView, Palette, Payload, Phase, Size, State, Verb,
};
use bots_tui::state::{Health, ThemeList};
use bots_tui::style::look::Look;
use bots_tui::style::metrics::CHROME_ROWS;

use crate::pane_support;
use crate::Entry;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The columns a panel part draws in, the mockup's narrow frame.
const PANEL_COLS: u16 = 80;

/// The body rows a panel part draws in, the rows the mockup's narrow frame leaves it.
const BODY_ROWS: u16 = 17;

/// The rows a state is sized for, the body plus the chrome rows the bands around it take.
const FRAME_ROWS: u16 = BODY_ROWS + CHROME_ROWS;

/// The columns of the box states, wide enough for a title and both counts on their own edges.
const BOX_COLS: u16 = 40;

/// The rows of the box states, the two borders and the rows the box holds.
const BOX_ROWS: u16 = 7;

/// The rows of the short body the scrolled command menu draws in.
const MENU_ROWS: u16 = 10;

/// The rows of the short body the scrolled help panel draws in.
const SHORT_ROWS: u16 = 8;

/// The columns a compact confirm line wraps at, narrow enough that the line takes two rows.
const COMPACT_COLS: u16 = 40;

/// The rows a compact confirm line draws in, the two its text wraps to inside a short body.
const COMPACT_ROWS: u16 = 4;

/// The first content line the scrolled answer panel shows, far enough down that the border counts
/// the lines on both sides of the view.
const SCROLLED_TOP: usize = 4;

/// The first text row the scrolled help panel shows.
const SCROLLED_HELP: usize = 2;

/// The answer line the typing state carries.
const TYPED: &str = "ship it after the freeze";

/// The refusal the answer service prints when the operator may not approve the item.
const NOT_APPROVER: &str = "bots: answer-not-approver";

/// The refusal an answer that timed out leaves, whose outcome the screen cannot know.
const TIMED_OUT: &str = "bots: answer timed out after 1s, it may have landed";

/// The command the panel keeps so an unknown outcome can be sent again.
const RERUN: &str = "bots answer -- 20261125T211204Z-7c1e9a40 approve --scope once";

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Every state of the panels this file owns, one entry per state of each component.
pub fn entries() -> Vec<Entry> {
    let mut entries = boxes();
    entries.extend(overlays());
    entries.extend(palettes());
    entries.extend(confirms());
    entries.extend(helps());
    entries.extend(theme_lists());
    entries.extend(health_pages());
    entries
}

/// The four box states: the plain frame and the frame naming the rows it hides above, below and on
/// both of its edges.
fn boxes() -> Vec<Entry> {
    vec![
        entry("panel", "plain", BOX_COLS, BOX_ROWS, |frame, area, look| {
            boxed(frame, area, look, 0, 0)
        }),
        entry("panel", "above", BOX_COLS, BOX_ROWS, |frame, area, look| {
            boxed(frame, area, look, 2, 0)
        }),
        entry("panel", "below", BOX_COLS, BOX_ROWS, |frame, area, look| {
            boxed(frame, area, look, 0, 3)
        }),
        entry("panel", "both", BOX_COLS, BOX_ROWS, |frame, area, look| {
            boxed(frame, area, look, 2, 3)
        }),
    ]
}

/// The ten answer panel states: every phase of the answer flow, the grant the panel can offer, the
/// confirm line it waits on and the view scrolled under the counts its border draws.
fn overlays() -> Vec<Entry> {
    vec![
        // The decision shape offers a yes, a no and a typed answer, and the cursor marks the row
        // Enter sends.
        entry(
            "overlay_panel",
            "decision",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let state = overlay_state(decision_item(), Phase::Idle, "", Some(0));
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
        // The choice shape numbers the options the item carries, so the title names a question.
        entry(
            "overlay_panel",
            "choice",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let state = overlay_state(choice_item(), Phase::Idle, "", Some(1));
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
        entry(
            "overlay_panel",
            "typing",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let state = overlay_state(decision_item(), Phase::Typing, TYPED, Some(0));
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
        // A send locks every answer key, so the panel dims and its status names the lock.
        entry(
            "overlay_panel",
            "sending",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let state = overlay_state(decision_item(), Phase::Sending, "", Some(0));
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
        // A refusal keeps the answer keys live and draws its first stderr line where the status goes.
        entry(
            "overlay_panel",
            "refused",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let phase = Phase::Refused(NOT_APPROVER.to_string());
                let state = overlay_state(decision_item(), phase, "", Some(0));
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
        // A gone item lists its options without digits, so no key can pick one.
        entry(
            "overlay_panel",
            "gone",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let state = overlay_state(choice_item(), Phase::Gone, "", None);
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
        // A grant adds the row that would stop the question being asked again, and the field that
        // names what the grant would cover.
        entry(
            "overlay_panel",
            "grant",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let state = overlay_state(granted_item(), Phase::Idle, "", Some(1));
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
        // The confirm line sits under the grant it would give, and the status says nothing is
        // written until Enter.
        entry(
            "overlay_panel",
            "grant confirm",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let mut state = overlay_state(granted_item(), Phase::Idle, "", Some(1));
                state.overlay_view.confirm = true;
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
        // A failure whose outcome is unknown keeps the command that re-runs the write, so the
        // operator never has to retype it.
        entry(
            "overlay_panel",
            "re-run",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let phase = Phase::Refused(TIMED_OUT.to_string());
                let mut state = overlay_state(decision_item(), phase, "", Some(0));
                if let Some(overlay) = state.overlay.as_mut() {
                    overlay.rerun = Some(RERUN.to_string());
                }
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
        // The question wraps past the view, so the border counts the lines on both sides of it.
        entry(
            "overlay_panel",
            "scrolled",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let mut state = overlay_state(long_item(), Phase::Idle, "", None);
                state.overlay_view.top = SCROLLED_TOP;
                overlay_panel::draw(frame, area, &state, look)
            },
        ),
    ]
}

/// The five command menu states: every command, a narrowed list, a miss, a list no row arms and a
/// window scrolled to the row Enter would run.
fn palettes() -> Vec<Entry> {
    vec![
        menu_entry("all", |frame, area, look| {
            let state = menu_state("", PANEL_COLS, FRAME_ROWS);
            palette_panel::draw_palette(frame, area, &state, look)
        }),
        // A word-start match is the command the operator is typing, so the border names its
        // position in the narrowed list.
        menu_entry("filtered", |frame, area, look| {
            let state = menu_state("r", PANEL_COLS, FRAME_ROWS);
            palette_panel::draw_palette(frame, area, &state, look)
        }),
        // A filter that matches nothing says so, so an empty panel never reads as a slow one.
        menu_entry("no match", |frame, area, look| {
            let state = menu_state("zzz", PANEL_COLS, FRAME_ROWS);
            palette_panel::draw_palette(frame, area, &state, look)
        }),
        // A match inside a word arms no row, so Enter sends nothing until an arrow arms one.
        menu_entry("none armed", |frame, area, look| {
            let state = menu_state("able", PANEL_COLS, FRAME_ROWS);
            palette_panel::draw_palette(frame, area, &state, look)
        }),
        // The window follows the selection, so the last row keeps its own line at the bottom.
        entry(
            "palette_panel",
            "scrolled",
            PANEL_COLS,
            MENU_ROWS,
            |frame, area, look| {
                let state = inbox_menu_state(PANEL_COLS, MENU_ROWS + CHROME_ROWS);
                palette_panel::draw_palette(frame, area, &state, look)
            },
        ),
    ]
}

/// The two forms of the confirm line: under the menu that holds it and alone over the view a short
/// menu cannot.
fn confirms() -> Vec<Entry> {
    vec![
        // The form the menu draws is laid out by the menu itself, because this component owns only
        // the form a panel too short to hold the line needs.
        entry(
            "palette_confirm",
            "in the palette",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let mut state = menu_state("", PANEL_COLS, FRAME_ROWS);
                if let Some(palette) = state.palette.as_mut() {
                    palette.confirm = Some((Verb::Run, BotId("digest".to_string())));
                }
                palette_panel::draw_palette(frame, area, &state, look)
            },
        ),
        // With no frame and no label, the line must still be read whole before the next key sends.
        entry(
            "palette_confirm",
            "compact",
            COMPACT_COLS,
            COMPACT_ROWS,
            |frame, area, look| {
                let confirm = (Verb::Run, BotId("digest".to_string()));
                let style = look.role(|roles| roles.panel);
                palette_confirm::draw_confirm_line(frame, area, &confirm, "digest", style)
            },
        ),
    ]
}

/// The two help panel states: the whole list and a list scrolled by its own keys in a short body.
fn helps() -> Vec<Entry> {
    vec![
        entry(
            "help_panel",
            "whole",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let mut state = pane_support::base(PANEL_COLS, FRAME_ROWS, Tab::Activity);
                state.help = Some(Help::default());
                help_panel::draw_help(frame, area, &state, look)
            },
        ),
        // The inbox tab lists the prompt keys as well, so a short body shows part of the list and
        // the border counts the rows on both sides of the view.
        entry(
            "help_panel",
            "scrolled",
            PANEL_COLS,
            SHORT_ROWS,
            |frame, area, look| {
                let rows = SHORT_ROWS + CHROME_ROWS;
                let mut state = pane_support::base(PANEL_COLS, rows, Tab::Inbox);
                state.help = Some(Help {
                    scroll: SCROLLED_HELP,
                });
                help_panel::draw_help(frame, area, &state, look)
            },
        ),
    ]
}

/// The two theme list states: all four themes with the cursor on one, and Mono alone while colour
/// is off whatever the theme.
fn theme_lists() -> Vec<Entry> {
    vec![
        entry(
            "theme_list",
            "four themes",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let mut state = pane_support::base(PANEL_COLS, FRAME_ROWS, Tab::Activity);
                state.themes = Some(ThemeList {
                    selected: 1,
                    opened_with: None,
                });
                theme_list::draw_themes(frame, area, &state, look)
            },
        ),
        entry(
            "theme_list",
            "mono alone",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let mut state = pane_support::base(PANEL_COLS, FRAME_ROWS, Tab::Activity);
                state.colour_off = true;
                state.themes = Some(ThemeList {
                    selected: 0,
                    opened_with: None,
                });
                theme_list::draw_themes(frame, area, &state, look)
            },
        ),
    ]
}

/// The two health page states: the fixture's bots, two of them held and one with a launchd job
/// not loaded, beside a listener that is down; and the calm line when nothing needs a look.
fn health_pages() -> Vec<Entry> {
    vec![
        entry(
            "health_page",
            "blocks",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let mut state = pane_support::base(PANEL_COLS, FRAME_ROWS, Tab::Activity);
                if let Some(listener) = state.status.rows.listeners.first_mut() {
                    listener.state = "down".to_string();
                }
                state.health = Some(Health::default());
                health_page::draw_health(frame, area, &state, look)
            },
        ),
        entry(
            "health_page",
            "calm",
            PANEL_COLS,
            BODY_ROWS,
            |frame, area, look| {
                let mut state = pane_support::base(PANEL_COLS, FRAME_ROWS, Tab::Activity);
                for row in &mut state.status.rows.rows {
                    row.state = "ok".to_string();
                    row.flags = vec!["ok".to_string()];
                    row.held_by = None;
                    row.launchd.clear();
                }
                state.health = Some(Health::default());
                health_page::draw_health(frame, area, &state, look)
            },
        ),
    ]
}

/// One entry: the component's file name, the state it draws, the area it draws in and its draw.
fn entry(
    component: &'static str,
    state: &'static str,
    cols: u16,
    rows: u16,
    draw: impl Fn(&mut Frame, Rect, &Look) + 'static,
) -> Entry {
    Entry {
        component,
        state,
        cols,
        rows,
        draw: Box::new(draw),
    }
}

/// One command menu entry, its state sized for the frame the menu is measured against.
fn menu_entry(state: &'static str, draw: impl Fn(&mut Frame, Rect, &Look) + 'static) -> Entry {
    entry("palette_panel", state, PANEL_COLS, BODY_ROWS, draw)
}

/// Draws the panel frame with a row of its own inside it, so the counts read against a box in use.
fn boxed(frame: &mut Frame, area: Rect, look: &Look, above: usize, below: usize) {
    let style = look.role(|roles| roles.panel);
    let block = panel::block(look, " Approval ", above, below, style);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(Paragraph::new("status   ready").style(style), inner);
}

/// A state at the mockup frame whose open overlay draws one phase of the answer flow.
///
/// The panel measures its own rectangle from the state's size, so the state keeps the frame size
/// the entry draws and the panel lands in the body band alone.
fn overlay_state(item: InboxItem, phase: Phase, buffer: &str, cursor: Option<usize>) -> State {
    State {
        size: Size {
            cols: PANEL_COLS,
            rows: FRAME_ROWS,
        },
        now: pane_support::now(),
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
        overlay_view: OverlayView {
            cursor,
            ..OverlayView::default()
        },
        ..State::default()
    }
}

/// One open inbox item with the question and the options the panel draws.
fn item(options: &[&str], question: &str) -> InboxItem {
    InboxItem {
        id: ItemId("20261125T211204Z-7c1e9a40".to_string()),
        bot_id: "hello".to_string(),
        question: question.to_string(),
        state: ItemState::Open,
        at: pane_support::NOW.to_string(),
        expires_at: pane_support::NOW.to_string(),
        options: options.iter().map(|option| option.to_string()).collect(),
        ..InboxItem::default()
    }
}

/// The decision item: one question and no options, so the panel offers a yes, a no and a typed
/// answer.
fn decision_item() -> InboxItem {
    item(&[], "Ship the release?")
}

/// The choice item: one question and two options to pick from.
fn choice_item() -> InboxItem {
    item(&["email", "chat"], "Which channel?")
}

/// The decision item that carries a standing grant, so the panel can offer to stop asking.
fn granted_item() -> InboxItem {
    InboxItem {
        grants: Some(Grant {
            kind: "send".to_string(),
            rung: "kind".to_string(),
        }),
        ..decision_item()
    }
}

/// The item whose question wraps past the view, so the border has lines to count on both sides.
fn long_item() -> InboxItem {
    let words: Vec<String> = (0..58).map(|index| format!("word{index:02}")).collect();
    let options: Vec<String> = (1..=12).map(|index| format!("option {index}")).collect();
    InboxItem {
        question: words.join(" "),
        options,
        ..decision_item()
    }
}

/// A state at the given frame size whose open menu sits over the routines list, narrowed by a
/// filter.
///
/// The routines tab names one bot on its selected row, so the menu lists the six verbs that bot
/// answers to beside the bot command and the filter.
fn menu_state(filter: &str, cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Routines);
    pane_support::land(
        &mut state,
        Payload::Routines(pane_support::routines_fixture()),
    );
    state.routines_view.selected = state
        .routines
        .rows
        .first()
        .map(|routine| routine.bot_id.clone());
    state.palette = Some(Palette {
        filter: filter.to_string(),
        ..Palette::default()
    });
    state
}

/// A state at a short frame whose open menu sits over the inbox list with its last row selected,
/// so the window shows the rows above the one Enter runs.
fn inbox_menu_state(cols: u16, rows: u16) -> State {
    let mut state = pane_support::base(cols, rows, Tab::Inbox);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    state.inbox_view.selected = state.inbox.rows.first().map(|item| item.id.clone());
    state.palette = Some(Palette::default());
    let last = palette_listed(&state).len().saturating_sub(1);
    if let Some(palette) = state.palette.as_mut() {
        palette.selected = last;
    }
    state
}
