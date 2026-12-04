// ───────────────────────────────────────────────────────────────────
// MODULE: List Actions
// ───────────────────────────────────────────────────────────────────

//! The list and drill actions of the reducer, and the selection and scroll they keep in range.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{Surface, Tab};
use crate::keys::Action;
use crate::model::{ItemState, RunState};

use super::overlay::on_overlay_action;
use super::plain_look;
use super::reads::refresh;
use crate::state::{
    activity_key, activity_keys, filtered_view, inbox_keys, routine_keys, selected_row,
    DrillOrigin, Effect, State,
};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The list's move actions on the active tab's pane view.
pub fn on_list_action(state: &mut State, action: Action) -> Vec<Effect> {
    let page = state.page_rows();
    match state.active_tab {
        Tab::Activity => {
            let keys = activity_keys(state);
            if keys.is_empty() {
                return Vec::new();
            }
            let position = keys
                .iter()
                .position(|key| state.activity_view.selected.as_ref() == Some(key));
            let current = match position {
                Some(index) => index,
                None => state.activity_view.anchor.min(keys.len() - 1),
            };
            let next = match action {
                Action::MoveUp => current.saturating_sub(1),
                Action::MoveDown => (current + 1).min(keys.len() - 1),
                Action::PageUp => current.saturating_sub(page),
                Action::PageDown => (current + page).min(keys.len() - 1),
                _ => current,
            };
            state.activity_view.selected = Some(keys[next].clone());
            state.activity_view.anchor = next;
        }
        Tab::Inbox => {
            let keys = inbox_keys(state);
            if keys.is_empty() {
                return Vec::new();
            }
            let position = keys
                .iter()
                .position(|key| state.inbox_view.selected.as_ref() == Some(key));
            let current = match position {
                Some(index) => index,
                None => state.inbox_view.anchor.min(keys.len() - 1),
            };
            let next = match action {
                Action::MoveUp => current.saturating_sub(1),
                Action::MoveDown => (current + 1).min(keys.len() - 1),
                Action::PageUp => current.saturating_sub(page),
                Action::PageDown => (current + page).min(keys.len() - 1),
                _ => current,
            };
            state.inbox_view.selected = Some(keys[next].clone());
            state.inbox_view.anchor = next;
        }
        Tab::Routines => {
            let keys = routine_keys(state);
            if keys.is_empty() {
                return Vec::new();
            }
            let position = keys
                .iter()
                .position(|key| state.routines_view.selected.as_ref() == Some(key));
            let current = match position {
                Some(index) => index,
                None => state.routines_view.anchor.min(keys.len() - 1),
            };
            let next = match action {
                Action::MoveUp => current.saturating_sub(1),
                Action::MoveDown => (current + 1).min(keys.len() - 1),
                Action::PageUp => current.saturating_sub(page),
                Action::PageDown => (current + page).min(keys.len() - 1),
                _ => current,
            };
            state.routines_view.selected = Some(keys[next].clone());
            state.routines_view.anchor = next;
        }
        Tab::Chat => return Vec::new(),
    }
    clamp_scroll(state);
    Vec::new()
}

