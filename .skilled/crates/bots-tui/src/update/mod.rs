// ───────────────────────────────────────────────────────────────────
// MODULE: Reducer
// ───────────────────────────────────────────────────────────────────

//! How the state changes: the reducer, one file per area.

/// The list and drill actions, selection and scroll.
pub mod lists;

#[cfg(test)]
/// Fixtures the reducer tests share.
pub(crate) mod test_support;
