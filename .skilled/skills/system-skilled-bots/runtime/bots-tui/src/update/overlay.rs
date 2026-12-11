// ───────────────────────────────────────────────────────────────────
// MODULE: Overlay Actions
// ───────────────────────────────────────────────────────────────────

//! The answer panel's actions in the reducer: moving, picking, confirming and pasting.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::ItemId;
use crate::keys::Action;
use crate::layout::overlay::ListLayout;
use crate::model::ItemState;
use crate::text::draft::draft_byte;

use super::readline_edit;
use crate::state::{
    list_rows, AnswerError, AnswerOk, Effect, ListRow, Overlay, OverlayView, Phase, Scope, State,
    GRANT_HOURS,
};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The overlay's own actions, the answer flow.
pub fn on_overlay_action(state: &mut State, action: Action) -> Vec<Effect> {
    match action {
        Action::OpenItem => {
            if state.overlay.is_some() {
                return Vec::new();
            }
            let Some(selected) = state.inbox_view.selected.clone() else {
                return Vec::new();
            };
            let Some(item) = state
                .inbox
                .rows
                .iter()
                .find(|item| item.id == selected)
                .cloned()
            else {
                return Vec::new();
            };
            // The captured id decides the `Phase`, so a refresh that reorders rows cannot retarget the answer.
            let phase = if state.pending_answers.contains(&item.id) {
                Phase::Sending
            } else if item.state != ItemState::Open
                || state.answered.iter().any(|mark| mark.id == item.id)
            {
                Phase::Gone
            } else {
                Phase::Idle
            };
            state.overlay_view = OverlayView::default();
            // A prompt the next-waiting key left with a typed answer opens on that answer.
            let draft = match phase {
                Phase::Idle => state
                    .answer_drafts
                    .iter()
                    .position(|(id, _)| id == &item.id)
                    .map(|at| state.answer_drafts.remove(at).1),
                _ => None,
            };
            let (phase, buffer) = match draft {
                Some(draft) => (Phase::Typing, draft),
                None => (phase, String::new()),
            };
            let caret = buffer.chars().count();
            state.overlay = Some(Overlay {
                item_id: item.id.clone(),
                options: item.options.clone(),
                item,
                phase,
                buffer,
                caret,
                rerun: None,
            });
            Vec::new()
        }
        Action::Close => {
            // The answer in flight still lands, so the pending list is left alone.
            if let Some(open) = state.overlay.take() {
                // A typed answer is kept for its item, so a panel closed by mistake loses no words.
                // A send still out carries its own text, so it keeps no draft.
                if !open.buffer.is_empty() && open.phase != Phase::Sending {
                    stash_answer_draft(state, open.item_id, open.buffer);
                }
            }
            state.overlay_view = OverlayView::default();
            Vec::new()
        }
        _ => {
            let Some(mut overlay) = state.overlay.take() else {
                return Vec::new();
            };
            let id = overlay.item_id.clone();
            let answerable = matches!(overlay.phase, Phase::Idle | Phase::Refused(_))
                && !state.pending_answers.contains(&id);
            // While the confirm line is open the list keys rest, so only Enter and Esc act.
            let listing = answerable && !state.overlay_view.confirm;
            let typing_before = overlay.phase == Phase::Typing;
            let mut answer: Option<(String, Scope)> = None;
            match action {
                Action::Deny if listing => answer = Some(("deny".to_string(), Scope::Deny)),
                Action::ApproveOnce if listing && overlay.options.is_empty() => {
                    // An approval given to a question the operator could not see is not an approval,
                    // so the key sends only while the view holds the last line of the ask.
                    if crate::layout::overlay::ask_shown(state, &overlay) {
                        answer = Some(("approve".to_string(), Scope::Once));
                    }
                }
                Action::Pick(k) if listing => {
                    if let Some(index) = usize::from(k).checked_sub(1) {
                        let layout = crate::layout::overlay::layout(state, &overlay);
                        if row_shown(&layout, index, state.overlay_view.top) {
                            if list_rows(&overlay).get(index) == Some(&ListRow::Grant) {
                                open_grant_confirm(state, &overlay, index);
                            } else {
                                answer = pick_row(&mut overlay, index);
                            }
                        } else if index < layout.rows.len() {
                            // A digit on a row out of view moves the cursor there and sends nothing.
                            state.overlay_view.cursor = Some(index);
                            reveal_row(state, &layout, index);
                        }
                    }
                }
                Action::PickRow if listing => {
                    if let Some(index) = state.overlay_view.cursor {
                        let layout = crate::layout::overlay::layout(state, &overlay);
                        if row_shown(&layout, index, state.overlay_view.top) {
                            if list_rows(&overlay).get(index) == Some(&ListRow::Grant) {
                                open_grant_confirm(state, &overlay, index);
                            } else {
                                answer = pick_row(&mut overlay, index);
                            }
                        } else {
                            // Enter on a row out of view pages toward it and sends nothing.
                            move_toward_shown(state, &layout, index);
                        }
                    }
                }
                Action::GrantConfirm if answerable && state.overlay_view.confirm => {
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    if let Some(range) = layout.confirm {
                        if range_shown(&layout, range, state.overlay_view.top) {
                            state.overlay_view.confirm = false;
                            answer = Some(("approve".to_string(), Scope::Always(GRANT_HOURS)));
                        } else {
                            // Enter on a confirm line out of view pages toward it and sends nothing.
                            move_range_toward_shown(state, &layout, range);
                        }
                    }
                }
                Action::GrantBack if state.overlay_view.confirm => {
                    // Going back writes nothing and leaves the cursor on the row that opened the line.
                    state.overlay_view.confirm = false;
                    if let Some(index) = list_rows(&overlay)
                        .iter()
                        .position(|row| *row == ListRow::Grant)
                    {
                        state.overlay_view.cursor = Some(index);
                        let layout = crate::layout::overlay::layout(state, &overlay);
                        reveal_row(state, &layout, index);
                    }
                }
                Action::MoveDown if listing => {
                    let last = list_rows(&overlay).len().saturating_sub(1);
                    state.overlay_view.cursor = Some(match state.overlay_view.cursor {
                        None => 0,
                        Some(index) => (index + 1).min(last),
                    });
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    if let Some(index) = state.overlay_view.cursor {
                        reveal_row(state, &layout, index);
                    }
                }
                Action::MoveUp if listing => {
                    let last = list_rows(&overlay).len().saturating_sub(1);
                    state.overlay_view.cursor = Some(match state.overlay_view.cursor {
                        None => last,
                        Some(index) => index.saturating_sub(1),
                    });
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    if let Some(index) = state.overlay_view.cursor {
                        reveal_row(state, &layout, index);
                    }
                }
                Action::PageDown => {
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    page_view(state, &layout, true);
                }
                Action::PageUp => {
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    page_view(state, &layout, false);
                }
                Action::EnterText
                    if matches!(overlay.phase, Phase::Idle | Phase::Refused(_))
                        && !state.overlay_view.confirm =>
                {
                    // The buffer is kept, so a refused line comes back to be edited.
                    overlay.phase = Phase::Typing;
                }
                Action::TypeChar(c) if overlay.phase == Phase::Typing => {
                    // The character lands at the caret, so typing into the middle of a line keeps
                    // the tail that follows it.
                    let at = draft_byte(&overlay.buffer, overlay.caret);
                    overlay.buffer.insert(at, c);
                    overlay.caret += 1;
                }
                Action::DeleteChar if overlay.phase == Phase::Typing => {
                    // A caret at the start of the line has nothing before it, so the key leaves the
                    // line and the caret alone.
                    if overlay.caret > 0 {
                        let from = draft_byte(&overlay.buffer, overlay.caret - 1);
                        let to = draft_byte(&overlay.buffer, overlay.caret);
                        overlay.buffer.replace_range(from..to, "");
                        overlay.caret -= 1;
                    }
                }
                Action::CaretLeft if overlay.phase == Phase::Typing => {
                    overlay.caret = overlay.caret.saturating_sub(1);
                }
                Action::CaretRight if overlay.phase == Phase::Typing => {
                    let len = overlay.buffer.chars().count();
                    overlay.caret = overlay.caret.saturating_add(1).min(len);
                }
                Action::CaretHome if overlay.phase == Phase::Typing => overlay.caret = 0,
                Action::CaretEnd if overlay.phase == Phase::Typing => {
                    overlay.caret = overlay.buffer.chars().count();
                }
                Action::WordLeft
                | Action::WordRight
                | Action::DeleteWordBefore
                | Action::DeleteWordAfter
                | Action::DeleteToEnd
                | Action::PutBack
                    if overlay.phase == Phase::Typing =>
                {
                    let killed = &mut state.overlay_view.killed;
                    readline_edit(&mut overlay.buffer, &mut overlay.caret, killed, &action);
                }
                Action::SendText if overlay.phase == Phase::Typing => {
                    if !overlay.buffer.trim().is_empty() && !state.pending_answers.contains(&id) {
                        answer = Some((overlay.buffer.clone(), Scope::Once));
                    }
                }
                _ => {}
            }
            // The typed line is the last content line, so entering text mode brings it into view.
            if overlay.phase == Phase::Typing && !typing_before {
                let layout = crate::layout::overlay::layout(state, &overlay);
                state.overlay_view.top = state
                    .overlay_view
                    .top
                    .max(layout.lines.len().saturating_sub(layout.room));
            }
            let effects = match answer {
                Some((text, scope)) => {
                    overlay.phase = Phase::Sending;
                    state.pending_answers.push(id.clone());
                    vec![Effect::Answer { id, text, scope }]
                }
                None => Vec::new(),
            };
            state.overlay = Some(overlay);
            effects
        }
    }
}

