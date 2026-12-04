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
- Review Target: system-skilled-bots docs and guides against the code: SKILL.md, README.md, ARCHITECTURE.md, INSTALL-GUIDE.md, USER-GUIDE.md and the mode packet references, checked against .skilled/bin/bots.cjs and runtime/lib (files)
- Started: 2026-12-04T00:48:17Z
- Status: COMPLETE
- Iteration: 3 of 3
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-luna-1796345003084-kjg7y1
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
| P1 (Required) | 0 |
| P2 (Suggestions) | 4 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | Correctness: compare the enqueue source refusal, extra positional argument and malformed drained request ID documentation against the CLI/runtime. Operator review focus: check concrete bots documentation claims against .skilled/bin/bots.cjs and runtime/lib, including the latest behavior changes. | correctness | 1.00 | 0/0/1 | complete |
| 2 | Security: secret prompt cancellation after a typed byte and read-only child access to bots secret list. Operator review focus: check concrete documentation claims against .skilled/bin/bots.cjs and runtime/lib, including whether the latest secret behavior is documented accurately. | security | 0.67 | 0/0/3 | complete |
| 3 | Traceability: setup record job undo id and setup engine documentation references. Operator review focus: check concrete bots documentation claims against .skilled/bin/bots.cjs and runtime/lib, including the latest setup record behavior. | traceability | 0.25 | 0/0/4 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 1 |
| security | covered | 2 |
| traceability | covered | 1 |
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
- Last 3 ratios: 1.00 -> 0.67 -> 0.25
- convergenceScore: 0.75
- openFindings: 4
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
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: maintainability.
- Focus area: not reviewed in this lineage.
- Reason: the configured maximum of three iterations has been reached.
- Rotation status: correctness, security, and traceability reviewed; maintainability remains uncovered at the cap.
- Blocked/productive carry-forward: the direct documentation-to-code and reference-to-call-site checks were productive; retain the bounded manifest and named code surfaces.
- Required evidence: a new authorized iteration budget would be needed to review maintainability.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 4 active P2 finding(s) — advisory only; release is not blocked by P2 alone, but the debt is tracked here so it does not disappear.

<!-- /ANCHOR:active-risks -->