/// The two list keys of the main and inbox contexts: read again now and drill into a row.
pub fn on_drill_action(state: &mut State, action: Action) -> Vec<Effect> {
    match action {
        Action::Refresh => {
            // The poll due time moves back to now, so the next read runs at once rather than at the
            // end of the wait the last refresh set.
            state.next_poll_at = state.now;
            refresh(state)
        }
        Action::Drill => match state.active_tab {
            Tab::Activity => {
                // The row the selection names carries the bot whose prompt the drill opens, so the
                // row is read out before the inbox is touched.
                let bot = state
                    .activity
                    .rows
                    .iter()
                    .flat_map(|group| group.rows.iter().map(move |row| (group, row)))
                    .find(|(group, row)| {
                        state.activity_view.selected.as_ref() == Some(&activity_key(group, row))
                    })
                    .filter(|(_, row)| row.state == RunState::NeedsYou)
                    .map(|(_, row)| row.bot_id.clone());
                let Some(bot) = bot else {
                    return Vec::new();
                };
                // The oldest open item of that bot is the one the answer waits on, so it is the one
                // the drill opens.
                let item = state
                    .inbox
                    .rows
                    .iter()
                    .filter(|item| item.bot_id == bot && item.state == ItemState::Open)
                    .min_by(|left, right| left.at.cmp(&right.at))
                    .map(|item| item.id.clone());
                let Some(item) = item else {
                    return Vec::new();
                };
                // A row filter could hide the item the drill names. Clearing it first keeps the
                // selection on that item instead of moving to another bot's item and opening its
                // prompt.
                state.filters.inbox.clear();
                state.drill_origin =
                    Some(DrillOrigin::Activity(state.activity_view.selected.clone()));
                state.active_tab = Tab::Inbox;
                state.inbox_view.selected = Some(item);
                reconcile_selection(state, Surface::Inbox);
                clamp_scroll(state);
                on_overlay_action(state, Action::OpenItem)
            }
            Tab::Routines => {
                // A routine with no last run names no row on the list, so there is nothing to show.
                let run = state
                    .routines
                    .rows
                    .iter()
                    .find(|routine| state.routines_view.selected.as_ref() == Some(&routine.bot_id))
                    .and_then(|routine| routine.last_run.as_ref())
                    .map(|run| run.run_id.clone());
                let Some(run) = run else {
                    return Vec::new();
                };
                // A row filter could hide the run row the drill names, so it is cleared before the
                // selection looks for that row.
                state.filters.activity.clear();
                state.drill_origin =
                    Some(DrillOrigin::Routines(state.routines_view.selected.clone()));
                state.active_tab = Tab::Activity;
                // The first row carrying the run id is the row the run moved to, so the selection
                // follows the run rather than the slot the routine fired from.
                let key = state.activity.rows.iter().find_map(|group| {
                    group
                        .rows
                        .iter()
                        .find(|row| row.run_id.as_deref() == Some(run.as_str()))
                        .map(|row| activity_key(group, row))
                });
                if let Some(key) = key {
                    state.activity_view.selected = Some(key);
                    reconcile_selection(state, Surface::Activity);
                    clamp_scroll(state);
                }
                refresh(state)
            }
            Tab::Inbox | Tab::Chat => Vec::new(),
        },
        Action::DrillBack => {
            let Some(origin) = state.drill_origin.take() else {
                return Vec::new();
            };
            // The row the drill left is selected again where it still stands, and the reconcile
            // moves to its neighbour when a read since has dropped it.
            match origin {
                DrillOrigin::Activity(selected) => {
                    state.active_tab = Tab::Activity;
                    state.activity_view.selected = selected;
                    reconcile_selection(state, Surface::Activity);
                }
                DrillOrigin::Routines(selected) => {
                    state.active_tab = Tab::Routines;
                    state.routines_view.selected = selected;
                    reconcile_selection(state, Surface::Routines);
                }
            }
            clamp_scroll(state);
            refresh(state)
        }
        _ => Vec::new(),
    }
}

/// Keeps the selection when it survives a read, else falls to the nearest row.
pub fn reconcile_selection(state: &mut State, surface: Surface) {
    match surface {
        Surface::Status | Surface::Chat => return,
        Surface::Activity => {
            let keys = activity_keys(state);
            if keys.is_empty() {
                state.activity_view.selected = None;
                state.activity_view.anchor = 0;
                state.activity_view.scroll = 0;
            } else {
                let position = keys
                    .iter()
                    .position(|key| state.activity_view.selected.as_ref() == Some(key));
                match position {
                    Some(index) => state.activity_view.anchor = index,
                    None => {
                        let index = state.activity_view.anchor.min(keys.len() - 1);
                        state.activity_view.selected = Some(keys[index].clone());
                        state.activity_view.anchor = index;
                    }
                }
            }
        }
        Surface::Inbox => {
            let keys = inbox_keys(state);
            if keys.is_empty() {
                state.inbox_view.selected = None;
                state.inbox_view.anchor = 0;
                state.inbox_view.scroll = 0;
            } else {
                let position = keys
                    .iter()
                    .position(|key| state.inbox_view.selected.as_ref() == Some(key));
                match position {
                    Some(index) => state.inbox_view.anchor = index,
                    None => {
                        let index = state.inbox_view.anchor.min(keys.len() - 1);
                        state.inbox_view.selected = Some(keys[index].clone());
                        state.inbox_view.anchor = index;
                    }
                }
            }
        }
        Surface::Routines => {
            let keys = routine_keys(state);
            if keys.is_empty() {
                state.routines_view.selected = None;
                state.routines_view.anchor = 0;
                state.routines_view.scroll = 0;
            } else {
                let position = keys
                    .iter()
                    .position(|key| state.routines_view.selected.as_ref() == Some(key));
                match position {
                    Some(index) => state.routines_view.anchor = index,
                    None => {
                        let index = state.routines_view.anchor.min(keys.len() - 1);
                        state.routines_view.selected = Some(keys[index].clone());
                        state.routines_view.anchor = index;
                    }
                }
            }
        }
    }
    // A detail page with no row left under it closes for good, so a later selection on this tab
    // or another one never reopens a page the operator did not ask for there.
    if !selected_row(state) {
        state.detail = false;
    }
    clamp_scroll(state);
}

