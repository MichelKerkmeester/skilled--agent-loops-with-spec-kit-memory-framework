// ───────────────────────────────────────────────────────────────────
// MODULE: Inbox Screen
// ───────────────────────────────────────────────────────────────────

//! Draws the inbox pane: its caption of counts, its four groups and its detail column.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use crate::components::detail_block::{inbox_detail, inbox_dock};
use crate::components::empty_state::{filter_miss_body, inbox_empty_body, title_weight};
use crate::components::error_body::error_body;
use crate::components::group_heading;
use crate::components::inbox_row::{inbox_bot_line, inbox_row_line, is_open};
use crate::components::loading::loading_body;
use crate::components::overlay_panel;
use crate::components::pane_frame::{row_at, Body, Pane};
use crate::components::pane_title::filtered_title;
use crate::ids::{ItemId, Tab};
use crate::layout::pane::{geometry, rhythm, PaneKind};
use crate::model::{InboxItem, ItemState};
use crate::state::{PaneState, State};
use crate::style::look::Look;
use crate::style::metrics::DETAIL_WIDTH;
use crate::text::age::stale_label;
use crate::text::wrap;
use crate::text::{clip, count};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The line the inbox pane draws under its items once one of them has expired.
const EXPIRED_NOTE: &str = "Expired items stay listed and cannot be answered.";

/// The columns the expired note gives up at the start, so it stands under the item questions.
const NOTE_INDENT: usize = 4;

/// The inbox pane.
const INBOX: Pane = Pane {
    name: "Inbox",
    verb: "inbox",
};

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The group an inbox item draws under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    /// An open item that needs a permission or a decision.
    Permission,
    /// An open item of any other kind.
    Waiting,
    /// An item that stopped being answerable.
    Expired,
    /// An answered item and an item whose state this build does not know.
    Closed,
}

/// What a list body draws above its own lines.
enum Header<'a> {
    /// The caption of counts, which the body builds from the groups it sorts.
    Caption,
    /// The age of the last good read, which a stale pane keeps in the counts' place and in the
    /// weight the page's own name takes.
    Stale(&'a str),
}

/// The items of the inbox, sorted into the groups the pane draws, each keeping the payload's order.
struct Listing<'a> {
    /// The open items that need a permission or a decision.
    permission: Vec<&'a InboxItem>,
    /// The open items of any other kind.
    waiting: Vec<&'a InboxItem>,
    /// The items that stopped being answerable.
    expired: Vec<&'a InboxItem>,
    /// The answered items and the items whose state this build does not know.
    closed: Vec<&'a InboxItem>,
}

