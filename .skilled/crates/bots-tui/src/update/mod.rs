// ───────────────────────────────────────────────────────────────────
// MODULE: Reducer
// ───────────────────────────────────────────────────────────────────

//! How the state changes: the reducer, one file per area.

/// The chat's actions and replies.
pub mod chat;

/// The list and drill actions, selection and scroll.
pub mod lists;

/// The answer panel's actions.
pub mod overlay;

#[cfg(test)]
/// Fixtures the reducer tests share.
pub(crate) mod test_support;
