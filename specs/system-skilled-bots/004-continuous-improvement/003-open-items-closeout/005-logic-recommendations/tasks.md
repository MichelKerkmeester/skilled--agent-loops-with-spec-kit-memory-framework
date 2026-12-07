---
title: "Tasks: Phase 5: logic-recommendations"
description: "Three setup tasks, twelve implementation tasks and eleven verification tasks that build the run-control recommendations, from provider outage waits and postchecks to drain lanes and routine continuation."
trigger_phrases:
  - "logic recommendations tasks"
  - "run control tasks"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 5: logic-recommendations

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

`L` is `.skilled/skills/system-skilled-bots/runtime/lib`. `T` is `.skilled/skills/system-skilled-bots/runtime/tests`. `RT` is `.skilled/skills/system-skilled-bots/runtime`. `E` is this child's `evidence/`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Fast-forward the lane to the base (`git merge --ff-only system-skilled-bots`). Verify: `git log -1` names `b9800a3dc31`. Evidence: fast-forwarded to `b9800a3dc31`, the 004 close-out merge.
- [x] T002 Capture the baseline (`RT`). Verify: the baseline numbers are recorded. Evidence: bots runtime 81 files, 1731 tests; deep-loop 231 files, 4098 passed, 11 skipped (child 003's report); playbook scenarios=110 violations=0.
- [x] T003 List every caller of the shared `runAuditedExecutorCommandAsync` before editing. Verify: `rg -n runAuditedExecutorCommandAsync .skilled --glob '*.ts'`. Evidence: one production caller, `L/dispatch.ts:870`; test callers in `T/apps.vitest.ts`, `T/runner.vitest.ts` and four deep-loop unit files, listed in `implementation-summary.md`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 `abortSignal` on the async audited runner (`executor-audit.ts`). Verify: `executor-audit-abort.vitest.ts` red then green. Evidence: `E/red/abort-red.txt` (timed out at 30 s), green after.
- [x] T005 1.5 provider outage waits (`L/dispatch.ts`, `L/request-drain.ts`, `L/request-queue.ts`, `L/run-record.ts`, `L/routine-state.ts`, `L/delivery.ts`). Verify: `T/provider-wait.vitest.ts`. Evidence: `E/red/provider-wait-red.txt`, `E/red/provider-activity-red.txt`; 7 pass.
- [x] T006 1.11 postcheck (`L/definition.ts`, `L/runner.ts`). Verify: `T/postcheck.vitest.ts`. Evidence: `E/red/postcheck-red.txt`; 5 pass.
- [x] T007 1.7 no-update outcome (`L/dispatch.ts`, `L/runner.ts`, `L/delivery.ts`). Verify: `T/no-update.vitest.ts`. Evidence: `E/red/no-update-red.txt`; 5 pass.
- [x] T008 1.6 orphan triage, the safe half (`L/request-drain.ts`, `L/request-queue.ts`). Verify: `T/orphan-triage.vitest.ts` and the property test. Evidence: `E/red/orphan-triage-red.txt`, `E/red/property-mutation.txt`; 5 pass.
- [x] T009 1.8 harness session resume (`L/dispatch.ts`, `L/runner.ts`, `L/run-record.ts`). Verify: `T/session-resume.vitest.ts`. Evidence: `E/red/session-resume-red.txt`; 4 pass.
- [x] T010 1.9 stop and 1.13 stall and progress (`L/run-control.ts`, `L/runner.ts`, `L/status.ts`, `L/activity.ts`). Verify: `T/run-control.vitest.ts`. Evidence: `E/red/run-control-red.txt`; 6 pass.
- [x] T011 1.10 drain lanes (`L/request-drain.ts`, `L/repo-config.ts`). Verify: `T/drain-lanes.vitest.ts`. Evidence: `E/red/drain-lanes-red.txt`; 6 pass.
- [x] T012 1.12 until continuation (`L/routine.ts`, `L/runner.ts`, `L/run-context.ts`). Verify: `T/until-continue.vitest.ts`. Evidence: `E/red/until-continue-red.txt`; 5 pass.
- [x] T013 Inherited CLI and payload pieces (`.skilled/bin/bots.cjs`, `L/activity.ts`, `L/run-history.ts`, `L/status.ts`, `L/runner.ts`). Verify: `T/cli-logic.vitest.ts`, `T/cli-ui.vitest.ts`. Evidence: `E/red/cli-red.txt` (9 failed), then 33 pass.
- [x] T014 IO-31 flake (`T/runner.vitest.ts`). Verify: the case under a 300 ms hook budget. Evidence: `E/red/io31-hook-300-red.txt` (`Hook timed out in 300ms`), `E/io31-hook-300-green.txt` (passed).
- [x] T015 1.6 recovery preamble, opt-in by Q156 (`L/request-drain.ts`, `L/request-record.ts`, `L/runner.ts`, `L/dispatch.ts`, `L/definition.ts`). Verify: `T/orphan-recovery.vitest.ts`, BOT-154. Evidence: `E/r1/red.txt` 5 of 5 red, `E/r1/green.txt`; BOT-154 PASS on stub and pi.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T016 Scenarios BOT-140 to BOT-155 (`manual-testing-playbook/run-control/`). Verify: the validator prints `violations=0`. Evidence: `E/gates.txt`, scenarios=124 violations=0 warnings=0.
- [x] T017 Each scenario run on the stub and on pi GLM 5.3 Flash by a pi-worker DeepSeek worker. Verify: `E/scenario-runs.md`. Evidence: 28 final rows, 27 PASS and 1 SKIP (BOT-152 external, no built screen binary with the switch); two first-run FAILs on scenario text, fixed and rerun PASS.
- [x] T018 Docs: ARCHITECTURE, USER-GUIDE, creation reference, bots and deep-loop catalogs, drain header. Verify: `rg -n "stop|drainLanes|stall_minutes|postcheck" USER-GUIDE.md ARCHITECTURE.md`. Evidence: each names the new keys and verbs.
- [x] T019 Bots runtime gate. Verify: `suite-lock.sh ... npm test` and `npm run typecheck`. Evidence: `E/gates.txt`, 90 files, 1783 passed, exit 0; r3 `E/r3/gate-bots-npm-test.txt`, 95 files, 1811 passed, exit 0; typecheck exit 0 (`E/r3/gate-bots-typecheck.txt`).
- [x] T021 Review r1 fixes: P1-1 stall out of the streak, P1-2 stderr counts as work and silent kinds refuse `stall_minutes`, P1-3 logs committed as `.txt`, P2-1 to P2-7. Verify: `T/run-logic-review.vitest.ts`. Evidence: `E/r1/red.txt` (13 failed of 15 with the recovery file), `E/r1/green.txt` (15 passed).
- [x] T022 Changed scenarios rerun on stub and pi: BOT-140, 143, 145, 147, 148, 150, 154. Verify: `E/scenario-runs.md` section Review r1 reruns. Evidence: 14 rows, 14 PASS.
- [x] T023 `bots ui --no-motion` passthrough (`.skilled/bin/bots.cjs`). Verify: `T/cli-ui.vitest.ts`, BOT-152 stub. Evidence: `E/r1/no-motion-red.txt` (`unknown option: --no-motion`, exit 1), `E/r1/no-motion-green.txt` (26 passed); BOT-152 stub PASS, pi row left to child 010's rerun.
- [x] T024 Review r2 fixes: P0-1 a dead run's live child holds its claim and its bot's lease (`L/run-control.ts` `settleRunChild`, `onSpawn` through the shared runner), P2-2 recoveries counted apart from attempts, P2-3 an unknown interrupted run named as unknown, P2-1 NFR-R01, P2-4 AC-009. Verify: `T/orphan-live-child.vitest.ts`, `T/orphan-recovery.vitest.ts`, `T/runner-kill.vitest.ts`. Evidence: `E/r2/red.txt` (8 failed of 13, exit 1), `E/r2/green.txt` (13 passed, exit 0). Three suites that killed a run's owner and reclaimed its lease beside the still-working stub child (`T/runner-kill`, `T/isolation`, `T/lease-heartbeat`) now end that child first, because the bot stays busy while it works. The red run of the unknown-run prompt case failed on a test builder that lacked `--`, not on the behaviour; the drain-side case for an unnamed run was red on the behaviour.
- [x] T025 Review r3 fixes, each confirmed in code first: P2-1 the audited runner guards `onSpawn` with a try/catch (`executor-audit.ts`), and `onSpawn` in `L/runner.ts` names the child with a null start token before the `ps` read, then rewrites it with the token; P2-2 `settleRunChild` (`L/run-control.ts`) returns `ended` only once the group has no member after SIGKILL, else `working`; P2-3 `leftoverChildOf`, `leftoverChildren` and `stopLeftoverChildren` (`L/run-control.ts`), a `leftover-child` working row (`L/status.ts`, `L/activity.ts`), and `bots stop` ending it (`.skilled/bin/bots.cjs`). Verify: `executor-audit-abort.vitest.ts`, `T/leftover-child.vitest.ts`, `T/side-file-before-token.vitest.ts`. Evidence: red `E/r3/red-onspawn-throw.txt` (1 failed, exit 1), `E/r3/red-bots.txt` (4 failed of 4, exit 1); green `E/r3/green-onspawn-throw.txt` (4 passed), `E/r3/green-bots.txt` (10 files, 42 passed). `bots status` itself lists no running runs; the Working group is `bots activity`'s, which `status --with activity` and the screen read, so the row lands there. The stop test runs the CLI asynchronously, because a blocked test process leaves its own ended child an unreaped zombie that still counts as a group member.
- [x] T026 BOT-155 (new) and BOT-145 (rerun, `bots stop` changed) on stub and pi through pi-worker DeepSeek workers. Verify: `E/scenario-runs.md` section Review r3 runs. Evidence: 4 rows, 4 PASS; validator scenarios=126 violations=0.
- [x] T020 Deep-loop gate. Verify: `suite-lock.sh ... npm test` and `npm run typecheck`. Evidence: `E/gates.txt`, 232 files, 4099 passed, 11 skipped, exit 0; r3 `E/r3/gate-deeploop-npm-test.txt`, 232 files, 4102 passed, 11 skipped, exit 0; typecheck exit 0 (`E/r3/gate-deeploop-typecheck.txt`).
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks are `[x]`.
- [x] Every acceptance row but the review row is Met.
- [x] `validate.sh <child> --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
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

A blocked task is marked `[B]` with its blocker; a P0 blocker holds the handoff.
<!-- /ANCHOR:protocol -->

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Callers of the shared contract listed with file:line before the edit. Evidence: T003
- [x] CHK-002 [P1] Each item's premise checked against the code. Evidence: every Fable citation read; no item's premise was false
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Typecheck clean in both runtimes. Evidence: `E/gates.txt`
- [x] CHK-011 [P1] No code comment names a spec path, phase number or requirement id. Evidence: `git diff` grep for `specs/`, `BOT-1`, `Q1`, `REQ-` in comments found none
- [x] CHK-012 [P1] The new module stands alone. Evidence: `L/run-control.ts`, used by `bots.cjs`, `runner` and `status`
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Each item has red output kept. Evidence: thirteen files in `E/red/`
- [x] CHK-021 [P0] The full suites pass. Evidence: T019, T020
- [x] CHK-022 [P1] Edge cases: a stop before dispatch, a superseded continuation, a lane cap of 1, an orphan with no attempt left. Evidence: run-control, until-continue, drain-lanes and orphan-triage cases
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] The shared contract change is optional and additive. Evidence: deep-loop suite 4099 passed
- [x] CHK-FIX-002 [P0] Every orphan test that modelled a dispatched orphan plants dispatch evidence. Evidence: `T/race.vitest.ts`, `T/orphan-race.vitest.ts`, `T/queue-property.vitest.ts`
- [x] CHK-FIX-003 [P1] The exact-shape payload tests updated for the new fields. Evidence: `T/activity.vitest.ts`, `T/status.vitest.ts`, `T/definition.vitest.ts`
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] Live progress never carries output text. Evidence: `readRunProgress` reads size, time and an event word that passes `EVENT_WORD`
- [x] CHK-031 [P0] `runs show` rescans the answer for stored secrets. Evidence: `readRunAnswer` in `L/runner.ts`
- [x] CHK-032 [P1] `bots stop` is refused inside a bot run. Evidence: `stop` in `CHILD_REFUSED_VERBS`
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan, tasks and acceptance agree. Evidence: this file and `acceptance-criteria.md`
- [x] CHK-041 [P1] The docs describe every new key, verb and field. Evidence: T018
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in the session scratchpad or the gitignored run folder only. Evidence: worker runs under `.skilled/skills/.state/vibe-runs/005-scen/`
- [x] CHK-051 [P1] Raw scenario logs kept in `E/runs/` as committed `.txt` files with the key redacted. Evidence: every `LLMGATEWAY_API_KEY=` line reads `<redacted>`, and no file holds the key value
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 9 | 9/9 |
| P1 Items | 11 | 11/11 |
| P2 Items | 0 | 0/0 |

**Verification Date**: 2026-12-05
<!-- /ANCHOR:summary -->

---
