---
title: "Implementation Summary: Phase 3: runtime faults"
description: "A busy bot now makes a request wait instead of failing, a reused pid no longer reads as the owner it replaced, and a timed-out bot run ends every process it started, all behind a seeded property test of the request queue."
trigger_phrases:
  - "runtime faults implementation summary"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/003-runtime-faults"
    last_updated_at: "2026-12-05T18:00:00Z"
    last_updated_by: "runtime-lane"
    recent_action: "Fixed the review round 2 P2 and closed the packet"
    next_safe_action: "Coordinator merges the lane"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "runtime-lane-003"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Phase 3: runtime faults

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 003-runtime-faults |
| **Completed** | 2026-12-05, review round 2 PASS |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A bot inside a long run no longer loses the requests that arrive meanwhile: they wait with a not-before time and no attempt counted, and only six hours of waiting quarantines one. A timed-out run now ends every process its executor started, the runner stays responsive while a child works, and a pid the system has handed to a later process no longer reads as the claim or lease owner it replaced.

### Phase 3: runtime faults

The property test came first. It drives random sequences of enqueue, drain, crash and clock steps through the real queue and checks four laws after every step, so each later change ran against it. The three faults were then each shown by a test that failed on the old code before any fix.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | Modified | `notBefore` and `deferrals` on a queued request, validated on read |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Modified | The delay rule, the deferral, the due peek, the age bound, the claim owner start token |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Modified | A busy refusal defers, an entry not yet due is skipped, a `clock` input for tests |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Modified | Awaits the asynchronous audited runner with a 5 second kill grace |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modified | Ten minute heartbeat lease with a per-run timer and the owner start token |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts` | Modified | `processStartToken` and `ownerAlive`, used by `isStaleLoopLock` |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Modified | The asynchronous runner reaches parity, and its grace SIGKILL outlives the leader |
| `.skilled/skills/system-skilled-bots/runtime/package.json`, `package-lock.json` | Modified | `fast-check` 4.11.0 as a devDependency |
| `.skilled/skills/system-skilled-bots/runtime/tests/queue-property.vitest.ts`, `busy-wait.vitest.ts`, `pid-reuse.vitest.ts`, `dispatch-group.vitest.ts` | Created | The property test and the three fault tests |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/loop-lock-start-token.vitest.ts`, `executor-audit-async-parity.vitest.ts` | Created | Lock token and runner parity tests |
| `.skilled/skills/system-skilled-bots/runtime/tests/retry.vitest.ts`, `resume.vitest.ts`, `runner.vitest.ts`, `apps.vitest.ts` | Modified | Tests whose asserted behaviour changed, and mocks moved to the async runner |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor/codex-stub.cjs` | Modified | `STUB:grandchild=<seconds>` directive |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `USER-GUIDE.md`, two feature catalog pages, `runtime/tests/README.md` | Modified | The new behaviour, and citations re-anchored to the moved code |
| `.skilled/skills/system-deep-loop/runtime/references/state-format.md`, `.skilled/skills/system-deep-loop/runtime/feature-catalog/executor/executor-audit.md` | Modified | The lease token and the async runner |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` BOT-091, BOT-092, BOT-093 and the root page | Created, Modified | One scenario per fixed behaviour, with a stub and a live variant |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each fault was confirmed in code, then a test showed it on the old code. The red runs:

| Test | Red on the old code |
|------|---------------------|
| `busy-wait.vitest.ts` | `Tests  6 failed (6)` |
| `dispatch-group.vitest.ts` | `expected false to be true` (grandchild alive), `expected 0 to be greater than 8` (ticks), `expected 1022000 to be less than or equal to 600000` (lease) |
| `executor-audit-async-parity.vitest.ts` | `Tests  4 failed (4)` on the old runner. The SIGTERM-ignoring grandchild case failed on the parity code: `expected true to be false` |
| `pid-reuse.vitest.ts` | `expected null to be 'pid 14104'`, `expected 'undefined' to be 'string'` |
| `loop-lock-start-token.vitest.ts` | `Tests  4 failed | 1 passed (5)` |

