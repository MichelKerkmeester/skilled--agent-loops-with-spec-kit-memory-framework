---
title: "Implementation Plan: Phase 5: logic-recommendations"
description: "Build Fable's run logic items 1.5 to 1.13 and the inherited runtime halves in the order the brief gives, each test-first, with a playbook scenario run on the stub and on pi GLM 5.3 Flash by an external worker."
trigger_phrases:
  - "logic recommendations plan"
  - "run control plan"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 5: logic-recommendations

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript (Node, ESM) for the runtime; CommonJS for `.skilled/bin/bots.cjs` |
| **Framework** | None; the bots runtime's own modules and the deep-loop audited runner |
| **Storage** | Files under the state root: run records, lease side files, queue folders, the new `<lease>.stop.json` |
| **Testing** | Vitest (`npm test` in the bots runtime and the deep-loop runtime), `npm run typecheck`, the playbook validator |

### Overview
Each item lands where its run decision is made: the provider class in `dispatch.ts`, its wait in the drain, the postcheck and no-update after a clean run in `runner.ts`, orphan triage in the drain's orphan loop, sessions in the dispatch flags, stop and stall in a control timer that aborts the audited runner, lanes in the drain loop and continuation after the until check. The reads join existing payloads with additive fields. Each step starts with a test that fails on the base.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented (`spec.md` sections 2 and 3)
- [x] Success criteria measurable (`spec.md` section 5)
- [x] Dependencies met: the lane started from `b9800a3dc31`, which holds child 003 and child 004

### Definition of Done
- [ ] All acceptance criteria met except the review row
- [ ] Bots runtime `npm test` and `npm run typecheck` exit 0 through `suite-lock.sh`
- [ ] Deep-loop runtime full suite and typecheck exit 0, because `executor-audit.ts` changed
- [ ] The playbook validator prints `violations=0`
- [ ] Docs updated (spec, plan, tasks, ARCHITECTURE, USER-GUIDE, the catalogs)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Files as the control plane: a stop is a file beside the lease, progress is the size of a log, and every wait is a not-before time on a request.

### Key Components
- **`runtime/lib/run-control.ts`**: new. Stop requests, live run files from lease side files, run progress from the stdout log.
- **`runtime/lib/runner.ts`**: the control timer, the postcheck, the no-update flag, the session choice, the continuation and `readRunAnswer`.
- **`runtime/lib/request-drain.ts`**: the provider defer, orphan triage by `dispatchEvidence` and `runInLanes`.
- **`deep-loop/executor-audit.ts`**: an optional `abortSignal` on the asynchronous runner, its one production caller `runtime/lib/dispatch.ts:870`.
- **`.skilled/bin/bots.cjs`**: `stop`, `activity --explain`, `runs show`, `ui --bell-failed` and the chat notice.

### Data Flow
`bots stop` writes `<lease>.stop.json` naming the run. The run's control timer reads it once a second, or sees the stdout log stop growing past `stall_minutes`, and aborts the dispatch; the audited runner ends the child's group and the runner records why. A failed dispatch with a provider marker returns `provider-unavailable`, and the drain defers its request with a wait cause. A claimed request with a dead owner is retried or quarantined by what the leases and records say.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow `tasks.md`. Setup captures the baseline. Implementation builds the nine items in the brief's order, then the inherited pieces and the flake fix. Verification runs the suites, the playbook validator and every scenario twice through pi-worker DeepSeek workers in detached tmux sessions.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each item gets a vitest file that fails on the base, with the red output kept in `evidence/red/`. The shared contract gets its own red test in the deep-loop runtime. CLI behaviour is tested by spawning `bots.cjs` against a temp world. The scenarios run under Q146: a worker drives each one in a detached tmux session under `env -i`, once with the stub executor and once with pi GLM 5.3 Flash.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