/// Moves each scroll so its selected row stays visible.
pub fn clamp_scroll(state: &mut State) {
    // Each list pane decides its own window from the one the state kept, so the number stored here
    // is the first line the pane draws and a later click or key reads the same window.
    let shown = filtered_view(state);
    let area = crate::layout::frame::body_rect(state);
    let look = plain_look();
    state.activity_view.scroll = match state.activity_view.selected {
        None => 0,
        Some(_) => crate::screens::activity::activity_window_start(&shown, &look, area),
    };
    state.inbox_view.scroll = match state.inbox_view.selected {
        None => 0,
        Some(_) => crate::screens::inbox::inbox_window_start(&shown, &look, area),
    };
    state.routines_view.scroll = match state.routines_view.selected {
        None => 0,
        Some(_) => crate::screens::routines::routines_window_start(&shown, &look, area),
    };
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{BotId, ItemId};
    use crate::model::{ActivityGroup, Routine};
    use crate::state::{ActivityKey, PaneView, Payload, Read, Remote};
    use crate::update::reads::on_fetched;
    use crate::update::test_support::*;

    #[test]
    fn selection_is_a_row_key_per_pane() {
        let mut state = State {
            inbox: Remote {
                generation: 1,
                ..Remote::default()
            },
            inbox_view: PaneView {
                selected: Some(ItemId("b".to_string())),
                ..PaneView::default()
            },
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Inbox,
            1,
            inbox_read(vec![item("c"), item("b"), item("a")]),
        );
        assert_eq!(state.inbox_view.selected, Some(ItemId("b".to_string())));

        let key = ActivityKey::Run {
            identity: "hello".to_string(),
            bot_id: "hello".to_string(),
            run_id: "run-1".to_string(),
        };
        let mut state = State {
            activity: Remote {
                generation: 1,
                ..Remote::default()
            },
            activity_view: PaneView {
                selected: Some(key.clone()),
                ..PaneView::default()
            },
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Activity,
            1,
            Ok(Read {
                payload: Payload::Activity(vec![ActivityGroup {
                    id: "needs-you".to_string(),
                    title: "Needs you".to_string(),
                    rows: vec![
                        activity_row("other", "run-2"),
                        activity_row("hello", "run-1"),
                    ],
                }]),
                warning: None,
            }),
        );
        assert_eq!(state.activity_view.selected, Some(key));

        let mut state = State {
            routines: Remote {
                generation: 1,
                ..Remote::default()
            },
            routines_view: PaneView {
                selected: Some(BotId("hello".to_string())),
                ..PaneView::default()
            },
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Routines,
            1,
            Ok(Read {
                payload: Payload::Routines(vec![
                    Routine {
                        bot_id: BotId("other".to_string()),
                        ..Routine::default()
                    },
                    Routine {
                        bot_id: BotId("hello".to_string()),
                        ..Routine::default()
                    },
                ]),
                warning: None,
            }),
        );
        assert_eq!(
            state.routines_view.selected,
            Some(BotId("hello".to_string()))
        );
    }
}
