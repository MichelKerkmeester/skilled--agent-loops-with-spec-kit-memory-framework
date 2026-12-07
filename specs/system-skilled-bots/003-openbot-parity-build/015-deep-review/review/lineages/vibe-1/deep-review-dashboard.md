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
- Started: 2026-11-29T09:01:21.922Z
- Status: COMPLETE
- Iteration: 10 of 24
- Provisional Verdict: CONDITIONAL
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-vibe-1-1795942815799-kltu0c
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
| P1 (Required) | 12 |
| P2 (Suggestions) | 7 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | Frontier node F-1-001: correctness | correctness | 1.00 | 0/1/3 | complete |
| 2 | Frontier node F-1-006: correctness | correctness | 1.00 | 0/1/0 | complete |
| 3 | Frontier node F-1-001: security | security | 1.00 | 0/0/2 | complete |
| 4 | Frontier node F-1-006: security | security | 1.00 | 0/1/0 | complete |
| 5 | Frontier node F-1-001: traceability | traceability | 1.00 | 0/3/0 | complete |
| 6 | Frontier node F-1-006: traceability | traceability | 1.00 | 0/4/0 | complete |
| 7 | Frontier node F-1-001: maintainability | maintainability | 1.00 | 0/0/2 | complete |
| 8 | Frontier node F-1-006: maintainability | maintainability | 0.00 | 0/0/0 | complete |
| 9 | Cross-reference fallback: the last eight seeded rows | traceability | 1.00 | 0/2/0 | complete |
| 10 | Traceability closeout: contracts/versioning.md rule 3 across the ten state files | traceability | 0.00 | 0/0/0 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 7 |
| security | covered | 3 |
| traceability | covered | 7 |
| maintainability | covered | 2 |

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
- Last 3 ratios: 0.00 -> 1.00 -> 0.00
- convergenceScore: 1.00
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
- Frontier size: 2 nodes (0 open, 0 active, 2 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 0
- Revisits: 0
- Budget depth1: 8 of 12 iterations spent
- Budget depth2: 0 of 12.4 iterations spent
- Budget depth3: 0 of 16 iterations spent
- Active node: none
- Follow-up review work: none

<!-- /ANCHOR:frontier -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: none remaining
- Focus area: synthesis — the traceability closeout is complete and the coverage gate's last input is satisfied
- Reason: both bound nodes covered across all four canonical dimensions, all 24 seeded rows dispositioned, and the versioning contract verified complete
- Rotation status: F-1-001 all four dimensions covered; F-1-006 all four dimensions covered; cross-reference fallback complete; traceability closeout complete
- Blocked/productive carry-forward: productive — enumerating the contract's own file list turned a vague "records are versioned" claim into ten verified rows
- Required evidence: none; the next step is the terminal gates and the synthesis report

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 12 active P1 finding(s) — required before release; not a P0 but still blocks PASS.

<!-- /ANCHOR:active-risks -->
