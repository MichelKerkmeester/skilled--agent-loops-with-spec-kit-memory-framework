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
- Review Target: system-skilled-bots slash commands and their assets: /bots:create, /bots:run, /bots:schedule, /bots:status and /doctor:bots command docs, their auto/confirm workflow YAML and presentation assets, and the command metadata, checked against .skilled/bin/bots.cjs, runtime/ and the mode packets (files)
- Started: 2026-12-04T01:44:02Z
- Status: COMPLETE
- Iteration: 2 of 2
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-glm-1796348560447-gbirdp
- Parent Session: 2026-12-04T01:42:24Z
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
| P2 (Suggestions) | 4 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness | correctness | 1.00 | 0/1/3 | complete |
| 2 | security | security | 0.11 | 0/0/1 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 4 |
| security | covered | 1 |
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
- Last 3 ratios: 1.00 -> 0.11
- convergenceScore: 0.89
- openFindings: 5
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
- graphCoverageMode: graph
- candidateCoverage: covered=5, ruledOut=3, deferred=0, blocked=0

### Search Debt
[None yet]

### Ruled-Out Candidates
- iteration 2 secret_exposure (ruled_out): vault contract verified in CLI and scoped text; evidence=.skilled/bin/bots.cjs:143
- iteration 2 privilege_misuse (ruled_out): no workflow passes --scope always or --expires; evidence=.skilled/bin/bots.cjs:599
- iteration 2 readonly_bypass (ruled_out): verb confinement matches CLI option tables; evidence=.skilled/commands/bots/status.md:21

### Clean Search Proof
- iteration 2 secret_exposure (ruled_out): vault contract verified in CLI and scoped text; evidence=.skilled/bin/bots.cjs:143
- iteration 2 privilege_misuse (ruled_out): no workflow passes --scope always or --expires; evidence=.skilled/bin/bots.cjs:599
- iteration 2 readonly_bypass (ruled_out): verb confinement matches CLI option tables; evidence=.skilled/commands/bots/status.md:21

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- dimension: none remaining under the 2-iteration cap — traceability and maintainability were not covered; the terminal gates record them as missing coverage
- focus area: the loop stops here per the max-iterations stop policy
- reason: iteration 2 of 2 is the cap
- rotation status: correctness complete (CONDITIONAL), security complete (CONDITIONAL on the carried P1), traceability and maintainability uncovered
- blocked/productive carry-forward: ITER1-P1-001 active; P2 advisories ITER1-P2-001/002/003 and ITER2-P2-005 active
- required evidence: n/a — loop ends
- recovery note: a follow-up review should cover the traceability and maintainability dimensions, which this cap left uncovered

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 1 active P1 finding(s) — required before release; not a P0 but still blocks PASS.

<!-- /ANCHOR:active-risks -->
