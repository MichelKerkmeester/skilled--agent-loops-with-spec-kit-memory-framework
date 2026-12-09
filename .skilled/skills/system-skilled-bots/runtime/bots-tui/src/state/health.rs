// ───────────────────────────────────────────────────────────────────
// MODULE: Health
// ───────────────────────────────────────────────────────────────────

//! The health page's data and the rows it draws from the status read: a block for each bot that
//! needs a look, a line for each listener that is down, and a calm line when neither applies.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::model::{calm_state_word, StatusRow};
use crate::text::printable;

use super::{bot_name, bots_by_attention, PaneState, State};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The line the page draws when no bot and no listener needs a look.
pub const CALM_LINE: &str = "Nothing needs a look.";

/// The line the page draws before the first status read lands, when it knows nothing yet.
const WAITING_LINE: &str = "No status read has landed yet.";

/// The line above the rows of an older read, when the newest status read failed.
const STALE_LINE: &str = "The newest status read failed; this is the read before it.";

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The health page's scroll, the first row it draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Health {
    /// The first row the page draws.
    pub scroll: usize,
}

/// One row of the health page, before it is wrapped to the panel's width or styled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HealthRow {
    /// The blank row between two blocks.
    Gap,
    /// A bot's heading: the name the screen draws for it and its state word.
    Bot {
        /// The bot's shown name.
        name: String,
        /// The bot's state word, empty when the read names none.
        state: String,
    },
    /// One thing a bot needs, under its heading.
    Detail(String),
    /// The command that repairs the bot, drawn on a row of its own so it copies whole. The screen
    /// never runs it.
    Fix(String),
    /// A listener that is down.
    Listener(String),
    /// A line about the page as a whole: calm, waiting for a read, or reading an older one.
    Note(String),
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The health page's rows from the status read, in the bots column's attention order.
///
/// A bot gets a block when its state word is not one the bots column reads as calm, or when it
/// carries a detail whatever its word, so a held bot names
/// its holder and a bot whose launchd job is not loaded says so even while its state reads `ok`.
/// Every string the payload carries passes through `printable` here, once, before any cell holds
/// it.
pub fn health_rows(state: &State) -> Vec<HealthRow> {
    let mut rows: Vec<HealthRow> = Vec::new();
    match state.status.pane_state() {
        PaneState::Loading => return vec![HealthRow::Note(WAITING_LINE.to_string())],
        PaneState::Error => {
            let error = state.status.error.as_deref().unwrap_or_default();
            return vec![HealthRow::Note(printable(&format!(
                "The status read failed: {error}"
            )))];
        }
        PaneState::Stale => rows.push(HealthRow::Note(STALE_LINE.to_string())),
        PaneState::Empty | PaneState::Rows => {}
    }
    let mut said = false;
    for row in bots_by_attention(state) {
        let details = bot_details(row);
        let word = row.state.as_str();
        if details.is_empty() && calm_state_word(word) {
            continue;
        }
        if !rows.is_empty() {
            rows.push(HealthRow::Gap);
        }
        rows.push(HealthRow::Bot {
            name: printable(&bot_name(state, &row.bot_id)),
            state: printable(word),
        });
        rows.extend(details);
        said = true;
    }
    let down: Vec<HealthRow> = state
        .status
        .rows
        .listeners
        .iter()
        .filter(|listener| listener.state == "down")
        .map(|listener| {
            HealthRow::Listener(printable(&format!(
                "listener down: {} ({})",
                listener.channel, listener.identity
            )))
        })
        .collect();
    if !down.is_empty() {
        if !rows.is_empty() {
            rows.push(HealthRow::Gap);
        }
        rows.extend(down);
        said = true;
    }
    if !said {
        rows.push(HealthRow::Note(CALM_LINE.to_string()));
    }
    rows
}