None new. `AbortController` and `node:crypto` are built in.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a run, a drain or a chat regresses. Revert the lane's merge commit on `system-skilled-bots`. Every new key is opt-in (`postcheck`, `stall_minutes`, `continue`, `drainLanes`), every new record field is optional, and a stop file left behind is ignored by the old runner, so state written meanwhile stays readable.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `deep-loop/executor-audit.ts` | Async audited runner | update: optional `abortSignal` | `executor-audit-abort.vitest.ts`, deep-loop full suite |
| `runtime/lib/dispatch.ts` | The one production caller | update | dispatch, dispatch-group vitest |
| `runtime/lib/runner.ts` | Run order and record | update | runner, resume, postcheck, no-update, run-control vitest |
| `runtime/lib/request-drain.ts` | Drain routing | update | queue-property, race, orphan-race, orphan-triage, drain-lanes vitest |
| Activity and status payloads | Read by the crate | additive fields | status and activity vitest; the crate ignores unknown fields |
| `bots-tui` | Draws the payloads | not touched | child 007 |

Required inventories:
- Callers of the shared contract: `rg -n "runAuditedExecutorCommandAsync" .skilled --glob '*.ts'` gives `runtime/lib/dispatch.ts:870` in production and the test callers listed in `implementation-summary.md`.
- Consumers of the payload: `rg -n "ActivityRow|CheckoutScope" .skilled/skills/system-skilled-bots`.
- Algorithm invariant: a request leaves the drain once per pass; a request that may have dispatched is never retried.
<!-- /ANCHOR:affected-surfaces -->

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | 003 and 004 merged | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Close and review |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
executor-audit abortSignal ──► run-control + runner timer ──► bots stop, stall
dispatch provider class ──► drain defer ──► chat notice
run-record fields ──► activity reasons ──► explain, runs show
session flags ──► resume reopen
drain loop ──► orphan triage, lanes
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| `abortSignal` | None | A way to end a dispatch early | Stop, stall |
| Provider class | `dispatch.ts` failure rows | `provider-unavailable` | Drain wait, chat notice |
| Record fields | `run-record.ts` | `exit.detail`, `noUpdate`, `harnessSession` | Explain, runs show |
<!-- /ANCHOR:dependency-graph -->

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **The abort input on the shared runner** - CRITICAL
2. **The runner's control timer and the drain's routing** - CRITICAL
3. **External scenario runs through pi-worker** - CRITICAL

**Parallel Opportunities**:
- The stub scenario runs run eight at once; the external runs go one at a time.
- Docs are written while the external runs work.
<!-- /ANCHOR:critical-path -->

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Red evidence | One failing file per item under `evidence/red/` | Implementation start |
| M2 | Items built | The suite and typecheck green | Implementation end |
| M3 | Verified | Every scenario has a stub and an external row in `evidence/scenario-runs.md` | Verification end |
<!-- /ANCHOR:milestones -->

## AI Execution Protocol

### Pre-Task Checklist
Before starting any task, verify:
1. [ ] spec.md scope unchanged
2. [ ] Task dependencies in `tasks.md` are satisfied
3. [ ] The task's red test exists and its failing output is saved

### Execution Rules
| Rule | Description |
|------|-------------|
| TASK-SEQ | Red test, then fix, then green, in the order `tasks.md` gives |
| TASK-SCOPE | Edit only the files the task names; `runtime/bots-tui` is never touched |
| TASK-VERIFY | Run the task's Verify command and read output and exit status |
| TASK-DOC | Update `tasks.md` when a task closes |

### Status Reporting
Each report names the task id, the state (Done, In Progress, Blocked) and the command output that shows it.

### Blocked Task Protocol
A blocked task is marked `[B]` with its blocker named. After three failed fixes for one symptom, work stops and the coordinator is told, with options and a recommendation.

---

## L3: ARCHITECTURE DECISION RECORD

No separate decision record. The decisions are in `spec.md` (Key Decisions) and `implementation-summary.md` (Key Decisions): the payload contract major stays 1, the dispatch evidence is the lease side file and the run record, the session id derives from the run id, and the recovery preamble waits for the operator.

---
