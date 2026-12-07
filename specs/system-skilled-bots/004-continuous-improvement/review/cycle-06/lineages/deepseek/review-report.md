# Review Report - cycle 06, lineage deepseek

## 1. Executive Summary

- **Overall verdict: FAIL.** The FAIL is raised by the terminal coverage gate, not by a blocking finding: `P0=0, P1=1, P2=5` and the required gate `coverage` failed at the stop because security, traceability and maintainability were not reviewed under the one-iteration cap. The derived verdict is `review-verdict.cjs` on the registry and state log: `{"verdict":"FAIL","active_p0":0,"active_p1":1,"active_p2":5,"failed_required_gate_ids":["coverage"]}`.
- **hasAdvisories: false.** This is not a PASS with advisories; the FAIL is a gate result.
- **Counts the verdict used:** active P0 = 0, active P1 = 1, active P2 = 5, search debt = 0. The counts are the reducer's registry counts at the stop.
- **Self-check outcomes:** the adversarial self-check re-read the one active P1 (chain progress) and confirmed it; no severity changed and no finding was called a false positive, so no claim-adjudication row was appended. The five P2 findings were re-read against their call sites and kept.
- **Review scope:** fifteen files under `.skilled/skills/system-skilled-bots/runtime/lib` plus `.skilled/bin/bots.cjs`, bound by `review-scope-files.txt`. Context reads: `status.ts`, `installer.ts`, the packet spec and the directory listing that shows no `checklist.md`. The Rust crate is out of scope.
- **Operator review focus, verbatim:** Correctness under failure only. Find: state-root lock races (read-modify-write by two processes, a lock not released on an exception path, check-then-act gaps); crash recovery (a run killed mid-write leaving a half file, a torn last JSONL line that makes a reader throw or drop all rows, writes without temp-then-rename, a stale lock from a dead pid that blocks forever or is stolen from a live owner); idempotency of enqueue, drain and answer (same key enqueued twice, an item claimed twice or lost if killed between claim and record, an answer applied twice); clock and timezone edges in schedules and routines (DST gap or repeat, UTC versus local day, clock going backwards, cron that never fires or fires twice). Already fixed in cycle 01, do not repeat: producer-owned enqueue sources, malformed drained id, cross-checkout drain, resume key namespace, recycled pid sidecar, chain-lock timeout. The Rust crate is out of scope. Report only defects with file, line and the failing sequence.
- **How the focus was addressed:** every finding names a crash, concurrency or clock sequence inside the focused surface; the six excluded cycle-01 items were not re-reviewed; the DST and torn-read angles were closed as ruled out with evidence rather than left unexamined.

## 2. Planning Trigger

