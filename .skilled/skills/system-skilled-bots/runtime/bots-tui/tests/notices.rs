// ───────────────────────────────────────────────────────────────────
// MODULE: Notice Tests
// ───────────────────────────────────────────────────────────────────

//! The files lifted from OpenAI Codex quote the source project's NOTICE byte for byte.
//! Its copyright line joins its words with two no-break spaces, which a hand-typed copy loses
//! without any visible change, so the quote is held here rather than by eye.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::fs;
use std::path::Path;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The NOTICE file's copyright line as the source project writes it, with U+00A0 between words.
const NOTICE_LINE: &str = "Copyright\u{a0}2025\u{a0}OpenAI";

/// The crate's files lifted from Codex, each quoting the NOTICE in its header.
const LIFTED: &[&str] = &[
    "src/notify_osc.rs",
    "src/paste_burst.rs",
    "src/external_editor.rs",
];

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

/// Each lifted file and each of their notices entries quotes the NOTICE line byte for byte.
#[test]
fn lifted_files_quote_the_notice_line_byte_for_byte() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in LIFTED {
        let source = fs::read_to_string(root.join(file)).expect("the lifted file is readable");
        assert!(
            source
                .lines()
                .any(|line| line == format!("// {NOTICE_LINE}")),
            "{file} does not quote the NOTICE line byte for byte"
        );
    }
    let notices = root.join("../../skills/system-skilled-bots/THIRD_PARTY_NOTICES.md");
    let notices = fs::read_to_string(notices).expect("the notices file is readable");
    let quoted = notices.lines().filter(|line| *line == NOTICE_LINE).count();
    assert_eq!(
        quoted,
        LIFTED.len(),
        "each Codex entry in THIRD_PARTY_NOTICES.md quotes the NOTICE line byte for byte"
    );
}
