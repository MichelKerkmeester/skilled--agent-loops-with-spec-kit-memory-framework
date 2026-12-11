// ───────────────────────────────────────────────────────────────────
// MODULE: Rows
// ───────────────────────────────────────────────────────────────────

//! The list keys, filters and selection lookups of the list panes.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{BotId, ItemId, Tab};
use crate::model::{ActivityGroup, ActivityRow, ItemState, RunState};
use crate::style::metrics::{DOCK_FROM_ROWS, DOCK_ROWS};

use super::State;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The activity selection key, built from one row.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ActivityKey {
    /// A row that carries a run id, so the key follows the run as it moves.
    Run {
        /// The bot's identity.
        identity: String,
        /// The bot's id.
        bot_id: String,
        /// The run's id.
        run_id: String,
    },
    /// A row with no run id, keyed by its group and its own timestamp.
    Slot {
        /// The bot's identity.
        identity: String,
        /// The bot's id.
        bot_id: String,
        /// The group the row sits in.
        group: String,
        /// The row's own timestamp.
        at: String,
    },
    /// The heading of a group that folds, which the selection can stand on to open the group.
    Heading {
        /// The group's id.
        group: String,
    },
}

// ───────────────────────────────────────────────────────────────────
// 3. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The Activity groups that ask nothing of the reader, so they draw folded to their heading until
/// the selection opens one, once the whole list is taller than the pane.
const FOLDED_GROUPS: [&str; 4] = ["scheduled", "done", "stopped", "recurring"];

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The row filter of one tab, empty on Chat.
pub fn tab_filter(state: &State, tab: Tab) -> &str {
    match tab {
        Tab::Activity => &state.filters.activity,
        Tab::Inbox => &state.filters.inbox,
        Tab::Routines => &state.filters.routines,
        Tab::Chat => "",
    }
}

/// A copy whose three list payloads hold only the rows whose bot id contains their tab's filter, so
/// the panes and the list keys read one list.
pub fn filtered_view(state: &State) -> State {
    let filters = &state.filters;
    let mut shown = state.clone();
    // An empty filter is contained in every bot id, so it keeps every row.
    shown.activity.rows.retain_mut(|group| {
        group
            .rows
            .retain(|row| row.bot_id.contains(&filters.activity));
        !group.rows.is_empty()
    });
    shown
        .inbox
        .rows
        .retain(|item| item.bot_id.contains(&filters.inbox));
    shown
        .routines
        .rows
        .retain(|routine| routine.bot_id.0.contains(&filters.routines));
    shown
}

/// The selection key of one activity row, so the selection follows a run as it moves between groups.
pub fn activity_key(group: &ActivityGroup, row: &ActivityRow) -> ActivityKey {
    match &row.run_id {
        Some(run_id) => ActivityKey::Run {
            identity: row.identity.clone(),
            bot_id: row.bot_id.clone(),
            run_id: run_id.clone(),
        },
        None => ActivityKey::Slot {
            identity: row.identity.clone(),
            bot_id: row.bot_id.clone(),
            group: group.id.clone(),
            at: row.at.clone(),
        },
    }
}

/// Whether an Activity group is one of the quiet groups that fold.
pub fn folds(group: &ActivityGroup) -> bool {
    FOLDED_GROUPS.contains(&group.id.as_str())
}

/// How many lines an activity row takes, using the same read-only facts its component draws.
pub fn activity_row_lines(state: &State, row: &ActivityRow) -> usize {
    let asks = row.state == RunState::NeedsYou
        && state
            .inbox
            .rows
            .iter()
            .any(|item| item.state == ItemState::Open && item.bot_id == row.bot_id);
    let doing = row.state == RunState::Working && row.progress.is_some();
    let reason = matches!(
        row.state,
        RunState::Failed | RunState::Stopped | RunState::Working
    ) && row
        .reason
        .as_deref()
        .is_some_and(|reason| !reason.trim().is_empty());
    if asks || doing || reason {
        2
    } else {
        1
    }
}

/// Whether the quiet groups fold: the whole list, every group open with a heading over its rows
/// and a blank row between two groups, is taller than the rows the Activity pane holds, so the
/// list cannot be read on one screen.
///
/// The measure ignores the selection and any open panel, so opening a group or a panel never
/// refolds the list under the reader.
pub fn activity_folding(state: &State) -> bool {
    let shown = filtered_view(state);
    let groups: Vec<&ActivityGroup> = shown
        .activity
        .rows
        .iter()
        .filter(|group| !group.rows.is_empty())
        .collect();
    let gaps = groups.len().saturating_sub(1);
    let lines: usize = groups
        .iter()
        .map(|group| {
            let rows: usize = group
                .rows
                .iter()
                .map(|row| activity_row_lines(state, row))
                .sum();
            1 + rows
        })
        .sum();
    // A narrow pane tall enough to dock the selected row's detail gives the dock its rows.
    let body = state.body_rows();
    let docked = !state.detail_column() && body >= usize::from(DOCK_FROM_ROWS);
    let room = body.saturating_sub(if docked { usize::from(DOCK_ROWS) } else { 0 });
    lines + gaps > room
}

/// Whether a group draws its rows: a group that never folds always does, every group does while
/// the list fits its pane, and a folded one while the selection stands on its heading or on one
/// of its rows.
pub fn group_open(group: &ActivityGroup, selected: Option<&ActivityKey>, folding: bool) -> bool {
    if !folds(group) || !folding {
        return true;
    }
    match selected {
        Some(ActivityKey::Heading { group: id }) => id == &group.id,
        Some(key) => group
            .rows
            .iter()
            .any(|row| &activity_key(group, row) == key),
        None => false,
    }
}

/// The selection keys of the activity pane, in the order the pane draws its lines: while the list
/// folds, a quiet group's heading, then the rows of every group that is open.
pub(crate) fn activity_keys(state: &State) -> Vec<ActivityKey> {
    let shown = filtered_view(state);
    let selected = state.activity_view.selected.as_ref();
    let folding = activity_folding(state);
    let mut keys = Vec::new();
    for group in shown
        .activity
        .rows
        .iter()
        .filter(|group| !group.rows.is_empty())
    {
        if folding && folds(group) {
            keys.push(ActivityKey::Heading {
                group: group.id.clone(),
            });
        }
        if group_open(group, selected, folding) {
            for row in &group.rows {
                keys.push(activity_key(group, row));
            }
        }
    }
    keys
}

/// The selection keys of every activity row, folded or not, in draw order, so a lookup by bot finds
/// a row a folded group holds.
pub(crate) fn activity_row_keys(state: &State) -> Vec<ActivityKey> {
    let shown = filtered_view(state);
    shown
        .activity
        .rows
        .iter()
        .flat_map(|group| group.rows.iter().map(|row| activity_key(group, row)))
        .collect()
}

/// The selection keys of the inbox pane, in the order the pane draws its rows.
pub(crate) fn inbox_keys(state: &State) -> Vec<ItemId> {
    let shown = filtered_view(state);
    shown
        .inbox
        .rows
        .iter()
        .map(|item| item.id.clone())
        .collect()
}

/// The selection keys of the routines pane, in the order the pane draws its rows.
pub(crate) fn routine_keys(state: &State) -> Vec<BotId> {
    let shown = filtered_view(state);
    shown
        .routines
        .rows
        .iter()
        .map(|routine| routine.bot_id.clone())
        .collect()
}
