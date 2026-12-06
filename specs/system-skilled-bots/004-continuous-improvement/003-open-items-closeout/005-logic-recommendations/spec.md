---
title: "Feature Specification: Phase 5: logic-recommendations"
description: "A run that went wrong could only be ended by killing its process, a provider outage counted as a crash, an orphaned claim was always quarantined and a row said failed without saying why. This child builds Fable's run logic items 1.5 to 1.13 and the inherited runtime halves: provider waits, postcheck, no-update, orphan triage, harness session resume, bots stop, drain lanes, the stall watchdog, until continuation and the explain, runs show and elsewhere reads."
trigger_phrases:
  - "logic recommendations"
  - "phase 5 logic recommendations"
  - "bots stop run control"
  - "provider unavailable wait"
  - "drain lanes stall watchdog"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 5: logic-recommendations

<!-- SPECKIT_LEVEL: 3 -->
---

<!-- ANCHOR:metadata -->
## EXECUTIVE SUMMARY

The bot runtime could not end a run on request, treated a provider's usage limit as a crash, quarantined every orphaned claim, ran one request at a time and told an operator that a bot failed without saying why. This child builds Fable's items 1.5 to 1.13 and the runtime halves inherited from children 003, 004 and 006, each red first, with a playbook scenario run on the stub and on pi GLM 5.3 Flash. The base commit has none of the new names (Measured Behavior), and the lane's tests, scenarios and gates prove each one now.

**Key Decisions**: the activity contract major stays 1 because every field is additive and the crate's serde reads ignore unknown fields; orphan triage reads the lease side file and the run record as dispatch evidence; a harness session id is derived from the run id; the 1.6 recovery preamble is built opt-in by operator ruling Q156.

**Critical Dependencies**: child 003's asynchronous dispatch and notBefore, and child 004's send-order drain, both merged before this lane started at `b9800a3dc31`.

---

## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-05 |
| **Branch** | `worktrees/655-openbot-closeout-runtime`, cut from `system-skilled-bots` at `b9800a3dc31` |
| **Parent Spec** | ../spec.md |
| **Phase** | 5 of 10 |
| **Predecessor** | 004-channel-history-system |
| **Successor** | 006-terminal-ux-recommendations |
| **Handoff Criteria** | `validate.sh <child> --strict` prints `RESULT: PASSED`, every acceptance row but the review row is Met, and `evidence/scenario-runs.md` holds a stub and an external row per new scenario |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 5** of the open items close-out: Fable's run logic items from `002-reference-repo-review/research/fable-review.md` 1.5 to 1.13, plus the runtime halves of 2.2, 2.3 and 2.8, the `--bell-failed` passthrough, the deferred-chat notice and the IO-31 flake.

**Scope Boundary**: the bots runtime library, `.skilled/bin/bots.cjs`, the deep-loop asynchronous audited runner's abort input, their tests, playbook scenarios BOT-140 to BOT-155 and the docs. The `bots-tui` crate is out of scope: the screen halves are child 007's, which reads the payload and CLI fields this child names.

**Dependencies**:
- Child 003's asynchronous dispatch and `notBefore`, which 1.5, 1.9, 1.10 and 1.13 build on.
- Child 004's send-order drain, `listInboxInSendOrder`, already on the base.

**Deliverables**:
- Nine run logic items and the inherited runtime halves, each with a red test kept in `evidence/red/`.
- Fourteen playbook scenarios, two with a scripted test conversation, each run twice by a pi-worker DeepSeek worker.
- ARCHITECTURE, USER-GUIDE, the creation reference, the feature catalog and the deep-loop executor-audit catalog entry.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A run could be ended only by finding and killing its process, which left no record of why it ended, and a run whose model call hung held its bot for the whole budget. A usage limit counted as a crash, so three drains quarantined the request and the failure streak could pause a healthy bot, and every orphaned claim was quarantined even when it had never started (`request-drain.ts:445` on the base). One slow run held every other bot's request, and an activity row said `failed` with no reason.

### Purpose
An operator can end, explain and inspect a run with one command each, and the queue waits out a provider outage, retries what never started and runs bots that cannot collide side by side.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Run read-only on 2026-12-05 in the lane worktree against the base commit `b9800a3dc31`. No new name exists in the runtime library or the CLI, and the orphan route quarantines without looking for evidence.