/// Picks one row of the prompt's list: the answer it sends, or the typed line it opens.
pub(super) fn pick_row(overlay: &mut Overlay, index: usize) -> Option<(String, Scope)> {
    let row = *list_rows(overlay).get(index)?;
    match row {
        ListRow::Approve => Some(("approve".to_string(), Scope::Once)),
        // The grant row opens its confirm line in the caller, so a pick here sends nothing.
        ListRow::Grant => None,
        ListRow::Choice(at) => overlay
            .options
            .get(at)
            .cloned()
            .map(|text| (text, Scope::Once)),
        ListRow::Deny => Some(("deny".to_string(), Scope::Deny)),
        ListRow::Type => {
            if matches!(overlay.phase, Phase::Idle | Phase::Refused(_)) {
                // The buffer is kept, so a refused line comes back to be edited.
                overlay.phase = Phase::Typing;
            }
            None
        }
    }
}

/// The last content line the prompt's view can start on and still fill itself.
pub(super) fn max_top(layout: &ListLayout) -> usize {
    layout.lines.len().saturating_sub(layout.room)
}

/// Whether the whole of one list row is in the view.
///
/// A row taller than the view counts as shown once its last line is the view's last line.
pub(super) fn row_shown(layout: &ListLayout, index: usize, top: usize) -> bool {
    layout
        .rows
        .get(index)
        .is_some_and(|&range| range_shown(layout, range, top))
}

/// Whether the whole of one line range is in the view.
///
/// A range taller than the view counts as shown once its last line is the view's last line.
pub(super) fn range_shown(layout: &ListLayout, range: (usize, usize), top: usize) -> bool {
    let (start, end) = range;
    let top = top.min(max_top(layout));
    let room = layout.room;
    if end.saturating_sub(start) > room {
        end == top.saturating_add(room)
    } else {
        start >= top && end <= top.saturating_add(room)
    }
}

/// Moves the view the least it takes to show the whole of one list row.
pub(super) fn reveal_row(state: &mut State, layout: &ListLayout, index: usize) {
    let Some(&(start, end)) = layout.rows.get(index) else {
        return;
    };
    let room = layout.room;
    let top = state.overlay_view.top.min(max_top(layout));
    let next = if end.saturating_sub(start) > room || start < top {
        start
    } else if end > top.saturating_add(room) {
        end.saturating_sub(room)
    } else {
        top
    };
    state.overlay_view.top = next.min(max_top(layout));
}

