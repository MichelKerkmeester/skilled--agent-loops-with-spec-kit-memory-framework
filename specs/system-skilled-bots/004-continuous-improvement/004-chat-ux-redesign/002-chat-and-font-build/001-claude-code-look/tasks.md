---
title: "Tasks: Claude Code look for the bots screen"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "claude code look tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Claude Code look for the bots screen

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
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Record the baseline: the crate's test count and the five golden files at `164d7c60536` (`scratch/baseline.txt`). Verify: `cargo test --locked` exits 0 and its pass count is in `scratch/baseline.txt`.
- [ ] T002 [P] List every role and glyph the C frames use and the sheet entry each maps to (`scratch/role-map.md`). Verify: `rg -c '^\| ' scratch/role-map.md` prints at least 12.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 Write the failing sheet test for the Claude Code roles, then set the system and dark inks and the light sheet's darker roles (`bots-tui/src/style/sheet.rs`). Verify: the test failed before the change and `cargo test --locked style::` passes after it.
- [ ] T004 Rewrite the goldens and gallery for the palette alone and commit them on their own (`bots-tui/tests/golden/`). Verify: `git diff --stat` for that commit names only the sheet and frame files.
- [ ] T005 Write failing goldens for the open transcript, then drop the chat box and draw the `▎` bar, the sender row and the `●` reply mark (`bots-tui/src/components/turn.rs`, `pane_frame.rs`). Verify: the chat goldens at 132x30 and 80x24 match the C rows.
- [ ] T006 Write a failing test for a ten-line draft, then draw the rounded input frame naming the bot and raise `COMPOSER_MAX_ROWS` to 6 (`bots-tui/src/components/composer.rs`, `style/metrics.rs`). Verify: the test shows six rows and `↑ 4 more lines`.
- [ ] T007 Write failing tests for the status line at widths 80 and 132 and outside git, then add the branch read and the line (`bots-tui/src/state/context.rs`, `components/chat_status.rs`, `screens/chat.rs`, `layout/chat.rs`). Verify: width 80 drops the keys, a folder with no `.git` drops the branch, both tests pass.
- [ ] T008 [P] Write a failing golden for the bot list, then draw it with no box behind one thin rule on every tab (`bots-tui/src/components/sidebar.rs`). Verify: the four tab goldens show the rule and no box corner.
- [ ] T009 [P] Write a failing test for the line-counting chip and the failed-send row, then change both (`bots-tui/src/components/scroll_marker.rs`, `turn.rs`). Verify: a tall reply shows `lines above` and a failed send shows `Enter sends it again`.
- [ ] T010 Write a failing test for the icon tier, then add the Nerd Font field, the `--nerd-font` flag and today's mark as the fallback (`bots-tui/src/style/look.rs`, `app.rs`, `main.rs`). Verify: with the flag the bot icon draws, without it today's mark draws, with `--ascii` the stand-in draws.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T011 Run the whole crate suite and clippy (`bots-tui/`). Verify: `cargo test --locked` and `cargo clippy --locked --all-targets -- -D warnings` exit 0, and the pass count is above the T001 count.
- [ ] T012 Capture the release binary on the stub at 132x30 and 80x24 and set it beside the C frames (`scratch/captures/`). Verify: the sheet shows the same rows in the same roles.
- [ ] T013 Write the look scenario and run it on an external executor CLI (`manual-testing-playbook/`). Verify: the playbook validator prints `PASS` and the run's verdict is recorded in `goal.md`.
- [ ] T014 Validate this phase (`validate.sh --strict`). Verify: `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed: the capture beside the C frames and the executor scenario
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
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
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] Requirements documented in spec.md
- [ ] CHK-002 [P0] Technical approach defined in plan.md
- [ ] CHK-003 [P1] Dependencies identified and available
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] Code passes lint/format checks
- [ ] CHK-011 [P0] No console errors or warnings
- [ ] CHK-012 [P1] Error handling implemented
- [ ] CHK-013 [P1] Code follows project patterns
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] All acceptance criteria met
- [ ] CHK-021 [P0] Manual testing complete
- [ ] CHK-022 [P1] Edge cases tested
- [ ] CHK-023 [P1] Error scenarios validated
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-FIX-001 [P0] Each actionable finding has a finding class: `instance-only`, `class-of-bug`, `cross-consumer`, `algorithmic`, `matrix/evidence`, or `test-isolation`.
- [ ] CHK-FIX-002 [P0] Same-class producer inventory completed, or instance-only status proven by grep.
- [ ] CHK-FIX-003 [P0] Consumer inventory completed for changed helpers, policies, schema fields, response fields, docs, and tests.
- [ ] CHK-FIX-004 [P0] Security/path/parser/redaction fixes include adversarial table tests for delimiter, joined-input, outside-root, no-op, and fallback cases.
- [ ] CHK-FIX-005 [P1] Matrix axes and row count are listed before completion is claimed.
- [ ] CHK-FIX-006 [P1] Hostile env/global-state variant executed when tests or code read process-wide state.
- [ ] CHK-FIX-007 [P1] Evidence is pinned to a fix SHA or explicit diff range, not a moving branch-relative range.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] The branch read runs `git` with a fixed argv and no shell: `rg -n 'Command::new\("git"\)' bots-tui/src/state/context.rs` prints one line and no `sh -c`.
- [ ] CHK-031 [P0] No capture holds a key, token or account name.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] Spec/plan/tasks synchronized
- [ ] CHK-041 [P1] Code comments adequate
- [ ] CHK-042 [P2] README updated (if applicable)
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] Temp files in scratch/ only
- [ ] CHK-051 [P1] scratch/ cleaned before completion
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 0/12 |
| P1 Items | 12 | 0/12 |
| P2 Items | 1 | 0/1 |

**Verification Date**: 2026-12-07
<!-- /ANCHOR:summary -->

---