The fixes were briefed to DeepSeek V4.1 Flash workers through `pi-worker.sh` on disjoint files (w1 to w6), and the docs (d1 to d7) and scenarios (s1 to s4) the same way. Each worker finished. The orchestrator verified every diff, ran the targeted tests after each, then both full suites under the suite lock. Each scenario was then run by a DeepSeek worker in a detached tmux session with a clean environment, once with the stub and once with `cli-pi` on GLM 5.3 Flash (`evidence/scenario-runs.md`). Nothing was pushed or merged.

The orchestrator did these by hand rather than through a worker, each small and verified: the spec, plan and test files; the `STUB:grandchild` directive; the grace timer fix; the `now` to `clock` rename and the request id union guard; removing the unused `isDue`; one runner comment; the test mock moves; the citation re-anchoring; and the three live-variant fixes in BOT-091, BOT-092 and BOT-093 that the first live runs called for.
### Review round 1

The review returned REVISE with three P1 and five P2 findings. Each was confirmed in the code, shown by a test that failed first, then fixed. The red and green outputs are in `evidence/r1/`, and `evidence/r1/mutations.txt` names the two mutations used where the code was right but untested.

| Finding | Fix | Red, then green |
|---------|-----|-----------------|
| The heartbeat refresh moved the lease aside, so a second acquirer could take it and run the bot twice | `refreshLoopLockInPlace` in the loop lock renames a fresh record over the lease while the record is younger than its TTL, and falls back to the claim path otherwise; the run heartbeat calls it through `refreshRunLease` | `{ wins: 6, refreshFailures: 5378 }`, then `1 passed` |
| The grace timer was unref'd, so a caller that exited inside the grace left a SIGTERM-ignoring child alive | The grace timer stays referenced and holds the caller open until it sends the group SIGKILL | `expected true to be false` (grandchild alive), then passed |
| No scripted chat conversation to a busy bot | BOT-096, a two-line fixture conversation sent to a busy bot, run four times by DeepSeek workers | four PASS rows in `evidence/scenario-runs.md` |
| A prompt the child never read crashed the caller with EPIPE | An `error` listener on the child's stdin | `Error: write EPIPE` unhandled, then passed |
| An error while the run was wrapped up became an uncaught exception | The promise rejects with it, so the runner closes the record | `promise resolved "+0" instead of rejecting`, then passed |
| The bots grandchild test passed without the group kill | The grandchild sleeps 120 seconds and the run must return inside 10 | with a pid-only kill `expected 30621 to be less than 10000`, restored passed |
| The token check in `closeKilledRun` and the heartbeat were untested | `lease-heartbeat.vitest.ts`, with a `leaseHeartbeatMs` input only tests shorten | both cases failed under their mutations, restored `2 passed` |
| `bots activity` and the loop-lock CLI judged liveness by pid alone | Both read the lease's `owner_start_token` and use `ownerAlive`; a lease with no token keeps the pid rule | `1 failed | 1 passed` each, then passed |

The shared contract callers were listed before the edit. `runAuditedExecutorCommandAsync` has one production caller, the bots dispatch at `runtime/lib/dispatch.ts:870`, plus tests; the blocking `runAuditedExecutorCommand` and its caller `system-deep-loop/runtime/scripts/dispatch-iteration.cjs:394` are untouched. `refreshLoopLock` keeps its body and its callers (`startHeartbeat` in `loop-lock.ts` and `scripts/loop-lock.cjs`), and the new `refreshLoopLockInPlace` has the bots runner as its one caller. The rename-over design was chosen over changing `refreshLoopLock` itself, because the deep-loop test `does not clobber a lock reclaimed after a stale refresh read` pins the claim path's no-clobber guarantee for its existing callers.

### Review round 2

The second review passed with one P2. A lease whose heartbeat came back more than one TTL late, as after a laptop sleep, still went through the claim-path refresh, which moves the lease aside for a moment, and the heartbeat ignored a refresh that failed. The in-place refresh now renames over the lease while its heartbeat is under one and a half TTLs. A live owner's lease is reclaimable only past two TTLs (`isStaleLoopLock`), so 1.5 leaves half a TTL, five minutes for a bot run, between the read and the earliest reclaim, and covers a sleep of up to fifteen minutes. A failed refresh now prints `bots: <bot> run <run id> lost its lease; another run of the bot may start beside it` once on stderr and stops the timer. The run itself goes on, because ending it mid-dispatch would lose its work, and the line tells the operator a second run may be beside it. The aged case failed `{ wins: 134, refreshFailures: 1023575 }` before the fix and the log case `expected [] to have a length of 1`, and both pass after (`evidence/r2/`). The race cannot be driven from the CLI, which `evidence/scenario-runs.md` records.

