// ───────────────────────────────────────────────────────────────────
// MODULE: Top Bar
// ───────────────────────────────────────────────────────────────────

//! The tab strip: the brand, the four tabs and the read age or a flag at its right edge.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::components::tab_bar;
use crate::ids::Tab;
use crate::model::parse_utc;
use crate::state::{bot_count, State};
use crate::style::look::{Look, Tier};
use crate::style::sheet::SHEET;
use crate::text::age::{age_label, stale_label};
use crate::text::printable;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The name of a role the bar draws in, so the caller resolves it with the sheet that caller holds.
///
/// A component names a part and never a value, and a role copied out of the sheet const would keep
/// the weights of that const even when the caller draws with another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleName {
    /// The product name at the row's left edge.
    AppTitle,
    /// A tab the frame is not showing.
    Tab,
    /// The tab the frame is showing.
    TabActive,
    /// The count of what waits beside the Inbox tab.
    TabCount,
    /// A flag for a failed read, which a colour cannot carry alone.
    FlagFailed,
    /// The warning that the readings are old.
    FlagStale,
}

impl RoleName {
    /// The style this role draws in, read from the look the caller draws with.
    pub fn style(self, look: &Look) -> Style {
        match self {
            RoleName::AppTitle => look.role(|roles| roles.app_title),
            RoleName::Tab => look.role(|roles| roles.tab),
            RoleName::TabActive => look.role(|roles| roles.tab_active),
            RoleName::TabCount => look.role(|roles| roles.tab_count),
            RoleName::FlagFailed => look.role(|roles| roles.flag_failed),
            RoleName::FlagStale => look.role(|roles| roles.flag_stale),
        }
    }
}

