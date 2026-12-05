---
title: "Feature Specification: Phase 3: runtime faults"
description: "A request for a busy bot is quarantined within minutes, a timed-out run can leave its CLI's children alive and block the event loop, and liveness rests on a bare pid. This phase adds a property test over the queue first, then fixes the three faults, each shown by a test that fails before the fix."
trigger_phrases:
  - "runtime faults"
  - "phase 3 runtime faults"
  - "busy bot notBefore"
  - "pid start token"
  - "async bots dispatch process group"
  - "queue property test fast-check"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/003-runtime-faults"
    last_updated_at: "2026-12-05T15:40:00Z"
    last_updated_by: "runtime-lane"
    recent_action: "Spec authored with the design and the fast-check rollback"
    next_safe_action: "Install fast-check, then write the property test"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts"
      - ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts"
      - ".skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts"
      - ".skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts"
      - ".skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "runtime-lane-003"
      parent_session_id: null
    completion_pct: 5
    open_questions: []
    answered_questions:
      - "Q142: fast-check may be installed as a devDependency of the bots runtime"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: runtime faults

<!-- SPECKIT_LEVEL: 3 -->
---

<!-- ANCHOR:metadata -->
## EXECUTIVE SUMMARY

Fable's second review found three runtime faults the first review missed: a request for a busy bot is quarantined within minutes, the bots dispatch blocks the event loop so a timeout reaches only the direct child, and a claim or lease owner is judged alive by its pid alone. This phase first adds one property test over random sequences of enqueue, claim, crash, retry and drain, then fixes each fault behind a test that fails first. The proof is the property test plus one red-then-green test per fault, the full runtime suite and the deep-loop runtime suite.

**Key Decisions**: a `notBefore` time and a `deferrals` count on the request record with a growing delay; a busy bot adds no attempt and is bounded by the request's age; a start token from `ps -o lstart=` read in a fixed locale and time zone; the async audited runner brought to parity with the blocking one and used by the bots dispatch, with a ten minute heartbeat lease refreshed by a per-run timer.

**Critical Dependencies**: `fast-check` as a test-only dependency (Q142); the deep-loop runtime's own tests for the shared executor contract.

---

## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-05 |
| **Branch** | `worktrees/655-openbot-closeout-runtime` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 10 |
| **Predecessor** | 002-coverage-gaps |
| **Successor** | 004-channel-history-system |
| **Handoff Criteria** | The property test and the three fault fixes are merged, and `npm test` through `suite-lock.sh` exits 0 with the property test in its count |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the open items close-out. It is the first phase of the runtime lane, so 004 and 005 build on the queue and dispatch it leaves.