`/speckit:plan` is required for the P1 remediation. The three unreviewed dimensions also need a follow-on review run; they are not remediation work.

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {"id": "R1-P1-001", "severity": "P1", "title": "Chain progress is not crash-consistent", "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:446", "dimension": "correctness", "findingClass": "crash-consistency", "fixCompletenessRequired": true},
    {"id": "R1-P2-001", "severity": "P2", "title": "Generation stamp is not atomic with the change it announces", "file": ".skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:688", "dimension": "correctness", "findingClass": "read-modify-write-race", "fixCompletenessRequired": false},
    {"id": "R1-P2-002", "severity": "P2", "title": "Routine-state rewrites are last-writer-wins", "file": ".skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229", "dimension": "correctness", "findingClass": "lost-update", "fixCompletenessRequired": false},
    {"id": "R1-P2-003", "severity": "P2", "title": "An enqueue retry reports duplicate for an event that never queued", "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:162", "dimension": "correctness", "findingClass": "idempotency-state-mismatch", "fixCompletenessRequired": false},
    {"id": "R1-P2-004", "severity": "P2", "title": "Two drains can quarantine the same orphan and the loser aborts its pass", "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:360", "dimension": "correctness", "findingClass": "check-then-act-race", "fixCompletenessRequired": false},
    {"id": "R1-P2-005", "severity": "P2", "title": "Whole-record rewrites of one run record are last-writer-wins", "file": ".skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:560", "dimension": "correctness", "findingClass": "lost-update", "fixCompletenessRequired": false}
  ],
  "remediationWorkstreams": [
    {"id": "WS-1", "priority": "P1", "findingIds": ["R1-P1-001"], "title": "Make the chain handoff durable", "fix": "Record chain progress before or with the queue move, and add a recovery sweep that re-derives a chain step's completion from its run record when progress was never written."},
    {"id": "WS-2", "priority": "P2", "findingIds": ["R1-P2-001", "R1-P2-002", "R1-P2-005"], "title": "Serialize the shared-state writers", "fix": "Give the generation stamp, routine state and run record one compare-and-swap or lock discipline, or merge the fields under one writer."},
    {"id": "WS-3", "priority": "P2", "findingIds": ["R1-P2-003", "R1-P2-004"], "title": "Make failure branches report the true queue state", "fix": "Remove the seen marker when the inbox rename fails; treat a vanished orphan as already handled instead of aborting the pass."}
  ],
  "specSeed": [
    "Add a failure-mode requirement: a completed chain step must be recoverable from durable state after a drain is killed between any two writes.",
    "State that the generation stamp must strictly increase for every record or item change, and name the mechanism that enforces it.",
    "State the queue's retry contract: duplicate means the request exists in a queue folder, never merely that the marker exists."
  ],
  "planSeed": [
    "Write a failing test that kills the drain between finishRequest and followChain and proves the next pass continues the chain.",
    "Write a two-process test that asserts the generation stamp advances once per change and the status index reports stale: true after the second change.",
    "Write a test that fails the inbox rename and proves a retry enqueues the event instead of returning duplicate.",
    "Write a test with two drain passes over one orphan and assert both passes report success, with exactly one quarantine."
  ],
  "findingClasses": ["crash-consistency", "read-modify-write-race", "lost-update", "idempotency-state-mismatch", "check-then-act-race"],
  "affectedSurfacesSeed": ["bots drain", "launchd drain job", "workflow chains", "bots status", "bots enable", "bots routines", "enqueue producers", "bots runs"],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

The registry projection carries `findingId`, `severity`, `title`, `file` and `line`; it drops `findingClass`, `scopeProof`, `affectedSurfaceHints` and the description because the delta finding rows did not carry them. Those four fields below are read from the iteration record's `findingDetails` in `deep-review-state.jsonl` (the same iteration, not prose inference). This projection gap is recorded as a residual risk in §10.

| ID | Severity | Title | Dimension | File:line | Finding class | Disposition |
|----|----------|-------|-----------|-----------|---------------|-------------|
| R1-P1-001 | P1 | Chain progress is not crash-consistent | correctness | `request-drain.ts:446` | crash-consistency | active |
| R1-P2-001 | P2 | Generation stamp is not atomic with the change it announces | correctness | `state-root.ts:688` | read-modify-write-race | active |
| R1-P2-002 | P2 | Routine-state rewrites are last-writer-wins | correctness | `routine-state.ts:229` | lost-update | active |
| R1-P2-003 | P2 | An enqueue retry reports duplicate for an event that never queued | correctness | `request-queue.ts:162` | idempotency-state-mismatch | active |
| R1-P2-004 | P2 | Two drains can quarantine the same orphan and the loser aborts its pass | correctness | `request-drain.ts:360` | check-then-act-race | active |
| R1-P2-005 | P2 | Whole-record rewrites of one run record are last-writer-wins | correctness | `run-record.ts:560` | lost-update | active |

### R1-P1-001 - Chain progress is not crash-consistent

- Evidence: `finishRequest` moves the request to `done/` at request-drain.ts:446; `followChain` records the completion at request-drain.ts:450. The wider window is inside `queueReadySteps`: steps are enqueued at request-drain.ts:286 and the progress file is written once at request-drain.ts:292, and `followChain` refuses to mark a step it never recorded as started at request-drain.ts:314.
- Impact: after a killed drain, the remaining steps of a workflow are never queued; no error, no retry and no reader of `done/`.
- Fix: write the progress intent before the queue action, or recover it from the run record when the next pass starts.
- Scope proof: both windows are in `request-drain.ts`; `chain.ts` is the only chain reader; `planChain` and `readChainProgress` are called only from `followChain`.
- Affected surfaces: the drain job, `bots drain`, chain files under the identity folder, the run record's `workflow` group.
- Case: kill the drain between line 446 and line 450; step A stays `started` and step B is never planned.

### R1-P2-001 - Generation stamp lost update

