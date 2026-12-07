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
- Started: 2026-12-04T05:04:55.000Z
- Status: INITIALIZED
- Iteration: 1 of 1
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: true
- hasAdvisories: false
- Session ID: fanout-luna-1796360398699-g6nv7a
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none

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
| P1 (Required) | 2 |
| P2 (Suggestions) | 1 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness | correctness | 1.00 | 0/2/1 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 3 |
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
- graphConvergenceScore: 0.40
- graphDecision: STOP_BLOCKED
- graphBlockers: {"count":0,"description":"Dimension coverage (0%) is below threshold (80%). 0 gap(s) found. STOP is blocked until all required dimensions have meaningful coverage.","severity":"blocking","type":"uncovered_dimensions"}

<!-- /ANCHOR:graph-convergence -->
<!-- ANCHOR:trend -->
## 8. TREND
- Last 3 ratios: 1.00
- convergenceScore: 0.00
- openFindings: 3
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
- candidateCoverage: covered=3, ruledOut=1, deferred=3, blocked=1

### Search Debt
- iteration 1 state_root_lock_races (deferred): Carry the generation-stamp and shared-lock review into a follow-up correctness pass.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:681-700
- iteration 1 run_record_crash_atomicity (deferred): Verify the imported helper in a future pass that includes the integration surface.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:503-509
- iteration 1 result_ledger_recovery (deferred): Review append and recovery behavior when the imported ledger implementation is within scope.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:140-220
- iteration 1 cron_dst_gap_or_repeat (blocked): Need the slot-enumeration implementation in review scope to confirm or rule out DST gaps and repeats.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:13, .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:327-351, .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:152-185

### Ruled-Out Candidates
- iteration 1 answer_duplicate_application (ruled_out): Direct inspection confirmed the lock and duplicate return path.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:371-377, .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:527-555

### Clean Search Proof
- iteration 1 answer_duplicate_application (ruled_out): Direct inspection confirmed the lock and duplicate return path.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:371-377, .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:527-555

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: security
- Focus area: trust boundaries and authorization in the same pre-bound runtime files
- Reason: correctness was reviewed in this iteration; the configured one-iteration cap is reached
- Rotation status: remaining
- Blocked/productive carry-forward: queue state-transition tracing was productive; cron slot enumeration and result-ledger crash recovery remain blocked by scope and pass budget
- Required evidence: authorization checks, input validation boundaries, and caller-to-runtime paths in the listed files

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 2 active P1 finding(s) — required before release; not a P0 but still blocks PASS.
- 4 search-debt obligation(s) remain deferred or blocked. Verdict is CONDITIONAL until they are covered or ruled out.

<!-- /ANCHOR:active-risks -->
