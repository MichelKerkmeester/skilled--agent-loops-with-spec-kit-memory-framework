// ───────────────────────────────────────────────────────────────────
// MODULE: Pane Bodies
// ───────────────────────────────────────────────────────────────────

//! Draws the four pane bodies into the body band.
//! Every runtime string passes through the theme's sanitizer before it reaches a cell.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::Frame;

use crate::components::activity_row::activity_row_line;
use crate::components::composer::chat_composer_block;
use crate::components::detail_block::{
    activity_detail, chat_detail, inbox_detail, routines_detail,
};
use crate::components::empty_state::{
    activity_empty_body, filter_miss_body, inbox_empty_body, routines_empty_body, CHAT_EMPTY_NOTE,
    CHAT_ERROR_NOTE, CHAT_NO_BOT, CHAT_NO_BOTS,
};
use crate::components::error_body::error_body;
use crate::components::first_run::first_run_body;
use crate::components::group_heading;
use crate::components::inbox_row::{inbox_row_line, is_open};
use crate::components::loading::loading_body;
use crate::components::pane_frame::{paint, Body, Composer, Pane};
use crate::components::pane_title::{chat_title, filtered_title, stale_title};
use crate::components::picker_row::{chat_picker_lines, chat_picker_row_title};
use crate::components::routine_row::routine_line;
use crate::components::scroll_marker;
use crate::components::turn;
use crate::components::working_line;
use crate::layout::pane::geometry;
use crate::model::{ActivityGroup, ActivityRow, InboxItem, ItemState};
use crate::state::{
    activity_key, chat_bots, chat_composer_framed, chat_draft_drawn_rows, chat_window,
    chat_window_rows, first_run, ActivityKey, BotId, ChatLine, ChatMode, PaneState, State, Tab,
};
use crate::style::metrics::{DETAIL_WIDTH, ROUTINE_LINES};
use crate::text::{clip, count, printable};
use crate::theme::Theme;
use crate::view::window_start;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The line the inbox pane draws under its items once one of them has expired.
const EXPIRED_NOTE: &str = "Expired items stay listed and cannot be answered.";

/// The note a stale transcript draws under its messages.
const STALE_NOTE: &str = "  Messages from the last successful read stay on screen.";

/// The activity pane.
const ACTIVITY: Pane = Pane {
    name: "Activity",
    verb: "activity",
};

/// The inbox pane.
const INBOX: Pane = Pane {
    name: "Inbox",
    verb: "inbox",
};

/// The routines pane.
const ROUTINES: Pane = Pane {
    name: "Routines",
    verb: "routines",
};

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the active tab's pane into the body and returns the list lines it built.
pub fn draw(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) -> usize {
    // The three list panes draw the filtered lists, so a row the filter hides never draws beside a
    // selection that walked past it.
    let shown = crate::state::filtered_view(state);
    // A repository with no bot has no list to draw, so the three list panes show what is missing.
    let check = first_run(state);
    let (body, composer) = match state.active_tab {
        Tab::Activity if check => (first_run_body(state, theme, area), None),
        Tab::Activity => (activity_pane(&shown, theme, area), None),
        Tab::Inbox if check => (first_run_body(state, theme, area), None),
        Tab::Inbox => (inbox_pane(&shown, theme, area), None),
        Tab::Routines if check => (first_run_body(state, theme, area), None),
        Tab::Routines => (routines_pane(&shown, theme, area), None),
        Tab::Chat => chat_pane(state, theme, area),
    };
    // The caret marks where typing lands, so an open overlay or palette keeps it hidden.
    let caret = composer.is_some()
        && state.chat_view.mode == ChatMode::Typing
        && state.overlay.is_none()
        && state.palette.is_none();
    paint(frame, area, theme, body, composer, caret)
}

/// The activity groups that hold at least one row, in payload order.
fn kept_groups(state: &State) -> Vec<&ActivityGroup> {
    state
        .activity
        .rows
        .iter()
        .filter(|group| !group.rows.is_empty())
        .collect()
}