- Evidence: state-root.ts:688-700 reads, adds one and writes with no lock; `writeRunRecord` (run-record.ts:503-509) writes a record without a stamp and leaves the stamp to its caller. The consumer treats the index as current while `generation > consumed` (status.ts:405-412) and records the stamp before reading records (status.ts:426-440).
- Impact: a lost increment or a kill between the two writes leaves `bots status` reporting `stale: false` and missing a run or a delivery change until a later write or a manual rebuild.
- Fix: advance the stamp inside the same atomic write as the change, or serialize it with a lock plus a monotonic read-modify-write.
- Scope proof: writer and record path are in scope; `status.ts` is the consumer contract.
- Case: writer A reads N, writer B reads N, both write N+1; the index consumed N+1 before B's record landed, so no later comparison sees a change.

### R1-P2-002 - Routine-state lost update

- Evidence: `recordEnable` (routine-state.ts:229-232), `recordLastRun` (routine-state.ts:257-271), `recordUntilOutcome` (routine-state.ts:212-216) and `evaluateFatigue` (routine-state.ts:489-540) each read the whole file and write the whole file; the enable call site is bots.cjs:3517 and the streak cutoff contract is routine-state.ts:295-298.
- Impact: an enable's `enabledAt` can be replaced by a finalizing run's older state, so pre-enable failures count toward the fatigue threshold and the bot can be switched off early.
- Fix: one writer or a compare-and-swap on the fields, at least for `enabledAt`, `fatiguedAt` and `untilMetAt`.
- Scope proof: all four writers are in scope; `runner.ts` is only the caller.
- Case: `bots enable` reads `{enabledAt: null}`; a run that read the same state writes after it, restoring `enabledAt: null`.

### R1-P2-003 - Enqueue duplicate after a failed rename

- Evidence: the seen marker is written exclusively at request-queue.ts:162 before the rename at request-queue.ts:173; a rename failure removes the temp file and returns `enqueue-rename-failed` at request-queue.ts:174-177; the retry finds `EEXIST` and returns `duplicate` at request-queue.ts:168. The result contract says duplicate names the request already sent (request-queue.ts:65-71).
- Impact: a producer that retries after freeing disk or fixing a mode is told the event is delivered; it never runs.
- Fix: remove the marker when the rename failed, because no request exists to deduplicate.
- Scope proof: marker, rename and retry branch are all inside `enqueueRequest`.
- Case: `renameSync` fails `EACCES`; the retry returns `duplicate` with a request id that exists nowhere in the queue folders.

### R1-P2-004 - Two drains, one orphan

- Evidence: the at-start reconciliation lists the same claimed folder in both passes (request-drain.ts:360); the loser's `quarantineRequest` gets `ENOENT` and returns `request-vanished` (request-queue.ts:514-516); `drainQueue` returns at request-drain.ts:365 before the inbox loop; the scheduled path records a backoff (installer.ts:1981-1990).
- Impact: a hand-run `bots drain` overlapping the launchd drain can make the scheduled pass fail and back off, delaying every queued request.
- Fix: treat `request-vanished` from an orphan quarantine as already handled and continue the pass.
- Scope proof: reconciliation, refusal and move are in scope; `installer.ts` is the backoff consequence.
- Case: both passes start in the same second over an orphan left by a killed drain; the winner quarantines, the loser aborts.

### R1-P2-005 - Run-record rewrite race

- Evidence: `setRunWorkflow` reads and writes the whole record (run-record.ts:569-577); `stampAnsweredBy` reads and writes the whole record (answer.ts:575-578); the drain calls the first at request-drain.ts:418.
- Impact: the later writer drops the other writer's field; `bots runs` shows a run without its workflow group or without its answerer.
- Fix: a field-level merge under a record lock, or one writer for both fields.
- Scope proof: both writers are in scope; two commands running at once is already normal for this CLI.
- Case: a chain run parks; the drain sets `workflow` while the operator answers, and the answer's record write drops `workflow`.

## 4. Remediation Workstreams

**P1, fix before the next scheduled run**

1. **WS-1, durable chain handoff.** Reorder or recover the completion: record the intent before `finishRequest`, or sweep completed run records whose chain progress never recorded them. Add the kill test from §6 first, so the fix has a failing case.

**P2, schedule before the next review cycle**

2. **WS-2, serialize shared-state writers.** One discipline for the generation stamp, routine state and run records: a lock, a compare-and-swap, or a single writer per file. The generation stamp fix must also cover the record write, so a kill between the two cannot leave an unannounced change.
3. **WS-3, truthful failure branches.** Remove the seen marker when the inbox rename fails. Treat a vanished orphan as handled. Both are small, local changes with a test each.

