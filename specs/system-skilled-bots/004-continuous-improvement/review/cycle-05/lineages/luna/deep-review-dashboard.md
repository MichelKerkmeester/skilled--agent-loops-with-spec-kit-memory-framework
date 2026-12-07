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
- Started: 2026-12-04T04:07:03Z
- Status: COMPLETE
- Iteration: 2 of 2
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-luna-1796356943641-754yyg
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
| 1 | correctness: test defects in the operator review focus | correctness | 1.00 | 0/0/3 | complete |
| 2 | security: test defects in the operator review focus | security | 0.25 | 0/0/4 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 3 |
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
- graphConvergenceScore: 0.40
- graphDecision: STOP_BLOCKED
- graphBlockers: {"count":0,"description":"Dimension coverage (0%) is below threshold (80%). 0 gap(s) found. STOP is blocked until all required dimensions have meaningful coverage.","severity":"blocking","type":"uncovered_dimensions"}

<!-- /ANCHOR:graph-convergence -->
<!-- ANCHOR:trend -->
## 8. TREND
- Last 3 ratios: 1.00 -> 0.25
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
- graphCoverageMode: graphless_fallback
- candidateCoverage: covered=11, ruledOut=7, deferred=0, blocked=0

### Search Debt
[None yet]

### Ruled-Out Candidates
- iteration 1 named_cli_fix_regressions (ruled_out): The scoped tests check each refusal and, for typo help, the process exit status.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:120-164, .skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:170-177
- iteration 1 setup_step_regressions (ruled_out): The step results and remedy text are asserted in the pre-bound tests.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:1263-1282, .skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:448-461, .skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:1050-1058
- iteration 1 secret_byte_bound (ruled_out): Both boundary and no-spawn assertions are present.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:709-714, .skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:323-335
- iteration 2 secret_storage_permissions (ruled_out): Tests assert owner-only directory and file modes after storage.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:284-292
- iteration 2 keychain_argument_confidentiality (ruled_out): The scoped test checks both forms are absent from every argv element and confirms stdin carries the value.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:305-322
- iteration 2 secret_output_redaction (ruled_out): The tests check encoded output forms and withholding when a leak occurs.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:699-875
- iteration 2 off_roster_answer_refusal (ruled_out): The direct answer tests verify refusal and unchanged item state.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:564-620

### Clean Search Proof
- iteration 1 named_cli_fix_regressions (ruled_out): The scoped tests check each refusal and, for typo help, the process exit status.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:120-164, .skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:170-177
- iteration 1 setup_step_regressions (ruled_out): The step results and remedy text are asserted in the pre-bound tests.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:1263-1282, .skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:448-461, .skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:1050-1058
- iteration 1 secret_byte_bound (ruled_out): Both boundary and no-spawn assertions are present.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:709-714, .skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:323-335
- iteration 2 secret_storage_permissions (ruled_out): Tests assert owner-only directory and file modes after storage.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:284-292
- iteration 2 keychain_argument_confidentiality (ruled_out): The scoped test checks both forms are absent from every argv element and confirms stdin carries the value.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:305-322
- iteration 2 secret_output_redaction (ruled_out): The tests check encoded output forms and withholding when a leak occurs.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:699-875
- iteration 2 off_roster_answer_refusal (ruled_out): The direct answer tests verify refusal and unchanged item state.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:564-620

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: traceability.
- Focus area: bounded code-to-test cross-reference integrity and named integration touchpoints.
- Reason: security coverage is complete for this pass; traceability is the next configured dimension.
- Rotation status: correctness and security reviewed; traceability and maintainability remain.
- Blocked/productive carry-forward: direct source-to-test comparison was productive; keep the exact pre-bound file list.
- Required evidence: exact scoped source/test pairs and any protocol status that can be evidenced within scope.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 4 active P2 finding(s) — advisory only; release is not blocked by P2 alone, but the debt is tracked here so it does not disappear.

<!-- /ANCHOR:active-risks -->
