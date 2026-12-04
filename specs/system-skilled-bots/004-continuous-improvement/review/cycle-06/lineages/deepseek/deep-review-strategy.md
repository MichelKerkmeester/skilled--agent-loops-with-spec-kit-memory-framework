---
title: Deep Review Strategy
description: Review strategy for the deepseek lineage of cycle 06, focused on correctness under failure in the system-skilled-bots runtime.
importance_tier: normal
contextType: planning
---

# Deep Review Strategy

## 1. OVERVIEW

- Topic: system-skilled-bots runtime logic under failure: state-root locking and atomic writes, the request queue, drain and answer paths, run and result records, routines and the cron translator.
- Session lineage: sessionId=fanout-deepseek-1796360398699-g6nv7a, parentSessionId=null, generation=1, lineageMode=new.
- Operator focus: correctness under failure, defect-only reporting, no repeat of the cycle-01 fixed items.
- Artifact directory: `specs/system-skilled-bots/004-continuous-improvement/review/cycle-06/lineages/deepseek/`.

## 2. TOPIC

Review the correctness of fifteen runtime files under crash, concurrency and clock failure. The Rust crate is out of scope. Findings must name a file, a line and the failing sequence.

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] security
- [ ] traceability
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- Style, naming and formatting preferences.
- The Rust crate, the installer's launchd mechanics and the channel transports.
- Fixes: this run reports findings only.
- Re-reporting the six defects cycle 01 already fixed: producer-owned enqueue sources, malformed drained id, cross-checkout drain, resume key namespace, recycled pid sidecar, chain-lock timeout.

## 5. STOP CONDITIONS

- `maxIterations` = 1, `stopPolicy` = max-iterations. The run stops at the cap whether or not the remaining dimensions have been reviewed.
- A `maxDurationReached` stop at 120 minutes.
- The terminal gates decide the release evidence at the stop; a short dimension coverage stays visible as a failed coverage gate.

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 1
- P2 (Suggestions): 5
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
- Reading each durable handoff end to end (queue move -> chain progress, record write -> generation stamp) exposed the crash windows that a per-function read hides (iteration 1).
- Comparing every read-modify-write against its consumers' stated contract (streak cutoff, staleness rule) turned two vague "races" into named failing sequences with a user-visible effect (iteration 1).
- Enumerating the reviewer's own candidate findings and dropping the two whose contract did not support them kept the report to defects (iteration 1).

## 9. WHAT FAILED
- Trying to prove a cron mistranslation from the code alone produced only refused-but-valid expressions; the translator's exact-or-refuse discipline held, so the angle was closed rather than stretched into a finding (iteration 1).
- The kill-window probability cannot be measured from the source; the P1 is stated with a downgrade trigger instead of a probability claim (iteration 1).

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **A chain lock left by an exception.** `withChainLock` removes the lock in a `finally` and takes over a lock whose holder is gone by ESRCH or by an unreadable lock older than the wait (chain.ts:312-383); the timeout variant is the documented fallback and was not re-reported as the cycle-01 item. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A chain lock left by an exception.** `withChainLock` removes the lock in a `finally` and takes over a lock whose holder is gone by ESRCH or by an unreadable lock older than the wait (chain.ts:312-383); the timeout variant is the documented fallback and was not re-reported as the cycle-01 item.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A cron expression that fires twice because of the lone-weekday rule.** The rule is `emit`, and the emitted set is a subset only when the author wrote an inconsistent day pair; that case is refused (`cron-day-fields-and`) rather than mistranslated (cron-translator.ts:234-262). -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A cron expression that fires twice because of the lone-weekday rule.** The rule is `emit`, and the emitted set is a subset only when the author wrote an inconsistent day pair; that case is refused (`cron-day-fields-and`) rather than mistranslated (cron-translator.ts:234-262).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A result event stored twice.** `resultEventKey(runId)` is the idempotency key and `sendResultEvent` re-sends the same prepared event on a failed write (result-ledger.ts:127-129, 256-272); the gateway stores a replayed event once. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A result event stored twice.** `resultEventKey(runId)` is the idempotency key and `sendResultEvent` re-sends the same prepared event on a failed write (result-ledger.ts:127-129, 256-272); the gateway stores a replayed event once.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A stale owner sidecar stealing a live claim / a dead claim blocking forever.** `writeOwner` refuses when the recorded pid is alive and re-creates the sidecar when it is not (request-queue.ts:385-400); the recycled-pid variant is the cycle-01 item and was not re-reviewed. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A stale owner sidecar stealing a live claim / a dead claim blocking forever.** `writeOwner` refuses when the recorded pid is alive and re-creates the sidecar when it is not (request-queue.ts:385-400); the recycled-pid variant is the cycle-01 item and was not re-reviewed.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A torn last JSONL line in the queue or state.** The queue is one file per request, not a JSONL log; every reader of a per-request file catches the parse failure. No JSONL queue reader exists in the reviewed files. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A torn last JSONL line in the queue or state.** The queue is one file per request, not a JSONL log; every reader of a per-request file catches the parse failure. No JSONL queue reader exists in the reviewed files.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **An answer applied twice.** Covered under Confirmed-Clean Surfaces; the lock, the stored-answer comparison and the key derivation together make the second application a duplicate. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **An answer applied twice.** Covered under Confirmed-Clean Surfaces; the lock, the stored-answer comparison and the key derivation together make the second application a duplicate.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

