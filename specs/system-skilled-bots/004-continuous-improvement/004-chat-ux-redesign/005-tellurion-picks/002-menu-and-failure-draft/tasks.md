---
title: "Tasks: Phase 2: menu-and-failure-draft"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "menu and failure draft tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: menu-and-failure-draft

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

`C` is `.skilled/skills/system-skilled-bots/runtime/bots-tui`. `T` is `cargo test --release --locked --manifest-path C/Cargo.toml`. `P` is `.skilled/skills/system-skilled-bots/manual-testing-playbook`. Every command runs from the repository root.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Capture the crate suite's baseline before any edit (`C/Cargo.toml`). Verify: `T 2>&1 | grep -E '^test result|FAILED|panicked'` prints only `ok` lines, the library line `633 passed`.
- [x] T002 Record the measured lines in the Measured Behavior block (`spec.md`). Verify: `rg -n "Key::Char\('a'\)" C/src/keys` prints nothing and exits 1 before the change.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T003 Add `Command::Answer(ItemId)` and one `answer` entry per waiting item after the commands and before the keys, its detail through `printable` (`C/src/state/palette.rs`). Verify: `T --lib --no-run` exits 0.
- [x] T004 Split the `Alt+N` landing into `open_waiting` and run `Command::Answer` through it from `PaletteRun` (`C/src/update/lists.rs`, `C/src/update/shell.rs`). Verify: `T --lib alt_n` prints `test result: ok`.
- [x] T005 Test the menu's answer entries and their landing (`C/src/update/attention_tests.rs`). Verify: `T --lib attention_tests` prints `test result: ok` with the listing and landing tests in it.
- [x] T006 Add the initials matcher and the third ranking tier after the substring hits (`C/src/state/palette.rs`). Verify: `T --test render_keys` prints `test result: ok` with the initials ranking test in it.
- [x] T007 Return every matched position from the panel's matcher and draw each in the menu's bold, with a test (`C/src/components/palette_panel.rs`). Verify: `T --lib palette_panel` prints `test result: ok`.
- [x] T008 Add `failed_draft` and the `failed_run` fact the key rows hold on (`C/src/state/attention.rs`, `C/src/state/context.rs`, `C/src/state/mod.rs`). Verify: `T --lib --no-run` exits 0.
- [x] T009 Add `Action::AskFailed`, `When::FailedRun` and the two `a ask` rows (`C/src/keys/mod.rs`, `C/src/keys/shell.rs`). Verify: `T --lib keys` prints `test result: ok`.
- [x] T010 Land the draft in the composer under the set-aside rule and route the action to it (`C/src/update/chat.rs`, `C/src/update/mod.rs`). Verify: `T --lib attention_tests` prints `test result: ok` with the draft, set-aside and key-reach tests in it.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T011 Name the new export and tests in the module tables (`C/src/state/README.md`, `C/src/update/README.md`). Verify: `rg -n 'failed_draft' C/src/state/README.md` prints one line.
- [x] T012 Regenerate the frames and the goldens and read each changed line (`C/design/write-frames.sh`, `C/tests/golden`). Verify: the script exits 0 with no `still failing:` line, `BOTS_GOLDEN_WRITE=1 T --test golden` prints `test result: ok`, and `git diff -U0 -- C/design C/tests/golden` against the pre-phase copies changes only the key table's two new rows, the menu's `answer` rows with their counts and the footer row that gains `a ask`.
- [x] T013 Search the playbook for quoted menu lists, match highlights, footer rows and help rows the change alters, and fix each one it makes wrong (`P`). Verify: `rg -n 'Commands +[0-9]+ of [0-9]+|Alt\+N next waiting|answer |a ask' P` lists no quote that disagrees with the new screen, and `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS`.
- [x] T014 Run the whole crate suite and clippy (`C/Cargo.toml`). Verify: `T 2>&1 | grep -E '^test result|FAILED|panicked'` prints only `ok` lines and `cargo clippy --release --locked --manifest-path C/Cargo.toml --all-targets -- -D warnings` exits 0.
- [x] T015 Validate the packet (`spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` reports no error outside `implementation-summary.md`.
<!-- /ANCHOR:phase-3 -->

---

## Phase 4: Added on the operator's "leave nothing open"

- [x] T016 Arm an `answer` entry only on its bot's name, with the `ref` test, and move the ranking test's word-start row onto a bot name (`C/src/state/palette.rs`, `C/src/update/attention_tests.rs`, `C/tests/render_keys.rs`). Verify: `T --lib a_question_word` prints `test result: ok`, and against the old matcher it fails with `left: Some(Answer(ItemId("i1")))`, `right: Some(Key("r refresh"))`.
- [x] T017 Describe the `a ask` key, the `answer` entries and initials matching (`USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md`, `C/README.md`). Verify: `rg -c 'first letters|letters in order'` prints at least 1 in each of the four.
- [x] T018 Remove the three load flakes at their causes (`C/src/lib.rs`, `C/tests/pty_smoke.rs`, `C/src/cli/mod.rs`, `C/tests/fixtures/bots`). Verify: two and three copies of the `pty_smoke` binary run at once each print `test result: ok. 37 passed`, and `T` passes three runs in a row.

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

- [x] CHK-001 [P0] Requirements documented in spec.md: `rg -c '^\| REQ-' spec.md` prints 12 [EVIDENCE: printed 12 on 2026-12-08, the nine planned requirements and the three the operator's additions brought]
- [x] CHK-002 [P0] Technical approach defined in plan.md: `rg -n 'The set-aside rule' plan.md` prints the rule's section [EVIDENCE: printed `78:### The set-aside rule`]
- [x] CHK-003 [P1] Dependencies identified and available: the baseline suite in T001 ran green [EVIDENCE: T001 library line `633 passed`]
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] Clippy with `-D warnings` exits 0 over all targets [EVIDENCE: `cargo clippy --release --locked --all-targets -- -D warnings` exited 0 with no warning or error line after the additions]
- [x] CHK-011 [P0] `rustfmt --check --edition 2021` over the changed Rust files exits 0 [EVIDENCE: `cargo fmt --check` over the whole crate exited 0]
- [x] CHK-012 [P1] Every missing field falls back under a test: no waiting item, an item with an empty question, a failed run with no reason, a bot that is not a chat bot [EVIDENCE: `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:698` (no waiting item, and an empty question listed as `gamma: `), `:858` (no reason drafts `Run r9 failed. What went wrong?`, and a bot the Chat tab cannot reach leaves `a` doing nothing)]
- [x] CHK-013 [P1] Code follows project patterns: the state module answers, the reducer acts, the components draw, and no comment names a spec, phase, task or finding id [EVIDENCE: `failed_draft` and the matchers answer in `src/state`, `draft_failed_run` acts in `src/update/chat.rs`, the panel draws in `src/components/palette_panel.rs`; a grep of the added comment lines in `C/src` and `C/tests` for REQ, AC, CHK, task, spec-path and phase ids printed nothing and exited 1]
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] Every acceptance row has a passing test or command behind it [EVIDENCE: each row of acceptance-criteria.md names the test at file:line or the command and its observed output from 2026-12-08]
- [x] CHK-021 [P0] Each changed frame and golden line read after `write-frames.sh` shows the intended cell [EVIDENCE: the build's own rewrite was read at T012; after the additions `write-frames.sh` exited 0 with no `still failing:` line and left both mockups.md copies byte-identical to the copies taken before it ran, and the golden suite passed `8 passed` unchanged]
- [x] CHK-022 [P1] Edge cases tested: no waiting item, a needle with no hit, a contiguous hit beside an initials hit, a done row, a non-chat bot, a composer with a draft and with a draft and a stash [EVIDENCE: `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:698`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs:4978` (`qz` lists nothing, runs above initials), `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_panel.rs:345`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs:5054` (done row), `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:858` (non-chat bot), `:910` (draft, and draft with stash), `:783` (a question word that would have armed its answer)]
- [x] CHK-023 [P1] Nothing sends: the landing and the draft tests assert no answer or chat-send effect [EVIDENCE: `writes()` covers `Effect::Answer`, `Effect::Verb`, `Effect::ChatSend` and `Effect::ChatSendTo`, and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:748`, `:783`, `:858` and `:887` assert it false]
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS
<!-- FILL: Write this section when the packet fixes a reported finding. Delete it otherwise. GOOD: CHK-FIX-001 [P0] Every finding names one class. WEAK: All findings handled. -->

- [x] CHK-FIX-001 [P0] Finding class named: the review suggestion is `instance-only`, one producer, `entry_at_word_start`, reading an answer's question as a word start; each flake is its own instance with the cause named in implementation-summary.md
- [x] CHK-FIX-002 [P0] Same-class producers listed: `rg -n 'fn match_span|entry_at_word_start|entry_inside_word' C/src` covers every menu matcher [EVIDENCE: printed `palette.rs:201`, `:205`, `:274`, `:298` and `:320`, `palette_panel.rs:193` and the README line; `palette_armed` at `:274` and the ranking at `:201` both read the one fixed producer at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs:298`]
- [x] CHK-FIX-003 [P0] Consumer inventory completed: `rg -n 'Command::|palette_listed|open_waiting_after' C/src C/tests` lists every reader of the changed symbols [EVIDENCE: printed 103 lines; the one ranking test that leaned on a question word at a word start, `tests/render_keys.rs:4978`, was moved onto a bot name, and every other reader passed unchanged]
- [x] CHK-FIX-004 [P0] N/A: no security, path, parser or redaction change; every payload string passes through `printable`
- [x] CHK-FIX-005 [P1] Matrix axes listed: needle hit (word start, inside a word, initials, none) by entry kind (command, answer, key); failed source (Activity row, shown bot's last run, none) by composer (empty, draft, draft and stash) [EVIDENCE: the answer row now splits word start into bot name and question, the question cell proved by `attention_tests.rs:783`]
- [x] CHK-FIX-006 [P1] N/A for the menu and the draft: they read no process-wide state and the clock is `State.now`. The start-up sweep reads the shared temp folder, which is why it now runs on its own thread
- [x] CHK-FIX-007 [P1] Evidence pinned to the diff of the crate files against the pre-phase copies taken at the start commit `cd94e5bc204` with the previous phase's uncommitted work
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No hardcoded secrets: the change adds only words, a key and a draft line [EVIDENCE: the additions add a match rule, a thread, test waits and a fixture hold, no credential]
- [x] CHK-031 [P0] Input validation implemented: questions, bot names, run ids and reasons pass through `printable` [EVIDENCE: `palette.rs` builds the answer detail through `printable`, `attention.rs` `failed_line` cleans each part, and `attention_tests.rs:698` asserts `Merge?[31m now?`]
- [x] CHK-032 [P1] N/A: the screen has no auth surface in this change, and nothing sends without Enter
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec, plan and tasks name the same files, the same key `a ask` and the same draft line [EVIDENCE: spec.md section 3 lists the added files beside plan.md section 3, and `a ask` and `Run <run id> failed: <reason>. What went wrong?` read the same in spec.md, plan.md and the four skill documents]
- [x] CHK-041 [P1] Each new function, variant and condition carries a doc comment that states its durable why [EVIDENCE: `Command::Answer`, `initials_at`, `entry_at_word_start`, `failed_draft`, `failed_line`, `When::FailedRun` and `draft_failed_run` each carry one, and the sweep thread's comment in `src/lib.rs` says why it leaves the start-up path]
- [x] CHK-042 [P2] Playbook leaves updated where a quote changed, or the search result recorded [EVIDENCE: the search result is recorded in acceptance-criteria.md AC-009]
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Temp files outside the repository: the pre-phase copies sit in the session scratchpad [EVIDENCE: the frame copies and the stress-run logs sat in the session scratchpad]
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



