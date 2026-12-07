---
title: "Tasks: Phase 3: runtime faults"
description: "Four setup tasks, twelve implementation tasks and fifteen verification tasks that fix four runtime faults in the bots queue, the dispatch group and the deep-loop lock, each with the test that decides it."
trigger_phrases:
  - "runtime faults tasks"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: runtime faults

<!-- SPECKIT_LEVEL: 3 -->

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

`B` is `.skilled/skills/system-skilled-bots/runtime`. `L` is `.skilled/skills/system-deep-loop/runtime`. Each worker named below is a DeepSeek V4.1 Flash max worker through `pi-worker.sh`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Capture both baselines under the suite lock. Verify: bots `74 passed` files and `1654 passed` tests, deep-loop `4078 passed`, `2 failed`, `11 skipped`.
- [x] T002 Confirm each Fable citation for 4.2, 1.1, 1.2 and 1.4 in code (`spec.md` Measured Behavior). Verify: the `rg` there prints the six cited lines.
- [x] T003 Write the `fast-check` rollback in `spec.md`, then install it (`B/package.json`). Verify: `grep fast-check B/package.json` prints `"fast-check": "4.11.0"`.
- [x] T004 Write the property test (`B/tests/queue-property.vitest.ts`). Verify: it passes on the old code, and a mutation that releases orphaned claims fails it with `dispatched after it was final`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T005 Red tests for 1.1, 1.4 and 1.2 (`B/tests/busy-wait.vitest.ts`, `B/tests/pid-reuse.vitest.ts`, `B/tests/dispatch-group.vitest.ts`, `L/tests/unit/loop-lock-start-token.vitest.ts`, `L/tests/unit/executor-audit-async-parity.vitest.ts`). Verify: each fails on the old code, red output in `implementation-summary.md`.
- [x] T006 [P] Start token in the loop lock, worker w1 (`L/lib/deep-loop/loop-lock.ts`). Verify: `npx vitest run tests/unit/loop-lock-start-token.vitest.ts tests/unit/loop-lock.vitest.ts tests/unit/loop-lock-cli.vitest.ts` prints `36 passed`.
- [x] T007 [P] Async runner parity, worker w2 (`L/lib/deep-loop/executor-audit.ts`). Verify: parity, process group and executor-audit tests print `104 passed`.
- [x] T008 [P] Busy bot wait, worker w3 (`B/lib/request-record.ts`, `request-queue.ts`, `request-drain.ts`). Verify: busy-wait and property tests pass.
- [x] T009 Update the tests whose asserted behaviour changed (`B/tests/retry.vitest.ts`, `B/tests/resume.vitest.ts`). Verify: both print `11 passed`.
- [x] T010 [P] Claim owner start token, worker w4 (`B/lib/request-queue.ts`). Verify: pid-reuse, orphan-race, request-queue, property and busy-wait tests print `27 passed`.
- [x] T011 [P] Async bots dispatch, worker w5 (`B/lib/dispatch.ts`, one line of `runner.ts`). Verify: dispatch-group cases one and two pass.
- [x] T012 Heartbeat lease and lease token, worker w6 (`B/lib/runner.ts`). Verify: dispatch-group, runner, apps, runner-kill, race and runner-hardening print `111 passed`.
- [x] T013 Grace timer keeps the group SIGKILL after the leader exits (`L/lib/deep-loop/executor-audit.ts`), red first. Verify: the SIGTERM-ignoring grandchild case passes.
- [x] T014 Rename the drain clock to `clock` so `scheduledDrain`'s `now: Date` cannot reach it (`B/lib/request-drain.ts`). Verify: `npm run typecheck` prints no error.
- [x] T015 Move the runner and apps test mocks to the async runner (`B/tests/runner.vitest.ts`, `B/tests/apps.vitest.ts`). Verify: both pass.
- [x] T016 Stub directive `STUB:grandchild=<seconds>` for the scenario (`B/tests/fixtures/stub-executor/codex-stub.cjs`). Verify: BOT-092 stub run reads a real grandchild pid.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T017 Full gates under the suite lock. Verify: bots `78 passed` files, `1667 passed` tests, typecheck clean. Deep-loop `4090 passed`, `0 failed`.
- [x] T018 [P] Docs, workers d1 to d7 (`ARCHITECTURE.md`, `USER-GUIDE.md`, `feature-catalog/requests/queue-drain.md`, `feature-catalog/runs/bot-runner.md`, `runtime/tests/README.md`, deep-loop `references/state-format.md` and `feature-catalog/executor/executor-audit.md`). Verify: each ARCHITECTURE citation into a changed file prints its target line.
- [x] T019 Re-anchor the citations the code changes shifted (`ARCHITECTURE.md`, two playbook files). Verify: 41 moved by exact line text, two by hand.
- [x] T020 [P] Playbook scenarios BOT-091 to BOT-093 and their root entries, workers s1 to s4. Verify: the validator prints `scenarios=91` and `violations=0`.
- [x] T021 Run each scenario with the stub and with `cli-pi` GLM 5.3 Flash through DeepSeek workers in clean detached tmux sessions (`evidence/scenario-runs.md`). Verify: `rg -c '^\| BOT-(091|092|093) \|' evidence/scenario-runs.md` prints `6`, each PASS. The first live attempts exposed three scenario defects, fixed and rerun.
- [x] T022 Strict validation of this folder. Verify: `RESULT: PASSED` with `Errors: 0  Warnings: 0`.