/// Builds the activity pane's body for whichever state its remote derives.
fn activity_pane(state: &State, theme: &Theme, area: Rect) -> Body {
    let pane = ACTIVITY;
    let kept = kept_groups(state);
    let rows: usize = kept.iter().map(|group| group.rows.len()).sum();
    let filter = crate::state::tab_filter(state, Tab::Activity);
    let title = filtered_title(
        &format!(
            "{} \u{b7} {} \u{b7} {}",
            pane.name,
            count(kept.len(), "group", "groups"),
            count(rows, "row", "rows")
        ),
        filter,
    );
    let stale = filtered_title(
        &stale_title(state, &pane, state.activity.last_ok_at),
        filter,
    );
    // A filter that keeps no row says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && rows == 0;
    match state.activity.pane_state() {
        PaneState::Loading => loading_body(theme, area, &pane),
        PaneState::Error => error_body(theme, area, &pane, state.activity.error.as_deref()),
        PaneState::Empty if miss => filter_miss_body(theme, area, &title, filter),
        PaneState::Empty => activity_empty_body(theme, area, pane.name),
        PaneState::Rows => activity_body(state, theme, area, &title, &kept),
        PaneState::Stale if miss => filter_miss_body(theme, area, &stale, filter),
        PaneState::Stale if rows == 0 => activity_empty_body(theme, area, &stale),
        PaneState::Stale => activity_body(state, theme, area, &stale, &kept),
    }
}

/// Builds the activity pane's visible row lines and its detail column under the given title.
fn activity_body(
    state: &State,
    theme: &Theme,
    area: Rect,
    title: &str,
    kept: &[&ActivityGroup],
) -> Body {
    let g = geometry(area);
    let ascii = theme.ascii;
    let selected = state.activity_view.selected.as_ref();
    let start = window_start(
        activity_selected_line(kept, selected),
        state.activity_view.scroll,
        g.visible,
    );

    // Only the lines inside the window are built, so a payload of thousands of rows costs the
    // same as one that fits.
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut line_no = 0usize;
    for group in kept {
        let group_len = 1 + group.rows.len();
        if line_no.saturating_add(group_len) <= start {
            line_no += group_len;
            continue;
        }
        if line_no >= start {
            if lines.len() >= g.visible {
                break;
            }
            lines.push(group_heading::line(&group.title, g.width, ascii));
        }
        let first_row = line_no.saturating_add(1);
        let skip = start.saturating_sub(first_row);
        for row in group.rows.iter().skip(skip) {
            if lines.len() >= g.visible {
                break;
            }
            lines.push(activity_row_line(
                state, theme, group, row, selected, g.width,
            ));
        }
        line_no += group_len;
        if lines.len() >= g.visible {
            break;
        }
    }

    let detail = match selected.and_then(|key| find_row(kept, key)) {
        Some(row) => activity_detail(row, DETAIL_WIDTH, ascii),
        None => Vec::new(),
    };
    Body {
        title: Line::from(clip(title, g.width, ascii)),
        lines,
        detail,
    }
}

/// The first display line of the selected activity row or zero when nothing is selected.
fn activity_selected_line(groups: &[&ActivityGroup], selected: Option<&ActivityKey>) -> usize {
    let Some(selected) = selected else {
        return 0;
    };
    let mut line = 0usize;
    for group in groups {
        line += 1;
        for row in &group.rows {
            if &activity_key(group, row) == selected {
                return line;
            }
            line += 1;
        }
    }
    0
}

/// The activity row the selection names, when the payload still holds it.
fn find_row<'a>(groups: &[&'a ActivityGroup], selected: &ActivityKey) -> Option<&'a ActivityRow> {
    for group in groups {
        for row in &group.rows {
            if &activity_key(group, row) == selected {
                return Some(row);
            }
        }
    }
    None
}

/// The inbox item the selection names, when the payload still holds it.
fn selected_item(state: &State) -> Option<&InboxItem> {
    let selected = state.inbox_view.selected.as_ref()?;
    state.inbox.rows.iter().find(|item| &item.id == selected)
}

/// The first display line of the selected inbox item or zero when nothing is selected.
fn inbox_selected_line(state: &State) -> usize {
    let Some(selected) = state.inbox_view.selected.as_ref() else {
        return 0;
    };
    state
        .inbox
        .rows
        .iter()
        .position(|item| &item.id == selected)
        .unwrap_or(0)
}

/// Builds the inbox pane's body for whichever state its remote derives.
fn inbox_pane(state: &State, theme: &Theme, area: Rect) -> Body {
    let pane = INBOX;
    let items = &state.inbox.rows;
    let open = items.iter().filter(|item| is_open(state, item)).count();
    let expired = items
        .iter()
        .filter(|item| item.state == ItemState::Expired)
        .count();
    let filter = crate::state::tab_filter(state, Tab::Inbox);
    let title = filtered_title(
        &format!("{} \u{b7} {open} open \u{b7} {expired} expired", pane.name),
        filter,
    );
    let stale = filtered_title(&stale_title(state, &pane, state.inbox.last_ok_at), filter);
    // A filter that keeps no item says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && items.is_empty();
    match state.inbox.pane_state() {
        PaneState::Loading => loading_body(theme, area, &pane),
        PaneState::Error => error_body(theme, area, &pane, state.inbox.error.as_deref()),
        PaneState::Empty if miss => filter_miss_body(theme, area, &title, filter),
        PaneState::Empty => inbox_empty_body(theme, area, pane.name),
        PaneState::Rows => inbox_body(state, theme, area, &title),
        PaneState::Stale if miss => filter_miss_body(theme, area, &stale, filter),
        PaneState::Stale if items.is_empty() => inbox_empty_body(theme, area, &stale),
        PaneState::Stale => inbox_body(state, theme, area, &stale),
    }
}

