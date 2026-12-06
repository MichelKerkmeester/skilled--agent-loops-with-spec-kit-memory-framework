---
title: "Implementation Plan: Phase 3: runtime faults"
description: "A seeded property test over the request queue first, then three fault fixes each behind a test that fails first: a busy-bot wait with a not-before time, a pid start token in claims and leases, and an asynchronous bots dispatch in its own process group with a short heartbeat lease."
trigger_phrases:
  - "runtime faults plan"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: runtime faults

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript on Node 22 or later, run by `tsx` |
| **Framework** | None. The bots runtime and the deep-loop runtime are plain module libraries |
| **Storage** | Files: the request queue folders, owner sidecars and lease lock files under the user state root |
| **Testing** | Vitest 4, `fast-check` 4.11.0 for the property test |

### Overview
The property test lands first and passes on the old code, so it guards every later change. Each fault is then confirmed in code, shown by a test that fails, fixed by a DeepSeek worker on disjoint files and verified by the orchestrator. The bots dispatch moves to the deep-loop asynchronous runner only after that runner has every capability the blocking one gives, and the blocking runner is left unchanged for its other callers.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Each Fable citation for 4.2, 1.1, 1.2 and 1.4 confirmed in code (`spec.md` Measured Behavior).
- [x] Baselines captured: bots runtime 74 files and 1654 tests passing, deep-loop runtime 4078 passing with 2 failing and 11 skipped.
- [x] The `fast-check` rollback written in `spec.md` before the install.

### Definition of Done
- [ ] `suite-lock.sh <runtime> npm test` exits 0 with `queue-property.vitest.ts` counted, and `npm run typecheck` exits 0.
- [ ] The deep-loop suite shows no failure outside its two baseline failures.
- [ ] `validate.sh <child> --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
File queue plus advisory lock, unchanged in shape. Each fix adds a field or a check inside the existing module that owns the behaviour.

### Key Components
- **`request-record.ts`**: carries `notBefore` and `deferrals`, validated on read.
- **`request-queue.ts`**: the delay rule, the deferral, the due peek, the age bound and the claim owner's start token.
- **`request-drain.ts`**: routes a busy bot to a deferral and skips an entry not yet due, with a clock input for tests.
- **`loop-lock.ts`**: `processStartToken` and `ownerAlive`, used by `isStaleLoopLock`.
- **`executor-audit.ts`**: the asynchronous runner gains stdout to a file, both sinks, the caller's environment keys behind the gate, the completion check, the unavailable marker and the provenance check.
- **`dispatch.ts` and `runner.ts`**: await the asynchronous runner, hold a ten minute heartbeat lease with a per-run timer and record the owner's start token.

### Data Flow
A request enters the inbox as today. The drain peeks at its `notBefore` before claiming it. A busy refusal writes a new `notBefore` and one more deferral and renames it back. A run dispatches through the asynchronous runner while the runner's own timer refreshes the lease, and a timeout signals the whole process group.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup installs `fast-check` and writes the property test. Implementation writes each red test, then briefs the fix to a DeepSeek worker. Verification runs the full suites under the lock, the playbook scenarios with the stub and an external executor, and the strict validator. `tasks.md` owns the checkboxes.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

- `npx vitest run tests/queue-property.vitest.ts` passes before and after every fix (seed 20261205, 60 runs).
- Each fault test is run on the old code first, and its red output is kept in `implementation-summary.md`.
- The deep-loop runtime's own suite proves the shared executor contract, compared with its baseline.
- Q146: each new playbook scenario runs once with the stub executor and once with `cli-pi` on GLM 5.3 Flash, driven by a DeepSeek worker, recorded in `evidence/scenario-runs.md`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

- `fast-check` 4.11.0, MIT, test-only, installed with the operator's yes (Q142).
- `ps` on the host, read with a fixed locale and time zone. When it is missing a record simply carries no token.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- Trigger: a fault fix breaks the queue or the dispatch in a way the gates missed.
- Code: revert the phase's one commit.
- Install: `npm uninstall fast-check` in `.skilled/skills/system-skilled-bots/runtime`, then `git restore package.json package-lock.json` there.
- Records written meanwhile stay readable: a request with `notBefore` is only valid to the new reader, so a revert must come with an empty inbox, and a lock or sidecar with a start token is read by the old code as a plain pid record.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runAuditedExecutorCommand` (blocking) | Deep-loop `dispatch-iteration.cjs:394` and the deep-loop tests | unchanged | `git diff` shows no change in its body. Deep-loop suite against baseline |
| `runAuditedExecutorCommandAsync` | No production caller before this phase. Test `executor-audit-process-group.vitest.ts:77` | update | Parity and process group tests |
| `isStaleLoopLock`, `processAlive` callers | Every deep-loop lock user and the bots runner | update (start token only when recorded) | `loop-lock.vitest.ts`, `loop-lock-cli.vitest.ts`, start token tests |
| `retryRequest` | The drain only | update | `retry.vitest.ts`, `busy-wait.vitest.ts` |
| `DrainLine.outcome` consumers | `bots.cjs` drain verb prints it, the chat verb reads `lost-claim` and `ran` | not changed here; a deferred chat line prints no notice and is named for child 005 | `rg -n "line.outcome" .skilled/bin/bots.cjs` |
| Tests asserting the old busy rule | `retry.vitest.ts`, `resume.vitest.ts` | update | Both pass after the change |
| Tests mocking the blocking runner around a bot run | `runner.vitest.ts`, `apps.vitest.ts` | update to the asynchronous runner | Both pass after the change |
<!-- /ANCHOR:affected-surfaces -->

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Property test ──► Busy wait ──► Claim token
      │                            ▲
      └──► Lock token ─────────────┘
      └──► Async parity ──► Async bots dispatch ──► Heartbeat lease
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Property test (4.2) | `fast-check` install | Every queue change |
| Busy wait (1.1) | Property test | Claim token (same file) |
| Lock token (1.4) | None | Claim token, heartbeat lease |
| Async parity (1.2) | None | Async bots dispatch |
| Async bots dispatch (1.2) | Async parity | Heartbeat lease (same file) |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
fast-check ─► queue-property test ─► request-record/queue/drain (busy wait) ─► request-queue (claim token)
loop-lock (token) ───────────────────────────────────────────────────────────┘           │
executor-audit (async parity) ─► dispatch.ts (await) ─► runner.ts (lease, token) ◄───────┘
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| `loop-lock.ts` token | None | `processStartToken`, `ownerAlive` | Claim token, runner lease |
| `executor-audit.ts` parity | None | Async runner with every capability | `dispatch.ts` |
| Busy wait | Property test | `notBefore`, deferrals, `wait-bound` | Claim token |
| `runner.ts` lease | `dispatch.ts`, `loop-lock.ts` | Ten minute heartbeat lease with token | Docs, scenarios |
<!-- /ANCHOR:dependency-graph -->

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **Async parity, then async bots dispatch, then heartbeat lease** - three serial briefs - CRITICAL
2. **Docs and scenarios** - after the code settles - CRITICAL
3. **Full gates under the suite lock** - about twelve minutes - CRITICAL

