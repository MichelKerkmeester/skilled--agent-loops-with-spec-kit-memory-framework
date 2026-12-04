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
- Started: 2026-12-04T00:44:58.000Z
- Status: COMPLETE
- Iteration: 3 of 3
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-glm-1796345003084-kjg7y1
- Parent Session: 2026-12-04T00:43:00Z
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
| P2 (Suggestions) | 2 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness | correctness | 1.00 | 0/1/1 | complete |
| 2 | security | security | 0.14 | 0/0/1 | complete |
| 3 | traceability | traceability | 0.00 | 0/0/0 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 3 |
| security | covered | 0 |
| traceability | covered | 0 |
| maintainability | pending | 0 |

<!-- /ANCHOR:dimension-coverage -->
<!-- ANCHOR:blocked-stops -->
## 6. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 7. GRAPH CONVERGENCE
- graphConvergenceScore: 0.75
- graphDecision: STOP_BLOCKED
- graphBlockers: {"count":2,"description":"Dimension coverage (0%) is below threshold (80%). 2 gap(s) found. STOP is blocked until all required dimensions have meaningful coverage.","severity":"blocking","type":"uncovered_dimensions"}

<!-- /ANCHOR:graph-convergence -->
<!-- ANCHOR:trend -->
## 8. TREND
- Last 3 ratios: 1.00 -> 0.14 -> 0.00
- convergenceScore: 1.00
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
- graphCoverageMode: graph
- candidateCoverage: covered=3, ruledOut=6, deferred=0, blocked=0

### Search Debt
[None yet]

### Ruled-Out Candidates
- iteration 1 wrong_exit_code (ruled_out): docs already updated; tests workflow.vitest.ts:404-428 pin the behavior; evidence=.skilled/skills/system-skilled-bots/USER-GUIDE.md:2394
- iteration 1 failing_command (ruled_out): grep hits were answer.json/proposal.json/config.json cross-references, none a drained request id; evidence=.skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md:62
- iteration 2 trust_boundary_mismatch (ruled_out): lists match the code checks exactly; evidence=.skilled/bin/bots.cjs:3363
- iteration 2 wrong_exit_code (ruled_out): every documented code matches; evidence=.skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:38
- iteration 3 stale_claim (ruled_out): every checked constant and refusal name matches; evidence=.skilled/skills/system-skilled-bots/runtime/lib/skills.ts:29
- iteration 3 wrong_exit_code (ruled_out): documented exits match the code paths; evidence=.skilled/bin/bots.cjs:2718
- iteration 3 broken_cross_reference (ruled_out): only the section 6 enforcement table drifts (R1-P1-001); evidence=.skilled/skills/system-skilled-bots/ARCHITECTURE.md:168
- iteration 3 broken_cross_reference (ruled_out): no anchors to drift; evidence=.skilled/skills/system-skilled-bots/README.md:1

### Clean Search Proof
- iteration 1 wrong_exit_code (ruled_out): docs already updated; tests workflow.vitest.ts:404-428 pin the behavior; evidence=.skilled/skills/system-skilled-bots/USER-GUIDE.md:2394
- iteration 1 failing_command (ruled_out): grep hits were answer.json/proposal.json/config.json cross-references, none a drained request id; evidence=.skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md:62
- iteration 2 trust_boundary_mismatch (ruled_out): lists match the code checks exactly; evidence=.skilled/bin/bots.cjs:3363
- iteration 2 wrong_exit_code (ruled_out): every documented code matches; evidence=.skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:38
- iteration 3 stale_claim (ruled_out): every checked constant and refusal name matches; evidence=.skilled/skills/system-skilled-bots/runtime/lib/skills.ts:29
- iteration 3 wrong_exit_code (ruled_out): documented exits match the code paths; evidence=.skilled/bin/bots.cjs:2718
- iteration 3 broken_cross_reference (ruled_out): only the section 6 enforcement table drifts (R1-P1-001); evidence=.skilled/skills/system-skilled-bots/ARCHITECTURE.md:168
- iteration 3 broken_cross_reference (ruled_out): no anchors to drift; evidence=.skilled/skills/system-skilled-bots/README.md:1

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: none remaining under the cap; the run stops at `maxIterationsReached` with `maintainability` uncovered.
- Focus area: follow-up work for a future run — a maintainability pass (pattern compliance and documentation-quality claims across the same 11 docs) and a full anchor audit of every `file:line` citation in the skill's docs against current code.
- Reason: the 3-iteration cap is reached; the two open findings and the uncovered dimension are recorded for the merge.
- Rotation status: correctness (1), security (2), traceability (3) complete; maintainability uncovered.
- Blocked/productive carry-forward: productive — the anchor-sweep method is proven; nothing blocked.
- Required evidence: any follow-up finding needs doc file:line plus code file:line, per the bound focus.
- Recovery note: not applicable.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 1 active P1 finding(s) — required before release; not a P0 but still blocks PASS.

<!-- /ANCHOR:active-risks -->