/// Builds the inbox pane's visible item lines and its detail column under the given title.
fn inbox_body(state: &State, theme: &Theme, area: Rect, title: &str) -> Body {
    let g = geometry(area);
    let ascii = theme.ascii;
    let items = &state.inbox.rows;
    let expired = items
        .iter()
        .filter(|item| item.state == ItemState::Expired)
        .count();
    let start = window_start(
        inbox_selected_line(state),
        state.inbox_view.scroll,
        g.visible,
    );
    // The note under the items takes two display lines of its own, so the window counts them.
    let total = items.len() + if expired > 0 { 2 } else { 0 };
    let end = start.saturating_add(g.visible).min(total);

    // Only the lines inside the window are built, so a long inbox costs the same as a short one.
    let mut lines: Vec<Line<'static>> = Vec::new();
    for line_no in start..end {
        if let Some(item) = items.get(line_no) {
            lines.push(inbox_row_line(state, theme, item, g.width));
        } else if line_no == items.len() {
            lines.push(Line::from(""));
        } else {
            lines.push(Line::from(clip(EXPIRED_NOTE, g.width, ascii)));
        }
    }

    let detail = match selected_item(state) {
        Some(item) => inbox_detail(state, item, DETAIL_WIDTH, ascii),
        None => Vec::new(),
    };
    Body {
        title: Line::from(clip(title, g.width, ascii)),
        lines,
        detail,
    }
}

/// Builds the routines pane's body for whichever state its remote derives.
fn routines_pane(state: &State, theme: &Theme, area: Rect) -> Body {
    let pane = ROUTINES;
    let routines = &state.routines.rows;
    let filter = crate::state::tab_filter(state, Tab::Routines);
    let title = filtered_title(
        &format!(
            "{} \u{b7} {}",
            pane.name,
            count(routines.len(), "routine", "routines")
        ),
        filter,
    );
    let stale = filtered_title(
        &stale_title(state, &pane, state.routines.last_ok_at),
        filter,
    );
    // A filter that keeps no routine says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && routines.is_empty();
    match state.routines.pane_state() {
        PaneState::Loading => loading_body(theme, area, &pane),
        PaneState::Error => error_body(theme, area, &pane, state.routines.error.as_deref()),
        PaneState::Empty if miss => filter_miss_body(theme, area, &title, filter),
        PaneState::Empty => routines_empty_body(theme, area, pane.name),
        PaneState::Rows => routines_body(state, theme, area, &title),
        PaneState::Stale if miss => filter_miss_body(theme, area, &stale, filter),
        PaneState::Stale if routines.is_empty() => routines_empty_body(theme, area, &stale),
        PaneState::Stale => routines_body(state, theme, area, &stale),
    }
}

/// Builds the routines pane's visible routine lines and its detail column under the given title.
fn routines_body(state: &State, theme: &Theme, area: Rect, title: &str) -> Body {
    let g = geometry(area);
    let ascii = theme.ascii;
    let routines = &state.routines.rows;
    let selected = state.routines_view.selected.as_ref();
    let selected_line = selected
        .and_then(|key| routines.iter().position(|routine| &routine.bot_id == key))
        .map_or(0, |index| index * ROUTINE_LINES);
    let start = window_start(selected_line, state.routines_view.scroll, g.visible);
    let total = routines.len() * ROUTINE_LINES;
    let end = start.saturating_add(g.visible).min(total);

    // Only the lines inside the window are built, so a long list costs the same as a short one.
    let mut lines: Vec<Line<'static>> = Vec::new();
    for line_no in start..end {
        let Some(routine) = routines.get(line_no / ROUTINE_LINES) else {
            continue;
        };
        lines.push(routine_line(
            theme,
            routine,
            line_no % ROUTINE_LINES,
            selected,
            g.width,
        ));
    }

    let detail =
        match selected.and_then(|key| routines.iter().find(|routine| &routine.bot_id == key)) {
            Some(routine) => routines_detail(routine, DETAIL_WIDTH, ascii),
            None => Vec::new(),
        };
    Body {
        title: Line::from(clip(title, g.width, ascii)),
        lines,
        detail,
    }
}