/// The top bar at one width: the runs it draws and the warning it had no room for.
pub struct TopBar {
    /// The styled runs of the row, in the order they draw, with the blanks between them.
    pub spans: Vec<Span<'static>>,
    /// The warning the row could not hold, which the caller draws somewhere else.
    pub overflow: Option<String>,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The look a sentence with no frame behind it reads: the 16-colour tier with both flags off.
///
/// A sentence is text and not a style, so its glyph is the same at every tier and in Mono, and the
/// frame's last ASCII pass draws the stand-in of a terminal that cannot take it. One fixed look
/// therefore reads every glyph a line's words carry.
fn plain_look() -> Look {
    Look::new(&SHEET, Tier::C16, false, false)
}

/// The header's one line, the bot count and the age of the index it came from.
pub fn title(state: &State) -> String {
    let separator = plain_look().glyph(|glyphs| glyphs.separator);
    let bots = bot_label(state);
    let age = match state.status.rows.updated_at.as_deref().or(state
        .status
        .rows
        .built_at
        .as_deref())
    {
        None => "never".to_string(),
        Some(text) => match parse_utc(text) {
            Some(at) => age_label(state.now, at),
            None => "?".to_string(),
        },
    };
    format!("bots {separator} {bots} {separator} index {age}")
}

/// The warning the bar draws on the right: a failed read first, then the stale label, then each
/// channel whose listener is down.
pub fn flag(state: &State) -> Option<String> {
    if state.status.error.is_some() {
        return Some("status failed".to_string());
    }
    if !state.status.rows.stale {
        return listener_flag(state);
    }
    match state.status.rows.updated_at.as_deref().and_then(parse_utc) {
        Some(at) => Some(stale_label(state.now, at)),
        None => Some("stale".to_string()),
    }
}

/// The listener warning: each channel whose listener is down, absent while every listener is up.
pub fn listener_flag(state: &State) -> Option<String> {
    let mut down: Vec<&str> = state
        .status
        .rows
        .listeners
        .iter()
        .filter(|listener| listener.state == "down")
        .map(|listener| listener.channel.as_str())
        .collect();
    down.sort_unstable();
    down.dedup();
    if down.is_empty() {
        None
    } else {
        Some(format!("listener down: {}", down.join(", ")))
    }
}

/// Whether a flag word reports a failure, which outranks a reading that is only old.
fn is_failure(text: &str) -> bool {
    text == "status failed" || text.starts_with("listener down")
}

/// The bot count as a sentence, singular for one bot.
fn bot_label(state: &State) -> String {
    let count = bot_count(state);
    if count == 1 {
        "1 bot".to_string()
    } else {
        format!("{count} bots")
    }
}

/// The text the bar draws at its right edge, with the role it draws in.
///
/// A flag outranks the bot count because it says the numbers on the screen may be wrong, and a
/// failure outranks a stale reading because it says they may be missing as well. With no flag, a
/// count of items open in other identities takes the place of the read age, in the ink of the
/// Inbox count, so a wait in another repository reads from this screen.
pub fn right_text(state: &State) -> (String, RoleName) {
    match flag(state) {
        Some(text) => {
            let role = match is_failure(&text) {
                true => RoleName::FlagFailed,
                false => RoleName::FlagStale,
            };
            (printable(&text), role)
        }
        None => match waiting_elsewhere(state) {
            0 => (read_label(state), RoleName::Tab),
            n => (format!("{n} waiting elsewhere"), RoleName::TabCount),
        },
    }
}

/// How many open items the other identities the state root serves hold, none in a payload that
/// does not say.
pub fn waiting_elsewhere(state: &State) -> u64 {
    state.status.rows.checkout.as_ref().map_or(0, |scope| {
        scope
            .waiting_elsewhere
            .iter()
            .map(|other| other.waiting)
            .fold(0, u64::saturating_add)
    })
}

/// How old the shown tab's own last good read is, which the tab strip carries at its right end so
/// the status bar keeps its room for news. A tab that has never read says nothing there, because
/// another surface's read says nothing about this one.
fn read_label(state: &State) -> String {
    let read = match state.active_tab {
        Tab::Activity => state.activity.last_ok_at,
        Tab::Inbox => state.inbox.last_ok_at,
        Tab::Routines => state.routines.last_ok_at,
        Tab::Chat => state.chat.last_ok_at,
    };
    match read {
        Some(at) => format!("read {}", age_label(state.now, at)),
        None => String::new(),
    }
}

/// The columns a run covers, measured the way the terminal measures the cells it draws.
fn text_width(text: &str) -> u16 {
    u16::try_from(UnicodeWidthStr::width(text)).unwrap_or(u16::MAX)
}

/// Adds one run to the row: the blanks up to its column and then its own styled text.
fn push_run(spans: &mut Vec<Span<'static>>, at: &mut u16, column: u16, text: String, style: Style) {
    if column > *at {
        spans.push(Span::raw(" ".repeat(usize::from(column - *at))));
        *at = column;
    }
    *at = at.saturating_add(text_width(&text));
    spans.push(Span::styled(text, style));
}

/// The top bar at a width and the warning it could not hold.
///
/// The tab row decides the form and the columns, so the bar and the rule drawn under it read one
/// choice. The right-hand text is placed one column in from the edge, because a word that touches
/// the frame's edge reads as if the frame had cut it.
pub fn top_bar(state: &State, width: u16, look: &Look) -> TopBar {
    let row = tab_bar::row(state, width);
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut at: u16 = 0;
    for run in row.runs {
        let style = run.role.style(look);
        push_run(&mut spans, &mut at, run.column, run.text, style);
    }
    let (text, role) = right_text(state);
    let Some(column) = row.right else {
        return TopBar {
            spans,
            overflow: flag(state),
        };
    };
    push_run(&mut spans, &mut at, column, text, role.style(look));
    TopBar {
        spans,
        overflow: None,
    }
}

/// Draws the tab strip on the page itself: the brand, the tabs and the warning or the read age at
/// the right end, with one solid chip behind the active tab. No band runs behind the row and no
/// chip sits behind the other tabs, so the active tab is the strip's only fill, as the agent apps
/// this screen follows draw their headers. It returns the warning the row had no room for, which
/// the status bar draws instead.
pub fn draw_top_bar(frame: &mut Frame, area: Rect, state: &State, look: &Look) -> Option<String> {
    let bar = top_bar(state, area.width, look);
    frame.render_widget(Paragraph::new(Line::from(bar.spans)), area);
    let tabs = tab_bar::row(state, area.width);
    // The active tab is a solid chip with its words in the chip's own ink, and in reverse where
    // the tier holds no fill.
    let chip = look.role(|roles| roles.tab_chip);
    let (start, end) = tabs.active;
    for x in start.min(area.width)..end.min(area.width) {
        let column = area.x.saturating_add(x);
        frame.buffer_mut()[(column, area.y)].set_style(chip);
    }
    bar.overflow
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use crate::ids::{ItemId, Tab};
    use crate::model::{InboxItem, ItemState, ListenerRow, StatusPayload, StatusRow};
    use crate::state::Remote;

    /// A state on one tab with four bots behind a landed status read, one read per surface and two
    /// open inbox items, which is the frame the mockups count.
    fn mockup(active: Tab) -> State {
        State {
            active_tab: active,
            status: Remote {
                rows: StatusPayload {
                    updated_at: Some("2026-11-25T21:13:52.000Z".to_string()),
                    rows: (0..4)
                        .map(|_| StatusRow {
                            kind: "bot".to_string(),
                            ..StatusRow::default()
                        })
                        .collect(),
                    ..StatusPayload::default()
                },
                last_ok_at: parse_utc("2026-11-25T21:13:52.000Z"),
                ..Remote::default()
            },
            activity: Remote {
                last_ok_at: parse_utc("2026-11-25T21:13:52.000Z"),
                ..Remote::default()
            },
            routines: Remote {
                last_ok_at: parse_utc("2026-11-25T21:13:52.000Z"),
                ..Remote::default()
            },
            chat: Remote {
                last_ok_at: parse_utc("2026-11-25T21:13:52.000Z"),
                ..Remote::default()
            },
            inbox: Remote {
                rows: (0..2)
                    .map(|index| InboxItem {
                        id: ItemId(format!("i{index}")),
                        state: ItemState::Open,
                        ..InboxItem::default()
                    })
                    .collect(),
                last_ok_at: parse_utc("2026-11-25T21:13:52.000Z"),
                ..Remote::default()
            },
            now: parse_utc("2026-11-25T21:14:04.000Z").unwrap(),
            ..State::default()
        }
    }

    /// Open items in other identities the state root serves draw as one count at the right end in
    /// place of the read age, a count and no question text, and any flag still outranks it.
    #[test]
    fn items_waiting_elsewhere_draw_as_one_count() {
        use crate::model::{CheckoutScope, WaitingElsewhere};
        let mut state = mockup(Tab::Activity);
        let quiet = right_text(&state);
        assert_eq!(quiet.0, "read 12s ago");
        state.status.rows.checkout = Some(CheckoutScope {
            waiting_elsewhere: vec![
                WaitingElsewhere {
                    identity: "other/one".to_string(),
                    waiting: 2,
                },
                WaitingElsewhere {
                    identity: "other/two".to_string(),
                    waiting: 1,
                },
                WaitingElsewhere {
                    identity: "other/none".to_string(),
                    waiting: 0,
                },
            ],
            ..CheckoutScope::default()
        });
        assert_eq!(
            right_text(&state),
            ("3 waiting elsewhere".to_string(), RoleName::TabCount)
        );
        assert!(bar(&state, 120).0.contains("3 waiting elsewhere"));
        state.status.rows.stale = true;
        assert!(right_text(&state).0.starts_with("stale"));
    }

    /// Counts whose sum passes the largest count a payload can hold stop at that largest count
    /// rather than overflowing, so a malformed payload never takes the screen down.
    #[test]
    fn waiting_counts_past_the_largest_stop_there() {
        use crate::model::{CheckoutScope, WaitingElsewhere};
        let mut state = mockup(Tab::Activity);
        state.status.rows.checkout = Some(CheckoutScope {
            waiting_elsewhere: vec![
                WaitingElsewhere {
                    identity: "other/one".to_string(),
                    waiting: u64::MAX,
                },
                WaitingElsewhere {
                    identity: "other/two".to_string(),
                    waiting: 2,
                },
            ],
            ..CheckoutScope::default()
        });
        assert_eq!(waiting_elsewhere(&state), u64::MAX);
    }

    /// The bar's one row at a width and the warning it could not hold.
    fn bar(state: &State, width: u16) -> (String, Option<String>) {
        let look = plain_look();
        let mut terminal =
            Terminal::new(TestBackend::new(width, 1)).expect("the test terminal opens");
        let mut overflow = None;
        terminal
            .draw(|frame| overflow = draw_top_bar(frame, frame.area(), state, &look))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        let row: String = (0..width).map(|x| buffer[(x, 0)].symbol()).collect();
        (row, overflow)
    }

    /// The full form draws the brand, every tab's digit and label and the read age at the right edge,
    /// with one blank column after it.
    #[test]
    fn top_bar_full_form_at_the_wide_mockup() {
        let (row, overflow) = bar(&mockup(Tab::Activity), 100);
        assert_eq!(
            row,
            " bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                 read 12s ago "
        );
        assert_eq!(overflow, None);
    }

    /// A row too narrow for the full form still keeps the read age at the edge, one column in.
    #[test]
    fn top_bar_full_form_holds_the_edge_at_92() {
        let (row, _) = bar(&mockup(Tab::Activity), 92);
        assert_eq!(
            row,
            " bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                         read 12s ago "
        );
        assert!(row.ends_with("read 12s ago "), "{row:?}");
        assert_eq!(row.chars().count(), 92);
    }

    /// The chat tab is the last one, so its label ends where the full form runs out of room.
    #[test]
    fn top_bar_full_form_on_the_last_tab_at_80() {
        let (row, overflow) = bar(&mockup(Tab::Chat), 80);
        assert_eq!(
            row,
            " bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat             read 12s ago "
        );
        assert_eq!(overflow, None);
    }

    /// The compact form drops the brand and every inactive label, so a middling row keeps the tabs.
    #[test]
    fn top_bar_compact_form_at_46() {
        let (activity, _) = bar(&mockup(Tab::Activity), 46);
        assert_eq!(activity, " 1 Activity  2 (2)  3  4         read 12s ago ");

        let (inbox, _) = bar(&mockup(Tab::Inbox), 46);
        assert_eq!(inbox, " 1  2 Inbox (2)  3  4            read 12s ago ");
    }

    /// The read age goes before the tabs do, so the narrowest frame keeps every digit.
    #[test]
    fn top_bar_bare_form_at_24() {
        let (activity, _) = bar(&mockup(Tab::Activity), 24);
        assert_eq!(activity, " 1 Activity  2 (2)  3  4");

        let (chat, _) = bar(&mockup(Tab::Chat), 24);
        assert_eq!(chat, " 1  2 (2)  3  4 Chat    ");
    }

    /// A flag that does not fit the row is handed back rather than dropped, so a narrow frame can
    /// still say the read failed.
    #[test]
    fn top_bar_returns_the_flag_it_cannot_hold() {
        let mut state = mockup(Tab::Activity);
        state.status.rows.stale = true;
        state.now = parse_utc("2026-11-25T21:15:52.000Z").unwrap();

        let (row, overflow) = bar(&state, 24);
        assert_eq!(row, " 1 Activity  2 (2)  3  4");
        assert_eq!(overflow, Some("stale 2m".to_string()));

        let (wide, overflow) = bar(&state, 100);
        assert!(wide.ends_with("stale 2m "), "{wide:?}");
        assert_eq!(overflow, None);
    }

    /// The flag outranks the read age, a failure outranks a stale age, and a screen that has read
    /// nothing says nothing there.
    #[test]
    fn right_text_reads_the_flag_before_the_read_age() {
        let state = mockup(Tab::Activity);
        assert_eq!(
            right_text(&state),
            ("read 12s ago".to_string(), RoleName::Tab)
        );

        let mut unread = mockup(Tab::Activity);
        unread.activity.last_ok_at = None;
        assert_eq!(right_text(&unread).0, "");

        let mut stale = mockup(Tab::Activity);
        stale.status.rows.stale = true;
        stale.status.rows.updated_at = Some("2026-11-25T21:13:52.000Z".to_string());
        stale.now = parse_utc("2026-11-25T21:14:04.000Z").unwrap();
        assert_eq!(right_text(&stale).0, "stale 12s");
        assert_eq!(right_text(&stale).1, RoleName::FlagStale);

        let mut failed = mockup(Tab::Activity);
        failed.status.error = Some("x".to_string());
        assert_eq!(
            right_text(&failed),
            ("status failed".to_string(), RoleName::FlagFailed)
        );

        let mut down = mockup(Tab::Activity);
        down.status.rows.listeners = vec![ListenerRow {
            channel: "telegram".to_string(),
            state: "down".to_string(),
            ..ListenerRow::default()
        }];
        assert_eq!(right_text(&down).1, RoleName::FlagFailed);
    }

    /// The bar counts bot rows only, so a needs-you row is not a bot.
    #[test]
    fn bot_label_counts_only_bot_rows() {
        let mut state = mockup(Tab::Activity);
        assert_eq!(bot_label(&state), "4 bots");

        state.status.rows.rows.truncate(1);
        assert_eq!(bot_label(&state), "1 bot");

        state.status.rows.rows.clear();
        assert_eq!(bot_label(&state), "0 bots");
    }

    /// The label names the shown tab's own last good read, so a read of another surface that
    /// landed a moment ago never passes for this one, and a tab that never read says nothing.
    #[test]
    fn the_label_reads_the_shown_tabs_own_read() {
        let now = parse_utc("2026-11-25T21:14:04.000Z").expect("the instant parses");
        let mut state = State {
            now,
            active_tab: Tab::Activity,
            ..State::default()
        };
        state.activity.last_ok_at = Some(now - 12_000);
        state.status.last_ok_at = Some(now);
        assert_eq!(read_label(&state), "read 12s ago");

        state.active_tab = Tab::Chat;
        assert_eq!(read_label(&state), "");
    }
}
