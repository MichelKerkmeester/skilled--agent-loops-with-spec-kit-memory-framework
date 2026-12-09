---
title: "Tasks: Phase 3: focus-and-health-page"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "focus and health page tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: focus-and-health-page

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`C` is `.skilled/skills/system-skilled-bots/runtime/bots-tui`. `T` is `cargo test --release --locked --manifest-path C/Cargo.toml`. `P` is `.skilled/skills/system-skilled-bots/manual-testing-playbook`. `N` is `find "$TMPDIR" -maxdepth 1 -name 'bots-tui-*' | wc -l`. Every command runs from the repository root.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Capture the crate suite's baseline and the temp folder count around it before any edit (`C/Cargo.toml`). Verify: `T 2>&1 | grep -E '^test result|FAILED|panicked'` prints only `ok` lines, the library line `640 passed`, and `N` grows over the run.
- [x] T002 Record the measured lines in the Measured Behavior block (`spec.md`). Verify: `rg -n -i 'focus(change|gained|lost)' C/src` prints nothing and exits 1 before the change.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T003 Add `Mode::FocusChange`, the `FOCUS` flag and `install_reporting`, turn the reports on in the production start, and test every way out (`C/src/terminal.rs`, `C/src/lib.rs`). Verify: `T --lib terminal` prints `test result: ok` with the focus guard test in it. [EVIDENCE: `T --lib terminal` printed `test result: ok. 23 passed` with the focus guard test]
- [x] T004 Map the two focus events to `Msg::Focus` and reduce it into a three-state `State.focus` (`C/src/event.rs`, `C/src/state/messages.rs`, `C/src/state/mod.rs`, `C/src/update/mod.rs`). Verify: `T --lib focus` prints `test result: ok` with the mapping test in it. [EVIDENCE: `T --lib focus` printed `test result: ok. 6 passed` with both mapping tests]
- [x] T005 Skip the seen mark while unfocused, with tests for each focus state and the return (`C/src/state/attention.rs`). Verify: `T --lib focus` prints `test result: ok` with the seen-mark tests in it. [EVIDENCE: `T --lib focus` ran both seen-mark tests `ok`]
- [x] T006 Skip the bell and notice while focused, with a loop test for each focus state (`C/src/app.rs`). Verify: `T --test end_to_end focus` prints `test result: ok` with the focus bell test in it. [EVIDENCE: `T --test end_to_end focus` printed `test result: ok. 1 passed`]
- [x] T007 Add the eight optional status row fields and `LaunchdJob`, with the fixture and older-row parse tests (`C/src/model.rs`). Verify: `T --lib model` prints `test result: ok` with both parse tests in it. [EVIDENCE: `T --lib model` printed `test result: ok. 15 passed` with both parse tests]
- [x] T008 Build the page's rows from the status read, every string through `printable` (`C/src/state/health.rs`, `C/src/state/mod.rs`). Verify: `T --lib health` prints `test result: ok` with the block, listener, calm and printable tests in it. [EVIDENCE: `T --lib health` printed `test result: ok. 9 passed`]
- [x] T009 Draw the page docked like help and wire its context, keys, scroll and close (`C/src/components/health_page.rs`, `C/src/keys/health.rs`, `C/src/keys/shell.rs`, `C/src/keys/mod.rs`, `C/src/state/context.rs`, `C/src/update/shell.rs`, `C/src/update/mod.rs`, `C/src/layout/palette.rs`, `C/src/screens/*.rs`). Verify: `T --test render_keys health` prints `test result: ok` with the open, close and scroll tests in it. [EVIDENCE: `T --test render_keys health` printed `test result: ok. 3 passed`]
- [x] T010 Return a removing guard from both temp folder helpers and keep it alive in every caller (`C/src/cli/mod.rs`, `C/tests/common/fixture.rs` and their callers). Verify: `T --lib --no-run` and `T --no-run` exit 0, and `rg -n 'temp_dir\(\)' C/src C/tests` lists no `bots-tui` folder without a guard or an end-of-test removal. [EVIDENCE: both builds exit 0; `test_dir` returns a `TestDir` that removes on drop, `Fixture` holds a removing guard field, the three early-drop sites (`terminal.rs`, the `cli/mod.rs` literal, `typing_app` with its seven callers) bind or return the guard, and `pty_smoke`'s `case_dir` folders are removed at each case's end]
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T011 Name the new exports, components and tests in the module tables (`C/src/state/README.md`, `C/src/components/README.md`, `C/src/keys/README.md`). Verify: `rg -n 'health' C/src/state/README.md C/src/components/README.md C/src/keys/README.md` prints a line in each. [EVIDENCE: the three tables name `health.rs`, `health_page.rs` and `HEALTH_ROWS`]
- [x] T012 Regenerate the frames and the goldens and read each changed line (`C/design/write-frames.sh`, `C/tests/golden`). Verify: the script exits 0 with no `still failing:` line, `BOTS_GOLDEN_WRITE=1 T --test golden` prints `test result: ok`, and every changed line is an `Alt+S health` key or menu row or a count that row moves. [EVIDENCE: write-frames exit 0, no `still failing:` and no `copied` line; `BOTS_GOLDEN_WRITE=1` golden run `8 passed`; the 484 lines this change moved, isolated against goldens regenerated without the two `Alt+S` rows, are each the `Alt+S health` key-table, help or menu row, a count it moves, a window row it pushes out or a style span shifted one row]
- [x] T013 Describe `Alt+S`, the health page and the focus rule (`USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md`, `C/README.md`). Verify: `rg -c 'Alt\+S'` prints at least 1 in each of the four. [EVIDENCE: `rg -c 'Alt\+S'` printed 3, 5, 2 and 2]
- [x] T014 Fix the playbook leaves the change makes wrong and add one scenario each for the health page and for focus (`P`). Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS`. [EVIDENCE: validator `PASS ... scenarios=167 ... violations=0 warnings=0`; BOT-065's menu count, BOT-070's and BOT-103's focus note fixed; BOT-190 and BOT-191 added]
- [x] T015 Run the whole crate suite twice with the temp folder count around it, clippy and fmt (`C/Cargo.toml`). Verify: each run prints only `ok` result lines, `N` after is not above `N` before, `cargo clippy --release --locked --manifest-path C/Cargo.toml --all-targets -- -D warnings` and `cargo fmt --check` exit 0. [EVIDENCE: two final runs each 16 of 16 `ok` lines, count 205,553 before and after each; clippy and fmt exit 0]
- [x] T016 Validate the packet (`spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` prints `RESULT: PASSED`. [EVIDENCE: with the draft auto-repair off, printed `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED` after the graph metadata alone was refreshed with the backfill script; `goal.md` unchanged]

### Additions on "leave nothing open" (2026-12-08)

Added after the review gate approved the phase at 96/100, on the operator's instruction "leave nothing open".

- [x] T017 Make `case_dir` return a `CaseDir` drop guard shaped like `Scratch` in `C/tests/chat.rs`, drop the pass-only removal from its callers, and make the `suspend`, `silent` and `launcher` cases' folders through it (`C/tests/pty_smoke.rs`). Verify: a throwaway panicking case's `case_dir` folder is gone after `T --test pty_smoke throwaway`, and the throwaway case is deleted. [EVIDENCE: on the old `case_dir` the folder `bots-tui-pty-throwaway-panic-57658` stayed; on the guard `ls` matched nothing; `grep -c throwaway` on the file prints 0]
- [x] T018 Wrap the 114-column `//!` line at 100 columns (`C/src/layout/palette.rs`). Verify: each `//!` line counts 100 characters or fewer. [EVIDENCE: three lines of 94, 95 and 15 columns]
- [x] T019 Remove the chat send's stderr file name once the send holds both handles, read it through the screen's own handle, and add a test that fails while the name stands mid-send (`C/src/cli/write.rs`, `C/src/cli/mod.rs`). Verify: `T --lib a_send_in_flight` prints `test result: ok`, and `ls "$TMPDIR" | grep -c bots-ui-chat` does not grow over `T --test chat quit_does_not_wait`. [EVIDENCE: the test failed on the old send and passes on the fix; the quit test took the count from 1,662 to 1,663 before the fix and left it at 1,663 after]
- [x] T020 Rerun the gates on the final code (`C/Cargo.toml`, `C/design/write-frames.sh`). Verify: two suite runs print only `ok` result lines, clippy with `-D warnings` and `cargo fmt --check` exit 0, and `write-frames.sh` exits 0 with no `still failing:` line. [EVIDENCE: two runs each 16 of 16 `ok` lines, 1,301 passed in all, library `655 passed`, exit 0, `bots-ui-chat` 1,662 and `bots-tui-pty-*` 577 before and after each; clippy exit 0; fmt exit 0; write-frames exit 0 with no `still failing:` line; `validate.sh --strict` printed `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED` after the graph metadata alone was refreshed with the backfill script, `goal.md` byte-identical to its state before this work]
- [x] T021 Read a state word as calm on the health page by the bots column's set, from one shared `calm_state_word`, with a test written first that fails on the old code (`C/src/model.rs`, `C/src/state/health.rs`, `C/src/components/sidebar.rs`). Verify: `T --lib health` prints `test result: ok` with `health_the_calm_words_of_the_bots_column_leave_the_page_calm ... ok`. [EVIDENCE: on the old code `test result: FAILED. 0 passed; 1 failed`, the page drawing `never-run`, `completed` and `held` blocks; on the fix `test result: ok. 10 passed; 0 failed`; the older-payload test now names `launchd-failed` and not `never-run`]
- [x] T022 Quote the real park line in BOT-190's turn 3 and read the leaf against the fixed code (`P/terminal-screen/health-page.md`, `P/manual-testing-playbook.md`). Verify: the validator prints `PASS` with `violations=0`. [EVIDENCE: the quote now reads `bots: pb-ask run <run id> is waiting on a decision: item <item id>. See bots inbox.`, from `describeOutcome` in `.skilled/bin/bots.cjs`, written to stdout; validator `PASS ... scenarios=170 ... violations=0 warnings=0`]
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the changed frames and goldens read as `spec.md` section 5 says
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance criteria**: See `acceptance-criteria.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist
<!-- FILL: Fill each checklist section below. GOOD: Each CHK line names the command that answers it. WEAK: The checklist is done. -->

<!-- ANCHOR:protocol -->
## Verification Protocol
<!-- FILL: Keep the three rows and add the rule this packet uses for a blocked task. GOOD: P0 blocks close. P1 needs a recorded reason. WEAK: Follow the priorities. -->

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
<!-- FILL: Write one check per setup fact, each with a command. GOOD: CHK-001 [P0] The start commit is in `goal.md` section 4. WEAK: Setup is ready. -->

- [x] CHK-001 [P0] Requirements documented in spec.md: `rg -c '^\| REQ-' spec.md` prints 17 [EVIDENCE: printed 12 at close, 15 after the first three additions on "leave nothing open", 17 after the calm set and the BOT-190 quote]
- [x] CHK-002 [P0] Technical approach defined in plan.md: `rg -n 'The focus rule' plan.md` prints the rule's section [EVIDENCE: printed `83:### The focus rule`]
- [x] CHK-003 [P1] Dependencies identified and available: the baseline suite in T001 ran green [EVIDENCE: the baseline printed 16 `ok` lines, library `640 passed`, exit 0]
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] Clippy with `-D warnings` exits 0 over all targets [EVIDENCE: exit 0 on the final code]
- [x] CHK-011 [P0] `cargo fmt --check` over the crate exits 0 [EVIDENCE: exit 0 on the final code]
- [x] CHK-012 [P1] Every missing field falls back under a test: an older status row, no status read, a status read that failed, a terminal that never reports focus [EVIDENCE: `status_row_without_health_fields_parses_empty`, `health_an_older_payload_names_only_its_state_words`, `health_no_read_a_failed_read_and_an_older_read_each_say_so` and the unknown-focus halves of the seen-mark and bell tests]
- [x] CHK-013 [P1] Code follows project patterns: the state module answers, the reducer acts, the components draw, and no comment names a spec, phase, task or finding id [EVIDENCE: `state/health.rs` answers, `update/shell.rs` acts, `components/health_page.rs` draws; a scan of the new code for spec, task, finding and playbook ids found none]
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] Every acceptance row has a passing test or command behind it [EVIDENCE: each row of acceptance-criteria.md names its command and the output observed on 2026-12-08]
- [x] CHK-021 [P0] Each changed frame and golden line read after `write-frames.sh` shows the intended cell [EVIDENCE: the 484 golden lines this change moved were read against a copy regenerated without the `Alt+S` rows; write-frames changed neither mockup]
- [x] CHK-022 [P1] Edge cases tested: unknown focus, a focus gain on another bot, an older payload, an `ok` bot with no detail, no down listener, no status read, escape characters in payload text [EVIDENCE: unknown focus in both seen and bell tests, a focus gain with `beta` shown, an older row and payload, an `ok` bot with no block, a read with no down listener, no read, a failed read and escape characters each have a test]
- [x] CHK-023 [P1] Nothing writes: opening, scrolling and closing the page return no effect that writes [EVIDENCE: `health_alt_s_opens_the_page_and_three_keys_close_it` asserts `press` returns no effect on open and on each close, and `scroll_help` returns nothing]
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS
<!-- FILL: Write this section when the packet fixes a reported finding. Delete it otherwise. GOOD: CHK-FIX-001 [P0] Every finding names one class. WEAK: All findings handled. -->

