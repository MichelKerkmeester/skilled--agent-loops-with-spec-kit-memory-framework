// ───────────────────────────────────────────────────────────────────
// MODULE: Reducer
// ───────────────────────────────────────────────────────────────────

//! How the state changes: the reducer, one file per area.

/// Answers and operator verbs.
pub mod answers;

/// The chat's actions and replies.
pub mod chat;

/// The list and drill actions, selection and scroll.
pub mod lists;

/// The answer panel's actions.
pub mod overlay;

/// Reads, replies, generations and identity.
pub mod reads;

/// Tabs, palette and help actions.
pub mod shell;

#[cfg(test)]
/// Fixtures the reducer tests share.
pub(crate) mod test_support;
