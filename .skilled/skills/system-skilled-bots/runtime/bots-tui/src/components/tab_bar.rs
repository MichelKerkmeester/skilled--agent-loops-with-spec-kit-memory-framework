// ───────────────────────────────────────────────────────────────────
// MODULE: Tab Bar
// ───────────────────────────────────────────────────────────────────

//! The tab row: the four tabs, the form the row takes at a width and the columns the active tab's
//! underline covers.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use unicode_width::UnicodeWidthStr;

use crate::components::header::{right_text, RoleName};
use crate::ids::Tab;
use crate::state::{open_count, unseen_count, State};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The four tabs in the order the bar draws them, each with the label it shows beside its digit.
pub const TABS: [(Tab, &str); 4] = [
    (Tab::Activity, "Activity"),
    (Tab::Inbox, "Inbox"),
    (Tab::Routines, "Routines"),
    (Tab::Chat, "Chat"),
];

/// The word the full form opens with, the product name at the row's left edge.
pub const BRAND: &str = "bots";

/// The one-column margin the row keeps at its left edge, so no word touches the frame's edge.
const MARGIN: u16 = 1;

/// The one-column margin the row keeps at its right edge, after the right-hand text.
const EDGE: u16 = 1;

/// The blank columns between two tabs of the full form and between the brand and the first tab.
const WIDE_GAP: u16 = 3;

/// The blank columns between two tabs of the compact form.
const NARROW_GAP: u16 = 2;

/// The blank column between a tab's digit and its label.
const DIGIT_GAP: u16 = 1;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The four forms the row tries, the first one that fits the width winning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Every tab as its digit and label, the brand first and the right-hand text at the edge.
    Full,
    /// The full row with the right-hand text dropped.
    FullBare,
    /// The active tab's digit and label, every other tab a bare digit and the right-hand text.
    Compact,
    /// The compact row with the right-hand text dropped.
    CompactBare,
}

impl Form {
    /// The forms in the order the row tries them, so the richest row survives until it stops
    /// fitting and the labels and the right-hand text give way in that order.
    pub const ORDER: [Form; 4] = [Form::Full, Form::FullBare, Form::Compact, Form::CompactBare];

    /// Whether this form labels every tab and opens with the brand.
    fn full(self) -> bool {
        matches!(self, Form::Full | Form::FullBare)
    }

    /// Whether this form draws the right-hand text at the row's edge.
    pub fn holds_right(self) -> bool {
        matches!(self, Form::Full | Form::Compact)
    }
}

/// One run of the row: the column it starts at, the text it draws and the role it draws in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The column the run starts at, counted from the row's left edge.
    pub column: u16,
    /// The text the run draws.
    pub text: String,
    /// The role the caller draws the text in.
    pub role: RoleName,
}

impl Run {
    /// The columns the run covers.
    fn width(&self) -> u16 {
        text_width(&self.text)
    }
}

/// The tab row at one width: its runs, the form it took and the columns the active tab covers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The form the row took.
    pub form: Form,
    /// The runs of the row's left side, in the order they draw.
    pub runs: Vec<Run>,
    /// The column the right-hand text starts at, when the form draws one.
    pub right: Option<u16>,
    /// The active tab's span: the column before its digit and the column after its last cell.
    pub active: (u16, u16),
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The digit in front of a tab's label, which is also the key that switches to the tab.
pub fn digit(tab: Tab) -> char {
    match tab {
        Tab::Activity => '1',
        Tab::Inbox => '2',
        Tab::Routines => '3',
        Tab::Chat => '4',
    }
}

/// The columns a run covers, measured the way the terminal measures the cells it draws.
fn text_width(text: &str) -> u16 {
    u16::try_from(UnicodeWidthStr::width(text)).unwrap_or(u16::MAX)
}

