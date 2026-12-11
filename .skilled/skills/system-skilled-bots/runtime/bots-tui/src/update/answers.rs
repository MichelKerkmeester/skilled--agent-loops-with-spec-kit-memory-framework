// ───────────────────────────────────────────────────────────────────
// MODULE: Answer Replies
// ───────────────────────────────────────────────────────────────────

//! Answers and operator verbs in the reducer: what is sent and what comes back.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{BotId, ItemId};

use super::overlay::overlay_on_answered;
use super::reads::refresh;
use crate::state::{
    AnswerError, AnswerOk, AnsweredRow, Effect, Outcome, Scope, Source, State, StatusLine, Verb,
};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Stores one write's reply and marks the answered row.
pub fn on_answered(
    state: &mut State,
    id: ItemId,
    text: String,
    scope: Scope,
    outcome: Result<AnswerOk, AnswerError>,
) {
    state.pending_answers.retain(|pending| pending != &id);
    match &outcome {
        Ok(ok) => {
            match &ok.warning {
                Some(warning) => {
                    state.last_error = Some(StatusLine {
                        source: Source::Answer,
                        text: warning.clone(),
                    });
                }
                None => {
                    if matches!(&state.last_error, Some(line) if line.source == Source::Answer) {
                        state.last_error = None;
                    }
                }
            }
            let word = match scope {
                Scope::Deny => Outcome::Denied,
                Scope::Always(_) => Outcome::Approved,
                Scope::Once if text == "approve" => Outcome::Approved,
                Scope::Once => Outcome::Answered,
            };
            state.answered.push(AnsweredRow {
                id: id.clone(),
                outcome: word,
                inbox_generation: state.inbox.generation,
            });
        }
        Err(error) => {
            // A typed answer the panel no longer holds goes back to its item's draft, so an answer
            // pressed after Esc keeps its words. An approval and one of the item's own options are
            // keys rather than typed text, so neither is kept.
            let typed = scope == Scope::Once
                && text != "approve"
                && state.overlay.as_ref().is_none_or(|open| open.item_id != id)
                && !state
                    .inbox
                    .rows
                    .iter()
                    .any(|row| row.id == id && row.options.contains(&text));
            if typed {
                super::overlay::stash_answer_draft(state, id.clone(), text.clone());
            }
            state.last_error = Some(StatusLine {
                source: Source::Answer,
                text: error.line.clone(),
            });
        }
    }
    overlay_on_answered(state, &id, &outcome);
}

/// Sends one operator verb on one bot and marks it pending, so its reply can be matched to it.
pub fn send_verb(state: &mut State, verb: Verb, bot: BotId) -> Vec<Effect> {
    state.pending_verbs.push((verb, bot.clone()));
    vec![Effect::Verb { verb, bot }]
}