- [x] CHK-FIX-001 [P0] Finding class named for the temp folder leak [EVIDENCE: class `cross-consumer`: two helpers make every `bots-tui-*` folder and their callers decided its life, so the fix sits in the two producers and each caller that drops early]
- [x] CHK-FIX-002 [P0] Same-class producers listed: `rg -n 'temp_dir\(\)' C/src C/tests` covers every temp folder the tests make [EVIDENCE: the search lists `test_dir` and `fixture`, which now drop-guard their folders; `chat.rs`'s `bots-tui-files-*` and `external_editor.rs`'s `bots-tui-editor-*`, already behind a `Scratch` drop guard; and about thirty `bots-tui-pty-*` folders in `pty_smoke.rs`. On "leave nothing open" `case_dir` now returns a `CaseDir` drop guard used by its eight callers and the `suspend`, `silent` and `launcher` cases; 26 other hand-rolled pty cases still remove their folder with `remove_dir_all` at the case's end, so one of those that panics midway still leaves its folder. Four full runs left 0 new `bots-tui-*` folders]
- [x] CHK-FIX-003 [P0] Consumer inventory completed: every caller of `test_dir` and `fixture` keeps its guard for the life of its test [EVIDENCE: every `test_dir` and `fixture` call binds its guard; the helpers that build one (`menu_filter_after`, `flow`, `sent`, `draw_first_frame_into`) keep it to their end, and `typing_app` now returns it]
- [x] CHK-FIX-004 [P0] Security, path, parser or redaction surface: the page's payload text through `printable`, with an adversarial test [EVIDENCE: `health_payload_text_passes_through_printable` with escape, bell and direction-override characters]
- [x] CHK-FIX-005 [P1] Matrix axes listed: focus (unknown, focused, unfocused) by effect (seen mark, notice) [EVIDENCE: unknown, focused and unfocused each tested against the seen mark and the notice]
- [x] CHK-FIX-006 [P1] Process-wide state: the guard's mode flags and the shared temp folder [EVIDENCE: `FOCUS` is reset with `MOUSE` and `SCHEME` in `install_reporting` and `restore`; the temp count is read with a marker per run, since other worktrees share the folder]
- [x] CHK-FIX-007 [P1] Evidence pinned to the diff of the crate files against the pre-phase copies [EVIDENCE: the golden delta was taken against a scratch copy of the crate, and the four suite runs and their counts are recorded in implementation-summary.md]
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No hardcoded secrets: the change adds a mode, a state field, a page and test guards [EVIDENCE: the diff adds no credential, token or path outside the crate's temp folder]
- [x] CHK-031 [P0] Input validation implemented: every payload string on the page passes through `printable` [EVIDENCE: `health_rows` passes every payload string through `printable` once, under test]
- [x] CHK-032 [P1] The page runs nothing: the fix command is text, and no page key returns a writing effect [EVIDENCE: `HEALTH_ROWS` binds only scroll, close, redraw, suspend and exit; `OpenHealth` returns no effect]
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec, plan and tasks name the same key `Alt+S`, the same focus rule and the same files [EVIDENCE: spec.md, plan.md and tasks.md name `Alt+S`, the focus rule and the same files; AC-004 and T006 now name the end-to-end test]
- [x] CHK-041 [P1] Each new type, function, variant and guard carries a doc comment that states its durable why [EVIDENCE: `Focus`, `Health`, `HealthRow`, `LaunchdJob`, `HEALTH_ROWS`, `install_reporting`, `TestDir` and the `Fixture` guard each carry a doc comment with its reason]
- [x] CHK-042 [P2] Playbook leaves updated where a quote changed, and the search result recorded [EVIDENCE: the search over `P` for menu counts, key lists and bell turns found BOT-065's `1 of 21` and twenty-one entries, and BOT-070's and BOT-103's bell turns; all three are corrected]
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Temp files outside the repository: logs and copies in the session scratchpad [EVIDENCE: logs, copies and the golden baseline crate live in the session scratchpad]
- [x] CHK-051 [P1] scratch/ cleaned before completion: it holds only `.gitkeep` [EVIDENCE: `ls -a scratch` lists only `.gitkeep`]
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary
<!-- FILL: Count the boxes by priority and write the three totals. GOOD: P0 12, P1 13, P2 1. WEAK: Most items done. -->

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-08
<!-- /ANCHOR:summary -->

---