### Review round 1 fixes

Each red and green output is under `evidence/r1/`. A finding whose code was already right but untested was shown red by a mutation of that code, restored before the green run.

- [x] T023 Merge `system-skilled-bots` and renumber this lane's scenarios to BOT-091, BOT-092 and BOT-093 (`manual-testing-playbook/`). Verify: the validator prints `scenarios=93` and `violations=0` after the merge.
- [x] T024 A lease never looks free while its holder refreshes it: `refreshLoopLockInPlace` in the loop lock, used by the run's heartbeat through `refreshRunLease` (`L/lib/deep-loop/loop-lock.ts`, `B/lib/runner.ts`). Verify: `B/tests/lease-refresh-window.vitest.ts` red `{ wins: 6, refreshFailures: 5378 }`, then `1 passed`.
- [x] T025 The grace SIGKILL lands when the caller exits inside the grace, an unread prompt costs no EPIPE crash and a wrap-up error rejects (`L/lib/deep-loop/executor-audit.ts`). Verify: `L/tests/unit/executor-audit-async-faults.vitest.ts` red `2 failed`, `2 errors` (EPIPE and the sink error unhandled), then `3 passed`.
- [x] T026 The bots grandchild test fails without the group kill (`B/tests/dispatch-group.vitest.ts`). Verify: with `killProcessGroup` signalling the pid alone it fails `expected 30621 to be less than 10000`, restored it passes.
- [x] T027 Tests for the start token in `closeKilledRun` and the heartbeat (`B/tests/lease-heartbeat.vitest.ts`, `leaseHeartbeatMs` in `B/lib/runner.ts`). Verify: with the token dropped and the refresh emptied both fail, restored `2 passed`.
- [x] T028 The activity read and the loop-lock CLI judge liveness by the lease start token (`B/lib/status.ts`, `L/scripts/loop-lock.cjs`). Verify: `B/tests/live-run-token.vitest.ts` and `L/tests/unit/loop-lock-cli-start-token.vitest.ts` each red `1 failed | 1 passed`, then green.
- [x] T029 Scripted chat conversation to a busy bot, BOT-096 (`manual-testing-playbook/conversations/chat-to-busy-bot-waits.md`). Verify: the validator prints `scenarios=94` and `violations=0`, and the runs are in `evidence/scenario-runs.md`.
- [x] T031 Review round 2: an aged lease keeps the rename path up to one and a half TTLs, and a failed refresh prints one `lost its lease` line and stops refreshing (`L/lib/deep-loop/loop-lock.ts`, `B/lib/runner.ts`). Verify: `B/tests/lease-refresh-window.vitest.ts` aged case red `{ wins: 134, refreshFailures: 1023575 }` and `B/tests/lease-heartbeat.vitest.ts` log case red `expected [] to have a length of 1`, then both green (`evidence/r2/`).
- [x] T030 Docs for each change (`ARCHITECTURE.md`, `USER-GUIDE.md`, the runner and activity catalog pages, `runtime/tests/README.md`, deep-loop `state-format.md` and `executor-audit.md`). Verify: every re-anchored `runner.ts` citation prints its target line.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `evidence/scenario-runs.md` holds its scenario rows and the coordinator's review row reads pass (`evidence/review.md`)
<!-- /ANCHOR:completion -->

---

## AI Execution Protocol

