// ───────────────────────────────────────────────────────────────────
// MODULE: Age
// ───────────────────────────────────────────────────────────────────

//! The age formatters: the unit a duration rounds down to, the label a stale read draws and the
//! timestamp forms a detail line reads.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::model::parse_utc;
use crate::state::EpochMs;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The largest whole unit a duration fits, rounded down.
pub fn span(ms: i64) -> String {
    let s = ms.unsigned_abs() / 1000;
    if s < 60 {
        format!("{s}s")
    } else if s < 3_600 {
        format!("{}m", s / 60)
    } else if s < 86_400 {
        format!("{}h", s / 3_600)
    } else {
        format!("{}d", s / 86_400)
    }
}

/// How long ago an instant was, or how far ahead it is.
pub fn age_label(now: EpochMs, at: EpochMs) -> String {
    if now >= at {
        format!("{} ago", span(now - at))
    } else {
        format!("in {}", span(at - now))
    }
}

/// The one age formatter for a stale flag, which the header draws and every pane title calls.
pub fn stale_label(now: EpochMs, last_ok_at: EpochMs) -> String {
    format!("stale {}", span(now - last_ok_at))
}

/// Drops the fraction from a timestamp or draws a question mark when it does not parse.
pub fn instant(text: &str) -> String {
    if parse_utc(text).is_none() {
        return "?".to_string();
    }
    match text.split_once('.') {
        Some((head, _)) => format!("{head}Z"),
        None => text.to_string(),
    }
}

/// The age of a timestamp or a question mark when it does not parse.
pub fn age(now: EpochMs, text: &str) -> String {
    match parse_utc(text) {
        Some(at) => age_label(now, at),
        None => "?".to_string(),
    }
}

/// The UTC hour and minute of a timestamp or a question mark when it does not parse.
pub fn clock(at: &str) -> String {
    match parse_utc(at) {
        Some(at) => {
            let minutes = at.div_euclid(60_000).rem_euclid(1_440);
            format!("{:02}:{:02}", minutes / 60, minutes % 60)
        }
        None => "?".to_string(),
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Every unit boundary the span formatter rounds down at.
    #[test]
    fn stale_label_formats_the_age() {
        assert_eq!(stale_label(1_000_120_000, 1_000_000_000), "stale 2m");
        assert_eq!(stale_label(1_000_059_000, 1_000_000_000), "stale 59s");
        assert_eq!(stale_label(1_000_119_999, 1_000_000_000), "stale 1m");
        assert_eq!(age_label(1_000_012_000, 1_000_000_000), "12s ago");
        assert_eq!(
            age_label(1_000_000_000, 1_000_000_000 + 10_856_000),
            "in 3h"
        );
        assert_eq!(
            age_label(1_000_000_000 + 2 * 86_400_000 + 5_000, 1_000_000_000),
            "2d ago"
        );
    }
}
