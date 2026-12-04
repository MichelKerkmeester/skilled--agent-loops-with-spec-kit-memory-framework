---
title: Deep Review Dashboard
description: Auto-generated reducer view over the review packet.
---

# Deep Review Dashboard - Session Overview

Auto-generated from JSONL state log, iteration files, findings registry, and strategy state. Never manually edited.

<!-- ANCHOR:overview -->
## 1. OVERVIEW

Reducer-generated observability surface for the active review packet.

<!-- /ANCHOR:overview -->
<!-- ANCHOR:status -->
## 2. STATUS
- Review Target: system-skilled-bots runtime logic under failure: state-root locking and atomic writes, the request queue, drain and answer paths, run and result records, routines and the cron translator in .skilled/skills/system-skilled-bots/runtime/lib and .skilled/bin/bots.cjs (files)
- Started: 2026-12-04T05:05:15Z
- Status: COMPLETE
- Iteration: 1 of 1
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-deepseek-1796360398699-g6nv7a
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:dimension-expansion -->
## 2A. DIMENSION EXPANSION
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:dimension-expansion -->
<!-- ANCHOR:findings-summary -->
## 3. FINDINGS SUMMARY

| Severity | Count |
|----------|------:|
| P0 (Blockers) | 0 |
| P1 (Required) | 1 |
| P2 (Suggestions) | 5 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness | correctness | 1.00 | 0/1/5 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 6 |
| security | pending | 0 |
| traceability | pending | 0 |
| maintainability | pending | 0 |

<!-- /ANCHOR:dimension-coverage -->
<!-- ANCHOR:blocked-stops -->
## 6. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 7. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: none
- graphBlockers: none

<!-- /ANCHOR:graph-convergence -->
<!-- ANCHOR:trend -->
## 8. TREND
- Last 3 ratios: 1.00
- convergenceScore: 0.00
- openFindings: 6
- persistentSameSeverity: 0
- severityChanged: 0
- repeatedFindings (deprecated combined bucket): 0

<!-- /ANCHOR:trend -->
<!-- ANCHOR:corruption-warnings -->
## 9. CORRUPTION WARNINGS
No corrupt JSONL lines detected.

<!-- /ANCHOR:corruption-warnings -->
<!-- ANCHOR:search-debt -->
## 10. SEARCH DEBT
- graphCoverageMode: graphless_fallback
- candidateCoverage: covered=3, ruledOut=4, deferred=0, blocked=0

### Search Debt
[None yet]

### Ruled-Out Candidates
- iteration 1 schedule_clock_timezone (ruled_out): The snapshot plus first-fire fallback never re-dispatches, and DST gaps are accounted as skipped rather than backfilled.; evidence=slot-accounting.ts:226, cron-translator.ts:291
- iteration 1 torn_read (ruled_out): Per-request files, not a JSONL log, and every production reader returns a refusal on a parse failure.; evidence=request-queue.ts:454, routine-state.ts:130
- iteration 1 lock_release_on_exception (ruled_out): The item lock and the chain lock are both released in a finally block.; evidence=answer.ts:375, chain.ts:381
- iteration 1 enqueue_drain_answer_idempotency (ruled_out): A repeat answer finds the stored answer, compares text and scope, and returns the existing resume request id.; evidence=answer.ts:528, request-record.ts:237

### Clean Search Proof
- iteration 1 schedule_clock_timezone (ruled_out): The snapshot plus first-fire fallback never re-dispatches, and DST gaps are accounted as skipped rather than backfilled.; evidence=slot-accounting.ts:226, cron-translator.ts:291
- iteration 1 torn_read (ruled_out): Per-request files, not a JSONL log, and every production reader returns a refusal on a parse failure.; evidence=request-queue.ts:454, routine-state.ts:130
- iteration 1 lock_release_on_exception (ruled_out): The item lock and the chain lock are both released in a finally block.; evidence=answer.ts:375, chain.ts:381
- iteration 1 enqueue_drain_answer_idempotency (ruled_out): A repeat answer finds the stored answer, compares text and scope, and returns the existing resume request id.; evidence=answer.ts:528, request-record.ts:237

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: correctness (the only dimension this run reviews), with the remaining dimensions named but not covered.
- Focus area: no further iteration is dispatched under the cap. The next review run should take the security, traceability and maintainability dimensions, and should re-enter finding 1's chain windows with a live kill test.
- Reason: `maxIterations` is 1, so the loop stops here. The coverage gate will report the three unreviewed dimensions, which is the honest state of this focused pass.
- Rotation status: correctness reviewed; security, traceability and maintainability not started.
- Blocked/productive carry-forward: productive areas were the drain/chain handoff, the shared-state writers (`generation`, routine state, run record) and the queue's failure branches. Blocked: none.
- Required evidence for the next run: a kill test for the chain handoff, a two-process test for the generation stamp, and a torn-reason-file test for the status reader.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 1 active P1 finding(s) — required before release; not a P0 but still blocks PASS.

<!-- /ANCHOR:active-risks -->