/// Opens the grant row's confirm line and moves the view the least it takes to show the row and
/// the whole line. Where both do not fit, the confirm line comes into view from its first line.
pub(super) fn open_grant_confirm(state: &mut State, overlay: &Overlay, index: usize) {
    state.overlay_view.confirm = true;
    state.overlay_view.cursor = Some(index);
    let layout = crate::layout::overlay::layout(state, overlay);
    let (Some(&(row_start, _)), Some((start, end))) = (layout.rows.get(index), layout.confirm)
    else {
        return;
    };
    let room = layout.room;
    let top = state.overlay_view.top.min(max_top(&layout));
    let next = if end.saturating_sub(row_start) <= room {
        if row_start < top {
            row_start
        } else if end > top.saturating_add(room) {
            end.saturating_sub(room)
        } else {
            top
        }
    } else {
        start
    };
    state.overlay_view.top = next.min(max_top(&layout));
}

/// Moves the view toward the place where one list row is shown, by no more than a screen.
pub(super) fn move_toward_shown(state: &mut State, layout: &ListLayout, index: usize) {
    if let Some(&range) = layout.rows.get(index) {
        move_range_toward_shown(state, layout, range);
    }
}

/// Moves the view toward the place where one line range is shown, by no more than a screen.
pub(super) fn move_range_toward_shown(
    state: &mut State,
    layout: &ListLayout,
    range: (usize, usize),
) {
    let (start, end) = range;
    let room = layout.room;
    let top = state.overlay_view.top.min(max_top(layout));
    let target = if end.saturating_sub(start) > room || start >= top {
        end.saturating_sub(room)
    } else {
        start
    };
    let next = if target > top {
        top.saturating_add(room).min(target)
    } else {
        top.saturating_sub(room).max(target)
    };
    state.overlay_view.top = next.min(max_top(layout));
}

/// Pages the view by one screen, and drops a cursor whose row the page left behind.
pub(super) fn page_view(state: &mut State, layout: &ListLayout, down: bool) {
    let limit = max_top(layout);
    let top = state.overlay_view.top.min(limit);
    state.overlay_view.top = if down {
        top.saturating_add(layout.room).min(limit)
    } else {
        top.saturating_sub(layout.room)
    };
    let top = state.overlay_view.top;
    let end = top.saturating_add(layout.room);
    if let Some(index) = state.overlay_view.cursor {
        if let Some(&(start, stop)) = layout.rows.get(index) {
            if stop <= top || start >= end {
                state.overlay_view.cursor = None;
            }
        }
    }
}

/// Moves an open overlay to gone when its item is no longer listed.
pub fn reconcile_overlay(state: &mut State) {
    let Some(mut overlay) = state.overlay.take() else {
        return;
    };
    if matches!(
        overlay.phase,
        Phase::Idle | Phase::Typing | Phase::Refused(_)
    ) {
        let listed = state
            .inbox
            .rows
            .iter()
            .any(|item| item.id == overlay.item_id && item.state == ItemState::Open);
        if !listed {
            // The item is kept as it stood, because the gone panel draws it.
            overlay.phase = Phase::Gone;
            state.overlay_view.confirm = false;
        }
    }
    state.overlay = Some(overlay);
}

/// Keeps a typed answer for the item it was written for, so a panel that closed and an answer the
/// CLI refused both leave the words where opening the item again finds them. An earlier draft for
/// the item goes first, because the newest words are the line the operator typed last.
pub(super) fn stash_answer_draft(state: &mut State, id: ItemId, text: String) {
    state.answer_drafts.retain(|(item, _)| item != &id);
    state.answer_drafts.push((id, text));
}

/// Moves a sending overlay on the reply it was waiting for.
pub fn overlay_on_answered(
    state: &mut State,
    id: &ItemId,
    outcome: &Result<AnswerOk, AnswerError>,
) {
    let Some(mut overlay) = state.overlay.take() else {
        return;
    };
    if &overlay.item_id != id || overlay.phase != Phase::Sending {
        state.overlay = Some(overlay);
        return;
    }
    match outcome {
        Ok(_) => {
            // A landed answer closes the overlay, so the row draws the outcome word instead. A
            // prompt the next-waiting key opened moves on to the next waiting item.
            if state.overlay_view.advance {
                state.overlay_view = OverlayView::default();
                let _ = super::lists::open_waiting_after(state, Some(id));
            }
            return;
        }
        Err(error) => {
            // The command outlives the phase, because a write that may have landed is worth
            // re-running even once the item it answered has left the list.
            overlay.rerun = error.rerun.clone();
            let gone_class = matches!(
                error.refusal.as_deref(),
                Some("item-unknown") | Some("item-expired") | Some("item-answered-differently")
            );
            if gone_class {
                overlay.phase = Phase::Gone;
            } else {
                let listed = state
                    .inbox
                    .rows
                    .iter()
                    .any(|item| item.id == overlay.item_id && item.state == ItemState::Open);
                overlay.phase = if listed {
                    Phase::Refused(error.line.clone())
                } else {
                    Phase::Gone
                };
            }
        }
    }
    state.overlay = Some(overlay);
}