/// One line of the inbox list, before the window decides which of them reaches the pane.
#[derive(Clone, Copy)]
enum Entry<'a> {
    /// A blank row between two blocks.
    Gap,
    /// A group's heading, naming how many items the group holds.
    Heading(&'static str, usize),
    /// An item's question line.
    Question(&'a InboxItem),
    /// An item's bot line, the second line under the question.
    Bot(&'a InboxItem),
    /// A wrapped line of the note under the list.
    Note(&'a str),
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Group {
    /// The heading a group draws above its items.
    fn heading(self) -> &'static str {
        match self {
            Group::Permission => "Permission needed",
            Group::Waiting => "Waiting for you",
            Group::Expired => "Expired",
            Group::Closed => "Closed",
        }
    }
}

impl<'a> Listing<'a> {
    /// Sorts the items into the groups the pane draws.
    fn of(state: &State, items: &'a [InboxItem]) -> Self {
        let mut listing = Listing {
            permission: Vec::new(),
            waiting: Vec::new(),
            expired: Vec::new(),
            closed: Vec::new(),
        };
        for item in items {
            match group_of(state, item) {
                Group::Permission => listing.permission.push(item),
                Group::Waiting => listing.waiting.push(item),
                Group::Expired => listing.expired.push(item),
                Group::Closed => listing.closed.push(item),
            }
        }
        listing
    }

    /// The groups in the order the pane draws them.
    fn groups(&self) -> [(Group, &[&'a InboxItem]); 4] {
        [
            (Group::Permission, self.permission.as_slice()),
            (Group::Waiting, self.waiting.as_slice()),
            (Group::Expired, self.expired.as_slice()),
            (Group::Closed, self.closed.as_slice()),
        ]
    }

    /// The caption of counts: what waits, what has expired and what is closed, each only while it
    /// is above zero, so a pane with nothing closed never spends a number on zero.
    fn caption(&self, look: &Look) -> String {
        let separator = look.glyph(|glyphs| glyphs.separator);
        let mut parts: Vec<String> = Vec::new();
        let open = self.permission.len() + self.waiting.len();
        if open > 0 {
            // One item reads as a singular sentence, so the words agree with the number before them.
            parts.push(count(open, "needs you", "need you"));
        }
        if !self.expired.is_empty() {
            parts.push(format!("{} expired", self.expired.len()));
        }
        if !self.closed.is_empty() {
            parts.push(format!("{} closed", self.closed.len()));
        }
        parts.join(&format!(" {separator} "))
    }
}

/// The group an item draws under, read from its state, its kind and the replies it offers.
fn group_of(state: &State, item: &InboxItem) -> Group {
    if item.state == ItemState::Expired {
        return Group::Expired;
    }
    if !is_open(state, item) {
        return Group::Closed;
    }
    // The runtime writes a question with replies as a decision too, so the replies, not the kind,
    // tell a permission from a question, the way the answer panel's title does.
    match (item.kind.as_deref(), item.options.is_empty()) {
        (None | Some("decision"), true) => Group::Permission,
        _ => Group::Waiting,
    }
}

/// The lines one group takes: its heading and the two lines of every item under it.
fn group_height(rows: &[&InboxItem]) -> usize {
    if rows.is_empty() {
        0
    } else {
        1 + 2 * rows.len()
    }
}

/// Pushes a group's heading and the question and bot line of every item it holds.
fn push_group<'a>(entries: &mut Vec<Entry<'a>>, group: Group, rows: &[&'a InboxItem]) {
    if rows.is_empty() {
        return;
    }
    entries.push(Entry::Heading(group.heading(), rows.len()));
    for item in rows {
        entries.push(Entry::Question(item));
        entries.push(Entry::Bot(item));
    }
}

/// Pushes the blank rows that follow one block and returns the index of the block after it.
fn push_gap<'a>(entries: &mut Vec<Entry<'a>>, gaps: &[usize], block: usize) -> usize {
    for _ in 0..gaps.get(block).copied().unwrap_or(0) {
        entries.push(Entry::Gap);
    }
    block.saturating_add(1)
}

/// The inbox item the selection names, when the payload still holds it.
fn selected_item(state: &State) -> Option<&InboxItem> {
    let selected = state.inbox_view.selected.as_ref()?;
    state.inbox.rows.iter().find(|item| &item.id == selected)
}

/// Builds the inbox pane's body for whichever state its remote derives.
pub fn inbox_pane(state: &State, look: &Look, area: Rect) -> Body {
    inbox_listing(state, look, area).0
}

/// The first display line the inbox list draws, so the state can keep the window it shows.
pub fn inbox_window_start(state: &State, look: &Look, area: Rect) -> usize {
    inbox_listing(state, look, area).2
}

/// The inbox item drawn at one screen cell of the body, so a click selects the item under it.
///
/// Both lines of an item name it. The caption, a group's heading, the blank rows between groups,
/// the expired note and the rows under the last item name none.
pub fn inbox_row_at(
    state: &State,
    look: &Look,
    area: Rect,
    column: u16,
    row: u16,
) -> Option<ItemId> {
    let (body, keys, _) = inbox_listing(state, look, area);
    row_at(area, &body, &keys, column, row)
}

/// The inbox pane's body and, beside each of its list lines, the item that line draws.
fn inbox_listing(state: &State, look: &Look, area: Rect) -> (Body, Vec<Option<ItemId>>, usize) {
    let mut first = 0;
    let pane = INBOX;
    let items = &state.inbox.rows;
    let filter = crate::state::tab_filter(state, Tab::Inbox);
    // A stale list keeps its items, so its own first line dates them: the age of the last good
    // read in the counts' place, then the tab's filter, so a short list still says why.
    let stale = filtered_title(
        &state
            .inbox
            .last_ok_at
            .map_or_else(String::new, |at| stale_label(state.now, at)),
        filter,
        look,
    );
    // A filter that keeps no item says so, so a narrowed list never reads as an empty payload.
    let miss = !filter.is_empty() && items.is_empty();
    let (body, keys) = match state.inbox.pane_state() {
        PaneState::Loading => (loading_body(look, area, &pane), Vec::new()),
        PaneState::Error => (
            error_body(look, area, &pane, state.inbox.error.as_deref()),
            Vec::new(),
        ),
        PaneState::Empty if miss => (filter_miss_body(look, area, pane.name, filter), Vec::new()),
        PaneState::Empty => (inbox_empty_body(look, area, pane.name), Vec::new()),
        PaneState::Rows => {
            let (body, keys, start) = inbox_body(state, look, area, Header::Caption, filter);
            first = start;
            (body, keys)
        }
        PaneState::Stale if miss => (filter_miss_body(look, area, pane.name, filter), Vec::new()),
        PaneState::Stale if items.is_empty() => {
            (inbox_empty_body(look, area, pane.name), Vec::new())
        }
        PaneState::Stale => {
            let (body, keys, start) = inbox_body(state, look, area, Header::Stale(&stale), filter);
            first = start;
            (body, keys)
        }
    };
    // A page beside the bots sidebar starts at the pane's own first column, because the divider in
    // front of it is the margin a page keeps at its sides.
    if state.sidebar() && body.kind == PaneKind::Page {
        return (
            Body {
                kind: PaneKind::SidebarPage,
                ..body
            },
            keys,
            first,
        );
    }
    (body, keys, first)
}

/// Builds the inbox pane's grouped item lines and its detail column under the given header, with
/// the item each line draws.
fn inbox_body(
    state: &State,
    look: &Look,
    area: Rect,
    header: Header,
    filter: &str,
) -> (Body, Vec<Option<ItemId>>, usize) {
    let kind = if state.sidebar() {
        PaneKind::SidebarList
    } else {
        PaneKind::List
    };
    let g = geometry(area, kind);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let meta = look.role(|roles| roles.row_meta);
    let listing = Listing::of(state, &state.inbox.rows);
    // The caption heads the list as its own first line, so the body leaves the pane's first row to
    // the list and names its counts or the age of its read there.
    let (caption, weight) = match &header {
        Header::Caption => (filtered_title(&listing.caption(look), filter, look), meta),
        Header::Stale(age) => ((*age).to_string(), title_weight(look)),
    };
    let visible = g.visible;
    // An expired item is the only reason to say what an expired item cannot do.
    let note: Vec<String> = if listing.expired.is_empty() {
        Vec::new()
    } else {
        wrap(EXPIRED_NOTE, g.width.saturating_sub(NOTE_INDENT))
    };

    // The blocks the blank rows go between, in draw order: the caption, both open groups as one
    // block, the expired block, the closed block and the note. A block that holds no line takes no
    // blank rows from the few that fit.
    let open_height = group_height(&listing.permission) + group_height(&listing.waiting);
    let expired_height = group_height(&listing.expired);
    let closed_height = group_height(&listing.closed);
    let mut heights: Vec<usize> = Vec::new();
    heights.push(1);
    for height in [open_height, expired_height, closed_height] {
        if height > 0 {
            heights.push(height);
        }
    }
    if !note.is_empty() {
        heights.push(note.len());
    }
    let gaps = rhythm(&heights, visible);

    // The caption stands on the pane's rule, so the entries start with the first group.
    let mut entries: Vec<Entry> = Vec::new();
    let mut block = 1usize;
    // Both open groups share one block, so no blank row stands between a permission and the
    // questions that wait beside it.
    if open_height > 0 {
        for (group, rows) in listing.groups().into_iter().take(2) {
            push_group(&mut entries, group, rows);
        }
        block = push_gap(&mut entries, &gaps, block);
    }
    for (group, rows) in listing.groups().into_iter().skip(2) {
        if rows.is_empty() {
            continue;
        }
        push_group(&mut entries, group, rows);
        block = push_gap(&mut entries, &gaps, block);
    }
    for text in &note {
        entries.push(Entry::Note(text));
    }

    // The selection keeps its question and the bot line under it in view, and the window moves no
    // further than that takes. A one-row window keeps the question, because a bot line alone above
    // a panel reads as an orphan word.
    let selected = state.inbox_view.selected.as_ref();
    let selected_line = selected.and_then(|id| {
        entries.iter().position(|entry| match entry {
            Entry::Question(item) => &item.id == id,
            _ => false,
        })
    });
    let mut start = state.inbox_view.scroll;
    if let Some(first) = selected_line {
        let last = if visible > 1 {
            first.saturating_add(1)
        } else {
            first
        };
        if first < start {
            start = first;
        } else if last >= start.saturating_add(visible) {
            start = last.saturating_add(1).saturating_sub(visible);
        }
    }
    // A group is never named with none of its rows in view, so a window that opens on a heading
    // moves past it. A blank row hides nothing and can lead the window.
    if start > 0 && matches!(entries.get(start), Some(Entry::Heading(..))) {
        start = start.saturating_add(1);
    }
    let end = start.saturating_add(visible).min(entries.len());

    // Only the lines inside the window are built, so a long inbox costs the same as a short one.
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(end.saturating_sub(start));
    let mut keys: Vec<Option<ItemId>> = Vec::with_capacity(end.saturating_sub(start));
    for (index, entry) in entries.iter().enumerate().take(end).skip(start) {
        keys.push(match entry {
            Entry::Question(item) | Entry::Bot(item) => Some(item.id.clone()),
            _ => None,
        });
        // A heading on the window's last line would name a group the pane cuts off at that line.
        if index.saturating_add(1) == end && matches!(entry, Entry::Heading(..)) {
            lines.push(Line::from(""));
            continue;
        }
        lines.push(match entry {
            Entry::Gap => Line::from(""),
            Entry::Heading(title, rows) => group_heading::line(title, *rows, g.width, look),
            Entry::Question(item) => {
                let held = state.overlay.is_some()
                    || state.palette.is_some()
                    || state.help.is_some()
                    || state.health.is_some();
                let row_look = if held { look.held() } else { *look };
                let mut line = inbox_row_line(state, &row_look, item, g.width);
                // A panel that is open holds the keys, so only its own list says where they act.
                // The row is built with the held look, so its band goes with its mark.
                if held {
                    overlay_panel::unmark(&mut line, look);
                }
                line
            }
            Entry::Bot(item) => inbox_bot_line(state, look, item, g.width),
            Entry::Note(text) => Line::styled(
                clip(
                    &format!("{}{text}", " ".repeat(NOTE_INDENT)),
                    g.width,
                    ellipsis,
                ),
                meta,
            ),
        });
    }

    let title = match &header {
        Header::Caption => crate::components::pane_title::rule_title(INBOX.name, &caption, look),
        Header::Stale(_) => Line::from(vec![
            Span::raw(format!(
                "{} {} ",
                INBOX.name,
                look.glyph(|glyphs| glyphs.separator)
            )),
            Span::styled(caption.clone(), weight),
        ]),
    };
    // The page is laid out in the column the pane paints it into, so a wide body keeps a fact on
    // one line and the split's own edge never cuts one.
    let detail_width = g
        .detail
        .map_or(DETAIL_WIDTH, |rect| usize::from(rect.width));
    // The open detail takes the whole body, so a terminal without the column reads the page.
    if let Some(item) = selected_item(state).filter(|_| state.detail) {
        let page = Body::detail_page(area, state.sidebar(), |width| {
            inbox_detail(state, item, width, look)
        });
        return (page, Vec::new(), start);
    }
    let detail = match selected_item(state) {
        // A body too narrow for the column and tall enough to spare the bottom rows draws four
        // lines of the same page in the dock there, so the selected item's words stay on screen.
        Some(item) if g.dock.is_some() => inbox_dock(state, item, g.width, look),
        Some(item) => inbox_detail(state, item, detail_width, look),
        None => Vec::new(),
    };
    let body = Body {
        title,
        lines,
        detail,
        kind,
    };
    (body, keys, start)
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::state::{Remote, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// A look over the sheet at the colour tier a terminal with colour draws at.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C256, false, false)
    }

    /// The words of one line, as the pane draws them.
    fn words(line: &Line<'static>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// A state at one size whose inbox read landed now and holds these items.
    fn state_with(items: Vec<InboxItem>, cols: u16, rows: u16) -> State {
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

    /// An empty inbox page names what lands in it on its own first row, so the pane opens on its
    /// words rather than under a title bar.
    #[test]
    fn the_empty_inbox_page_names_what_lands_in_it() {
        let look = look();
        let state = state_with(Vec::new(), 100, 30);
        let body = inbox_pane(&state, &look, Rect::new(0, 0, 100, 25));
        assert_eq!(words(&body.lines[0]), "Nothing needs you");
        assert_eq!(body.lines[0].style, title_weight(&look));
        assert_eq!(
            words(&body.lines[1]),
            "A bot that needs an answer appears here."
        );
    }

    /// A stale inbox keeps its items and dates them on its own first line, in the weight the
    /// page's own name takes, in place of the counts it drew while the read was good.
    #[test]
    fn a_stale_inbox_dates_itself_in_place_of_the_counts() {
        let look = look();
        let mut state = state_with(
            vec![InboxItem {
                id: crate::ids::ItemId("item".to_string()),
                bot_id: "hello".to_string(),
                state: ItemState::Open,
                ..InboxItem::default()
            }],
            100,
            30,
        );
        state.inbox.error = Some("bots: inbox --json exited 1: index locked".to_string());
        state.inbox.last_ok_at = Some(state.now - 90_000);
        let body = inbox_pane(&state, &look, Rect::new(0, 0, 100, 25));
        // The pane's rule carries the age in the counts' place, so the list starts on its rows.
        assert_eq!(words(&body.title), "Inbox \u{b7} stale 1m");
        assert_eq!(body.title.spans[1].style, title_weight(&look));
    }

    /// A body too narrow for the detail column and tall enough to spare the bottom rows docks four
    /// lines of the selected item there, so the question a phone reader has to answer and the key
    /// that answers it stay on screen.
    #[test]
    fn a_narrow_tall_body_docks_the_selected_item() {
        let look = look();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let mut state = state_with(
            vec![InboxItem {
                id: crate::ids::ItemId("item".to_string()),
                bot_id: "hello".to_string(),
                question: "Ship the release?".to_string(),
                state: ItemState::Open,
                at: "2026-11-25T21:12:04.000Z".to_string(),
                expires_at: "2026-11-26T17:44:04.000Z".to_string(),
                ..InboxItem::default()
            }],
            46,
            36,
        );
        // The fixture instant every payload is written at, so the dock reads the ages the frames do.
        state.now = 1_795_641_244_000;
        state.inbox_view.selected = Some(crate::ids::ItemId("item".to_string()));
        let body = inbox_pane(&state, &look, Rect::new(0, 0, 46, 31));
        assert_eq!(body.kind, PaneKind::List);
        assert_eq!(body.detail.len(), 4, "the dock holds four lines");
        assert_eq!(words(&body.detail[0]), "hello  Wants your approval");
        assert_eq!(words(&body.detail[1]), "Ship the release?");
        let expiry = format!("expires in 20h {separator} 26 Nov 17:44");
        assert_eq!(words(&body.detail[2]), expiry);
        assert_eq!(words(&body.detail[3]), "Enter answers it.");
        assert!(
            body.lines.len() <= 25,
            "the list built {} lines over a dock of six rows",
            body.lines.len()
        );

        // An expired item says how long ago it stopped taking an answer and offers no key, and the
        // dock keeps its fourth row blank rather than moving up the line above it.
        let gone = InboxItem {
            id: crate::ids::ItemId("item".to_string()),
            bot_id: "archive".to_string(),
            question: "Delete the old runs?".to_string(),
            state: ItemState::Expired,
            at: "2026-11-18T20:14:04.000Z".to_string(),
            expires_at: "2026-11-19T20:14:04.000Z".to_string(),
            ..InboxItem::default()
        };
        let mut state = state_with(vec![gone], 46, 36);
        // The fixture instant every payload is written at, so the dock reads the ages the frames do.
        state.now = 1_795_641_244_000;
        state.inbox_view.selected = Some(crate::ids::ItemId("item".to_string()));
        let body = inbox_pane(&state, &look, Rect::new(0, 0, 46, 31));
        assert_eq!(body.detail.len(), 4, "an expired dock keeps four lines");
        assert_eq!(words(&body.detail[0]), "archive  Expired");
        assert_eq!(words(&body.detail[2]), "expired 6d ago");
        assert!(
            words(&body.detail[3]).is_empty(),
            "a closed item offers no key"
        );
    }
}