/// Takes one operator verb's reply: a refusal takes the status row and a landed verb reads again.
pub fn on_verb_sent(
    state: &mut State,
    verb: Verb,
    bot: BotId,
    outcome: Result<AnswerOk, AnswerError>,
) -> Vec<Effect> {
    // One reply takes one pending entry, so two verbs on the same bot keep their own places.
    if let Some(index) = state
        .pending_verbs
        .iter()
        .position(|pending| pending.0 == verb && pending.1 == bot)
    {
        state.pending_verbs.remove(index);
    }
    match outcome {
        Err(error) => {
            state.last_error = Some(StatusLine {
                source: Source::Verb,
                text: error.line,
            });
            Vec::new()
        }
        Ok(ok) => {
            if matches!(&state.last_error, Some(line) if line.source == Source::Verb) {
                state.last_error = None;
            }
            if let Some(warning) = ok.warning {
                state.last_error = Some(StatusLine {
                    source: Source::Verb,
                    text: warning,
                });
            }
            refresh(state)
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::super::test_support::*;
    use super::*;
    use crate::ids::Surface;
    use crate::state::{Msg, Remote};
    use crate::update::reads::on_fetched;
    use crate::update::update;

    #[test]
    fn answered_issues_no_fetch() {
        let mut state = State::default();
        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("x".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert!(effects.is_empty());
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].id, ItemId("x".to_string()));
        assert_eq!(state.answered[0].outcome, Outcome::Approved);

        let mut state = State::default();
        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("y".to_string()),
                text: "deny".to_string(),
                scope: Scope::Deny,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert!(effects.is_empty());
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].outcome, Outcome::Denied);
    }

    #[test]
    fn outcome_word_survives_an_older_read() {
        let mut state = State {
            inbox: Remote {
                rows: vec![item("x"), item("y")],
                generation: 1,
                in_flight: true,
                ..Remote::default()
            },
            ..State::default()
        };
        let generation = state.inbox.generation;
        on_answered(
            &mut state,
            ItemId("x".to_string()),
            "approve".to_string(),
            Scope::Once,
            Ok(AnswerOk { warning: None }),
        );
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].inbox_generation, generation);

        on_fetched(
            &mut state,
            Surface::Inbox,
            generation,
            inbox_read(vec![item("y")]),
        );
        assert_eq!(state.answered.len(), 1);
        assert!(state
            .inbox
            .rows
            .iter()
            .any(|row| row.id == ItemId("x".to_string())));

        let effects = refresh(&mut state);
        assert!(
            effects.iter().any(|effect| matches!(
                effect,
                Effect::FetchRefresh { reads } if reads.contains(&(Surface::Inbox, generation + 1))
            )),
            "{effects:?}"
        );

        on_fetched(
            &mut state,
            Surface::Inbox,
            generation + 1,
            inbox_read(vec![item("y")]),
        );
        assert!(state.answered.is_empty());
        assert!(!state
            .inbox
            .rows
            .iter()
            .any(|row| row.id == ItemId("x".to_string())));
    }
}

#[cfg(test)]
mod verb_tests {
    use super::*;
    use crate::state::{FailKind, Msg};
    use crate::update::update;

    /// Sending a verb hands the worker one write and remembers it until its reply lands.
    #[test]
    fn io_12_send_verb_queues_one_write_and_marks_it_pending() {
        let mut state = State::default();
        let effects = send_verb(&mut state, Verb::Pause, BotId("digest".to_string()));
        assert_eq!(
            effects,
            vec![Effect::Verb {
                verb: Verb::Pause,
                bot: BotId("digest".to_string()),
            }]
        );
        assert_eq!(
            state.pending_verbs,
            vec![(Verb::Pause, BotId("digest".to_string()))]
        );
    }

    /// A landed verb clears its pending entry, drops an old verb line and reads the tabs again.
    #[test]
    fn io_12_landed_verb_clears_pending_and_reads_again() {
        let mut state = State {
            pending_verbs: vec![(Verb::Pause, BotId("digest".to_string()))],
            last_error: Some(StatusLine {
                source: Source::Verb,
                text: "old".to_string(),
            }),
            ..State::default()
        };

        let effects = update(
            &mut state,
            Msg::VerbSent {
                verb: Verb::Pause,
                bot: BotId("digest".to_string()),
                outcome: Ok(AnswerOk { warning: None }),
            },
        );

        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::Fetch { .. } | Effect::FetchRefresh { .. })),
            "{effects:?}"
        );
        assert!(state.pending_verbs.is_empty());
        assert_eq!(state.last_error, None);
    }

    /// A refused verb draws its own line on the status row and asks for no read.
    #[test]
    fn io_12_refused_verb_draws_its_line_and_reads_nothing() {
        let mut state = State {
            pending_verbs: vec![(Verb::Pause, BotId("digest".to_string()))],
            ..State::default()
        };

        let effects = update(
            &mut state,
            Msg::VerbSent {
                verb: Verb::Pause,
                bot: BotId("digest".to_string()),
                outcome: Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: None,
                    rerun: None,
                    line: "bots: bot-disabled".to_string(),
                }),
            },
        );

        assert!(effects.is_empty(), "{effects:?}");
        assert!(state.pending_verbs.is_empty());
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::Verb,
                text: "bots: bot-disabled".to_string(),
            })
        );
    }
}