**Total Critical Path**: three worker rounds plus the gates.

**Parallel Opportunities**:
- The lock token, the async parity and the busy wait run at once on disjoint files.
- The claim token and the async bots dispatch run at once, and so do the scenario writers.
<!-- /ANCHOR:critical-path -->

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Guard in place | `queue-property.vitest.ts` passes on the old code and fails on a mutation | Setup |
| M2 | Faults fixed | Each red test green, property test still green | Implementation |
| M3 | Ready to hand off | Full suites, scenario runs and strict validation pass | Verification |
<!-- /ANCHOR:milestones -->

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: A busy bot defers with no attempt, bounded by the request's age

**Status**: Accepted

**Context**: `lease-held` and `awaiting-resume-hold` counted an attempt, so a request for a bot inside a run was quarantined `retry-bound` after three drains a minute apart, and a chat request on the first one.

**Decision**: A busy refusal writes `notBefore` (30 seconds doubling to at most 15 minutes, by deferral count) and one more `deferrals`, and leaves `attempts` alone. A request still busy six hours after it was enqueued is quarantined `wait-bound`. A failed run also gets a growing `notBefore`, by attempt count. The drain peeks at `notBefore` before it claims.

**Consequences**:
- A busy bot no longer loses requests, and a chat waits for its bot.
- The drain job wakes every 60 seconds while a waiting request sits in the inbox. Mitigation: the peek costs one file read and claims nothing.

**Alternatives Rejected**:
- Claim then release a request that is not due: two renames and an owner sidecar per pass for nothing.

### ADR-002: A start token from `ps -o lstart=` in a fixed locale and time zone

**Status**: Accepted

**Context**: A claim owner and a lease name a pid only, so a later process holding the pid reads as the owner.

**Decision**: `processStartToken` runs `ps -o lstart= -p <pid>` with `LC_ALL=C` and `TZ=UTC`. A record stores it beside the pid. `ownerAlive` compares it when the record has one, and a token that cannot be read counts as alive.

**Consequences**:
- A reused pid reads as gone. A record without a token keeps the pid rule.
- One `ps` call per compare of a live pid. Mitigation: a process reads its own token once.

**Alternatives Rejected**:
- Reading the start time in the caller's own locale: the launchd job and a shell can differ, and a live owner would read as dead.

### ADR-003: The bots dispatch uses the asynchronous audited runner, the blocking one stays

**Status**: Accepted

**Context**: The blocking runner held the event loop, so the lease had to cover the whole run bound and a timeout reached only the direct child.

**Decision**: The asynchronous runner gains everything the blocking one gives, and the bots dispatch awaits it with a five second kill grace. The lease drops to a ten minute heartbeat TTL refreshed every 15 seconds by a per-run timer, and the grace timer still sends SIGKILL to the group after the leader exits.

**Consequences**:
- A timeout ends the whole group and the heartbeat lands during a run.
- Two runs can now be in flight in one process. Mitigation: each run owns its heartbeat timer instead of the loop lock's one shared heartbeat.

**Alternatives Rejected**:
- Moving the deep-loop callers too: they need no heartbeat, and their blocking behaviour is a contract other tests pin.
