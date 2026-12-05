// ───────────────────────────────────────────────────────────────────
// MODULE: Rows
// ───────────────────────────────────────────────────────────────────

//! The list keys, filters and selection lookups of the list panes.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{BotId, ItemId, Tab};
use crate::model::{ActivityGroup, ActivityRow};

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
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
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

/// The selection keys of the activity pane, in the order the pane draws its rows.
pub(crate) fn activity_keys(state: &State) -> Vec<ActivityKey> {
    let shown = filtered_view(state);
    let mut keys = Vec::new();
    for group in shown
        .activity
        .rows
        .iter()
        .filter(|group| !group.rows.is_empty())
    {
        for row in &group.rows {
            keys.push(activity_key(group, row));
        }
    }
    keys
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
