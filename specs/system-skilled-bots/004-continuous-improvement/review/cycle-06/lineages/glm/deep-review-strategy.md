---
title: Deep Review Strategy - fanout-glm-1796360398699-g6nv7a
description: Review strategy for the glm fan-out lineage of cycle-06 over system-skilled-bots runtime failure paths.
---

# Deep Review Strategy - Session Tracking (lineage glm)

## 2. TOPIC

Review: system-skilled-bots runtime logic under failure: state-root locking and atomic writes, the request queue, drain and answer paths, run and result records, routines and the cron translator in `.skilled/skills/system-skilled-bots/runtime/lib` and `.skilled/bin/bots.cjs`. Target type: files.

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] security
- [ ] traceability
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- The Rust crate is out of scope.
- Already fixed in cycle 01, do not repeat: producer-owned enqueue sources, malformed drained id, cross-checkout drain, resume key namespace, recycled pid sidecar, chain-lock timeout.
- Operator review focus bounds this lineage to correctness-under-failure defect classes; no style-only passes.

## 5. STOP CONDITIONS

- stopPolicy max-iterations with maxIterations=1: the loop stops at the iteration cap; convergence is telemetry only.
- Report only defects with file, line and the failing sequence.

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 1
- P2 (Suggestions): 4
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- RMW-race lens (read every writer of one state file, check for a shared lock, reconstruct the interleaving): surfaced all five findings across four files (iteration 1)
- Module-header contract comparison for spec_code: confirmed the documented tradeoffs (marker-before-rename loss, orphan quarantine, no slot backfill) and isolated the one real drift (iteration 1)

## 9. WHAT FAILED

- Line-by-line coverage of bots.cjs (3575 lines) was out of the iteration's tool budget; only the command map and the enable flow region were read — the CLI surface beyond that region is unreviewed (iteration 1)

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### An answer applied twice: the stored text+scope comparison (answer.ts:439-445), the `resumeRequestId` short-circuit (answer.ts:528-531) and the derived request id (request-record.ts:140-142, validated at request-record.ts:293) close both double-apply paths; the no-resume drop only unlinking from the inbox (answer.ts:508-517) can miss an already-claimed resume, which is inherent to "still queued" and matches the doc at answer.ts:14-15. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: An answer applied twice: the stored text+scope comparison (answer.ts:439-445), the `resumeRequestId` short-circuit (answer.ts:528-531) and the derived request id (request-record.ts:140-142, validated at request-record.ts:293) close both double-apply paths; the no-resume drop only unlinking from the inbox (answer.ts:508-517) can miss an already-claimed resume, which is inherent to "still queued" and matches the doc at answer.ts:14-15.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Cron that never fires or fires twice: launchd dictionary emission keeps one dictionary per slot tuple (cron-translator.ts:305-310), merges starts with exact-key dedupe (cron-translator.ts:406-416), and refuses the day-field AND case rather than mis-translating (cron-translator.ts:243-248); DST gap/repeat behavior belongs to launchd and slot accounting never backfills missed slots. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Cron that never fires or fires twice: launchd dictionary emission keeps one dictionary per slot tuple (cron-translator.ts:305-310), merges starts with exact-key dedupe (cron-translator.ts:406-416), and refuses the day-field AND case rather than mis-translating (cron-translator.ts:243-248); DST gap/repeat behavior belongs to launchd and slot accounting never backfills missed slots.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Half-written request or record reaching a reader: all writers stage in tmp/ (outside the watched inbox) and rename (request-queue.ts:116-125, 155-180); a crash mid-write leaves at most residue in tmp/, which no module reads. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Half-written request or record reaching a reader: all writers stage in tmp/ (outside the watched inbox) and rename (request-queue.ts:116-125, 155-180); a crash mid-write leaves at most residue in tmp/, which no module reads.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Same key enqueued twice running twice: prevented by the exclusive seen marker (request-queue.ts:162-168); the only bypass is a replay after `pruneSeenMarkers` removed the marker (request-queue.ts:294-328), which the header documents as the signed-source tradeoff (request-queue.ts:17-18). -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Same key enqueued twice running twice: prevented by the exclusive seen marker (request-queue.ts:162-168); the only bypass is a replay after `pruneSeenMarkers` removed the marker (request-queue.ts:294-328), which the header documents as the signed-source tradeoff (request-queue.ts:17-18).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Stale lock blocking forever / stolen from a live owner: the chain lock's ESRCH rule plus unique rename takeover bounds every wait at 10 s with a fallback (chain.ts:312-383); the claim sidecar's recycled-pid case is the cycle-01 fixed class and was not re-opened. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Stale lock blocking forever / stolen from a live owner: the chain lock's ESRCH rule plus unique rename takeover bounds every wait at 10 s with a fallback (chain.ts:312-383); the claim sidecar's recycled-pid case is the cycle-01 fixed class and was not re-opened.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Torn last JSONL line breaking a reader: no in-scope module reads an append-only JSONL log; records are one-JSON-per-file written by rename (state-root.ts:271-282), and readers parse whole files with explicit refusal results (run-record.ts:518-549, request-queue.ts:441-458). Not applicable to this target. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Torn last JSONL line breaking a reader: no in-scope module reads an append-only JSONL log; records are one-JSON-per-file written by rename (state-root.ts:271-282), and readers parse whole files with explicit refusal results (run-record.ts:518-549, request-queue.ts:441-458). Not applicable to this target.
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

