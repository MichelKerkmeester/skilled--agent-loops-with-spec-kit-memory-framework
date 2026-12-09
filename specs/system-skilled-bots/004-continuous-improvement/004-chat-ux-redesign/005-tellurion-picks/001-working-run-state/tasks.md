---
title: "Tasks: Phase 1: working-run-state"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "working run state tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: working-run-state

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`C` is `.skilled/skills/system-skilled-bots/runtime/bots-tui`. `T` is `cargo test --release --locked --manifest-path C/Cargo.toml`. Every command runs from the repository root.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Capture the crate suite's baseline before any edit (`C/Cargo.toml`). Verify: `T 2>&1 | grep -E '^test result|FAILED|panicked'` prints only `ok` lines, the library line `623 passed`.
- [x] T002 Record the measured lines in the Measured Behavior block (`spec.md`). Verify: `rg -n '"now"' C/src/components/activity_row.rs` prints line 40 before the change.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add `QUIET_MS`, `working_row` and `quiet_for` beside `FRESH_MS`, with `bot_working` built on `working_row`, and their tests (`C/src/state/attention.rs`). Verify: `T --lib attention` prints `test result: ok`.
- [x] T004 Re-export `working_row` and `quiet_for` beside `bot_working` (`C/src/state/mod.rs`). Verify: `T --lib --no-run` exits 0.
- [x] T005 Draw a working row's age through `span` in `activity_time`, `?` for an unparseable `at`, with tests (`C/src/components/activity_row.rs`). Verify: `T --lib activity_row` prints `test result: ok` and `rg -n '"now"' C/src/components/activity_row.rs` prints nothing.
- [x] T006 Draw a working row's reason in place of its progress, the reason word in the `flag_stale` ink, with tests (`C/src/components/activity_row.rs`). Verify: `T --lib activity_row` prints `test result: ok`.
- [x] T007 Lead a quiet working row's progress line with `quiet <span>` in the `flag_stale` ink, with tests at the bound and past it (`C/src/components/activity_row.rs`). Verify: `T --lib activity_row` prints `test result: ok`.
- [x] T008 Draw `Working <span>` and `Needs a look` on the bots column's second line, with tests (`C/src/components/sidebar.rs`). Verify: `T --lib sidebar` prints `test result: ok`.
- [x] T009 Date a working row in the detail column with `activity_time`, with its test rewritten (`C/src/components/detail_block.rs`). Verify: `T --lib detail_block` prints `test result: ok` and `rg -n '"now"' C/src/components/detail_block.rs` no longer prints line 362.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Regenerate the frames and the goldens and read each changed one, with the pane test's own working-row cell and the golden fixture's working rows given a dispatch instant (`C/design/write-frames.sh`, `C/tests/golden`, `C/tests/golden.rs`, `C/tests/panes/activity.rs`). Verify: the script exits 0 with no `still failing:` line, `BOTS_GOLDEN_WRITE=1 T --test golden` prints `test result: ok`, and `git diff -U0 -- C/design C/tests/golden` changes only working-row age cells, from `now` to a span or to `?` where the row has no `at`, the bots column's `Working` to `Working 24s`, and the bots column's first-line `now` above it to a clear edge.
- [x] T011 Search the playbook for a working row's `now` or the bots column's bare `Working` cell (`.skilled/skills/system-skilled-bots/manual-testing-playbook`). Verify: `rg -n '[◑*] [a-z0-9-]+ +now|[◑*] Working|working · now|working - now' .skilled/skills/system-skilled-bots/manual-testing-playbook` prints nothing and exits 1.
- [x] T012 Run the whole crate suite and clippy (`C/Cargo.toml`). Verify: `T 2>&1 | grep -E '^test result|FAILED|panicked'` prints only `ok` lines and `cargo clippy --release --locked --manifest-path C/Cargo.toml --all-targets -- -D warnings` exits 0.
- [x] T013 Validate the packet (`spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` reports no error outside `implementation-summary.md`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the changed frames read as `spec.md` section 5 says
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance criteria**: See `acceptance-criteria.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A blocked task takes `[B]` and names its blocker on the same line, and blocks close until it is cleared.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md: `rg -c '^\| REQ-' spec.md` prints 8 [EVIDENCE: printed 8 on 2026-12-08]
- [x] CHK-002 [P0] Technical approach defined in plan.md: `rg -n 'QUIET_MS' plan.md` prints the bound's section [EVIDENCE: printed plan.md lines 29, 57 and 66, the last the quiet bound section]
- [x] CHK-003 [P1] Dependencies identified and available: the baseline suite in T001 ran green [EVIDENCE: T001 library line `623 passed`]
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Clippy with `-D warnings` exits 0 over all targets [EVIDENCE: `cargo clippy --release --locked --all-targets -- -D warnings` exited 0 after the review fixes]
- [x] CHK-011 [P0] `rustfmt --check --edition 2021` over the changed Rust files exits 0 [EVIDENCE: exited 0 over activity_row.rs, sidebar.rs, detail_block.rs, attention.rs, mod.rs, tests/golden.rs and tests/panes/activity.rs]
- [x] CHK-012 [P1] Every new line falls back to the old one when its payload field is absent, each fallback under a test [EVIDENCE: activity_row.rs:487 (`?`), sidebar.rs:869 (`Working` alone), sidebar.rs:929 (no first-line age for an unparseable start), activity_row.rs:519 (blank reason keeps progress), attention.rs:533 (no output never quiet)]
- [x] CHK-013 [P1] Code follows project patterns: the state module answers, the components draw, and no comment names a spec, phase, task or finding id [EVIDENCE: the bound is judged in attention.rs `quiet_for`; a grep of the added comment lines for REQ, AC, CHK, task, priority, spec-path and phase ids printed nothing and exited 1]
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every acceptance row has a passing test or command behind it [EVIDENCE: acceptance-criteria.md rows AC-001 to AC-008 each cite the passing test at file:line or the command output observed on 2026-12-08]
- [x] CHK-021 [P0] Each changed frame read after `write-frames.sh` shows the intended cell [EVIDENCE: mockups.md and its packet copy change only six `now` cells to `24s`; tiers.txt drops the bots column's first-line `now` above `Working 24s`; lists.txt `keys: status row working count` reads `3m` and `42s`]
- [x] CHK-022 [P1] Edge cases tested: an unparseable `at`, an `at` in the future, output exactly at `QUIET_MS`, no output yet and an empty reason [EVIDENCE: activity_row.rs:487, activity_row.rs:544, attention.rs:519, attention.rs:533, activity_row.rs:519]
- [x] CHK-023 [P1] A working row with both a reason and progress draws the reason alone [EVIDENCE: activity_row.rs:498 asserts two lines, the second the reason and detail]
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class named: `class-of-bug`, a literal `now` and a dropped reason on more than one surface
- [x] CHK-FIX-002 [P0] Same-class producers listed: `rg -n '"now"' C/src/components` covers the row, the column and the detail column [EVIDENCE: the search over activity_row.rs, sidebar.rs and detail_block.rs now prints nothing and exits 1]
- [x] CHK-FIX-003 [P0] Consumer inventory completed: `rg -n 'activity_time|bot_working' C/src` lists every reader of the changed helpers [EVIDENCE: 14 lines in activity_row.rs, detail_block.rs, attention.rs, state/mod.rs and state/README.md; sidebar.rs reads `working_row` instead]
- [x] CHK-FIX-004 [P0] N/A: no security, path, parser or redaction change; the new strings pass through `printable`
- [x] CHK-FIX-005 [P1] Matrix axes listed: row state (working with reason, quiet, fresh, no output) by `at` (parseable, unparseable, future)
- [x] CHK-FIX-006 [P1] N/A: the code reads no process-wide state; the clock is `State.now`
- [x] CHK-FIX-007 [P1] Evidence pinned to the diff of the crate files this phase changed against the start commit `cd94e5bc204`
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets: the change adds only words and a time bound
- [x] CHK-031 [P0] Input validation implemented: payload strings pass through `printable` and timestamps through `parse_utc`
- [x] CHK-032 [P1] N/A: the screen has no auth surface in this change
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan and tasks name the same crate files and the same bound [EVIDENCE: plan.md section 3 now lists state/mod.rs, state/README.md, detail_block.rs, the goldens, tests/golden.rs, the pane test and the sidebar's own tests beside the spec's Files to Change table; the five-minute `QUIET_MS` reads the same in spec.md REQ-005, plan.md section 3 and T003]
- [x] CHK-041 [P1] Each new function and constant carries a doc comment that states its durable why [EVIDENCE: `QUIET_MS`, `working_row`, `quiet_for`, `working_age`, `quiet` and `News::NeedsLook` each carry a doc comment]
- [x] CHK-042 [P2] Playbook leaves updated where a quote changed, or the search result recorded [EVIDENCE: no leaf quoted a changed cell; the search result is recorded in acceptance-criteria.md AC-008]
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only [EVIDENCE: the golden and frame copies used for diffing sat in the session scratchpad, outside the repository]
- [x] CHK-051 [P1] scratch/ cleaned before completion [EVIDENCE: scratch/ holds only .gitkeep]
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-08
<!-- /ANCHOR:summary -->

---