/// The tab row at one width: the first form that fits, its runs and the active tab's columns.
///
/// A form cannot be chosen without the width of the right-hand text, and that text is the header's
/// to word, so the row reads it here. Reading it once is what keeps the bar and the rule drawn
/// under it on the same form.
///
/// The form is chosen without the drill crumb, and the crumb draws only where that form still fits
/// with it, so a pending drill never costs the bar its labels or a warning at its right end, which
/// is where the stale age and a down listener are named. The read age alone gives way to it.
pub fn row(state: &State, width: u16) -> Row {
    let (text, role) = right_text(state);
    let right_width = text_width(&text);
    let found = Form::ORDER
        .into_iter()
        .find(|form| fits(state, *form, width, right_width, false));
    let mut form = found.unwrap_or(Form::CompactBare);
    let mut crumb = found.is_some()
        && state.drill_origin.is_some()
        && fits(state, form, width, right_width, true);
    // The read age is no warning, so a full row gives it up for the crumb that says where Esc
    // returns, while a stale or failed flag keeps its place.
    if !crumb
        && form == Form::Full
        && role == RoleName::Tab
        && state.drill_origin.is_some()
        && fits(state, Form::FullBare, width, 0, true)
    {
        form = Form::FullBare;
        crumb = true;
    }
    let (runs, active) = layout(state, form, crumb);
    let drawn = form.holds_right();
    Row {
        form,
        runs,
        right: drawn.then(|| width.saturating_sub(EDGE + right_width)),
        active,
    }
}

/// Whether one form fits a row: the leading margin, the text on each side and one blank between
/// them, with one column left at the right edge.
fn fits(state: &State, form: Form, width: u16, right_width: u16, crumb: bool) -> bool {
    let end = layout(state, form, crumb)
        .0
        .last()
        .map_or(MARGIN, |run| run.column + run.width());
    match form.holds_right() {
        true => 1 + end + right_width + 1 + EDGE <= width,
        false => 1 + end + EDGE <= width,
    }
}

/// The runs of one form and the columns the active tab covers.
type Laid = (Vec<Run>, (u16, u16));

/// The runs of one form and the columns the active tab covers, its own cell on each side included.
///
/// A tab shows its label in every full form and in the compact form only while it is the active
/// one, which is why an inactive tab of the compact form is its digit alone. The drill crumb is
/// laid out only when asked for.
fn layout(state: &State, form: Form, crumb: bool) -> Laid {
    let count = open_count(state);
    let mut runs: Vec<Run> = Vec::new();
    let mut active = (0, 0);
    let mut at = MARGIN;
    if form.full() {
        runs.push(Run {
            column: at,
            text: BRAND.to_string(),
            role: RoleName::AppTitle,
        });
        at += text_width(BRAND);
    }
    for (index, (tab, label)) in TABS.into_iter().enumerate() {
        if form.full() || index > 0 {
            at += match form.full() {
                true => WIDE_GAP,
                false => NARROW_GAP,
            };
        }
        let shown = form.full() || tab == state.active_tab;
        // The Inbox counts what waits on an answer and Activity the runs that ended since their
        // bot was last shown.
        let open = match tab {
            Tab::Inbox => count,
            Tab::Activity => unseen_count(state),
            _ => 0,
        };
        // A digit reads muted, so the label beside it is what the eye lands on. A hidden tab that
        // counts something marks its digit too, so the count is seen before it is read.
        let digit_role = match shown || open == 0 {
            true => RoleName::Tab,
            false => RoleName::TabActive,
        };
        let digit_at = at;
        let text = digit(tab).to_string();
        at += text_width(&text);
        runs.push(Run {
            column: digit_at,
            text,
            role: digit_role,
        });
        if !shown {
            // The status bar leaves what waits to the Inbox tab, so a hidden Inbox label keeps
            // its count beside the digit and the count reads under mono too.
            if tab == Tab::Inbox && open > 0 {
                let text = format!(" ({open})");
                runs.push(Run {
                    column: at,
                    text: text.clone(),
                    role: RoleName::TabCount,
                });
                at += text_width(&text);
            }
            continue;
        }
        at += DIGIT_GAP;
        runs.push(Run {
            column: at,
            text: (*label).to_string(),
            role: match tab == state.active_tab {
                true => RoleName::TabActive,
                false => RoleName::Tab,
            },
        });
        at += text_width(label);
        if open > 0 {
            let text = format!(" ({open})");
            runs.push(Run {
                column: at,
                text: text.clone(),
                role: match tab {
                    Tab::Inbox => RoleName::TabCount,
                    _ => RoleName::TabActive,
                },
            });
            at += text_width(&text);
        }
        if tab == state.active_tab {
            active = (digit_at.saturating_sub(1), at + 1);
        }
    }
    // After a drill the bar names the tab it left, the one Esc returns to, as a short muted crumb.
    if let Some(origin) = state.drill_origin.as_ref().filter(|_| crumb) {
        let left = TABS
            .into_iter()
            .find(|(tab, _)| *tab == origin.tab())
            .map_or("", |(_, label)| label);
        at += match form.full() {
            true => WIDE_GAP,
            false => NARROW_GAP,
        };
        runs.push(Run {
            column: at,
            text: format!("from {left}"),
            role: RoleName::Tab,
        });
    }
    (runs, active)
}