**P2 advisories, separate from the blocking work**

- The `enqueueRequest` temp write at request-queue.ts:160 throws instead of returning a named refusal; the failure is loud, so it is not in the registry, but a producer that wraps the call should know.
- R1-P2-005 is a report-quality issue (who answered, which workflow) and can follow WS-2.

## 5. Spec Seed

- The chain contract needs a failure clause: "a completed step's chain progress is recoverable after any single process death; the next pass either records the completion or re-derives it from the run record."
- The generation stamp needs a stated invariant: "the stamp strictly increases with every change to a record or an item; a consumer that has seen generation N has seen every change up to N."
- The queue needs one sentence on `duplicate`: it means the request file exists (or the event is provably already queued), never merely that its marker exists.
- The drain needs a concurrency clause: two passes are allowed; a pass must not abort because another pass handled the same orphan.
- The routine state needs a merge rule: a writer changes only the fields it owns, and `enabledAt` never regresses.

## 6. Plan Seed

1. Add `iteration-kill-chain.test.ts`: spawn the drain, kill it after the step run is recorded but before the chain follow, run a second pass, assert the next step is queued.
2. Add `generation-stamp-race.test.ts`: two processes write one record each and assert the stamp advanced twice; then assert `bots status` reports `stale: true` when the index consumed the first stamp.
3. Add `enable-vs-finalize.test.ts`: hold `recordLastRun` mid-write, call `recordEnable`, release, assert `enabledAt` survives and the streak starts at zero.
4. Add `enqueue-rename-failure.test.ts`: make the inbox rename fail, call enqueue again, assert `enqueued` (not `duplicate`) and a request in the inbox.
5. Add `two-pass-orphan.test.ts`: two passes over one orphan; assert two successes, one quarantine reason file, and no backoff write.
6. Add `record-field-merge.test.ts`: call `setRunWorkflow` and `stampAnsweredBy` concurrently; assert both `workflow` and `answeredBy` survive.

## 7. Traceability Status

**Core protocols**

- `spec_code`: notApplicable, applicable false. The packet's `spec.md:25` describes the continuous-improvement loop and its baseline, not the reviewed runtime. No claim in it maps onto a line of the reviewed code.
- `checklist_evidence`: notApplicable, applicable false. The packet has `acceptance-criteria.md` but no `checklist.md`, so there is no checklist evidence to reconcile.

**Overlay protocols**

- `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability`: not run. No agent definition, runtime mirror, catalog claim or playbook scenario was in the review target for this correctness pass.

**AC_COVERAGE:** exempt. The review target is a file list, not the spec folder, so the acceptance-coverage signal does not apply.

**Resource Map Coverage Gate:** `resource-map.md` was not present in the packet at init (`resource_map_present: false`), so the gate is skipped. The reducer's derived `resource-map.md` in this lineage lists the fifteen reviewed files; it is not the audit input.

## 8. Deferred Items

- **Dimension coverage shortfall.** Security, traceability and maintainability were not reviewed. This is the cause of the failed coverage gate and the FAIL verdict. Remedy: a follow-on `/deep:review` with a cap of at least 4, or a focused pass per dimension. It is not remediation work for the six findings.
- **R1-P2-001 through R1-P2-005** are advisory for release, but they are all in the same durability theme as the P1. Fixing WS-1 without WS-2 leaves the status and record paths able to lose a change.
- **Registry projection gap.** The reducer's `openFindings` drops `findingClass`, `scopeProof`, `affectedSurfaceHints` and the description because the delta finding rows did not carry them. The iteration record holds them; the merged registry will not. A later cycle should either emit those fields on the delta finding rows or make the projection read `findingDetails`. This is a synthesis-quality item, not a code defect in the reviewed target.
- **No frontier object** in the registry, so there is no exhausted or blocked node to list as follow-up review work.

## Dimension Expansion Map

- Completed pivots: 0. Failed pivots: 0. Audited overrides: 0.
- Saturated directions: none. The correctness pass was a single focused sweep; no direction was swept twice.
- Remaining frontier: none admitted. Depth mode is `default`, so no frontier node exists and no `frontier_proposal` row was emitted.
- Selected review direction: correctness under failure, by the operator focus. The next breadth expansion is the three unreviewed dimensions, not a pivot.

