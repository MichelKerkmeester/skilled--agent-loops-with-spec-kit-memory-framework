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

- [x] T001 Record the baseline test counts of both suites at the phase's start commit (`scratch/baseline.txt`). Verify: `npm test` and `cargo test --locked` exit 0 and both counts are in the file. Evidence: `scratch/baseline.txt`: crate 1248 passed; runtime 1886 tests at `e878cc348d2` on an archive copy, whose five Mistral Vibe failures pass in the worktree and are read as the copy's environment.
- [x] T002 [P] Run one stub chat send and one real executor send and list the event words each run log ends on (`scratch/event-words.md`). Verify: the file lists at least three words with their source. Evidence: `scratch/event-words.md` lists `system`, `assistant`, `result`, `text`, `final`, `step_start`, `step_finish` with sources; three real text-format runs on this Mac end on no event word.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Write a failing test for a scoped stop, then add the optional run id to `requestStop` (`runtime/lib/run-control.ts`). Verify: with two live runs of one bot, only the named run gets a stop file. Evidence: `requestStop` takes `runId?: string`; the two-lease test in `run-control.vitest.ts` passes.
- [x] T004 Write a failing test for the chat send's SIGTERM handler with a stub executor that sleeps, then add the handler (`.skilled/bin/bots.cjs`). Verify: the executor's process group is gone and the run record says stopped by the operator. Evidence: `watchSend` in `bots.cjs`; the SIGTERM test in `cli-chat.vitest.ts` passes.
- [x] T005 Write a failing test for the step lines, then make the chat send write `· <bot> · <step>…` on each change of event type, at most once a second (`.skilled/bin/bots.cjs`). Verify: a stub run with three event types writes three step lines. Evidence: `SEND_STEPS` and the step line in `bots.cjs`; the step line test passes with four lines.
- [x] T006 Write a failing test for the step filter, then make `without_progress` drop every step line (`bots-tui/src/cli/write.rs`). Verify: three step lines and one warning leave the warning only. Evidence: `progress_step` and `without_progress`; `every_step_line_is_dropped_and_a_warning_stays` passes.
- [x] T007 Write a failing test for a send that is stopped, then make the send wait in poll steps, read new step lines and signal its child on a stop flag (`bots-tui/src/cli/write.rs`, `cli/child.rs`, `data.rs`). Verify: a fixture that sleeps exits on the flag and reports stopped. Evidence: `chat_send_watched` and `watch_send` in `cli/write.rs`, `terminate` in `cli/child.rs`, the stop flag and `Msg::ChatProgress` in `data.rs`; `a_stop_flag_ends_a_send_that_honours_sigterm`, `a_send_that_ignores_sigterm_is_killed_after_the_grace`, `a_watched_send_reports_each_new_step` and `chat_stop_ends_the_send_after_its_step_arrives` pass, each written and seen failing first.
- [x] T008 Write a failing key test, then map Esc to stop when a send is pending and to leave otherwise (`bots-tui/src/keys/chat.rs`, `update/chat.rs`). Verify: both cases pass, and a second Esc during a stop does nothing. Evidence: The `Esc stop` row and `Action::StopSend`; `esc_stops_a_pending_send_and_a_second_esc_does_nothing` and `esc_leaves_when_no_send_is_out` pass.
- [x] T009 Write failing goldens, then show the step in the working line and draw a stopped turn (`bots-tui/src/components/working_line.rs`, `turn.rs`). Verify: the goldens show `using a tool… 14s` and a stopped turn not drawn in red. Evidence: The working line and the stopped turn; goldens `chat: a send at the tool step` and `chat: a run stopped by you`, and the working-line and turn unit tests, pass.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Run both suites, the typecheck and clippy (`runtime/`, `bots-tui/`). Verify: all exit 0 and each count is above its T001 count. Evidence: Clean env: runtime 1889 passed, typecheck exit 0; crate 1260 passed 0 failed; clippy `-D warnings` and `fmt --check` exit 0. Both counts are above T001's.
- [x] T011 Stop a live send and watch the steps in the release binary on the stub in tmux (`scratch/captures/`). Verify: the turn says stopped, `bots status` shows the run stopped and a second run of the bot still live. Evidence: `scratch/captures/t011-*.txt`: `starting… 3s`, `writing… 12s`, `stopping…`, `⊘ stopped by you`, the input back empty; `bots status` names `stopped-by-operator`; a second bot's run stayed alive (one bot holds one live lease, see `goal.md`).
- [x] T012 Write the stop and progress scenarios and run them on an external executor CLI (`manual-testing-playbook/`). Verify: the playbook validator prints `PASS` and both verdicts are recorded in `goal.md`. Evidence: BOT-186 and BOT-187 written, validator `PASS` 163 scenarios `violations=0`; a cli-pi DeepSeek V4.1 Flash worker ran both, PASS on the stub and on cli-pi llmgateway `glm-5.3-flash`.
- [x] T013 Validate this phase (`validate.sh --strict`). Verify: `RESULT: PASSED`. Evidence: `validate.sh --strict` on this phase printed `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the live run on this Mac and the executor scenarios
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

- [x] CHK-001 [P0] Requirements documented in spec.md Evidence: `spec.md` §3 and §4.
- [x] CHK-002 [P0] Technical approach defined in plan.md Evidence: `plan.md`.
- [x] CHK-003 [P1] Dependencies identified and available Evidence: The lease side file names its owner pid, which the send reads; tmux, the stub and `pi` were present.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Code passes lint/format checks Evidence: clippy `-D warnings` and `cargo fmt --check` exit 0; `npm run typecheck` exit 0.
- [x] CHK-011 [P0] No console errors or warnings Evidence: The crate builds with no warning.
- [x] CHK-012 [P1] Error handling implemented Evidence: A failed wait kills the group and reports -1; a child that ignores SIGTERM is killed after the grace.
- [x] CHK-013 [P1] Code follows project patterns Evidence: The send polls as `wait_with` does; the stop goes through the runtime's own stop file.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met Evidence: Every row of `acceptance-criteria.md` is Met.
- [x] CHK-021 [P0] Manual testing complete Evidence: The T011 live stop and BOT-186 and BOT-187 on two variants.
- [x] CHK-022 [P1] Edge cases tested Evidence: A second Esc, Esc with no send, a child that ignores SIGTERM, a progress message for no send, a text-format run that stays on `working`.
- [x] CHK-023 [P1] Error scenarios validated Evidence: `a_send_that_ignores_sigterm_is_killed_after_the_grace`; a stopped send sets no failure line.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class: `instance-only`, `class-of-bug`, `cross-consumer`, `algorithmic`, `matrix/evidence`, or `test-isolation`. Evidence: Two findings in the build: Esc stop and Esc leave both listed on the footer, class `cross-consumer`; and the Activity read filing an operator stop under failed, class `class-of-bug`, reported as out of scope.
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed, or instance-only status proven by grep. Evidence: `rg -n 'Key::Esc' src/keys/chat.rs` lists the two typing Esc rows; the leave row now needs no send out.
- [x] CHK-FIX-003 [P0] Consumer inventory completed for changed helpers, policies, schema fields, response fields, docs, and tests. Evidence: Consumers of the Esc rows and the working line: `keys/tests.rs`, `tests/chat.rs`, `tests/chat/flow.rs`, `tests/panes.rs`, `tests/render_keys.rs`, the goldens and the chat frames; all updated. BOT-094 and the READMEs are left to the parent's docs pass.
- [x] CHK-FIX-004 [P0] Security/path/parser/redaction fixes include adversarial table tests for delimiter, joined-input, outside-root, no-op, and fallback cases. Evidence: `progress_step` parses a line: the filter test feeds step lines and a warning, and an unknown event word maps to `working`. No path or redaction change.
- [x] CHK-FIX-005 [P1] Matrix axes and row count are listed before completion is claimed. Evidence: Scenarios: two (stop, progress) by two variants (stub, external), four runs, all PASS.
- [x] CHK-FIX-006 [P1] Hostile env/global-state variant executed when tests or code read process-wide state. Evidence: The runtime suite ran under `env -i`, because the recursion guard reads the ancestry and the environment.
- [x] CHK-FIX-007 [P1] Evidence is pinned to a fix SHA or explicit diff range, not a moving branch-relative range. Evidence: Pinned to `b179b35245d`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No step line carries output text: the step map test feeds an event whose text holds a token and the line shows the step only. Evidence: The step line test's stub writes `Looked at the task` and the stderr holds no such text; `sendStep` reads only the event type.
- [x] CHK-031 [P0] The screen signals only the pid of the child it spawned and that child's group: `rg -n "libc::kill" bots-tui/src/cli` shows no pid read from a file. Evidence: `rg -n 'libc::kill' src/cli` shows `child.id()` in `terminate` (`child.rs:144`) and the group of that id in `kill_tree` (`child.rs:131`), so the product code reads no pid from a file. The third hit, `cli/mod.rs:772`, is a test that reads the fake CLI's group from its log and sends signal 0, which only asks whether the group is gone.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized Evidence: `spec.md` names the files that followed; tasks and plan agree.
- [x] CHK-041 [P1] Code comments adequate Evidence: Comments give the reason and carry no ids.
- [x] CHK-042 [P2] README updated (if applicable) Evidence: Deferred to the parent phase 003 docs pass, with BOT-094.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only Evidence: Captures, verdicts and notes are under `scratch/`.
- [x] CHK-051 [P1] scratch/ cleaned before completion Evidence: `scratch/` holds only the evidence kept: baseline, event words, captures and verdicts.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 12 | 12/12 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-07
<!-- /ANCHOR:summary -->

---



