// ───────────────────────────────────────────────────────────────────
// MODULE: Overlay
// ───────────────────────────────────────────────────────────────────

//! The answer panel's data and the rows its list shows.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::ids::{EpochMs, ItemId};
use crate::model::InboxItem;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// How many hours a standing grant the prompt offers lasts. The runtime refuses a grant longer
/// than 24 hours, and the prompt asks for the shortest one, so a grant outlives the operator's
/// intent by as little as it can.
pub const GRANT_HOURS: u32 = 1;

/// The decision or choice overlay, when one is open.
#[derive(Clone, Debug, PartialEq)]
pub struct Overlay {
    /// The item id captured on open, the only id an answer from here carries.
    pub item_id: ItemId,
    /// The options captured on open, empty for the decision shape.
    pub options: Vec<String>,
    /// The item as it stood on open.
    pub item: InboxItem,
    /// Where the overlay is in the answer flow.
    pub phase: Phase,
    /// The typed line, kept through a refusal so a retry does not retype it.
    pub buffer: String,
    /// The caret, a character index into the typed line from 0 to its length.
    pub caret: usize,
    /// The command that re-runs the write, kept when the failure left the outcome unknown.
    pub rerun: Option<String>,
}

/// Where the prompt's cursor rests, kept beside the overlay so the overlay's own fields stay as they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverlayView {
    /// The list row under the cursor, none when the cursor rests on no row.
    pub cursor: Option<usize>,
    /// The first content line the prompt's view shows.
    pub top: usize,
    /// Whether the grant row's confirm line is open, so `Enter` sends the standing approval it
    /// names and `Esc` goes back to the list.
    pub confirm: bool,
    /// The text the last word or line delete took from the typed answer, which the put back
    /// inserts.
    pub killed: String,
    /// The prompt was opened by the next-waiting key, so a landed answer opens the next waiting
    /// item instead of closing.
    pub advance: bool,
}

/// Where the overlay is in the answer flow.
#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// The overlay is open and its shortcuts are live.
    Idle,
    /// Every printable key is text.
    Typing,
    /// An answer is out and every answer key is a no-op.
    Sending,
    /// The refusal's first stderr line, and the answer keys are live again.
    Refused(String),
    /// The item is gone and every answer key is disabled.
    Gone,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// When a standing grant given now would end, `GRANT_HOURS` from the tick time.
pub fn grant_expiry(now: EpochMs) -> EpochMs {
    now.saturating_add(i64::from(GRANT_HOURS).saturating_mul(3_600_000))
}

/// One row of the prompt's numbered list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListRow {
    /// Approve the decision once.
    Approve,
    /// Approve the decision and stop asking for its kind from its bot until the grant ends.
    Grant,
    /// The option at this index of the captured options.
    Choice(usize),
    /// Deny the item.
    Deny,
    /// Open the typed line.
    Type,
}

/// The prompt's rows in the order the list draws them.
pub fn list_rows(overlay: &Overlay) -> Vec<ListRow> {
    if overlay.options.is_empty() {
        // The grant row is offered only on a decision item that carries a grant, and never beside
        // a typed answer, because a typed line always sends once. An item the runtime raised
        // itself carries a kind, and no grant answers one. The fallback kind other covers every
        // question the word lists cannot place, so no grant names it.
        if overlay.item.kind.is_none()
            && overlay
                .item
                .grants
                .as_ref()
                .is_some_and(|grant| grant.kind != "other")
            && overlay.phase != Phase::Typing
        {
            return vec![
                ListRow::Approve,
                ListRow::Grant,
                ListRow::Deny,
                ListRow::Type,
            ];
        }
        return vec![ListRow::Approve, ListRow::Deny, ListRow::Type];
    }
    let mut rows: Vec<ListRow> = (0..overlay.options.len()).map(ListRow::Choice).collect();
    rows.push(ListRow::Deny);
    rows.push(ListRow::Type);
    rows
}

/// The text one row draws. The grant row names the bot by `bot`, its alias with its id when it has
/// one, and the end of the grant it would give, from the tick time, in the zone the state reads, so
/// the operator meets the hour their own clock will show.
pub fn row_label(
    overlay: &Overlay,
    row: ListRow,
    bot: &str,
    now: EpochMs,
    offset: fn(EpochMs) -> i64,
) -> String {
    match row {
        ListRow::Approve => "Approve once".to_string(),
        ListRow::Grant => {
            let kind = overlay
                .item
                .grants
                .as_ref()
                .map_or("", |grant| grant.kind.as_str());
            format!(
                "Approve and stop asking for {} from {} until {}",
                crate::text::printable(kind),
                crate::text::printable(bot),
                crate::text::age::short_date(now, grant_expiry(now), offset)
            )
        }
        ListRow::Choice(index) => crate::text::printable(&overlay.options[index]),
        ListRow::Deny => "Deny".to_string(),
        ListRow::Type => "Type an answer\u{2026}".to_string(),
    }
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// A standing grant given now ends one hour later, the shortest grant the runtime accepts.
    #[test]
    fn ui_30_grant_expiry_is_one_hour_after_now() {
        assert_eq!(GRANT_HOURS, 1);
        assert_eq!(grant_expiry(1_795_641_244_000), 1_795_644_844_000);
    }
}