The deferred-chat notice the review named belongs in `bots.cjs`, which this round did not edit, so it stays with child 005.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| A busy refusal adds no attempt and only age ends the wait | A bot inside a long run is not failing, and three drains a minute apart used to quarantine its request in three minutes (ADR-001) |
| The peek reads `notBefore` before claiming | Claiming and releasing a request that is not due costs two renames and a sidecar per pass |
| The start token is read with `LC_ALL=C` and `TZ=UTC` | The launchd job and a shell can differ in locale, and a live owner must never read as dead (ADR-002) |
| An unreadable token counts as alive | A false dead would quarantine a live claim or steal a live lease, a false alive only delays |
| The bots dispatch moves to the async runner, the blocking one stays | Its other callers need no heartbeat and their tests pin its blocking contract (ADR-003) |
| The drain's clock field is `clock`, not `now` | `scheduledDrain` spreads its own `now: Date` into the drain input, so a function named `now` would have been replaced by a Date and thrown |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Bots runtime suite, suite lock | PASS: 78 files, 1667 tests, exit 0 (baseline 74 files, 1654 tests). After review round 1: 81 files, 1672 tests, exit 0 (round 1 start: 78 files, 1667 tests). After review round 2: 81 files, 1674 tests, exit 0 |
| Bots runtime typecheck | PASS: no error |
| Deep-loop suite, suite lock | PASS: 228 files, 4090 passed, 11 skipped, 0 failed (baseline 4078 passed, 2 failed). After review round 1: 231 files, 4098 passed, 11 skipped, 0 failed, exit 0 (round 1 start: 228 files, 4090 passed, 11 skipped). After review round 2: the same, 231 files, 4098 passed, 11 skipped, exit 0 |
| Deep-loop `npm run typecheck` | PASS: no error |
| Property test mutation check | PASS: releasing orphaned claims made it fail with `dispatched after it was final` |
| Playbook validator | PASS: `scenarios=91 ... violations=0`. After the merge and BOT-096: `scenarios=94 categories=17 operator=88 ... violations=0` |
| Scenario runs | PASS: six of six, stub and `cli-pi` GLM 5.3 Flash (`evidence/scenario-runs.md`). The first live runs found three scenario defects, fixed and rerun. Round 1: BOT-092 and BOT-096, stub and `cli-pi`, four of four PASS |
| Goal checker | PASS: `RESULT: PASSED (5/5 checks)`, durable slice 3,095 characters |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A deferred chat prints no notice.** `bots chat` reads only `lost-claim` and `ran` from a drain line, so a chat request that defers prints its working line, no reply and exits 1, as BOT-096 records. The notice that says the message waits for a busy bot belongs in `bots.cjs`, which child 005 owns.
2. **The deep-loop test typecheck carries older errors.** `npm run typecheck:tests` there reports 216 errors, all outside the two new test files. The 23 in executor-audit and loop-lock tests are TS2739 fixtures missing `ExecutorConfig` fields, a type defined in `executor-config.ts`, which this phase did not change, and no file carrying an error is one this phase edited. The review counted 216 on the merge base and 216 at its head, and this round's run also prints 216 with none in its new test files.
3. **Scenario ids.** This lane's scenarios are BOT-091, BOT-092, BOT-093 and BOT-096 after the merge with child 001. The coverage lane adds BOT-094, BOT-095, BOT-098 and BOT-099 to the same index, and the coordinator reconciles the two when both land.
4. **The lease refresh in place relies on the TTL margin.** A rename cannot check what it replaces, so the in-place refresh is safe only because a reclaimer replaces a live owner's record only past two TTLs, while the refresh renames only a record younger than one and a half TTLs. A wall clock that jumps forward, or a system suspend that lands, by more than half a TTL between the read and the rename breaks that margin. A run that slept longer than one and a half TTLs refreshes through the claim path, where a drain on wake can take its lease; the run then prints its `lost its lease` line and finishes.
<!-- /ANCHOR:limitations -->

---