<!-- /ANCHOR:exhausted-approaches -->
## 10A. SATURATED / SWEPT DIMENSIONS AND EXPANSION FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

## 11. RULED OUT DIRECTIONS
- Double dispatch of one request: the exclusive owner sidecar before the rename and the orphan quarantine close it (iteration 1, evidence: request-queue.ts:385-421, request-drain.ts:360-366).
- An answer applied twice: the item lock, the stored-answer comparison and the item-id resume key make the second answer a duplicate (iteration 1, evidence: answer.ts:527-555).
- A cron mistranslation that fires twice: the translator either matches cron's either-match rule or refuses; the lone-weekday rule is verified and emitted (iteration 1, evidence: cron-translator.ts:234-311).
- A backwards clock re-dispatching a slot: the snapshot makes the previous slot explicit and a backwards clock falls back to first-fire accounting, which never dispatches (iteration 1, evidence: slot-accounting.ts:215-228).
- A torn queue or record file crashing a reader: every reader catches the parse failure; the one thrower has no production caller (iteration 1, evidence: request-queue.ts:441-458, routine-state.ts:116-169).

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: correctness (the only dimension this run reviews), with the remaining dimensions named but not covered.
- Focus area: no further iteration is dispatched under the cap. The next review run should take the security, traceability and maintainability dimensions, and should re-enter finding 1's chain windows with a live kill test.
- Reason: `maxIterations` is 1, so the loop stops here. The coverage gate will report the three unreviewed dimensions, which is the honest state of this focused pass.
- Rotation status: correctness reviewed; security, traceability and maintainability not started.
- Blocked/productive carry-forward: productive areas were the drain/chain handoff, the shared-state writers (`generation`, routine state, run record) and the queue's failure branches. Blocked: none.
- Required evidence for the next run: a kill test for the chain handoff, a two-process test for the generation stamp, and a torn-reason-file test for the status reader.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: the fifteen paths in `review-scope-files.txt`, all under `.skilled/skills/system-skilled-bots/runtime/lib` plus `.skilled/bin/bots.cjs`.
- Behavior claims to verify: the queue is a rename-based at-most-once queue under the user state root; every state change is a temp file and rename; a claim records its owner and an orphaned claim is quarantined, never re-run; an answer is written once and its resume is keyed by the item id; a run writes one record and one result event; a routine's fatigue streak is derived from records and only runs after `enabledAt` count; the cron translator is the only cron reader and must either translate exactly or refuse.
- Reuse and conventions: `writeStateAtomic` in the deep-loop runtime (fsync, rename); `writeStateFile` in state-root (temp, chmod 0600, rename); `withChainLock` for chain progress; per-request claim by exclusive owner sidecar plus rename.
- Review risks and gaps: the per-bot lease (runner.ts) and the item lock (needs-you.ts) are out of scope, so a finding that depends on them is reported at the scope boundary; status.ts is the consumer of the generation stamp and is read for contract only.

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | notApplicable | 1 | The packet spec (spec.md:25) describes the improvement loop, not the reviewed runtime modules; no claim maps to the code. |
| `checklist_evidence` | core | notApplicable | 1 | The packet has no checklist.md; acceptance-criteria.md is the only closure doc and it is not a checklist. |
| `skill_agent` | overlay | notApplicable | - | No agent definition is in the review target. |
| `agent_cross_runtime` | overlay | notApplicable | - | No runtime mirror is in the review target. |
| `feature_catalog_code` | overlay | notApplicable | - | Not run in this correctness pass. |
| `playbook_capability` | overlay | notApplicable | - | Not run in this correctness pass. |
<!-- MACHINE-OWNED: END -->

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `.skilled/bin/bots.cjs` | D1 | 1 | 0 P0, 0 P1, 1 P2 (enable/recordEnable race) | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | D1 | 1 | 0 P0, 0 P1, 1 P2 (generation stamp) | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | D1 | 1 | 0 P0, 0 P1, 2 P2 (enqueue retry, orphan move) | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | D1 | 1 | 0 P0, 1 P1 (chain handoff), 1 P2 (orphan abort) | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | clean |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | D1 | 1 | 0 P0, 0 P1, 1 P2 (run-record rewrite) | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` | D1 | 1 | 0 P0, 0 P1, 2 P2 (unstamped write, rewrite) | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | clean |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | clean |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts` | D1 | 1 | 0 P0, 0 P1, 1 P2 (lost update) | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | clean |
| `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | clean |
| `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 (context for the P1) | clean |
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | clean |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-history.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | clean |
<!-- MACHINE-OWNED: END -->

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 1
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-deepseek-1796360398699-g6nv7a, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T05:05:15Z
<!-- MACHINE-OWNED: END -->