- Torn-JSONL-reader class: no in-scope module reads an append-only JSONL log; records are one-JSON-per-file renamed atomically (iteration 1, evidence: request-queue.ts:116-125, run-record.ts:518-549)
- Double-apply of enqueue/drain/answer: closed by seen markers, resumeRequestId short-circuit and gateway idempotent replay (iteration 1, evidence: request-queue.ts:162-168, answer.ts:528-531, result-ledger.ts:256-273)
- Stale-lock forever / live-owner steal: chain lock is bounded (10 s, ESRCH takeover); recycled-pid sidecar is the cycle-01 fixed class, not re-opened (iteration 1, evidence: chain.ts:312-383)
- Cron never-fires/twice: translator refuses the inexpressible AND-day case and dedupes merged dictionaries (iteration 1, evidence: cron-translator.ts:234-262, 406-416)

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- dimension: security
- focus area: trust boundaries across the queue and state files (untrusted request fields reaching prompts, roster and grant checks, secret handling in answers)
- reason: the loop's one iteration covered correctness under the operator focus; security is the next canonical dimension for a follow-up run (maxIterations=1 stops this lineage here)
- rotation status: correctness covered (1 pass); security, traceability, maintainability uncovered by this lineage
- blocked/productive carry-forward: productive — the RMW-race lens (read writers, check for a shared lock, reconstruct the interleaving) surfaced all five findings; prefer it for the remaining state files
- required evidence: file:line plus failing sequence for any reported defect

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: `.skilled/bin/bots.cjs` (CLI entry, lock orchestration, command surface) and 14 runtime/lib modules: state-root.ts, request-queue.ts, request-drain.ts, request-record.ts, answer.ts, run-record.ts, result-ledger.ts, routine.ts, routine-state.ts, cron-translator.ts, slot-accounting.ts, chain.ts, activity.ts, run-history.ts.
- Behavior claims: bots persist state under concurrent CLI invocations; crash mid-write must not corrupt readers; enqueue/drain/answer are idempotent per key; schedules survive DST, UTC/local day boundaries, backwards clocks.
- Review risks: read-modify-write races between processes; check-then-act gaps; locks not released on exception paths; stale locks from dead pids; torn last JSONL line; writes without temp-then-rename; double-apply of answers; DST gap/repeat; UTC vs local day; cron never-fires/twice.
- Out of scope: Rust crate; cycle-01 fixed classes (producer-owned enqueue sources, malformed drained id, cross-checkout drain, resume key namespace, recycled pid sidecar, chain-lock timeout).

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | partial | 1 | module-header contracts vs implementation over all 15 files; one drift: routine-state enabledAt invariant broken under concurrent writers (R1-P1-001) |
| `checklist_evidence` | core | notApplicable | 1 | files target with no checklist artifact |
| `skill_agent` | overlay | pending | - | |
| `agent_cross_runtime` | overlay | pending | - | |
| `feature_catalog_code` | overlay | pending | - | |
| `playbook_capability` | overlay | pending | - | |
<!-- MACHINE-OWNED: END -->

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|---------------------|----------------|----------|--------|
| .skilled/bin/bots.cjs | D1 (partial: command map + enable flow) | 1 | 0 P0, 0 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts | D1 | 1 | 0 P0, 0 P1, 2 P2 | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | D1 | 1 | 0 P0, 0 P1, 1 P2 | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | D1 | 1 | clean | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts | D1 | 1 | clean | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/answer.ts | D1 | 1 | 0 P0, 0 P1, 1 P2 (shared R1-P2-003) | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts | D1 | 1 | 0 P0, 0 P1, 1 P2 (shared R1-P2-003) | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts | D1 | 1 | clean | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/routine.ts | D1 | 1 | clean | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts | D1 | 1 | 0 P0, 1 P1, 0 P2 | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts | D1 | 1 | clean | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts | D1 | 1 | clean | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/chain.ts | D1 | 1 | clean | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/activity.ts | D1 | 1 | clean | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/run-history.ts | D1 | 1 | clean | complete |
<!-- MACHINE-OWNED: END -->

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 1
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-glm-1796360398699-g6nv7a, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T05:01:40.000Z
<!-- MACHINE-OWNED: END -->

resource-map.md not present; skipping coverage gate.