```text
$ git grep -c -E "PROVIDER_UNAVAILABLE|stallMinutes|drainLanes|noUpdate|harnessSession|requestStop" b9800a3dc31 -- .skilled/skills/system-skilled-bots/runtime/lib .skilled/bin/bots.cjs; echo "exit=$?"
exit=1
$ git show b9800a3dc31:.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | grep -n "claim-orphaned\|may already have dispatched"
137: * re-run, because the dead drain may already have dispatched it.
139:export const ORPHANED_CLAIM_REASON = 'claim-orphaned';
445:  // A claim whose drain died is quarantined rather than re-run, because that drain may already have dispatched it.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- 1.5 provider outage class that waits; 1.11 postcheck; 1.7 no-update outcome; 1.6 orphan triage by dispatch evidence (the safe half); 1.8 harness session resume; 1.9 `bots stop`; 1.10 drain lanes with a cap; 1.13 stall watchdog and live progress; 1.12 until continuation with a count cap (operator ruling Q142).
- Inherited: activity `reason`, `detail` and `bots activity --explain`; `bots runs show`; the `waitingElsewhere` count; `bots ui --bell-failed`; the deferred-chat notice; the IO-31 flake.
- Scenarios BOT-140 to BOT-154 and the docs that describe each behaviour.
- The review r1 fixes (three P1, seven P2) and the 1.6 recovery preamble, built opt-in by operator ruling Q156.

### Out of Scope
- The screen halves of 1.9, 1.13, 2.2, 2.3 and 2.8, which child 007 draws from the fields listed in `implementation-summary.md`.
- The send-order drain, already built by child 004 as `listInboxInSendOrder` and run by BOT-117 turn 4.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Modify | `abortSignal` on the asynchronous audited runner |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | Create | Stop requests, live run files, run progress |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | Postcheck, no-update, session choice, control timer, continuation, `readRunAnswer` |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Modify | Provider classification, no-update marker, session flags, abort pass-through |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Modify | Provider defer, orphan triage, drain lanes |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts`, `request-record.ts` | Modify | `waitCause`, the provider minimum, `claimOwnerTime` |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts`, `run-context.ts`, `routine.ts`, `routine-state.ts`, `definition.ts`, `repo-config.ts`, `delivery.ts` | Modify | New exits, fields and keys |
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts`, `status.ts`, `status-index.ts`, `run-history.ts` | Modify | Row reasons, progress, explain, one-run detail, `waitingElsewhere` |
| `.skilled/bin/bots.cjs` | Modify | `stop`, `activity --explain`, `runs show`, `ui --bell-failed`, the chat notice |
| `.skilled/skills/system-skilled-bots/runtime/tests/` | Create, Modify | Red then green tests per item, the IO-31 fix, the stub's `say` and `stderr` directives |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/` | Create | BOT-140 to BOT-153 |
| ARCHITECTURE, USER-GUIDE, the creation reference, both feature catalogs | Modify | Each behaviour described |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A provider refusal waits instead of failing | Record `provider-unavailable`, request deferred at least ten minutes with no attempt, no streak count |
| REQ-002 | An orphan never dispatched is retried and one with evidence is quarantined | Orphan cases with and without a lease side file or record |
| REQ-003 | `bots stop` ends a live run's process group and records why | A stopped run records `stopped-by-operator`; a stop with nothing live exits 4 |
| REQ-004 | The shared executor-audit contract keeps every caller working | The deep-loop full suite and typecheck exit 0 |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-005 | `postcheck` fails a clean run whose check fails | Record `postcheck-failed`, class `author` |
| REQ-006 | A `[NO-UPDATE]` answer completes and delivers nothing | Record `noUpdate: true`, no declared target sent |
| REQ-007 | A resume reopens the harness session its question was asked in | Pi and Claude Code argv carry the run's session id |
| REQ-008 | `drainLanes` runs bots that cannot collide side by side, capped | Lane tests for overlap, the shared lane, the cap and the default |
| REQ-009 | `stall_minutes` ends a silent run and live rows show progress | Record `stalled`; working rows carry `progress` |
| REQ-010 | `continue` runs an unmet routine to its count | Continuations keyed by the series, none past the count |
| REQ-011 | The inherited reads and notices exist | `--explain`, `runs show`, `waitingElsewhere`, `--bell-failed`, the chat notice |
| REQ-012 | The IO-31 flake's cause is fixed | Red under a tight hook budget, green after |
| REQ-013 | Every behaviour has a scenario run twice by an external worker | `evidence/scenario-runs.md` rows; validator `violations=0` |
| REQ-014 | The docs describe what the code does | ARCHITECTURE, USER-GUIDE, the catalogs and the creation reference |
| REQ-015 | Every review r1 finding is fixed, the behaviour ones red first | `evidence/r1/red.txt` red, `evidence/r1/green.txt` green |
| REQ-016 | `recovery: true` re-runs an orphan that had started, at most twice a day, as a run told it recovers | `T/orphan-recovery.vitest.ts`, BOT-154 |
| REQ-017 | Review r3's three P2 findings are fixed red first: a throwing spawn callback, a group that outlives SIGKILL, and a dead run's working child that status and stop could not see | `evidence/r3/` red and green, BOT-155 |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The Measured Behavior grep prints a count for each new name in the lane's tree.
- **SC-002**: `npm test` and `npm run typecheck` in the bots runtime exit 0 through `suite-lock.sh`, and so do the deep-loop suite and typecheck.
- **SC-003**: Each scenario BOT-140 to BOT-155 has a stub row and an external row in `evidence/scenario-runs.md`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `executor-audit.ts` is shared with the deep-loop dispatch | A changed contract breaks a caller | One production caller, `dispatch.ts:870`; the input is optional; the deep-loop suite reruns |
| Risk | Lanes run two bots that write the same checkout | High | Only worktree or read-only bots get their own lane; a test keeps two shared writers serial |
| Risk | Orphan triage reruns work that happened | High | Any lease side file or record of the request after the claim counts as evidence; an unreadable side file counts too |
| Risk | The crate rejects the new payload fields | Med | The crate's serde reads have no `deny_unknown_fields`; the fields are additive |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## 7. NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The control timer polls once a second and reads one file size, so a run's cost does not grow with its output.
- **NFR-P02**: The live progress read reads at most the last 8 KB of a stdout log.

