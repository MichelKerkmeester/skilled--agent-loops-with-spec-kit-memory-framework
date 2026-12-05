// ───────────────────────────────────────────────────────────────────
// MODULE: Frame Gallery Entries
// ───────────────────────────────────────────────────────────────────

//! The bands and frames around a pane: `header`, `tab_bar`, `rule`, `sidebar`, `too_small`,
//! `pane_frame`, `pane_title`, `banner`, `status_line` and `footer_keys`.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use bots_tui::components::pane_frame::{paint, Body, Composer, Pane};
use bots_tui::components::pane_title::{chat_title, filtered_title, stale_title};
use bots_tui::components::{banner, footer_keys, header, rule, sidebar, status_line, too_small};
use bots_tui::ids::{BotId, ItemId, Surface, Tab};
use bots_tui::keys::ExitKey;
use bots_tui::layout::pane::PaneKind;
use bots_tui::model::{InboxItem, ItemState, ListenerRow};
use bots_tui::screens::activity::activity_pane;
use bots_tui::state::{
    ChatMode, ExitHint, Help, Overlay, Palette, Payload, Phase, Source, State, StatusLine,
};
use bots_tui::style::look::Look;
use bots_tui::style::metrics::SIDEBAR_WIDTH;

use crate::{chat_support, pane_support, Entry};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Every state of the bands this file owns, one entry per state of each component.
pub fn entries() -> Vec<Entry> {
    vec![
        entry("header", "full", 100, 1, |frame, area, look| {
            let state = counts();
            let _ = header::draw_top_bar(frame, area, &state, look);
        }),
        entry("header", "stale flag", 100, 1, |frame, area, look| {
            let mut state = counts();
            state.status.rows.stale = true;
            let _ = header::draw_top_bar(frame, area, &state, look);
        }),
        entry("header", "status failed", 100, 1, |frame, area, look| {
            let mut state = counts();
            state.status.error = Some("bots: status --json exited 1: index locked".to_string());
            let _ = header::draw_top_bar(frame, area, &state, look);
        }),
        entry("header", "listener down", 100, 1, |frame, area, look| {
            let mut state = counts();
            state.status.rows.listeners = vec![listener("telegram", "down")];
            let _ = header::draw_top_bar(frame, area, &state, look);
        }),
        // A row too narrow for the count or the flag keeps the tabs and hands the text back.
        entry("header", "flag overflow", 24, 1, |frame, area, look| {
            let mut state = counts();
            state.status.rows.stale = true;
            let _ = header::draw_top_bar(frame, area, &state, look);
        }),
        // The tab row is the top bar's left side, so its three forms are drawn through it.
        entry(
            "tab_bar",
            "every tab labelled",
            100,
            1,
            |frame, area, look| {
                let state = state_on(Tab::Activity);
                let _ = header::draw_top_bar(frame, area, &state, look);
            },
        ),
        entry("tab_bar", "active tab only", 46, 1, |frame, area, look| {
            let state = counts_on(Tab::Chat);
            let _ = header::draw_top_bar(frame, area, &state, look);
        }),
        entry("tab_bar", "digits only", 24, 1, |frame, area, look| {
            let state = counts_on(Tab::Chat);
            let _ = header::draw_top_bar(frame, area, &state, look);
        }),
        // A run that ended after the run last seen for its bot counts on the Activity tab.
        entry("tab_bar", "an unseen run", 140, 1, |frame, area, look| {
            let _ = header::draw_top_bar(frame, area, &unseen_state(Tab::Chat), look);
        }),
        entry(
            "rule",
            "under the first tab",
            100,
            1,
            |frame, area, look| rule::draw(frame, area, &state_on(Tab::Activity), look),
        ),
        // The count widens the label, so the underline reaches further under an open inbox.
        entry(
            "rule",
            "under the inbox count",
            46,
            1,
            |frame, area, look| rule::draw(frame, area, &counts_on(Tab::Inbox), look),
        ),
        entry("rule", "under the last tab", 24, 1, |frame, area, look| {
            rule::draw(frame, area, &counts_on(Tab::Chat), look)
        }),
        // The column of bots breaks the rule where its divider rises to it, so the tee is drawn in
        // the weight the cells beside it already carry: the light rule where the active tab leaves
        // that column light, and the tab's own underline where it covers the column. The state is a
        // whole 140x40 frame, because the column arrives at a width and never below it.
        entry(
            "rule",
            "over the bots divider",
            140,
            1,
            |frame, area, look| rule::draw(frame, area, &sidebar_state(Tab::Activity), look),
        ),
        entry(
            "rule",
            "under the tab over the bots divider",
            140,
            1,
            |frame, area, look| rule::draw(frame, area, &sidebar_state(Tab::Inbox), look),
        ),
        // The column draws its own rectangle, which is the one the shell hands it beside the pane.
        entry("sidebar", "four bots", 29, 35, |frame, area, look| {
            let lines = sidebar::sidebar_lines(
                &sidebar_state(Tab::Activity),
                look,
                Some("hello"),
                usize::from(area.width),
                usize::from(area.height),
            );
            frame.render_widget(Paragraph::new(lines), area);
        }),
        // A bot whose run ended after the run last seen for it ends its first line with `new`.
        entry("sidebar", "an unseen run", 29, 35, |frame, area, look| {
            let lines = sidebar::sidebar_lines(
                &unseen_state(Tab::Activity),
                look,
                Some("hello"),
                usize::from(area.width),
                usize::from(area.height),
            );
            frame.render_widget(Paragraph::new(lines), area);
        }),
        // The shell separates the column of bots from the pane beside it with a divider down every
        // body row, and no component draws that line for itself, so this entry paints the column
        // the way the shell does: the bots on the left and the line standing on the cell one blank
        // column past their last one.
        entry(
            "sidebar",
            "beside the pane",
            140,
            40,
            |frame, area, look| {
                let column = Rect::new(area.x, area.y, SIDEBAR_WIDTH, area.height);
                let lines = sidebar::sidebar_lines(
                    &sidebar_state(Tab::Activity),
                    look,
                    Some("hello"),
                    usize::from(column.width),
                    usize::from(column.height),
                );
                frame.render_widget(Paragraph::new(lines), column);
                let divider = column.x.saturating_add(column.width).saturating_add(1);
                let glyph = look.glyph(|glyphs| glyphs.divider);
                let style = look.role(|roles| roles.divider);
                let buffer = frame.buffer_mut();
                for row in 0..area.height {
                    if let Some(cell) = buffer.cell_mut((divider, area.y.saturating_add(row))) {
                        cell.set_symbol(glyph);
                        cell.set_style(style);
                    }
                }
            },
        ),
        entry("too_small", "one", 23, 1, too_small::draw),
        entry("pane_frame", "narrow", 80, 10, |frame, area, look| {
            let separator = look.glyph(|glyphs| glyphs.separator);
            let divider = look.glyph(|glyphs| glyphs.divider);
            let body = Body {
                title: Line::from(format!("Inbox {separator} 2 open {separator} 1 expired")),
                lines: vec![
                    Line::from("  \u{203a} ! hello     needs_you   2m ago"),
                    Line::from("    ! digest    needs_you   9m ago"),
                    Line::from("    \u{b7} archive   running     now"),
                    Line::from("  \u{25cb} nightly   scheduled   in 4h"),
                ],
                detail: Vec::new(),
                kind: PaneKind::List,
            };
            let composer = Composer {
                top: Some(Line::from(divider.repeat(usize::from(area.width)))),
                lines: vec![Line::from("  is the release ready?")],
                caret_row: 0,
                caret: 2,
                bottom: Some(Line::from(divider.repeat(usize::from(area.width)))),
            };
            paint(frame, area, look, body, Some(composer), false);
        }),
        // The list tab's body at a width that splits: the rows at the left and the selected row's
        // page beside them, which is where the tile, the ask and the facts are drawn.
        entry("pane_frame", "wide list", 120, 14, |frame, area, look| {
            let mut state = pane_support::base(area.width, area.height, Tab::Activity);
            pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
            pane_support::land(
                &mut state,
                Payload::Activity(pane_support::activity_fixture()),
            );
            let body = activity_pane(&state, look, area);
            paint(frame, area, look, body, None, false);
        }),
        // The one body that still sets a rule between its halves, so the divider is drawn here.
        entry("pane_frame", "wide chat", 120, 10, |frame, area, look| {
            let separator = look.glyph(|glyphs| glyphs.separator);
            let body = Body {
                title: Line::from(format!("Chat {separator} hello {separator} 4 messages")),
                lines: vec![
                    Line::from("hello  Is the release ready?"),
                    Line::from("       Shipping it now."),
                ],
                detail: vec![
                    Line::from("conversation  hello"),
                    Line::from("default bot   hello"),
                    Line::from("messages      4"),
                ],
                kind: PaneKind::Chat,
            };
            paint(frame, area, look, body, None, false);
        }),
        entry("pane_title", "plain", 48, 1, |frame, area, look| {
            let mut state = chat_support::base(80, 24);
            chat_support::land_chat(&mut state, "chat-transcript.json");
            let bot = state.chat_view.bot.clone();
            let title = chat_title(
                &state,
                bot.as_ref(),
                state.chat.pane_state(),
                look.glyph(|glyphs| glyphs.ellipsis),
                look,
            );
            title_row(frame, area, &title, look);
        }),
        entry("pane_title", "stale", 48, 1, |frame, area, look| {
            let state = state_on(Tab::Inbox);
            let pane = Pane {
                name: "Inbox",
                verb: "inbox",
            };
            let title = stale_title(&state, &pane, Some(state.now - 150_000), look);
            title_row(frame, area, &title, look);
        }),
        // The filter is appended, so a narrowed list says why it is short.
        entry("pane_title", "filtered", 48, 1, |frame, area, look| {
            let separator = look.glyph(|glyphs| glyphs.separator);
            let title = format!("Inbox {separator} 2 open {separator} 0 expired");
            let title = filtered_title(&title, "hello", look);
            title_row(frame, area, &title, look);
        }),
        entry("banner", "one item", 40, 1, |frame, area, look| {
            let mut state = state_on(Tab::Inbox);
            pane_support::land(&mut state, Payload::Inbox(vec![item("a", ItemState::Open)]));
            banner::draw(frame, area, &state, look)
        }),
        entry("banner", "several", 40, 1, |frame, area, look| {
            let mut state = state_on(Tab::Inbox);
            let items = vec![
                item("a", ItemState::Open),
                item("b", ItemState::Open),
                item("c", ItemState::Expired),
            ];
            pane_support::land(&mut state, Payload::Inbox(items));
            banner::draw(frame, area, &state, look)
        }),
        entry(
            "status_line",
            "working count",
            80,
            1,
            |frame, area, look| status_line::draw_status(frame, area, &activity_state(), look),
        ),
        entry("status_line", "failure", 80, 1, |frame, area, look| {
            let mut state = activity_state();
            state.last_error = Some(StatusLine {
                source: Source::Read(Surface::Inbox),
                text: "bots: inbox --json exited 1: index locked".to_string(),
            });
            status_line::draw_status(frame, area, &state, look)
        }),
        // The re-run command is drawn only while the whole line fits the row.
        entry(
            "status_line",
            "failure with re-run",
            120,
            1,
            |frame, area, look| {
                let mut state = activity_state();
                state.last_error = Some(StatusLine {
                    source: Source::Answer,
                    text: "bots-ui: answer timed out after 1s, it may have landed".to_string(),
                });
                state.overlay = Some(Overlay {
                    rerun: Some("bots answer -- a approve --scope once".to_string()),
                    ..overlay()
                });
                status_line::draw_status(frame, area, &state, look)
            },
        ),
        // A send's removal notice is not a failure, so it draws in the plain status role.
        entry("status_line", "notice", 80, 1, |frame, area, look| {
            let mut state = activity_state();
            state.last_error = Some(StatusLine {
                source: Source::ChatSend,
                text: "Removed 2 hidden characters before sending.".to_string(),
            });
            status_line::draw_status(frame, area, &state, look)
        }),
        entry("status_line", "exit hint", 80, 1, |frame, area, look| {
            let mut state = activity_state();
            state.exit_hint = Some(ExitHint {
                key: ExitKey::CtrlC,
                at: 0,
            });
            status_line::draw_status(frame, area, &state, look)
        }),
        entry(
            "status_line",
            "exit hint with a draft",
            80,
            1,
            |frame, area, look| {
                let mut state = activity_state();
                state.exit_hint = Some(ExitHint {
                    key: ExitKey::CtrlC,
                    at: 0,
                });
                state.chat_view.bot = Some(BotId("hello".to_string()));
                state.chat_view.draft = "is the release ready?".to_string();
                status_line::draw_status(frame, area, &state, look)
            },
        ),
        // The row keeps its failure ink and draws no character, which is what a failure whose
        // message arrived empty leaves on screen.
        entry("status_line", "blank", 80, 1, |frame, area, look| {
            let mut state = activity_state();
            state.last_error = Some(StatusLine {
                source: Source::Shell,
                text: String::new(),
            });
            status_line::draw_status(frame, area, &state, look)
        }),
        entry("footer_keys", "list", 80, 2, |frame, area, look| {
            footer_keys::draw(frame, area, &state_on(Tab::Routines), look)
        }),
        // A selected needs-you row puts the key that answers it first.
        entry(
            "footer_keys",
            "needs-you row",
            80,
            2,
            |frame, area, look| footer_keys::draw(frame, area, &needs_you_row_state(), look),
        ),
        entry("footer_keys", "inbox", 80, 2, |frame, area, look| {
            footer_keys::draw(frame, area, &state_on(Tab::Inbox), look)
        }),
        entry("footer_keys", "chat", 80, 2, |frame, area, look| {
            footer_keys::draw(frame, area, &state_on(Tab::Chat), look)
        }),
        entry("footer_keys", "typing", 80, 2, |frame, area, look| {
            let mut state = state_on(Tab::Chat);
            state.chat_view.mode = ChatMode::Typing;
            footer_keys::draw(frame, area, &state, look)
        }),
        entry("footer_keys", "answer panel", 80, 2, |frame, area, look| {
            let mut state = state_on(Tab::Inbox);
            state.overlay = Some(overlay());
            footer_keys::draw(frame, area, &state, look)
        }),
        entry("footer_keys", "palette", 80, 2, |frame, area, look| {
            let mut state = state_on(Tab::Inbox);
            state.palette = Some(Palette::default());
            footer_keys::draw(frame, area, &state, look)
        }),
        entry("footer_keys", "help", 80, 2, |frame, area, look| {
            let mut state = state_on(Tab::Inbox);
            state.help = Some(Help::default());
            footer_keys::draw(frame, area, &state, look)
        }),
        // A drag over two rows marks the end of the first and the start of the second.
        entry("selection_mark", "two rows", 20, 2, |frame, area, look| {
            frame.render_widget(
                Paragraph::new(vec![
                    Line::from("one two three"),
                    Line::from("four five six"),
                ]),
                area,
            );
            bots_tui::components::selection_mark::draw(
                frame,
                area,
                |column, row| (row == 0 && column >= 4) || (row == 1 && column <= 3),
                look,
            );
        }),
        // A label that does not fit is dropped whole, so a narrow row keeps the keys that matter.
        entry("footer_keys", "shortened", 30, 2, |frame, area, look| {
            footer_keys::draw(frame, area, &state_on(Tab::Activity), look)
        }),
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

/// A state at the mockup frame with the status fixture landed, so a band reads real values.
///
/// Its size stays a frame the shell draws, because a band drawn at a narrow row still reads the
/// context of a whole screen.
fn state_on(tab: Tab) -> State {
    pane_support::base(80, 24, tab)
}

/// A state with four bots behind the status read and two open inbox items, the counts the mockups
/// draw in the bar.
fn counts_on(tab: Tab) -> State {
    let mut state = state_on(tab);
    pane_support::land(&mut state, Payload::Inbox(inbox_fixture()));
    state
}

/// The column of bots with every last run seen but the one of `archive`, which ended after the
/// run last seen for it.
fn unseen_state(tab: Tab) -> State {
    let mut state = sidebar_state(tab);
    bots_tui::state::baseline_seen(&mut state);
    if let Some(entry) = state.seen_runs.iter_mut().find(|(bot, _)| bot == "archive") {
        entry.1 = String::new();
    }
    state
}

/// The Activity tab with one needs-you row, selected.
fn needs_you_row_state() -> State {
    use bots_tui::model::{ActivityGroup, ActivityRow, RunState};
    let mut state = state_on(Tab::Activity);
    let group = ActivityGroup {
        id: "needs_you".to_string(),
        title: "Needs you".to_string(),
        rows: vec![ActivityRow {
            bot_id: "hello".to_string(),
            state: RunState::NeedsYou,
            at: "2026-11-25T21:00:00.000Z".to_string(),
            ..ActivityRow::default()
        }],
    };
    state.activity_view.selected = Some(bots_tui::state::activity_key(&group, &group.rows[0]));
    state.activity.rows = vec![group];
    state
}

/// A state on one tab at a whole 140x40 frame whose status read names the fixture's four bots and
/// whose inbox read holds the fixture's open items, so the column of bots is drawn beside the pane
/// and the Inbox tab carries a count that widens its underline over the divider.
fn sidebar_state(tab: Tab) -> State {
    let mut state = pane_support::base(140, 40, tab);
    pane_support::land(&mut state, Payload::Inbox(pane_support::inbox_fixture()));
    state
}

/// The same counts on the activity tab, which is the tab the frame opens on.
fn counts() -> State {
    counts_on(Tab::Activity)
}

/// The inbox fixture, so the bar has two open items to count.
fn inbox_fixture() -> Vec<InboxItem> {
    vec![item("a", ItemState::Open), item("b", ItemState::Open)]
}

/// A state on the activity tab whose read landed twelve seconds before the fixture instant, so the
/// status row names an age rather than the moment the read landed.
fn activity_state() -> State {
    let mut state = state_on(Tab::Activity);
    state.now -= 12_000;
    pane_support::land(
        &mut state,
        Payload::Activity(pane_support::activity_fixture()),
    );
    state.now += 12_000;
    state
}

/// One inbox item in the given state, named so an id is never taken from the clock.
fn item(id: &str, state: ItemState) -> InboxItem {
    InboxItem {
        id: ItemId(id.to_string()),
        state,
        ..InboxItem::default()
    }
}

/// One configured channel's listener in the state the header reads.
fn listener(channel: &str, state: &str) -> ListenerRow {
    ListenerRow {
        channel: channel.to_string(),
        state: state.to_string(),
        ..ListenerRow::default()
    }
}

/// An answer panel open on one open item, with no options so it takes the decision shape.
fn overlay() -> Overlay {
    Overlay {
        item_id: ItemId("a".to_string()),
        options: Vec::new(),
        item: item("a", ItemState::Open),
        phase: Phase::Idle,
        buffer: String::new(),
        caret: 0,
        rerun: None,
    }
}

/// A pane title drawn in the title role, which is the role every pane names it in.
fn title_row(frame: &mut Frame, area: Rect, title: &str, look: &Look) {
    frame.render_widget(
        Paragraph::new(title.to_string()).style(look.role(|roles| roles.pane_title)),
        area,
    );
}
