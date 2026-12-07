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
- Review Target: specs/system-skilled-bots/003-openbot-parity-build (spec-folder)
- Started: 2026-11-29T09:01:23Z
- Status: COMPLETE
- Iteration: 12 of 24
- Provisional Verdict: PASS
- hasSearchDebt: false
- hasAdvisories: true
- Session ID: fanout-pi-1795942815799-kltu0c
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: converged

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
| P1 (Required) | 0 |
| P2 (Suggestions) | 19 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | Frontier node F-1-003: correctness | correctness | 1.00 | 0/0/2 | complete |
| 2 | Frontier node F-1-008: correctness | correctness | 1.00 | 0/0/12 | complete |
| 3 | Frontier node F-1-003: security | security | 0.00 | 0/0/0 | complete |
| 4 | Frontier node F-1-008: security | security | 0.00 | 0/0/0 | complete |
| 5 | Frontier node F-1-003: traceability | traceability | 1.00 | 0/0/1 | complete |
| 6 | Frontier node F-1-003: maintainability | maintainability | 1.00 | 0/0/2 | complete |
| 7 | Frontier node F-1-008: traceability | traceability | 0.00 | 0/0/0 | complete |
| 8 | Frontier node F-1-008: maintainability | maintainability | 1.00 | 0/0/1 | complete |
| 9 | Frontier node F-2-009: correctness | correctness | 0.00 | 0/0/0 | complete |
| 10 | Frontier node F-2-009: security | security | 0.00 | 0/0/0 | complete |
| 11 | Frontier node F-2-009: traceability | traceability | 0.00 | 0/0/0 | complete |
| 12 | Frontier node F-2-009: maintainability | maintainability | 1.00 | 0/0/1 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 14 |
| security | covered | 0 |
| traceability | covered | 1 |
| maintainability | covered | 4 |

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
- Last 3 ratios: 0.00 -> 0.00 -> 1.00
- convergenceScore: 0.00
- openFindings: 19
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
- No search-depth state captured (legacy v1 record).
- graphCoverageMode: none

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:frontier -->
## 10B. FRONTIER
- Frontier size: 3 nodes (0 open, 0 active, 3 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 0
- Revisits: 0
- Budget depth1: 8 of 12 iterations spent
- Budget depth2: 4 of 12.4 iterations spent
- Budget depth3: 0 of 12 iterations spent
- Active node: none
- Follow-up review work: none

<!-- /ANCHOR:frontier -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: none remaining
- Focus area: the frontier is drained once F-2-009 closes; the next step is the stop decision, which the convergence script computes
- Reason: all three nodes now have all four dimensions covered
- Rotation status: all dimensions complete for F-2-009
- Required evidence: none
- Recovery note: none

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 19 active P2 finding(s) — advisory only; release is not blocked by P2 alone, but the debt is tracked here so it does not disappear.

<!-- /ANCHOR:active-risks -->
