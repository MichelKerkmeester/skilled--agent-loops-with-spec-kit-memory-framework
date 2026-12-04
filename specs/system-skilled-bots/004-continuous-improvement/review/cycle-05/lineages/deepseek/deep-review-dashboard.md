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
- Started: 2026-12-04T04:02:50Z
- Status: COMPLETE
- Iteration: 2 of 2
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: true
- hasAdvisories: false
- Session ID: fanout-deepseek-1796356943641-754yyg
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
| 1 | correctness | correctness | 1.00 | 0/1/3 | complete |
| 2 | security, traceability, maintainability | security/traceability/maintainability | 0.11 | 0/0/1 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 5 |
| security | covered | 0 |
| traceability | covered | 0 |
| maintainability | covered | 0 |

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
- candidateCoverage: covered=4, ruledOut=4, deferred=1, blocked=0

### Search Debt
- iteration 2 missing_test_coverage (deferred): Neither file was read in either iteration; the iteration cap was reached; evidence=specs/system-skilled-bots/004-continuous-improvement/review/cycle-05/lineages/deepseek/review-scope-files.txt:20

### Ruled-Out Candidates
- iteration 1 flaky_test (ruled_out): Relative item states are preserved and no fixture boundary is near the shifted clock; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:208
- iteration 2 flaky_test (ruled_out): Every temp dir comes from mkdtempSync and no in-scope file mutates process.env or module state; evidence=.skilled/skills/system-skilled-bots/runtime/tests/support.ts:18, .skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts:47
- iteration 2 secrecy_assertion (ruled_out): Five distinct surfaces assert the plaintext value is absent; evidence=.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:685
- iteration 2 flaky_test (ruled_out): A six-hour cron leaves hours of margin between the computed value and the assertion; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:470
- iteration 2 weak_assertion (ruled_out): The guard rejects a not-found lookup, which is what it is for; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:622

### Clean Search Proof
- iteration 1 flaky_test (ruled_out): Relative item states are preserved and no fixture boundary is near the shifted clock; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:208
- iteration 2 flaky_test (ruled_out): Every temp dir comes from mkdtempSync and no in-scope file mutates process.env or module state; evidence=.skilled/skills/system-skilled-bots/runtime/tests/support.ts:18, .skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts:47
- iteration 2 secrecy_assertion (ruled_out): Five distinct surfaces assert the plaintext value is absent; evidence=.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:685
- iteration 2 flaky_test (ruled_out): A six-hour cron leaves hours of margin between the computed value and the assertion; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:470
- iteration 2 weak_assertion (ruled_out): The guard rejects a not-found lookup, which is what it is for; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:622

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: none remaining — all four configured dimensions are reviewed
- Focus area: the open P1 needs a CLI-level case (`runCli(world, ['badverb', '--help'])` asserting the usage exit) and the new P2 needs one case (`channel roster --as` and `channel unlink --as`)
- Reason: the iteration cap is reached, so this pass becomes the synthesis input rather than a new review pass
- Rotation status: correctness swept in iteration 1, security/traceability/maintainability swept in iteration 2; no dimension exhausted
- Blocked/productive carry-forward: productive — the parser-to-`main` seam and the untested `parseChannel` branches are where surviving mutations live
- Required evidence: none further at this cap; the deferred scope files are named in the search ledger rather than reported clean

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 1 active P1 finding(s) — required before release; not a P0 but still blocks PASS.
- 1 search-debt obligation(s) remain deferred or blocked. Verdict is CONDITIONAL until they are covered or ruled out.

<!-- /ANCHOR:active-risks -->