### Pre-Task Checklist
Before each task:
1. [ ] `spec.md` scope unchanged, and the task's files are in this lane
2. [ ] `queue-property.vitest.ts` still passes
3. [ ] A behaviour fix has its red test run on the old code first
4. [ ] The doc that describes the behaviour is named for the same change

### Execution Rules
| Rule | Description |
|------|-------------|
| TASK-SEQ | Property test, then the busy wait, the pid token and the async dispatch, in that order |
| TASK-SCOPE | No change to `channel-terminal.ts`, `conversation.ts` or `bots.cjs` |
| TASK-VERIFY | Each task's Verify line is run and its output read before `[x]` |
| TASK-DOC | Mark a task `[x]` with its evidence as soon as it is verified |

### Status Reporting Format
`HANDOFF 003-runtime-faults <sha>` or `HELD at <step> (<reason>)`, then tasks done and held, workers and outcomes, gate numbers against the baseline, deviations and any operator question.

### Blocked Task Protocol
A blocked task is marked `[B]` with its blocker and the evidence, and the handoff becomes `HELD`.

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance criteria**: See `acceptance-criteria.md`
- **Source review**: `../../002-reference-repo-review/research/fable-review.md`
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

A blocked task is marked `[B]` with its blocker named, and holds the handoff.
<!-- /ANCHOR:protocol -->

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements in `spec.md` section 4, each with a command.
- [x] CHK-002 [P0] Approach and ADRs in `plan.md`.
- [x] CHK-003 [P1] `fast-check` installed under Q142 with its rollback written first.
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `npm run typecheck` prints no error in both runtimes.
- [x] CHK-011 [P0] No added em dash and no spec path, task id or review item in an added code comment (scan of the diff printed nothing).
- [x] CHK-012 [P1] A refused key, an unreadable token and an unreadable inbox entry each fail safe (parity test, `ownerAlive`, `notDueYet`).
- [x] CHK-013 [P1] Each change sits in the module that owns the behaviour, in its existing style.
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Each fault test failed on the old code and passes now (`implementation-summary.md`).
- [x] CHK-021 [P0] Scenario runs recorded with the stub and an external executor: six PASS rows.
- [x] CHK-022 [P1] Edge cases: the age bound, a record with no token, a grandchild that ignores SIGTERM.
- [x] CHK-023 [P1] Property test seeded (20261205) and bounded (60 runs, 24 steps).
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Classes: 1.1 class-of-bug (every busy cause), 1.4 cross-consumer (claims and leases), 1.2 cross-consumer (shared executor contract).
- [x] CHK-FIX-002 [P0] Same-class producers: `TRANSIENT_CAUSES` holds both busy causes, and both pid readers (`pidAlive`, `isStaleLoopLock`) and `closeKilledRun` take the token.
- [x] CHK-FIX-003 [P0] Consumers listed in `plan.md` Affected Surfaces, the blocking runner's callers included.
- [x] CHK-FIX-004 [P0] Adversarial cases: a forged token, a missing token, a pid with no process, a locale and time zone change.
- [x] CHK-FIX-005 [P1] Matrix: busy cause by source (webhook, chat), token present or absent, leader dies or ignores SIGTERM.
- [x] CHK-FIX-006 [P1] The token test changes `TZ` and `LC_ALL` in the test process and reads the same token.
- [x] CHK-FIX-007 [P1] Evidence pinned: red outputs in `implementation-summary.md` and run logs in `evidence/scenario-runs.md`, both in the handoff commit.
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No secret written: the scenario runs pass the gateway key by name, never its value.
- [x] CHK-031 [P0] `notBefore` and `deferrals` are validated on read, and a caller key outside the gate throws before any receipt in the async runner.
- [x] CHK-032 [P1] The environment gate is the same function for both runners.
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md` agree.
- [x] CHK-041 [P1] Each new constant and function carries a comment that states its why.
- [x] CHK-042 [P2] `runtime/tests/README.md` lists the four new test files.
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Worker prompts and run output live under `.skilled/skills/.state/vibe-runs/c003/` (git-ignored), scenario worlds under `/tmp/b3scen.*`.
- [x] CHK-051 [P1] Each scenario's last step removed its world. The `/tmp/b3scen.*` run folders hold only the logs and stay as evidence. No stray process or tmux session is left.
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 11 | 11/11 |
| P1 Items | 14 | 14/14 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-05
<!-- /ANCHOR:summary -->

---



