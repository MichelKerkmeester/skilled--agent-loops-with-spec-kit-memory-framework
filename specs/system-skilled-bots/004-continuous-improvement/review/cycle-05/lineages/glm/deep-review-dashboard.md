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
- Review Target: system-skilled-bots tests: the vitest suite under .skilled/skills/system-skilled-bots/runtime/tests against runtime/lib and .skilled/bin/bots.cjs, with weight on the code cycles 01 to 04 changed (answer.ts, channel-setup.ts, first-run-setup.ts, request-drain.ts, secrets.ts, setup-steps.ts, bots.cjs) (files)
- Started: 2026-12-04T04:04:45Z
- Status: COMPLETE
- Iteration: 2 of 2
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-glm-1796356943641-754yyg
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
| P2 (Suggestions) | 4 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness + operator review focus (test defects: untested behaviour, flaky tests, weak assertions, named-fix coverage) | correctness | 1.00 | 0/1/3 | complete |
| 2 | security + operator review focus (test defects: flaky-timer resolution, security-surface coverage sweep) | security | 0.11 | 0/0/1 | complete |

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
- graphCoverageMode: graphless_fallback
- candidateCoverage: covered=3, ruledOut=3, deferred=0, blocked=0

### Search Debt
[None yet]

### Ruled-Out Candidates
- iteration 1 weak_assertion (ruled_out): no assertion found that passes whatever the code does; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:100-101
- iteration 2 env_isolation (ruled_out): env and temp-dir hygiene verified clean; evidence=.skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts:39-45
- iteration 2 missing_gate_coverage (ruled_out): gate refusal path covered; evidence=.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:272-286

### Clean Search Proof
- iteration 1 weak_assertion (ruled_out): no assertion found that passes whatever the code does; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:100-101
- iteration 2 env_isolation (ruled_out): env and temp-dir hygiene verified clean; evidence=.skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts:39-45
- iteration 2 missing_gate_coverage (ruled_out): gate refusal path covered; evidence=.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:272-286

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- dimension: none remaining — the iteration cap (2) is reached; D3 Traceability and D4 Maintainability stay uncovered and are named for the operator or a rerun.
- focus area: n/a (terminal stop).
- reason: stopPolicy max-iterations with maxIterations 2; terminal gates and synthesis follow.
- rotation status: D1 complete (CONDITIONAL), D2 complete (CONDITIONAL via carried P1), D3/D4 not covered.
- blocked/productive carry-forward: PRODUCTIVE — exact-string guard grep + targeted region read; the uncovered roster `--as` guard and the three guard-family P2s are the concrete remediation seeds.
- required evidence: n/a (terminal stop).
- recovery note: a rerun of `/deep:review` over the same target with D3/D4 dimensions would close the coverage gap the cap leaves.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 1 active P1 finding(s) — required before release; not a P0 but still blocks PASS.

<!-- /ANCHOR:active-risks -->