/// What one bot row says beyond its state word, in the order an operator would act on it: the
/// other states that apply, the path, the reinstall and its fix, the holder, then the jobs launchd
/// does not hold.
fn bot_details(row: &StatusRow) -> Vec<HealthRow> {
    let mut details: Vec<HealthRow> = Vec::new();
    // The flags list the shown state word too, and `ok` says nothing, so only the others are named.
    let others: Vec<&str> = row
        .flags
        .iter()
        .map(String::as_str)
        .filter(|flag| *flag != row.state && *flag != "ok")
        .collect();
    if !others.is_empty() {
        details.push(HealthRow::Detail(printable(&format!(
            "also {}",
            others.join(", ")
        ))));
    }
    let path = row.path.as_deref().unwrap_or_default();
    match row.path_state.as_deref() {
        Some("missing") => details.push(HealthRow::Detail(printable(&format!(
            "path missing: {path}"
        )))),
        Some("unreadable") => details.push(HealthRow::Detail(printable(&format!(
            "path unreadable: {path}"
        )))),
        _ => {}
    }
    if let Some(previous) = row.previous_path.as_deref() {
        details.push(HealthRow::Detail(printable(&format!(
            "moved from {previous} to {path}"
        ))));
    }
    if !row.reinstall.is_empty() {
        details.push(HealthRow::Detail(printable(&format!(
            "needs reinstall: {}",
            row.reinstall.join(", ")
        ))));
    }
    if let Some(fix) = row.fix.as_deref() {
        details.push(HealthRow::Detail("to fix it, run:".to_string()));
        details.push(HealthRow::Fix(printable(fix)));
    }
    if let Some(holder) = row.held_by.as_deref() {
        details.push(HealthRow::Detail(printable(&format!("held by {holder}"))));
    }
    for job in row
        .launchd
        .iter()
        .filter(|job| job.presence == "not-loaded")
    {
        details.push(HealthRow::Detail(printable(&format!(
            "launchd job not loaded: {}",
            job.label
        ))));
    }
    details
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::{LaunchdJob, ListenerRow, StatusPayload};
    use crate::state::Remote;

    /// A bot row in the given state, with nothing else to say.
    fn bot(id: &str, word: &str) -> StatusRow {
        StatusRow {
            kind: "bot".to_string(),
            bot_id: id.to_string(),
            state: word.to_string(),
            flags: vec![word.to_string()],
            path: Some(format!("/code/{id}")),
            path_state: Some("present".to_string()),
            ..StatusRow::default()
        }
    }

    /// A state whose status read landed with these rows and listeners.
    fn landed(rows: Vec<StatusRow>, listeners: Vec<ListenerRow>) -> State {
        State {
            status: Remote {
                rows: StatusPayload {
                    rows,
                    listeners,
                    ..StatusPayload::default()
                },
                last_ok_at: Some(1),
                ..Remote::default()
            },
            ..State::default()
        }
    }

    /// A listener of one channel in one state.
    fn listener(channel: &str, word: &str) -> ListenerRow {
        ListenerRow {
            identity: "o/r".to_string(),
            channel: channel.to_string(),
            state: word.to_string(),
            since: None,
        }
    }

    /// The detail rows of the block headed by one bot.
    fn block(rows: &[HealthRow], id: &str) -> Vec<HealthRow> {
        let start = rows
            .iter()
            .position(|row| matches!(row, HealthRow::Bot { name, .. } if name == id))
            .unwrap_or_else(|| panic!("no block for {id}: {rows:?}"));
        rows[start + 1..]
            .iter()
            .take_while(|row| matches!(row, HealthRow::Detail(_) | HealthRow::Fix(_)))
            .cloned()
            .collect()
    }

    /// A bot that needs a reinstall after its checkout moved gets every detail in its block, the
    /// fix on a row of its own; a held bot names its holder; a job launchd does not hold is named
    /// under an `ok` bot; and a bot with nothing to say gets no block.
    #[test]
    fn health_each_bot_with_something_to_say_gets_its_block() {
        let mut moved = bot("mover", "needs-reinstall");
        moved.flags = vec!["missing".to_string(), "needs-reinstall".to_string()];
        moved.path = Some("/new/place".to_string());
        moved.path_state = Some("missing".to_string());
        moved.previous_path = Some("/old/place".to_string());
        moved.reinstall = vec!["checkout moved".to_string(), "label changed".to_string()];
        moved.fix = Some("bots schedule install mover".to_string());
        let mut held = bot("waiter", "held");
        held.held_by = Some("20261125T210504Z-3f9d2b11".to_string());
        let mut unloaded = bot("sleeper", "ok");
        unloaded.launchd = vec![LaunchdJob {
            label: "com.skilled.bots.sleeper.0".to_string(),
            presence: "not-loaded".to_string(),
            state: "not loaded".to_string(),
        }];
        let state = landed(
            vec![moved, held, unloaded, bot("calm", "ok")],
            vec![listener("telegram", "up")],
        );
        let rows = health_rows(&state);
        assert_eq!(
            block(&rows, "mover"),
            vec![
                HealthRow::Detail("also missing".to_string()),
                HealthRow::Detail("path missing: /new/place".to_string()),
                HealthRow::Detail("moved from /old/place to /new/place".to_string()),
                HealthRow::Detail("needs reinstall: checkout moved, label changed".to_string()),
                HealthRow::Detail("to fix it, run:".to_string()),
                HealthRow::Fix("bots schedule install mover".to_string()),
            ]
        );
        assert_eq!(
            block(&rows, "waiter"),
            vec![HealthRow::Detail(
                "held by 20261125T210504Z-3f9d2b11".to_string()
            )]
        );
        assert_eq!(
            block(&rows, "sleeper"),
            vec![HealthRow::Detail(
                "launchd job not loaded: com.skilled.bots.sleeper.0".to_string()
            )]
        );
        assert!(
            !rows
                .iter()
                .any(|row| matches!(row, HealthRow::Bot { name, .. } if name == "calm")),
            "{rows:?}"
        );
        assert!(!rows.contains(&HealthRow::Note(CALM_LINE.to_string())));
        // One blank row stands between two blocks and none opens the page.
        assert_ne!(rows.first(), Some(&HealthRow::Gap));
        assert_eq!(rows.iter().filter(|row| **row == HealthRow::Gap).count(), 2);
    }

    /// Each listener that is down gets a line of its own, after the bots; with nothing down and
    /// every bot `ok` the page reads its calm line alone.
    #[test]
    fn health_down_listeners_get_a_line_and_a_quiet_read_is_calm() {
        let state = landed(
            vec![bot("calm", "ok")],
            vec![
                listener("telegram", "down"),
                listener("slack", "up"),
                listener("email", "down"),
            ],
        );
        assert_eq!(
            health_rows(&state),
            vec![
                HealthRow::Listener("listener down: telegram (o/r)".to_string()),
                HealthRow::Listener("listener down: email (o/r)".to_string()),
            ]
        );
        let quiet = landed(vec![bot("calm", "ok")], vec![listener("telegram", "up")]);
        assert_eq!(
            health_rows(&quiet),
            vec![HealthRow::Note(CALM_LINE.to_string())]
        );
    }

    /// Each state word the bots column reads as calm leaves the page calm when the bot has nothing
    /// else to say, so a fresh world of bots that never ran reads the calm line alone; a held bot
    /// that names its holder still gets its block.
    #[test]
    fn health_the_calm_words_of_the_bots_column_leave_the_page_calm() {
        let state = landed(
            vec![
                bot("fresh", "never-run"),
                bot("done", "completed"),
                bot("paused", "held"),
                bot("calm", "ok"),
            ],
            vec![listener("telegram", "up")],
        );
        assert_eq!(
            health_rows(&state),
            vec![HealthRow::Note(CALM_LINE.to_string())]
        );
        let mut held = bot("waiter", "held");
        held.held_by = Some("20261125T210504Z-3f9d2b11".to_string());
        let rows = health_rows(&landed(vec![held, bot("fresh", "never-run")], Vec::new()));
        assert_eq!(
            rows,
            vec![
                HealthRow::Bot {
                    name: "waiter".to_string(),
                    state: "held".to_string(),
                },
                HealthRow::Detail("held by 20261125T210504Z-3f9d2b11".to_string()),
            ]
        );
    }

    /// Before a read lands the page says so rather than calling the bots calm, a failed first read
    /// names its failure, and a failed later read keeps the older rows under a line that says so.
    #[test]
    fn health_no_read_a_failed_read_and_an_older_read_each_say_so() {
        assert_eq!(
            health_rows(&State::default()),
            vec![HealthRow::Note(WAITING_LINE.to_string())]
        );
        let mut failed = State::default();
        failed.status.error = Some("bots: exit 1".to_string());
        assert_eq!(
            health_rows(&failed),
            vec![HealthRow::Note(
                "The status read failed: bots: exit 1".to_string()
            )]
        );
        let mut older = landed(vec![bot("stuck", "launchd-failed")], Vec::new());
        older.status.error = Some("bots: exit 1".to_string());
        let rows = health_rows(&older);
        assert_eq!(rows.first(), Some(&HealthRow::Note(STALE_LINE.to_string())));
        assert!(rows.contains(&HealthRow::Bot {
            name: "stuck".to_string(),
            state: "launchd-failed".to_string(),
        }));
    }

    /// A row from an older payload carries no detail field, so the page names only the bots whose
    /// state word is not calm, each with its word alone.
    #[test]
    fn health_an_older_payload_names_only_its_state_words() {
        let older = |id: &str, word: &str| StatusRow {
            kind: "bot".to_string(),
            bot_id: id.to_string(),
            state: word.to_string(),
            ..StatusRow::default()
        };
        let state = landed(
            vec![
                older("a", "ok"),
                older("b", "launchd-failed"),
                older("c", "never-run"),
            ],
            Vec::new(),
        );
        assert_eq!(
            health_rows(&state),
            vec![HealthRow::Bot {
                name: "b".to_string(),
                state: "launchd-failed".to_string(),
            }]
        );
    }

    /// A path, a reason, a holder, a fix, a job label, a state word and a listener carrying an
    /// escape or a direction override each draw a question mark in its place.
    #[test]
    fn health_payload_text_passes_through_printable() {
        let mut row = bot("x\u{1b}[31m", "held\u{7}");
        row.path = Some("/tmp/\u{1b}]0;evil\u{7}".to_string());
        row.path_state = Some("missing".to_string());
        row.reinstall = vec!["moved\u{202e}".to_string()];
        row.fix = Some("bots schedule install x\u{1b}[2J".to_string());
        row.held_by = Some("i\u{1b}1".to_string());
        row.launchd = vec![LaunchdJob {
            label: "l\u{1b}".to_string(),
            presence: "not-loaded".to_string(),
            state: String::new(),
        }];
        let mut down = listener("tele\u{1b}gram", "down");
        down.identity = "o\u{2066}r".to_string();
        let rows = health_rows(&landed(vec![row], vec![down]));
        let text: Vec<String> = rows
            .iter()
            .map(|row| match row {
                HealthRow::Bot { name, state } => format!("{name} {state}"),
                HealthRow::Detail(text)
                | HealthRow::Fix(text)
                | HealthRow::Listener(text)
                | HealthRow::Note(text) => text.clone(),
                HealthRow::Gap => String::new(),
            })
            .collect();
        for line in &text {
            assert!(
                !line
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '\u{202e}' | '\u{2066}')),
                "{line:?}"
            );
        }
        assert!(text.contains(&"x?[31m held?".to_string()), "{text:?}");
        assert!(
            text.contains(&"bots schedule install x?[2J".to_string()),
            "{text:?}"
        );
        assert!(
            text.contains(&"listener down: tele?gram (o?r)".to_string()),
            "{text:?}"
        );
    }
}