/// Inserts a pasted text at the typed line's caret, and does nothing anywhere else.
pub(super) fn overlay_on_paste(state: &mut State, text: &str) {
    let Some(overlay) = state.overlay.as_mut() else {
        return;
    };
    if overlay.phase != Phase::Typing {
        return;
    }
    // The paste lands where the caret is, and each line break becomes one space.
    let pasted: String = text
        .chars()
        .map(|c| match c {
            '\r' | '\n' => ' ',
            other => other,
        })
        .collect();
    let at = draft_byte(&overlay.buffer, overlay.caret);
    overlay.buffer.insert_str(at, &pasted);
    overlay.caret += pasted.chars().count();
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod on_overlay_action {
    use super::super::apply;
    use super::*;
    use crate::ids::{EpochMs, Surface, Tab};
    use crate::keys::Key;
    use crate::model::InboxItem;
    use crate::state::{
        cond, list_rows, row_label, utc, AnsweredRow, FailKind, Msg, Outcome, Payload, Read, Size,
        Source, StatusLine,
    };
    use crate::update::test_support::overlay;
    use crate::update::update;

    /// A state at a size the screen draws, so keys resolve against the overlay and not the too-small context.
    fn state_on_inbox() -> State {
        State {
            size: Size { cols: 80, rows: 24 },
            active_tab: Tab::Inbox,
            ..State::default()
        }
    }

    /// One inbox item with the fields the answer flow reads.
    fn item(id: &str, state: ItemState, options: &[&str]) -> InboxItem {
        InboxItem {
            id: ItemId(id.to_string()),
            bot_id: "hello".to_string(),
            question: "Ship it?".to_string(),
            state,
            options: options.iter().map(|option| option.to_string()).collect(),
            ..InboxItem::default()
        }
    }

    /// A state on the inbox with one item listed and an overlay open on it.
    fn state_with(phase: Phase, rows: Vec<InboxItem>) -> State {
        let mut state = state_on_inbox();
        state.inbox.generation = 1;
        state.inbox.rows = rows;
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        if phase == Phase::Sending {
            state.pending_answers.push(ItemId("i1".to_string()));
        }
        state.overlay = Some(Overlay {
            item_id: ItemId("i1".to_string()),
            options: Vec::new(),
            item: item("i1", ItemState::Open, &[]),
            phase,
            buffer: String::new(),
            caret: 0,
            rerun: None,
        });
        state
    }

    /// One inbox read's reply at this generation.
    fn fetched(generation: u64, rows: Vec<InboxItem>) -> Msg {
        Msg::Fetched {
            surface: Surface::Inbox,
            generation,
            outcome: Ok(Read {
                payload: Payload::Inbox(rows),
                warning: None,
            }),
        }
    }

    /// One answer's reply for this item.
    fn answered(id: &str, outcome: Result<AnswerOk, AnswerError>) -> Msg {
        Msg::Answered {
            id: ItemId(id.to_string()),
            text: "approve".to_string(),
            scope: Scope::Once,
            outcome,
        }
    }

    /// The one effect an answer key returns for the overlay's item.
    fn answer(text: &str, scope: Scope) -> Vec<Effect> {
        vec![Effect::Answer {
            id: ItemId("i1".to_string()),
            text: text.to_string(),
            scope,
        }]
    }

    /// The `Phase` the overlay is in, absent when it is closed.
    fn phase_of(state: &State) -> Option<Phase> {
        state.overlay.as_ref().map(|open| open.phase.clone())
    }

    /// The typed line the overlay holds, empty when it is closed.
    fn buffer_of(state: &State) -> &str {
        state
            .overlay
            .as_ref()
            .map(|open| open.buffer.as_str())
            .unwrap_or("")
    }

    /// The first press sends one answer and every later answer key is a no-op until the reply lands.
    #[test]
    fn overlay_locks_after_first_press() {
        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty());
        assert_eq!(phase_of(&state), Some(Phase::Idle));

        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(effects, answer("approve", Scope::Once));
        assert_eq!(phase_of(&state), Some(Phase::Sending));
        assert_eq!(state.pending_answers, vec![ItemId("i1".to_string())]);

        for key in [
            Key::Char('y'),
            Key::Char('n'),
            Key::Char('t'),
            Key::Enter,
            Key::Char('1'),
            Key::Backspace,
        ] {
            let effects = update(&mut state, Msg::Key(key));
            assert!(effects.is_empty(), "{key:?} produced {effects:?}");
            assert_eq!(
                state.pending_answers,
                vec![ItemId("i1".to_string())],
                "{key:?} changed the pending list"
            );
        }
    }

    /// Every key the overlay binds, from each `Phase` it can start in, with where it lands.
    #[test]
    fn overlay_transition_table() {
        type Case = (
            Phase,
            &'static [&'static str],
            &'static str,
            Key,
            Option<Phase>,
            &'static str,
            Vec<Effect>,
        );
        let refused = || Phase::Refused("bots: answer-not-approver".to_string());
        let cases: Vec<Case> = vec![
            // Idle, the decision shape.
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('t'),
                Some(Phase::Typing),
                "",
                Vec::new(),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('n'),
                Some(Phase::Sending),
                "",
                answer("deny", Scope::Deny),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('y'),
                Some(Phase::Sending),
                "",
                answer("approve", Scope::Once),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('1'),
                Some(Phase::Sending),
                "",
                answer("approve", Scope::Once),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('2'),
                Some(Phase::Sending),
                "",
                answer("deny", Scope::Deny),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('3'),
                Some(Phase::Typing),
                "",
                Vec::new(),
            ),
            (Phase::Idle, &[], "", Key::Esc, None, "", Vec::new()),
            (Phase::Idle, &[], "", Key::Ctrl('c'), None, "", Vec::new()),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('x'),
                Some(Phase::Idle),
                "",
                Vec::new(),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Ctrl('d'),
                Some(Phase::Idle),
                "",
                Vec::new(),
            ),
            // Idle, the choice shape.
            (
                Phase::Idle,
                &["email", "chat"],
                "",
                Key::Char('2'),
                Some(Phase::Sending),
                "",
                answer("chat", Scope::Once),
            ),
            (
                Phase::Idle,
                &["email", "chat"],
                "",
                Key::Char('3'),
                Some(Phase::Sending),
                "",
                answer("deny", Scope::Deny),
            ),
            (
                Phase::Idle,
                &["email", "chat"],
                "",
                Key::Char('y'),
                Some(Phase::Idle),
                "",
                Vec::new(),
            ),
            (
                Phase::Idle,
                &["email", "chat"],
                "",
                Key::Char('t'),
                Some(Phase::Typing),
                "",
                Vec::new(),
            ),
            // Typing.
            (
                Phase::Typing,
                &[],
                "hol",
                Key::Char('d'),
                Some(Phase::Typing),
                "hold",
                Vec::new(),
            ),
            (
                Phase::Typing,
                &[],
                "hol",
                Key::Char('y'),
                Some(Phase::Typing),
                "holy",
                Vec::new(),
            ),
            (
                Phase::Typing,
                &[],
                "hold",
                Key::Backspace,
                Some(Phase::Typing),
                "hol",
                Vec::new(),
            ),
            (
                Phase::Typing,
                &[],
                "hold",
                Key::Enter,
                Some(Phase::Sending),
                "hold",
                answer("hold", Scope::Once),
            ),
            (
                Phase::Typing,
                &[],
                "   ",
                Key::Enter,
                Some(Phase::Typing),
                "   ",
                Vec::new(),
            ),
            (Phase::Typing, &[], "", Key::Esc, None, "", Vec::new()),
            // Sending.
            (
                Phase::Sending,
                &[],
                "",
                Key::Char('y'),
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (
                Phase::Sending,
                &[],
                "",
                Key::Char('n'),
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (
                Phase::Sending,
                &[],
                "",
                Key::Char('t'),
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (
                Phase::Sending,
                &[],
                "",
                Key::Enter,
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (
                Phase::Sending,
                &[],
                "",
                Key::Char('1'),
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (Phase::Sending, &[], "", Key::Esc, None, "", Vec::new()),
            // Refused.
            (
                refused(),
                &[],
                "",
                Key::Char('y'),
                Some(Phase::Sending),
                "",
                answer("approve", Scope::Once),
            ),
            (
                refused(),
                &[],
                "",
                Key::Char('n'),
                Some(Phase::Sending),
                "",
                answer("deny", Scope::Deny),
            ),
            (
                refused(),
                &[],
                "hold",
                Key::Char('t'),
                Some(Phase::Typing),
                "hold",
                Vec::new(),
            ),
            (refused(), &[], "", Key::Esc, None, "", Vec::new()),
            // Gone.
            (
                Phase::Gone,
                &[],
                "",
                Key::Char('y'),
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (
                Phase::Gone,
                &[],
                "",
                Key::Char('n'),
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (
                Phase::Gone,
                &[],
                "",
                Key::Char('t'),
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (
                Phase::Gone,
                &[],
                "",
                Key::Enter,
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (
                Phase::Gone,
                &[],
                "",
                Key::Char('1'),
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (Phase::Gone, &[], "", Key::Esc, None, "", Vec::new()),
            (Phase::Gone, &[], "", Key::Ctrl('c'), None, "", Vec::new()),
        ];

        for (phase, options, buffer, key, expected_phase, expected_buffer, expected_effects) in
            cases
        {
            let mut state = state_on_inbox();
            state.inbox.rows = vec![item("i1", ItemState::Open, options)];
            state.inbox_view.selected = Some(ItemId("i1".to_string()));
            if phase == Phase::Sending {
                state.pending_answers.push(ItemId("i1".to_string()));
            }
            state.overlay = Some(Overlay {
                item_id: ItemId("i1".to_string()),
                options: options.iter().map(|option| option.to_string()).collect(),
                item: item("i1", ItemState::Open, options),
                phase: phase.clone(),
                buffer: buffer.to_string(),
                caret: buffer.chars().count(),
                rerun: None,
            });

            let effects = update(&mut state, Msg::Key(key));
            let label = format!("{phase:?} {key:?}");
            assert_eq!(phase_of(&state), expected_phase, "phase after {label}");
            assert_eq!(buffer_of(&state), expected_buffer, "buffer after {label}");
            assert_eq!(effects, expected_effects, "effects after {label}");
        }

        // The first exit press draws the hint, and the second one leaves the screen.
        let mut state = state_with(Phase::Idle, vec![item("i1", ItemState::Open, &[])]);
        update(&mut state, Msg::Key(Key::Ctrl('d')));
        let effects = update(&mut state, Msg::Key(Key::Ctrl('d')));
        assert_eq!(effects, vec![Effect::Quit { code: 0 }]);
    }

    /// Closing the overlay leaves the answer in flight, and its reply still lands on the status row.
    #[test]
    fn close_while_sending_keeps_the_answer() {
        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        update(&mut state, Msg::Key(Key::Enter));
        update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(state.pending_answers, vec![ItemId("i1".to_string())]);

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(state.pending_answers, vec![ItemId("i1".to_string())]);

        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Sending));

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());

        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("i1".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: Some("answer-not-approver".to_string()),
                    rerun: None,
                    line: "bots: answer-not-approver".to_string(),
                }),
            },
        );
        assert!(effects.is_empty());
        assert!(state.pending_answers.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::Answer,
                text: "bots: answer-not-approver".to_string(),
            })
        );

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        update(&mut state, Msg::Key(Key::Enter));
        update(&mut state, Msg::Key(Key::Char('y')));
        let effects = update(&mut state, Msg::Key(Key::Ctrl('c')));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(state.pending_answers, vec![ItemId("i1".to_string())]);

        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("i1".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert!(effects.is_empty());
        assert!(state.pending_answers.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].id, ItemId("i1".to_string()));
        assert_eq!(state.answered[0].outcome, Outcome::Approved);
    }

    /// Esc on a typed answer keeps it for its item, so reopening the prompt shows the words again,
    /// while an empty prompt leaves no draft behind for a reopen to restore.
    #[test]
    fn close_keeps_a_typed_answer_for_the_reopen() {
        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        update(&mut state, Msg::Key(Key::Enter));
        update(&mut state, Msg::Key(Key::Char('t')));
        for c in "later".chars() {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        assert_eq!(buffer_of(&state), "later");

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(
            state.answer_drafts,
            vec![(ItemId("i1".to_string()), "later".to_string())]
        );

        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Typing));
        assert_eq!(buffer_of(&state), "later");

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty());
        assert!(state.answer_drafts.is_empty());
    }

    /// A refused answer whose panel was already closed goes back to its item, so a refusal that
    /// lands after Esc keeps the typed words. An approval and one of the item's own options are
    /// keys rather than typed text, so neither leaves a draft.
    #[test]
    fn refusal_after_close_keeps_the_typed_answer_for_the_reopen() {
        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        update(&mut state, Msg::Key(Key::Enter));
        update(&mut state, Msg::Key(Key::Char('t')));
        for c in "later".chars() {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        let answered = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(answered, answer("later", Scope::Once));
        assert_eq!(phase_of(&state), Some(Phase::Sending));

        // The send is still out, so the panel leaves with the answer it is waiting for and no
        // draft, because the text it carried is already on its way.
        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
        assert!(state.answer_drafts.is_empty());

        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("i1".to_string()),
                text: "later".to_string(),
                scope: Scope::Once,
                outcome: Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: Some("answer-not-approver".to_string()),
                    rerun: None,
                    line: "bots: answer-not-approver".to_string(),
                }),
            },
        );
        assert!(effects.is_empty());
        assert_eq!(
            state.answer_drafts,
            vec![(ItemId("i1".to_string()), "later".to_string())]
        );

        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Typing));
        assert_eq!(buffer_of(&state), "later");

        for text in ["approve", "ship it"] {
            let mut state = state_on_inbox();
            state.inbox.rows = vec![item("i1", ItemState::Open, &["ship it", "hold"])];
            state.inbox_view.selected = Some(ItemId("i1".to_string()));

            update(&mut state, Msg::Key(Key::Enter));
            update(&mut state, Msg::Key(Key::Esc));
            let effects = update(
                &mut state,
                Msg::Answered {
                    id: ItemId("i1".to_string()),
                    text: text.to_string(),
                    scope: Scope::Once,
                    outcome: Err(AnswerError {
                        kind: FailKind::Exit(4),
                        refusal: None,
                        rerun: None,
                        line: "bots: answer-not-approver".to_string(),
                    }),
                },
            );
            assert!(effects.is_empty());
            assert!(state.answer_drafts.is_empty(), "{text} left a draft");
        }
    }

    /// A landed answer issues no read of its own, so the outcome word stays until the next poll.
    #[test]
    fn outcome_word_stays_until_the_next_poll() {
        let mut state = state_on_inbox();
        state.now = 1_000;
        state.next_poll_at = 6_000;
        state.inbox.generation = 1;
        state.inbox.in_flight = false;
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        update(&mut state, Msg::Key(Key::Enter));
        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(effects, answer("approve", Scope::Once));
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::Fetch { .. })));
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::FetchRefresh { .. })));

        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("i1".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].outcome, Outcome::Approved);

        let effects = update(&mut state, Msg::Tick { now: 2_000 });
        assert!(effects.is_empty());
        assert_eq!(state.answered.len(), 1);

        update(
            &mut state,
            fetched(1, vec![item("i1", ItemState::Open, &[])]),
        );
        assert_eq!(state.answered.len(), 1);

        let effects = update(&mut state, Msg::Tick { now: 6_000 });
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 2),
                    (Surface::Activity, 1),
                    (Surface::Status, 1)
                ],
            }]
        );

        update(&mut state, fetched(2, Vec::new()));
        assert!(state.answered.is_empty());
    }

    /// A refresh that drops the item moves the overlay on, and a reply moves it by the refusal it carries.
    #[test]
    fn overlay_moves_on_refresh_and_reply() {
        for phase in [
            Phase::Idle,
            Phase::Typing,
            Phase::Refused("bots: answer-not-approver".to_string()),
        ] {
            let mut state = state_with(phase.clone(), vec![item("i1", ItemState::Open, &[])]);
            update(&mut state, fetched(1, Vec::new()));
            assert_eq!(
                phase_of(&state),
                Some(Phase::Gone),
                "dropped from {phase:?}"
            );

            let mut state = state_with(phase.clone(), vec![item("i1", ItemState::Open, &[])]);
            update(
                &mut state,
                fetched(1, vec![item("i1", ItemState::Expired, &[])]),
            );
            assert_eq!(
                phase_of(&state),
                Some(Phase::Gone),
                "expired from {phase:?}"
            );
        }

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(&mut state, fetched(1, Vec::new()));
        assert_eq!(phase_of(&state), Some(Phase::Sending));

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(
            &mut state,
            answered(
                "i1",
                Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: Some("item-answered-differently".to_string()),
                    rerun: None,
                    line: "bots: item-answered-differently".to_string(),
                }),
            ),
        );
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(
            &mut state,
            answered(
                "i1",
                Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: Some("item-busy".to_string()),
                    rerun: None,
                    line: "bots: item-busy".to_string(),
                }),
            ),
        );
        assert_eq!(
            phase_of(&state),
            Some(Phase::Refused("bots: item-busy".to_string()))
        );

        let mut state = state_with(Phase::Sending, Vec::new());
        update(
            &mut state,
            answered(
                "i1",
                Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: Some("item-busy".to_string()),
                    rerun: None,
                    line: "bots: item-busy".to_string(),
                }),
            ),
        );
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(
            &mut state,
            answered(
                "i1",
                Err(AnswerError {
                    kind: FailKind::Timeout,
                    refusal: None,
                    rerun: None,
                    line: "bots-ui: answer timed out after 30s, it may have landed".to_string(),
                }),
            ),
        );
        assert_eq!(
            phase_of(&state),
            Some(Phase::Refused(
                "bots-ui: answer timed out after 30s, it may have landed".to_string()
            ))
        );

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(
            &mut state,
            answered("other", Ok(AnswerOk { warning: None })),
        );
        assert_eq!(phase_of(&state), Some(Phase::Sending));
    }

    /// A paste adds text to a typed line and never answers, opens a row or leaves the overlay alone.
    #[test]
    fn paste_appends_only_while_typing() {
        let mut state = state_with(Phase::Typing, vec![item("i1", ItemState::Open, &[])]);
        let open = state.overlay.as_mut().expect("the overlay is open");
        open.buffer = "a".to_string();
        open.caret = open.buffer.chars().count();
        let effects = update(&mut state, Msg::Paste("y\nz\r".to_string()));
        assert!(effects.is_empty());
        assert_eq!(buffer_of(&state), "ay z ");

        let mut state = state_with(Phase::Idle, vec![item("i1", ItemState::Open, &[])]);
        let effects = update(&mut state, Msg::Paste("y\nz\r".to_string()));
        assert!(effects.is_empty());
        assert_eq!(phase_of(&state), Some(Phase::Idle));
        assert_eq!(buffer_of(&state), "");

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        let effects = update(&mut state, Msg::Paste("y\n".to_string()));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
    }

    /// Opening an item reads its state, its answered mark and the answers already out.
    #[test]
    fn open_item_picks_its_phase() {
        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Expired, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        state.answered.push(AnsweredRow {
            id: ItemId("i1".to_string()),
            outcome: Outcome::Approved,
            inbox_generation: 0,
        });
        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        state.pending_answers.push(ItemId("i1".to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Sending));

        let mut state = state_on_inbox();
        let listed = item("i1", ItemState::Open, &["email", "chat"]);
        state.inbox.rows = vec![listed.clone()];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(overlay.phase, Phase::Idle);
        assert_eq!(
            overlay.options,
            vec!["email".to_string(), "chat".to_string()]
        );
        assert_eq!(overlay.item, listed);

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        update(&mut state, Msg::Key(Key::Enter));
        assert!(state.overlay.is_none());
    }

    /// The clock every grant test reads, so the grant row names a fixed end.
    const GRANT_NOW: i64 = 1_795_641_244_000;

    /// The id the grant item carries, so a test can open it by name.
    const GRANT_ID: &str = "20261125T211204Z-7c1e9a40";

    /// The decision item that carries a grant, the one shape the grant row is offered on.
    fn grant_item() -> InboxItem {
        InboxItem {
            id: ItemId(GRANT_ID.to_string()),
            bot_id: "hello".to_string(),
            question: "Ship the release?".to_string(),
            state: ItemState::Open,
            grants: Some(crate::model::Grant {
                kind: "send".to_string(),
                rung: "kind".to_string(),
            }),
            ..InboxItem::default()
        }
    }

    /// A state at the given size with the grant item listed and opened, so keys resolve against the overlay.
    fn grant_state(cols: u16, rows: u16) -> State {
        let mut state = State {
            size: Size { cols, rows },
            now: GRANT_NOW,
            active_tab: Tab::Inbox,
            ..State::default()
        };
        state.inbox.rows = vec![grant_item()];
        state.inbox_view.selected = Some(ItemId(GRANT_ID.to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        state
    }

    /// A decision item that carries a grant lists the grant as row two, and no other shape does.
    /// An item the runtime raised itself carries a kind, so it lists no grant row.
    #[test]
    fn ui_30_a_decision_item_with_a_grant_lists_the_grant_as_row_two() {
        let state = grant_state(80, 24);
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            list_rows(overlay),
            vec![
                ListRow::Approve,
                ListRow::Grant,
                ListRow::Deny,
                ListRow::Type
            ]
        );
        assert_eq!(
            row_label(
                overlay,
                ListRow::Grant,
                &overlay.item.bot_id,
                GRANT_NOW,
                utc
            ),
            "Approve and stop asking for send from hello until 22:14"
        );

        let mut bare = overlay.clone();
        bare.item.grants = None;
        assert_eq!(
            list_rows(&bare),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );

        let mut other = overlay.clone();
        let grant = other
            .item
            .grants
            .as_mut()
            .expect("the item carries a grant");
        grant.kind = "other".to_string();
        assert_eq!(
            list_rows(&other),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );

        let mut choice = overlay.clone();
        choice.options = vec!["email".to_string(), "chat".to_string()];
        assert_eq!(
            list_rows(&choice),
            vec![
                ListRow::Choice(0),
                ListRow::Choice(1),
                ListRow::Deny,
                ListRow::Type
            ]
        );

        let mut typing = overlay.clone();
        typing.phase = Phase::Typing;
        assert_eq!(
            list_rows(&typing),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );

        let mut failure = overlay.clone();
        failure.item.kind = Some("failure-notice".to_string());
        assert_eq!(
            list_rows(&failure),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );

        let mut proposal = overlay.clone();
        proposal.item.kind = Some("memory-proposal".to_string());
        assert_eq!(
            list_rows(&proposal),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );
    }

    /// The grant row and its confirming question name the end of the standing grant in the zone
    /// the state reads, with the hour and the minute and no zone word, so the operator meets the
    /// time their own clock will show.
    #[test]
    fn ui_30_the_grant_expiry_reads_as_a_local_time() {
        fn plus_hour(_: EpochMs) -> i64 {
            3_600
        }
        let mut state = grant_state(80, 24);
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            row_label(
                overlay,
                ListRow::Grant,
                &overlay.item.bot_id,
                GRANT_NOW,
                utc
            ),
            "Approve and stop asking for send from hello until 22:14"
        );
        assert_eq!(
            row_label(
                overlay,
                ListRow::Grant,
                &overlay.item.bot_id,
                GRANT_NOW,
                plus_hour
            ),
            "Approve and stop asking for send from hello until 23:14"
        );

        state.overlay_view.confirm = true;
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            crate::layout::overlay::grant_confirm_text(&state, overlay),
            Some("Approve this and stop asking for send from hello until 22:14?".to_string())
        );
        state.local_offset = plus_hour;
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            crate::layout::overlay::grant_confirm_text(&state, overlay),
            Some("Approve this and stop asking for send from hello until 23:14?".to_string())
        );
    }

    /// A decision item with a grant, whose question wraps over two lines of the smallest panel, so
    /// its four replies fill the view and the ask can sit outside it.
    fn wrapped_ask_item() -> InboxItem {
        InboxItem {
            id: ItemId(GRANT_ID.to_string()),
            bot_id: "hello".to_string(),
            question: "Ship it before the freeze?".to_string(),
            state: ItemState::Open,
            grants: Some(crate::model::Grant {
                kind: "send".to_string(),
                rung: "kind".to_string(),
            }),
            ..InboxItem::default()
        }
    }

    /// A state at the smallest frame with the wrapping question listed, opened and scrolled to the
    /// bottom of the panel, which leaves the ask above the view.
    fn ask_scrolled_state() -> State {
        let mut state = State {
            size: Size { cols: 24, rows: 8 },
            now: GRANT_NOW,
            active_tab: Tab::Inbox,
            ..State::default()
        };
        state.inbox.rows = vec![wrapped_ask_item()];
        state.inbox_view.selected = Some(ItemId(GRANT_ID.to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        for _ in 0..3 {
            update(&mut state, Msg::Key(Key::PageDown));
        }
        state
    }

    /// The `y` key approves only while the last line of the ask is in the view, and the status
    /// names the line the operator has to read before the key will act.
    #[test]
    fn ui_30_y_sends_only_while_the_last_line_of_the_ask_is_shown() {
        let mut state = ask_scrolled_state();

        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(phase_of(&state), Some(Phase::Idle));
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            crate::layout::overlay::status_text(&state, overlay),
            Some("read the ask first".to_string())
        );

        // Paging back to the top brings the last line of the ask into the view, and the same key
        // then sends the answer it names.
        for _ in 0..3 {
            let effects = update(&mut state, Msg::Key(Key::PageUp));
            assert!(effects.is_empty(), "{effects:?}");
        }
        assert_eq!(state.overlay_view.top, 0);
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(crate::layout::overlay::status_text(&state, overlay), None);

        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(
            effects,
            vec![Effect::Answer {
                id: ItemId(GRANT_ID.to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
            }]
        );
    }

    /// A digit or Enter on the grant row opens its confirm line and sends nothing.
    #[test]
    fn ui_30_picking_the_grant_row_opens_the_confirm_line_and_sends_nothing() {
        let mut state = grant_state(80, 24);

        let effects = update(&mut state, Msg::Key(Key::Char('2')));
        assert!(effects.is_empty(), "{effects:?}");
        assert!(state.overlay_view.confirm);
        assert_eq!(state.overlay_view.cursor, Some(1));
        assert_eq!(phase_of(&state), Some(Phase::Idle));
        assert!(cond(&state).confirming);

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(
            effects,
            vec![Effect::Answer {
                id: ItemId(GRANT_ID.to_string()),
                text: "approve".to_string(),
                scope: Scope::Always(1),
            }]
        );
        assert_eq!(phase_of(&state), Some(Phase::Sending));
        assert!(!state.overlay_view.confirm);

        let mut state = grant_state(80, 24);
        update(&mut state, Msg::Key(Key::Down));
        update(&mut state, Msg::Key(Key::Down));
        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty(), "{effects:?}");
        assert!(state.overlay_view.confirm);
        assert_eq!(state.overlay_view.cursor, Some(1));
    }

    /// Esc on the confirm line goes back to the list with the cursor on the grant row.
    #[test]
    fn ui_30_esc_on_the_confirm_line_goes_back_to_the_grant_row() {
        let mut state = grant_state(80, 24);
        update(&mut state, Msg::Key(Key::Char('2')));
        assert!(state.overlay_view.confirm);

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(phase_of(&state), Some(Phase::Idle));
        assert!(!state.overlay_view.confirm);
        assert_eq!(state.overlay_view.cursor, Some(1));

        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(
            effects,
            vec![Effect::Answer {
                id: ItemId(GRANT_ID.to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
            }]
        );
    }

    /// Enter sends only while the confirm line is in the view, and pages toward it otherwise.
    #[test]
    fn ui_30_enter_sends_only_while_the_confirm_line_is_shown() {
        // A body of seven rows is shorter than the grant, its question and the notice it ends on,
        // so the panel pages and the confirm line can stand outside the view.
        let mut state = grant_state(80, 9);

        let effects = update(&mut state, Msg::Key(Key::Char('2')));
        assert!(effects.is_empty(), "{effects:?}");
        assert!(
            state.overlay_view.confirm,
            "the digit opens the confirm line"
        );
        assert_eq!(state.overlay_view.cursor, Some(1));

        // Paging up leaves the whole question above the view, so the line waits on a page back.
        let effects = update(&mut state, Msg::Key(Key::PageUp));
        assert!(effects.is_empty(), "{effects:?}");

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty(), "{effects:?}");
        assert!(state.overlay_view.confirm);

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(
            effects,
            vec![Effect::Answer {
                id: ItemId(GRANT_ID.to_string()),
                text: "approve".to_string(),
                scope: Scope::Always(1),
            }]
        );
    }

    /// The standing grant needs its confirm line first, so the confirm key on its own grants nothing.
    #[test]
    fn grant_key_without_the_confirm_step_grants_nothing() {
        let mut state = grant_state(80, 24);
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert!(
            list_rows(overlay).contains(&ListRow::Grant),
            "the item offers a grant row"
        );
        assert!(!state.overlay_view.confirm, "no confirm line is open");

        let effects = apply(&mut state, Action::GrantConfirm);
        assert!(
            !effects.iter().any(|effect| matches!(
                effect,
                Effect::Answer {
                    scope: Scope::Always(_),
                    ..
                }
            )),
            "a grant fired without its confirm line: {effects:?}"
        );
        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(phase_of(&state), Some(Phase::Idle));
        assert!(!state.overlay_view.confirm);
        assert!(state.pending_answers.is_empty());
        assert!(!cond(&state).confirming);
    }

    /// A gone item closes the confirm line, so no key sends the grant it named.
    #[test]
    fn ui_30_a_gone_item_closes_the_confirm_line() {
        let mut state = grant_state(80, 24);
        update(&mut state, Msg::Key(Key::Char('2')));
        assert!(state.overlay_view.confirm);

        state.inbox.rows = Vec::new();
        reconcile_overlay(&mut state);

        assert_eq!(phase_of(&state), Some(Phase::Gone));
        assert!(!state.overlay_view.confirm);
        assert!(!cond(&state).confirming);
    }

    #[test]
    fn esc_produces_no_answer_effect() {
        let mut state = State::default();
        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::Answer { .. })));

        let mut state = State {
            overlay: Some(overlay(Phase::Idle)),
            ..State::default()
        };
        let effects = apply(&mut state, Action::Close);
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::Answer { .. })));
    }
}
