---
title: "Acceptance Criteria: Phase 1: working-run-state"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "working run state acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/001-working-run-state"
    last_updated_at: "2026-12-08T06:26:21Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-working-run-state"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 1: working-run-state

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** `001-working-run-state`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-08
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a working row dispatched three minutes before the screen's clock, When the Activity tab draws it, Then its time column reads `3m`, and with an unparseable `at` it reads `?` | `cargo test --release --locked --manifest-path C/Cargo.toml --lib activity_row` passes the working-age tests, and `rg -n '"now"' C/src/components/activity_row.rs` prints no line. Observed 2026-12-08: `cargo test --release --locked --manifest-path C/Cargo.toml --lib activity_row` printed `test result: ok. 11 passed; 0 failed`, covering `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs:472` (`3m`, `9s`) and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs:487` (`?` for an unparseable `at`, `0s` for one ahead of the clock); `rg -n '"now"' C/src/components/activity_row.rs` printed nothing and exited 1 | Met | - |
| AC-002 | REQ-002 | Given a working row with reason `leftover-child` and a detail, When the row draws, Then its second line reads `    leftover-child · <detail>` with the reason in the `flag_stale` ink and no progress line | `cargo test --release --locked --manifest-path C/Cargo.toml --lib activity_row` passes the dead-run test. Observed 2026-12-08: `cargo test --release --locked --manifest-path C/Cargo.toml --lib activity_row` printed `test result: ok. 11 passed; 0 failed`; the dead-run test `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs:498` asserts the line `    leftover-child · child pid 42`, two lines in all, and the reason span in the `flag_stale` role | Met | - |
| AC-003 | REQ-003 | Given a fresh Activity read whose working row for a bot carries a reason, When the bots column draws, Then that bot's second line reads `Needs a look` in the `flag_stale` ink | `cargo test --release --locked --manifest-path C/Cargo.toml --lib sidebar` passes the needs-a-look test. Observed 2026-12-08: `cargo test --release --locked --manifest-path C/Cargo.toml --lib sidebar` printed `test result: ok. 20 passed; 0 failed`; the needs-a-look test `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs:929` asserts `    * Needs a look` with the words in the `flag_stale` role | Met | - |
| AC-004 | REQ-004 | Given a fresh working row for a bot, When the bots column draws, Then the second line reads `Working <span>` for a parseable `at` and `Working` for an unparseable one | `cargo test --release --locked --manifest-path C/Cargo.toml --lib sidebar` passes the working-age test and the mockup-column test. Observed 2026-12-08: `cargo test --release --locked --manifest-path C/Cargo.toml --lib sidebar` printed `test result: ok. 20 passed; 0 failed`; `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs:912` asserts `    * Working 43m`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs:869` asserts `    * Working` for a row with no `at`, and the mockup-column test `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs:760` asserts `Working 7d` | Met | - |
| AC-005 | REQ-005 | Given a working row whose last output is six minutes old, When it draws, Then its second line reads `    quiet 6m · last <event> · <size>` with `quiet 6m` in the `flag_stale` ink, and at exactly `QUIET_MS` or with no output yet it reads as before | `cargo test --release --locked --manifest-path C/Cargo.toml --lib` passes the quiet tests in `activity_row` and `attention`. Observed 2026-12-08: `cargo test --release --locked --manifest-path C/Cargo.toml --lib` printed `test result: ok. 633 passed; 0 failed`; `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs:544` asserts `    quiet 6m · last assistant · 2.0 KB` with `quiet 6m` in the `flag_stale` role and the unchanged line at `QUIET_MS`, and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs:519` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs:533` hold the bound and the no-output case | Met | - |
| AC-006 | REQ-006 | Given a working row, When the detail column and the dock draw it, Then each reads `working · <span>`, the age the row draws | `cargo test --release --locked --manifest-path C/Cargo.toml --lib detail_block` passes the working-row detail test. Observed 2026-12-08: `cargo test --release --locked --manifest-path C/Cargo.toml --lib detail_block` printed `test result: ok. 16 passed; 0 failed`; `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs:1094` asserts `working · 7d` in the detail column and at the dock's end, and `working · ?` for an unparseable `at` | Met | - |
| AC-007 | REQ-007 | Given the finished change, When the gates run, Then every `test result` line reads `ok`, clippy prints no warning, and `write-frames.sh` exits 0 with no `still failing:` line | `cargo test --release --locked --manifest-path C/Cargo.toml 2>&1 \| grep -E '^test result\|FAILED\|panicked'`, `cargo clippy --release --locked --manifest-path C/Cargo.toml --all-targets -- -D warnings` and `bash C/design/write-frames.sh`. Observed 2026-12-08: The crate suite printed 16 `test result: ok` lines (library `633 passed`) and no `FAILED` or `panicked` line; clippy with `-D warnings` exited 0; `bash C/design/write-frames.sh` exited 0 and printed no `still failing:` line. Golden fixture: `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden.rs:1893` | Met | - |
| AC-008 | REQ-008 | Given the playbook, When it is searched for a working row's `now` or the bots column's bare `Working` cell, Then no expected signal quotes the old text | The playbook search in `tasks.md` T011 prints no stale quote. Observed 2026-12-08: the T011 search printed nothing and exited 1; the wider search for a bots-column `now` printed only chat facts-line ages, and `validate-playbook-package.cjs --package system-skilled-bots` printed `PASS ... violations=0 warnings=0`. The working-row leaf `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/run-progress-elsewhere-and-stop.md:31` quotes the progress line ten seconds into a run whose budget is 240 seconds, so the five-minute quiet word cannot appear there and the quote stays right | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT
<!-- FILL: Write Yes or No and one sentence. Name a criterion by its id only when it blocks closure. Never write a count of criteria or an id range, because every added row makes it wrong. GOOD: No. AC-002 is unmet. WEAK: All eight criteria AC-001 to AC-008 are met. -->

**Closeable:** Yes

Every criterion is Met with the evidence observed on 2026-12-08 after the review gate's three suggestions were fixed, and no row is waived or superseded.
<!-- /ANCHOR:closure -->
