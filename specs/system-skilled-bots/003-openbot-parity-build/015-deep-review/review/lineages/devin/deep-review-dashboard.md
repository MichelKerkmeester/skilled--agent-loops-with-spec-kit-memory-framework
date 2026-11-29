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
- Started: 2026-11-29T09:01:00Z
- Status: COMPLETE
- Iteration: 6 of 24
- Provisional Verdict: CONDITIONAL
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-devin-1795942815799-kltu0c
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
| P1 (Required) | 9 |
| P2 (Suggestions) | 6 |
| Resolved | 1 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | Frontier node F-1-004: correctness | correctness | 1.00 | 0/0/2 | complete |
| 2 | Frontier node F-1-004: security | security | 1.00 | 0/1/0 | complete |
| 3 | Frontier node F-1-004: traceability | traceability | 1.00 | 0/3/1 | complete |
| 4 | Frontier node F-1-004: maintainability | maintainability | 1.00 | 0/1/1 | complete |
| 5 | Seeded-row backlog: traceability | traceability | 1.00 | 0/2/1 | complete |
| 6 | Seeded-row backlog: traceability | traceability | 1.00 | 0/3/1 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 2 |
| security | covered | 1 |
| traceability | covered | 10 |
| maintainability | covered | 2 |

<!-- /ANCHOR:dimension-coverage -->
<!-- ANCHOR:blocked-stops -->
## 6. BLOCKED STOPS
### Iteration 5 — blocked by [dimensionCoverageGate]
- Recovery: Clear the failed legal-stop gates before stopping: dimensionCoverageGate. Unfinished core protocols: checklist_evidence. The last iteration under the cap is reserved for them, each needing file:line evidence.
- Gate results: candidateCoverageGate: true, claimAdjudicationGate: true, convergenceGate: true, dimensionCoverageGate: false, evidenceDensityGate: true, fixCompletenessReplayGate: true, graphlessFallbackGate: true, hotspotSaturationGate: true, p0ResolutionGate: true
- Timestamp: 2026-11-29T09:05:39.289Z

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 7. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: none
- graphBlockers: none

<!-- /ANCHOR:graph-convergence -->
<!-- ANCHOR:trend -->
## 8. TREND
- Last 3 ratios: 1.00 -> 1.00 -> 1.00
- convergenceScore: 0.00
- openFindings: 15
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
- Frontier size: 1 nodes (0 open, 0 active, 1 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 0
- Revisits: 0
- Budget depth1: 4 of 12 iterations spent
- Budget depth2: 0 of 16.4 iterations spent
- Budget depth3: 0 of 20 iterations spent
- Active node: none
- Follow-up review work: none

<!-- /ANCHOR:frontier -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: traceability (verification pass)
- Focus area: re-read the P1 findings raised in this run and confirm no new defect exists on the paths they name — `panes.rs` chat pane, the three probe prompts against the router vocabulary, and the trigger index build input
- Reason: every seeded row that could be settled is settled; the next pass should test convergence with a low-novelty verification iteration rather than open new scope
- Rotation status: all four dimensions covered; this is the third cross-cutting traceability pass
- Blocked/productive carry-forward: productive — evidence files from earlier phases settle probe rows without running the router
- Required evidence: file:line for any new claim; no new findings expected, and a clean pass must say so explicitly

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 9 active P1 finding(s) — required before release; not a P0 but still blocks PASS.
- Latest blocked_stop at run 5: dimensionCoverageGate. Recovery: Clear the failed legal-stop gates before stopping: dimensionCoverageGate. Unfinished core protocols: checklist_evidence. The last iteration under the cap is reserved for them, each needing file:line evidence..

<!-- /ANCHOR:active-risks -->