### Security
- **NFR-S01**: Progress never carries output text, only its size, time and the last JSON event type word.
- **NFR-S02**: `runs show` prints an answer read from the redacted log and checked again against every stored secret.

### Reliability
- **NFR-R01**: A stop and a stall never count toward a failure streak, and a provider wait does not on a queued or resumed run; on a scheduled or manual run it counts.
- **NFR-R02**: A stopped request and a postcheck failure are never retried.

<!-- ANCHOR:edge-cases -->
## 8. EDGE CASES

- Empty input: `bots stop` with no live run exits 4 `no-live-run`; `--explain` for a bot with no rows prints `bots: no activity for <bot>`.
- Maximum input: `drainLanes` above 8 and `continue` above 10 are refused at parse.
- Failure path: a stop that lands before dispatch skips the child; a resume whose Claude session file is gone starts a fresh session.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 22/25 | About 40 files, nine items and six inherited pieces |
| Risk | 18/25 | Changes the drain's routing, the runner's exit path and a shared contract |
| Research | 10/20 | Fable's items with file:line references, each checked |
| Multi-Agent | 8/15 | Scenario runs by fourteen worker pairs |
| Coordination | 10/15 | Child 007 draws the screen halves from this child's fields |
| **Total** | **68/100** | **Level 3** |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | An orphan that ran is run again | H | L | Evidence check before any retry |
| R-002 | Two shared-checkout bots run at once | H | L | One shared lane |
| R-003 | A stopped child outlives the stop | M | L | Group SIGTERM then SIGKILL, tested with a SIGTERM-ignoring child |
| R-004 | A healthy run is ended as stalled | M | L | Bound measured from the last growth; the external BOT-147 control converges |

## 11. USER STORIES

### US-001: An operator who ends a stuck run (Priority: P0)

**As an** operator, **I want** to stop a run and know why any run ended, **so that** a stuck bot costs minutes and not an hour.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: A queue that waits instead of failing (Priority: P1)

**As an** operator, **I want** the queue to wait out a provider outage and retry what never started, **so that** no event is lost to a healthy bot's bad hour.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Acceptance**: See `acceptance-criteria.md`

---

## 12. OPEN QUESTIONS

- Resolved by operator ruling Q156: the 1.6 recovery preamble is built in the r1 fix round, opt-in with `recovery: true`, at most two recoveries a day, and goes through the r2 review.
<!-- /ANCHOR:questions -->

---