## 9. Search Ledger

**Required bug classes:** `state_root_lock_race`, `crash_recovery`, `enqueue_drain_answer_idempotency`, `schedule_clock_timezone`.

**Covered:** `state_root_lock_race` (SL-002, SL-003, SL-005, SL-006), `crash_recovery` (SL-001), `enqueue_drain_answer_idempotency` (SL-004; the answer half is ruled out in SL-010).

**Ruled out:** `schedule_clock_timezone` (SL-007), `torn_read` (SL-008), `lock_release_on_exception` (SL-009).

**Deferred / blocked / search debt:** none. `hasSearchDebt: false`.

**Graph coverage mode:** `graphless_fallback`. The coverage graph holds the 16 seeded nodes and 15 COVERS edges, but it was not used for discovery; every check was a direct read or an exact search.

| ID | Bug class | Disposition | Target | Why |
|----|-----------|-------------|--------|-----|
| SL-001 | crash_recovery | finding R1-P1-001 | request-drain.ts, chain.ts | finish and progress writes are separate; no re-derivation |
| SL-002 | state_root_lock_race | finding R1-P2-001 | state-root.ts, status.ts | lockless stamp read-add-write |
| SL-003 | state_root_lock_race | finding R1-P2-002 | routine-state.ts, bots.cjs | four whole-file read-modify-writes |
| SL-004 | enqueue_drain_answer_idempotency | finding R1-P2-003 | request-queue.ts | marker survives a failed rename |
| SL-005 | state_root_lock_race | finding R1-P2-004 | request-drain.ts, request-queue.ts | two consumers on one orphan |
| SL-006 | state_root_lock_race | finding R1-P2-005 | run-record.ts, answer.ts | two whole-record writers |
| SL-007 | schedule_clock_timezone | ruled out | cron-translator.ts, slot-accounting.ts | snapshot plus first-fire fallback never re-dispatches; DST gaps are skipped slots |
| SL-008 | torn_read | ruled out | request-queue.ts, run-record.ts, routine-state.ts | every production reader catches a parse failure |
| SL-009 | lock_release_on_exception | ruled out | answer.ts, chain.ts | both locks released in `finally` |
| SL-010 | enqueue_drain_answer_idempotency | ruled out | answer.ts, request-record.ts | a repeat answer is a duplicate by stored answer and key |

**Ruled-out candidates:** SL-007, SL-008, SL-009, SL-010. No deferred or blocked rows, so `cleanSearchProof` is complete for the classes that were not findings.

## 10. Audit Appendix

**Convergence summary.** Stop decision `STOP` with `stopReason: maxIterationsReached` (the cap is 1). The graph decision is `STOP_BLOCKED` by `uncovered_dimensions`; weighted score 0.4; the loop stopped on the cap, not on convergence. Terminal gates: evidence `pass` (`all-findings-cited`), scope `pass` (`all-findings-in-scope`), coverage `fail` (`missing-dimensions`). Failed required gate ids: `["coverage"]`.

**Coverage summary.** Dimensions 1/4 (correctness). The three missing dimensions are security, traceability and maintainability. Iteration 1 wrote one narrative, one delta (23 rows) and one canonical state record. The reducer counted 6 open findings, 0 resolved, convergence score 0.

**Ruled-out claims.** Double dispatch of one request; an answer applied twice; a cron expression that fires twice; a backwards clock re-dispatching a slot; a torn queue or record file crashing a reader. Evidence for each is in the iteration's Ruled Out section and in SL-007 to SL-010.

**Sources reviewed.** The fifteen files in `review-scope-files.txt`, plus context reads of `status.ts` (stamp consumer), `installer.ts` (scheduled drain backoff), `needs-you.ts` and `runner.ts` call sites, the packet `spec.md`, and the packet directory listing that establishes the absence of `checklist.md`.

**Residual risks.**
- The P1's kill window is narrow and its probability was not measured; the finding carries a downgrade trigger rather than a probability claim.
- The two P2 lost-update findings need operator-vs-run or drain-vs-answer concurrency; the per-bot lease and the item lock are out of scope and could change the reach.
- The registry projection gap (§8) means the merged registry will carry null finding classes; this report fills them from the iteration record, but a merge reader that uses only the registry loses them.
- The three unreviewed dimensions are the largest residual risk: this is a focused correctness report, not a full four-dimension release review.
