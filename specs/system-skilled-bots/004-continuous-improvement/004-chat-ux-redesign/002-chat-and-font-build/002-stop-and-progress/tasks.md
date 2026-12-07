---
title: "Tasks: Stop a chat send and show its progress"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "stop and progress tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Stop a chat send and show its progress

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

- [ ] T001 Record the baseline test counts of both suites at the phase's start commit (`scratch/baseline.txt`). Verify: `npm test` and `cargo test --locked` exit 0 and both counts are in the file.
- [ ] T002 [P] Run one stub chat send and one real executor send and list the event words each run log ends on (`scratch/event-words.md`). Verify: the file lists at least three words with their source.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 Write a failing test for a scoped stop, then add the optional run id to `requestStop` (`runtime/lib/run-control.ts`). Verify: with two live runs of one bot, only the named run gets a stop file.
- [ ] T004 Write a failing test for the chat send's SIGTERM handler with a stub executor that sleeps, then add the handler (`.skilled/bin/bots.cjs`). Verify: the executor's process group is gone and the run record says stopped by the operator.
- [ ] T005 Write a failing test for the step lines, then make the chat send write `· <bot> · <step>…` on each change of event type, at most once a second (`.skilled/bin/bots.cjs`). Verify: a stub run with three event types writes three step lines.
- [ ] T006 Write a failing test for the step filter, then make `without_progress` drop every step line (`bots-tui/src/cli/write.rs`). Verify: three step lines and one warning leave the warning only.
- [ ] T007 Write a failing test for a send that is stopped, then make the send wait in poll steps, read new step lines and signal its child on a stop flag (`bots-tui/src/cli/write.rs`, `cli/child.rs`, `data.rs`). Verify: a fixture that sleeps exits on the flag and reports stopped.
- [ ] T008 Write a failing key test, then map Esc to stop when a send is pending and to leave otherwise (`bots-tui/src/keys/chat.rs`, `update/chat.rs`). Verify: both cases pass, and a second Esc during a stop does nothing.
- [ ] T009 Write failing goldens, then show the step in the working line and draw a stopped turn (`bots-tui/src/components/working_line.rs`, `turn.rs`). Verify: the goldens show `using a tool… 14s` and a stopped turn not drawn in red.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T010 Run both suites, the typecheck and clippy (`runtime/`, `bots-tui/`). Verify: all exit 0 and each count is above its T001 count.
- [ ] T011 Stop a live send and watch the steps in the release binary on the stub in tmux (`scratch/captures/`). Verify: the turn says stopped, `bots status` shows the run stopped and a second run of the bot still live.
- [ ] T012 Write the stop and progress scenarios and run them on an external executor CLI (`manual-testing-playbook/`). Verify: the playbook validator prints `PASS` and both verdicts are recorded in `goal.md`.
- [ ] T013 Validate this phase (`validate.sh --strict`). Verify: `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed: the live run on this Mac and the executor scenarios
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

- [ ] CHK-030 [P0] No step line carries output text: the step map test feeds an event whose text holds a token and the line shows the step only.
- [ ] CHK-031 [P0] The screen signals only the pid of the child it spawned and that child's group: `rg -n "libc::kill" bots-tui/src/cli` shows no pid read from a file.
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