/// The tab whose digit or label sits under a column of the bar at a width, as the bar draws it.
pub fn tab_at(state: &State, width: u16, column: u16) -> Option<Tab> {
    let bar = row(state, width);
    let mut found = None;
    for run in &bar.runs {
        // Each tab's label run follows its digit run, so the last digit seen names the tab.
        if let Some((tab, _)) = TABS
            .into_iter()
            .find(|(tab, _)| run.text == digit(*tab).to_string())
        {
            found = Some(tab);
        }
        let under = column >= run.column && column < run.column + run.width();
        // A hidden Inbox keeps its count beside the digit, so the count is the tab's too.
        let tabbed = run.role == RoleName::TabCount
            || TABS
                .into_iter()
                .any(|(tab, label)| run.text == label || run.text == digit(tab).to_string());
        if under && tabbed {
            return found;
        }
    }
    None
}

/// The columns the active tab's underline covers at a width: where it starts and how wide it is.
///
/// The same form choice as the bar keeps the underline under the label the bar drew, so a rule and
/// a bar can never part company.
pub fn underline_span(state: &State, width: u16) -> (u16, u16) {
    let (start, end) = row(state, width).active;
    let start = start.min(width);
    let end = end.min(width).max(start);
    (start, end - start)
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ids::ItemId;
    use crate::model::{InboxItem, ItemState, StatusPayload, StatusRow};
    use crate::state::Remote;

    /// The clock of every case, so the status read lands twelve seconds before it.
    const NOW: crate::ids::EpochMs = 1_764_105_244_000;

    /// A state on one tab with a status read of the given bot count and the given open items.
    fn state(active: Tab, bots: usize, open: usize) -> State {
        let rows: Vec<StatusRow> = (0..bots)
            .map(|_| StatusRow {
                kind: "bot".to_string(),
                ..StatusRow::default()
            })
            .collect();
        let items: Vec<InboxItem> = (0..open)
            .map(|index| InboxItem {
                id: ItemId(format!("i{index}")),
                state: ItemState::Open,
                ..InboxItem::default()
            })
            .collect();
        State {
            active_tab: active,
            status: Remote {
                rows: StatusPayload {
                    rows,
                    ..StatusPayload::default()
                },
                last_ok_at: Some(NOW - 12_000),
                ..Remote::default()
            },
            inbox: Remote {
                rows: items,
                ..Remote::default()
            },
            activity: Remote {
                last_ok_at: Some(NOW - 12_000),
                ..Remote::default()
            },
            routines: Remote {
                last_ok_at: Some(NOW - 12_000),
                ..Remote::default()
            },
            chat: Remote {
                last_ok_at: Some(NOW - 12_000),
                ..Remote::default()
            },
            now: NOW,
            ..State::default()
        }
    }

    /// The row's left side as the cells it covers, its margin column included, so a case reads as
    /// the line it draws.
    fn drawn(row: &Row) -> String {
        let mut line = String::new();
        for run in &row.runs {
            while line.len() < usize::from(run.column) {
                line.push(' ');
            }
            line.push_str(&run.text);
        }
        line
    }

    /// The bar reads no colour, so the cases below compare the words and the columns only.
    #[test]
    fn full_form_labels_every_tab_and_ends_with_the_read_age() {
        let row = row(&state(Tab::Activity, 4, 2), 100);
        assert_eq!(row.form, Form::Full);
        assert_eq!(
            drawn(&row),
            " bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat"
        );
        assert_eq!(row.right, Some(87));
        assert_eq!(row.active, (7, 19));
    }

    /// The full form keeps the read age at the right edge one column in, so the row ends in a blank.
    #[test]
    fn full_form_holds_the_right_edge_at_every_wide_row() {
        for width in [92, 100, 120] {
            let row = row(&state(Tab::Chat, 4, 2), width);
            assert_eq!(row.form, Form::Full, "at {width}");
            assert_eq!(row.right, Some(width - 1 - 12), "at {width}");
        }
    }

    /// The brand and the labels go before the read age does, so a middling row keeps every tab.
    #[test]
    fn compact_form_drops_the_brand_and_the_inactive_labels() {
        let row = row(&state(Tab::Activity, 4, 2), 46);
        assert_eq!(row.form, Form::Compact);
        assert_eq!(drawn(&row), " 1 Activity  2 (2)  3  4");
        assert_eq!(row.right, Some(33));

        let row = self::row(&state(Tab::Inbox, 4, 2), 46);
        assert_eq!(drawn(&row), " 1  2 Inbox (2)  3  4");
        assert_eq!(row.active, (3, 16));
    }

    /// At the narrowest frame the read age no longer fits, so both sides give way to the tabs.
    #[test]
    fn bare_form_drops_the_right_hand_text_at_the_floor() {
        let activity = row(&state(Tab::Activity, 4, 2), 24);
        assert_eq!(activity.form, Form::CompactBare);
        assert_eq!(drawn(&activity), " 1 Activity  2 (2)  3  4");
        assert_eq!(activity.right, None);

        let chat = row(&state(Tab::Chat, 4, 2), 24);
        assert_eq!(drawn(&chat), " 1  2 (2)  3  4 Chat");
        assert_eq!(chat.right, None);
    }

    /// A compact strip still counts what waits beside the Inbox digit, because the status bar
    /// leaves that count to the tab and a coloured digit alone says nothing under mono.
    #[test]
    fn a_compact_strip_keeps_the_inbox_count_beside_its_digit() {
        let chat = row(&state(Tab::Chat, 4, 2), 46);
        assert_eq!(chat.form, Form::Compact);
        assert_eq!(drawn(&chat), " 1  2 (2)  3  4 Chat");
        let clear = row(&state(Tab::Chat, 4, 0), 46);
        assert_eq!(drawn(&clear), " 1  2  3  4 Chat");
        assert_eq!(tab_at(&state(Tab::Chat, 4, 2), 46, 6), Some(Tab::Inbox));
    }

    /// The count is drawn only while the inbox holds an open item, on any tab.
    #[test]
    fn inbox_count_shows_only_while_items_are_open() {
        let open = row(&state(Tab::Chat, 4, 2), 100);
        assert!(drawn(&open).contains("2 Inbox (2)"));

        let clear = row(&state(Tab::Chat, 4, 0), 100);
        assert!(drawn(&clear).contains("2 Inbox  "), "{}", drawn(&clear));
        assert!(!drawn(&clear).contains('('));
    }

    /// The right-hand text is the age of the newest read, whatever the bot count, because the
    /// bots column already counts the bots.
    #[test]
    fn the_right_hand_text_is_the_read_age() {
        assert_eq!(right_text(&state(Tab::Activity, 1, 0)).0, "read 12s ago");
        assert_eq!(right_text(&state(Tab::Activity, 4, 0)).0, "read 12s ago");
    }

    /// The underline covers the active tab with one cell on each side, so the form decides it.
    #[test]
    fn underline_covers_the_active_tab_with_one_cell_each_side() {
        let cases = [
            (Tab::Activity, 100, (7, 12)),
            (Tab::Inbox, 100, (20, 13)),
            (Tab::Chat, 100, (47, 8)),
            (Tab::Activity, 46, (0, 12)),
            (Tab::Inbox, 46, (3, 13)),
            (Tab::Chat, 46, (13, 8)),
            (Tab::Activity, 24, (0, 12)),
            (Tab::Inbox, 24, (3, 13)),
            (Tab::Chat, 24, (13, 8)),
        ];
        for (tab, width, expected) in cases {
            let state = state(tab, 4, 2);
            assert_eq!(
                underline_span(&state, width),
                expected,
                "{tab:?} at {width}"
            );
        }
    }

    /// The underline never reaches past the row, so a rule drawn from it cannot wrap or panic.
    #[test]
    fn underline_stays_inside_the_row() {
        for width in 0..=100 {
            for tab in [Tab::Activity, Tab::Inbox, Tab::Routines, Tab::Chat] {
                let (start, length) = underline_span(&state(tab, 4, 2), width);
                assert!(
                    start + length <= width,
                    "{tab:?} at {width}: {start} + {length}"
                );
            }
        }
    }
}