/// One transcript line, styled by the message it belongs to.
fn chat_line(
    state: &State,
    theme: &Theme,
    line: &ChatLine,
    bot: &BotId,
    width: usize,
) -> Line<'static> {
    let ascii = theme.ascii;
    match line {
        ChatLine::Earlier(n) => scroll_marker::earlier_line(*n, width, ascii),
        ChatLine::Newer(n) => scroll_marker::newer_line(*n, width),
        ChatLine::Label(index) => turn::chat_label(state, theme, *index, width),
        ChatLine::Text(text) => turn::text_line(text, width, ascii),
        ChatLine::Working => working_line::line(state, theme, bot, width),
        ChatLine::StaleNote => Line::from(clip(STALE_NOTE, width, ascii)),
        ChatLine::Blank => Line::from(""),
    }
}

/// Builds the chat pane's body for whichever state its remote derives, with the composer's rows.
fn chat_pane(state: &State, theme: &Theme, area: Rect) -> (Body, Option<Composer>) {
    let g = geometry(area);
    let ascii = theme.ascii;
    let ellipsis = if ascii { "..." } else { "\u{2026}" };
    let bot = state.chat_view.bot.as_ref();
    let mode = state.chat_view.mode;
    let messages = &state.chat.rows.messages;
    let pane = state.chat.pane_state();
    let list_rows = g.visible;
    let framed = chat_composer_framed(state);
    // The composer takes the body's last rows, and its two rules take the rows around them.
    let window_rows = chat_window_rows(state);
    let drawn = chat_draft_drawn_rows(state);
    // A body of one row gives its only row to the picker's highlighted bot, so the bot Enter picks
    // is the bot on screen.
    let title = if mode == ChatMode::Picking && area.height == 1 {
        chat_picker_row_title(state, theme, g.width)
    } else {
        Line::from(clip(
            &chat_title(state, bot, pane, ellipsis),
            g.width,
            ascii,
        ))
    };

    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut composer: Option<Composer> = None;
    if mode == ChatMode::Picking {
        lines.extend(chat_picker_lines(state, theme, g.width, list_rows));
    } else if let Some(bot) = bot {
        match pane {
            PaneState::Loading => {
                let line = format!(
                    "  Loading{ellipsis}  bots chat {} --transcript --json",
                    printable(&bot.0)
                );
                lines.push(Line::from(clip(&line, g.width, ascii)));
            }
            PaneState::Error => {
                let first = state
                    .chat
                    .error
                    .as_deref()
                    .and_then(|line| line.lines().next())
                    .unwrap_or_default();
                // The two spaces that indent the line come out of the list width, so it still fits.
                let text = clip(&printable(first), g.width.saturating_sub(2), ascii);
                lines.push(Line::from(format!("  {text}")));
                lines.push(Line::from(""));
                lines.push(Line::from(clip(CHAT_ERROR_NOTE, g.width, ascii)));
            }
            _ if messages.is_empty() && state.chat_view.sending_to_chosen().is_none() => {
                lines.push(Line::from(clip(CHAT_EMPTY_NOTE, g.width, ascii)));
                let line = format!(
                    "  Press Enter, type a line and press Enter to send it to {}.",
                    printable(&bot.0)
                );
                lines.push(Line::from(clip(&line, g.width, ascii)));
                // The composer takes the body's last rows, and its rules take the rows around them.
                let list_height = list_rows.saturating_sub(if framed { drawn + 2 } else { 1 });
                while lines.len() < list_height {
                    lines.push(Line::from(""));
                }
                composer = Some(chat_composer_block(state, theme, bot, g.width, framed));
            }
            _ => {
                let window = chat_window(state, g.width, window_rows);
                for _ in 0..window_rows.saturating_sub(window.len()) {
                    lines.push(Line::from(""));
                }
                for line in &window {
                    lines.push(chat_line(state, theme, line, bot, g.width));
                }
                // The top rule takes the blank row above the composer, so only a bare row keeps it.
                if !framed {
                    lines.push(Line::from(""));
                }
                composer = Some(chat_composer_block(state, theme, bot, g.width, framed));
            }
        }
    } else {
        let line = if chat_bots(state).is_empty() {
            CHAT_NO_BOTS
        } else {
            CHAT_NO_BOT
        };
        lines.push(Line::from(clip(line, g.width, ascii)));
    }

    (
        Body {
            title,
            lines,
            detail: chat_detail(state, bot, pane, DETAIL_WIDTH, ascii),
        },
        composer,
    )
}
