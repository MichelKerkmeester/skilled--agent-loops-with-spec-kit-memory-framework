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
- Started: 2026-11-29T09:08:33Z
- Status: COMPLETE
- Iteration: 6 of 24
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-codex-1795942815799-kltu0c
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: blockedStop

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
| P2 (Suggestions) | 1 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | Frontier node F-1-005: correctness | correctness | 1.00 | 0/1/0 | complete |
| 2 | Frontier node F-1-005: security | security | 0.17 | 0/1/1 | complete |
| 3 | Frontier node F-1-005: traceability | traceability | 0.00 | 0/1/1 | complete |
| 4 | Frontier node F-1-005: maintainability | maintainability | 0.00 | 0/1/1 | complete |
| 5 | Frontier node F-1-005: traceability | traceability | 0.42 | 0/1/1 | complete |
| 6 | Frontier node F-1-005: traceability | traceability | 0.42 | 0/1/1 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 1 |
| security | covered | 1 |
| traceability | covered | 0 |
| maintainability | covered | 0 |

<!-- /ANCHOR:dimension-coverage -->
<!-- ANCHOR:blocked-stops -->
## 6. BLOCKED STOPS
### Iteration 5 — blocked by [dimensionCoverageGate]
- Recovery: Clear the failed legal-stop gates before stopping: dimensionCoverageGate.
- Gate results: candidateCoverageGate: true, claimAdjudicationGate: true, convergenceGate: true, dimensionCoverageGate: false, evidenceDensityGate: true, fixCompletenessReplayGate: true, graphlessFallbackGate: true, hotspotSaturationGate: true, p0ResolutionGate: true
- Timestamp: 2026-11-29T10:05:26.883Z

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 7. GRAPH CONVERGENCE
- graphConvergenceScore: 0.40
- graphDecision: STOP_BLOCKED
- graphBlockers: {"count":0,"description":"Dimension coverage (0%) is below threshold (80%). 0 gap(s) found. STOP is blocked until all required dimensions have meaningful coverage.","severity":"blocking","type":"uncovered_dimensions"}

<!-- /ANCHOR:graph-convergence -->
<!-- ANCHOR:trend -->
## 8. TREND
- Last 3 ratios: 0.00 -> 0.42 -> 0.42
- convergenceScore: 0.58
- openFindings: 2
- persistentSameSeverity: 2
- severityChanged: 0
- repeatedFindings (deprecated combined bucket): 2

<!-- /ANCHOR:trend -->
<!-- ANCHOR:corruption-warnings -->
## 9. CORRUPTION WARNINGS
No corrupt JSONL lines detected.

<!-- /ANCHOR:corruption-warnings -->
<!-- ANCHOR:search-debt -->
## 10. SEARCH DEBT
- graphCoverageMode: graph
- candidateCoverage: covered=11, ruledOut=19, deferred=0, blocked=0

### Search Debt
[None yet]

### Ruled-Out Candidates
- iteration 1 state_transition (ruled_out): No group id, order, or run-row decision mismatch was found.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:27-34,142-151, specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/design/data-model.md:43-53, specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/design/state-machines.md:80-95
- iteration 2 xml_injection (ruled_out): No XML injection path was found in the renderer.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:139-160
- iteration 2 shell_command_injection (ruled_out): No shell execution path from reviewed cron input was found.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1432-1433, .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:187-210,286-305
- iteration 3 stale_test_shape (ruled_out): No independent stale expected shape was confirmed.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:178,415-442, .skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts:139
- iteration 4 cross_phase_write_overlap (ruled_out): No unintended cross-phase ownership collision was confirmed.; evidence=specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/tasks.md:54-55,71-72, specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/tasks.md:82-84, .skilled/skills/system-skilled-bots/runtime/lib/status.ts:27-30,54-59, specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/tasks.md:83
- iteration 4 module_coupling (ruled_out): No runtime cycle or duplicate group-id source was found.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/status.ts:27-30,54-59, .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:20,26-38
- iteration 4 duplicated_rule_ownership (ruled_out): No separate duplicate-rule maintenance finding was confirmed.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:247-251, .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301, .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595,619-621
- iteration 5 unsupported_verb (ruled_out): No unsupported checker verb remains in the searched playbook.; evidence=specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/tasks.md:146,246, specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/contract-recheck.md:3,5
- iteration 5 scenario_recheck_coverage (ruled_out): No unsupported completion claim was found in the phase-013 scenario recheck rows.; evidence=specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/contract-recheck.md:3,5,17,19,33,37, specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:9-10, specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:37,39, specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/tasks.md:146,246
- iteration 6 refusal_mapping (ruled_out): No independent mismatch was confirmed in the inspected status-index or full-access TTY refusal surfaces.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/status.ts:442-466,489, .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:252-271,663-749, .skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts:82-102,379, .skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:515-525, .skilled/bin/bots.cjs:2091-2095, .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:707-708