**Scope Boundary**: Fable items 4.2, 1.1, 1.4 and 1.2 in that order, the docs each change touches and the playbook scenarios Q146 asks for. No stop verb, lanes or watchdog (items 1.9, 1.10 and 1.13 are child 005's). No change to `channel-terminal.ts` or `conversation.ts` (the crate lane may touch them).

**Dependencies**:
- Q142, the operator's yes for exactly one install: `fast-check` as a devDependency of the bots runtime.
- The deep-loop runtime tests, which prove the shared executor contract still holds for its other callers.

**Deliverables**:
- One seeded property test over the request queue and the drain.
- A busy-bot wait with a not-before time, a test that showed the quarantine first.
- A pid start token in claim owners and in lease records, a test that showed the reused pid first.
- An asynchronous bots dispatch in its own process group, a test that showed the surviving grandchild first.
- Updated `ARCHITECTURE.md`, `USER-GUIDE.md` and playbook scenarios, each run with the stub and an external executor.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A webhook, enqueue or chat request for a bot that is inside a run counts `lease-held` as a failed attempt, so with three attempts and a drain that launchd restarts every 60 seconds it is quarantined `retry-bound` after about three minutes, and a chat request is quarantined on its first `lease-held`. The bots dispatch calls the blocking `spawnSync`, so no heartbeat lands during a run, the lease must cover the whole run bound, and a timeout signals only the direct child. A claim owner and a lease record name only a pid, so after a reboot a later process that reuses the pid makes an orphaned claim or a dead run's lease read as live.

### Purpose
A busy bot makes a request wait instead of failing, a timed-out run takes its whole process group with it while the event loop stays free, and a reused pid never reads as the owner it replaced.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ cd .skilled/skills && rg -n "^const TRANSIENT_CAUSES|^export const RETRY_BOUND =|const owner: ClaimOwner =|const ownerDead =|result = spawnSync\(input.command|The audited spawn blocks" system-skilled-bots/runtime/lib/request-drain.ts system-skilled-bots/runtime/lib/request-queue.ts system-skilled-bots/runtime/lib/runner.ts system-deep-loop/runtime/lib/deep-loop/loop-lock.ts system-deep-loop/runtime/lib/deep-loop/executor-audit.ts
system-deep-loop/runtime/lib/deep-loop/loop-lock.ts:656:  const ownerDead = data.ownerKind === 'transient' ? false : !processAlive(data.ownerPid);
system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1624:      result = spawnSync(input.command, input.args, {
system-skilled-bots/runtime/lib/request-drain.ts:136:const TRANSIENT_CAUSES = new Set(['lease-held', 'awaiting-resume-hold']);
system-skilled-bots/runtime/lib/runner.ts:1229:  // The audited spawn blocks the event loop, so no heartbeat lands during a
system-skilled-bots/runtime/lib/request-queue.ts:44:export const RETRY_BOUND = 3;
system-skilled-bots/runtime/lib/request-queue.ts:393:  const owner: ClaimOwner = { pid: process.pid, claimedAt: new Date().toISOString() };
```
The red output of each fault test is kept in `implementation-summary.md`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Install `fast-check` as a devDependency of `.skilled/skills/system-skilled-bots/runtime` and add one seeded property test over enqueue, claim, crash, retry and drain.
- Add `notBefore` and `deferrals` to the request record, skip entries not yet due in the drain, give retries a growing delay, and let `lease-held` and `awaiting-resume-hold` add no attempt, bounded by the request's age.
- Add a start token beside the pid in the claim owner and the lease record, compared wherever liveness is read.
- Bring `runAuditedExecutorCommandAsync` to parity with the blocking runner and move the bots dispatch to it, with a short heartbeat lease.
- Update `ARCHITECTURE.md`, `USER-GUIDE.md` and the playbook for each behaviour change.

### Out of Scope
- A stop verb, lanes or a watchdog - child 005 owns items 1.9, 1.10 and 1.13.
- `channel-terminal.ts` and `conversation.ts` - the crate lane may change them, and one file has one writer.
- `bots.cjs` wording for a deferred chat line - not a file this lane owns; named for child 005.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/package.json`, `package-lock.json` | Modify | `fast-check` devDependency |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | Modify | `notBefore` and `deferrals` fields |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Modify | Retry delay, defer, due check, claim owner start token |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Modify | Skip entries not due, defer a busy bot, age bound, clock input |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Modify | Async dispatch through the async audited runner |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | Await the dispatch, heartbeat lease, start token in the lease, per-run heartbeat timer |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Modify | Async runner parity with the blocking one |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts` | Modify | Start token in the lease record and in the stale check |
| `.skilled/skills/system-skilled-bots/runtime/tests/*.vitest.ts` | Create/Modify | Property test, fault tests, tests whose asserted behaviour changed |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/*.vitest.ts` | Create | Async parity and start token tests |
| `.skilled/skills/system-skilled-bots/{ARCHITECTURE,USER-GUIDE}.md` | Modify | The new behaviour |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/**` | Create/Modify | One scenario per fixed behaviour (Q146) |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A seeded property test holds four laws over random sequences of enqueue, claim, crash, retry and drain | `npx vitest run tests/queue-property.vitest.ts` exits 0, before and after every fix |
| REQ-002 | A request for a busy bot waits instead of being quarantined, and a chat request waits too | The busy-bot test fails on the old code and passes after |
| REQ-003 | A claim owner or lease whose pid now belongs to a later process reads as gone | The pid reuse tests fail on the old code and pass after |
| REQ-004 | A timed-out bots run ends its whole process group and the event loop stays free during a dispatch | The dispatch tests fail on the old code and pass after |
| REQ-005 | The shared executor contract keeps its other callers' behaviour | The deep-loop runtime suite has no new failure against its baseline |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-006 | The docs describe the new behaviour | `rg` finds `notBefore`, the start token and the process group in `ARCHITECTURE.md` and `USER-GUIDE.md` |
| REQ-007 | Each fixed behaviour has a playbook scenario run with the stub and an external executor (Q146) | `evidence/scenario-runs.md` holds one row per scenario and executor, and the playbook validator prints `violations=0` |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `bash suite-lock.sh <runtime> npm test` exits 0 with the property test counted, and `npm run typecheck` exits 0.
- **SC-002**: Each of the three fault tests has a recorded red run on the old code and a green run after.
- **SC-003**: The deep-loop runtime suite shows no failure that its baseline did not have.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `fast-check` install (Q142) | Without it there is no property test | Rollback: `npm uninstall fast-check` in the runtime folder, then revert `package.json` and `package-lock.json` with `git restore` |
| Dependency | Deep-loop callers of `executor-audit.ts` | A changed shared contract breaks deep-loop dispatch | The blocking runner is left unchanged, and the async runner gains only what the blocking one already has; the deep-loop suite proves it |
| Risk | A start token read under another locale or time zone differs for the same process | High: a live owner would read as dead and a request could run twice | `ps` runs with `LC_ALL=C` and `TZ=UTC`, and a token that cannot be read counts as alive |
| Risk | A short lease stolen during a long synchronous step | High: two runs of one bot | The heartbeat lease is ten minutes, longer than the longest synchronous step (a 120 second worktree create plus its git calls), and the owner's start token is still checked |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: The property test finishes within 60 seconds under the suite lock.
- **NFR-P02**: A start token is read with one `ps` call, once per process for its own token, and only for a live pid when a stored token is compared.

### Security
- **NFR-S01**: The async dispatch passes the same environment gate as the blocking one: a caller key outside the bounded namespace is refused before any receipt.
- **NFR-S02**: The child's stdout goes to a file and is never held whole in memory.

### Reliability
- **NFR-R01**: The property test is seeded and bounded, so it gives the same result on every run.
- **NFR-R02**: A record without a start token keeps today's pid rule.
<!-- /ANCHOR:nfr -->

<!-- ANCHOR:edge-cases -->
## 8. EDGE CASES

- Empty input: an inbox that holds only entries not yet due drains nothing and leaves them in place.
- Maximum input: a request still waiting six hours after it was enqueued is quarantined `wait-bound`, so a bot held forever cannot keep the drain job running for ever.
- Failure path: `ps` missing or failing gives no token; a claim or lease then keeps the pid rule.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 18/25 | About 14 files across two runtimes, about 900 lines with tests |
| Risk | 20/25 | Shared deep-loop executor contract, queue state machine, lease liveness |
| Research | 10/20 | Each Fable citation confirmed in code |
| Multi-Agent | 8/15 | DeepSeek workers on disjoint files |
| Coordination | 10/15 | Runtime lane order 003, 004, 005 |
| **Total** | **66/100** | **Level 3** |
<!-- /ANCHOR:complexity -->

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | Token mismatch for a live owner | H | L | Fixed locale and time zone, unreadable token counts as alive |
| R-002 | Two in-process runs share the module-wide heartbeat | H | M | The runner keeps its own heartbeat timer per run |
| R-003 | Existing tests assert the old busy-bot quarantine | M | H | Those tests are updated and named in the implementation summary |

## 11. USER STORIES

### US-001: A busy bot makes a request wait (Priority: P0)

**As a** person who sends a webhook or a chat message to a bot that is already running, **I want** the request to wait for the bot, **so that** it runs once the bot is free instead of landing in quarantine.

**Acceptance criteria:** see `acceptance-criteria.md`.

---

### US-002: A timed-out run leaves nothing behind (Priority: P1)

**As an** operator, **I want** a run that hits its bound to end with every process its CLI started, **so that** nothing keeps working after the run is recorded as stopped.

**Acceptance criteria:** see `acceptance-criteria.md`.

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Source review**: `../../002-reference-repo-review/research/fable-review.md` items 4.2, 1.1, 1.2 and 1.4

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

- None block this phase. A deferred chat line prints no notice in `bots chat`; child 005 owns `bots.cjs` and is told in the handoff.
<!-- /ANCHOR:questions -->