### Clean Search Proof
- iteration 1 state_transition (ruled_out): No group id, order, or run-row decision mismatch was found.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:27-34,142-151, specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/design/data-model.md:43-53, specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/design/state-machines.md:80-95
- iteration 2 xml_injection (ruled_out): No XML injection path was found in the renderer.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:139-160
- iteration 2 shell_command_injection (ruled_out): No shell execution path from reviewed cron input was found.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1432-1433, .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:187-210,286-305
- iteration 3 stale_test_shape (ruled_out): No independent stale expected shape was confirmed.; evidence=.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:178,415-442, .skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts:139
- iteration 4 cross_phase_write_overlap (ruled_out): No unintended cross-phase ownership collision was confirmed.; evidence=specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/tasks.md:54-55,71-72, specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/tasks.md:82-84, .skilled/skills/system-skilled-bots/runtime/lib/status.ts:27-30,54-59, specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/tasks.md:83
- iteration 4 module_coupling (ruled_out): No runtime cycle or duplicate group-id source was found.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/status.ts:27-30,54-59, .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:20,26-38
- iteration 4 duplicated_rule_ownership (ruled_out): No separate duplicate-rule maintenance finding was confirmed.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:247-251, .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301, .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595,619-621
- iteration 5 unsupported_verb (ruled_out): No unsupported checker verb remains in the searched playbook.; evidence=specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/tasks.md:146,246, specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/contract-recheck.md:3,5
- iteration 5 scenario_recheck_coverage (ruled_out): No unsupported completion claim was found in the phase-013 scenario recheck rows.; evidence=specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/contract-recheck.md:3,5,17,19,33,37, specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:9-10, specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:37,39, specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/tasks.md:146,246
- iteration 6 refusal_mapping (ruled_out): No independent mismatch was confirmed in the inspected status-index or full-access TTY refusal surfaces.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/status.ts:442-466,489, .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:252-271,663-749, .skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts:82-102,379, .skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:515-525, .skilled/bin/bots.cjs:2091-2095, .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:707-708

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:frontier -->
## 10B. FRONTIER
- Frontier size: 1 nodes (0 open, 0 active, 1 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 0
- Revisits: 2
- Budget depth1: 6 of 12 iterations spent
- Budget depth2: 0 of 14.4 iterations spent
- Budget depth3: 0 of 18 iterations spent
- Active node: none
- Follow-up review work: none

<!-- /ANCHOR:frontier -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- dimension: traceability (cross-reference fallback; canonical dimensions are covered for F-1-005)
- focus area: compare phase-013/014 documentation, acceptance rows, tests, and file-touch records for unsupported verbs, flags, fields, or repeated cross-phase ownership; keep COD-001’s traceability gate active
- reason: the status and full-access schedule mappings are consistent, while COD-001 still has a real-checker reason mismatch and a false `Met` record
- rotation status: recovery continues because the legal-stop traceability gate remains blocked
- blocked/productive carry-forward: productive: compare 013/014 claims with in-scope parser, schema, caller, tests, and write records; blocked: do not broaden code findings beyond the fixed scope or treat a stubbed test as real-checker coverage
- required evidence: paired code/test and phase-013/014 line references for every candidate mismatch; record exact ruled-out names without inferring missing evidence

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 1 active P1 finding(s) — required before release; not a P0 but still blocks PASS.
- Latest blocked_stop at run 5: dimensionCoverageGate. Recovery: Clear the failed legal-stop gates before stopping: dimensionCoverageGate..

<!-- /ANCHOR:active-risks -->
