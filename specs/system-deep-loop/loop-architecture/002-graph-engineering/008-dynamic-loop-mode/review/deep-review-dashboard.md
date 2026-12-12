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
- Review Target: The whole /deep:loop dynamic loop mode: deep-loop packet (loop.cjs runner, loop-contract.md, tests), /deep:loop command and workflow YAML with runtime mirrors, loop-mode playbook scenarios, hub routing and registry wiring, and the goal Loop-row lint (files)
- Started: 2026-12-11T05:00:06Z
- Status: COMPLETE
- Iteration: 10 of 10
- Provisional Verdict: FAIL
- Failed required gates at stop: scope, coverage
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: 2026-12-11T05:00:06Z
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
| P1 (Required) | 4 |
| P2 (Suggestions) | 23 |
| Resolved | 4 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness: loop.cjs runner logic against loop-contract.md and tests | correctness | 1.00 | 0/1/3 | complete |
| 2 | correctness: deep-loop.yaml and loop.md against loop.cjs; goal lint Loop-row parity | correctness | 0.43 | 0/1/1 | complete |
| 3 | security: packet path resolution and writes, verify cells reaching a shell, deep-loop.yaml quoting, child-loop verify, mirrors | security | 0.26 | 0/0/5 | complete |
| 4 | traceability: spec_code and checklist_evidence | traceability | 0.14 | 0/0/3 | complete |
| 5 | traceability overlays: playbook vs behavior, feature catalog vs code, runtime mirrors vs .skilled sources | traceability | 0.24 | 0/1/2 | complete |
| 6 | maintainability: loop.cjs structure, duplication, error handling, test gaps, workflow and doc clarity | maintainability | 0.18 | 0/0/7 | complete |
| 7 | adversarial re-verification of open P1s and severity groups; loop.cjs record/next/status edge cases | correctness/traceability | 0.03 | 0/0/1 | complete |
| 8 | security escalation check of R3-P2-001 and R3-P2-003; deep-loop.yaml close and report steps against status output | security/correctness/traceability | 0.04 | 0/0/1 | complete |
| 9 | RECOVERY function-level maintainability and integration: hub routing vocabulary vs hub-identity contract, mode-registry loop entry, canary fixture, loop.md, v2.3.0.1 changelog claims, drift checker (out of scope) | maintainability | 0.12 | 0/1/0 | complete |
| 10 | final pass: recheck four open P1s with typed claim packets; loop-aliases overlap with research/review prompts; P0 sweep | correctness/security/traceability/maintainability | 0.00 | 0/0/0 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 18 |
| security | covered | 5 |
| traceability | covered | 3 |
| maintainability | covered | 1 |

<!-- /ANCHOR:dimension-coverage -->
<!-- ANCHOR:blocked-stops -->
## 6. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 7. GRAPH CONVERGENCE
- graphConvergenceScore: 0.96
- graphDecision: CONTINUE
- graphBlockers: none

<!-- /ANCHOR:graph-convergence -->
<!-- ANCHOR:trend -->
## 8. TREND
- Last 3 ratios: 0.04 -> 0.12 -> 0.00
- convergenceScore: 1.00
- openFindings: 27
- persistentSameSeverity: 1
- severityChanged: 0
- repeatedFindings (deprecated combined bucket): 1

<!-- /ANCHOR:trend -->
<!-- ANCHOR:corruption-warnings -->
## 9. CORRUPTION WARNINGS
No corrupt JSONL lines detected.

<!-- /ANCHOR:corruption-warnings -->
<!-- ANCHOR:search-debt -->
## 10. SEARCH DEBT
- graphCoverageMode: graphless_fallback
- candidateCoverage: covered=24, ruledOut=12, deferred=0, blocked=0

### Search Debt
[None yet]

### Ruled-Out Candidates
- iteration 1 off_by_one (ruled_out): verified by direct read; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:563
- iteration 2 shell_quoting (ruled_out): verified by direct read; evidence=.skilled/commands/deep/assets/deep-loop.yaml:54
- iteration 2 state_transition (ruled_out): rounds complete on repeat units only; deps resolve on verified rows; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:553, .skilled/commands/deep/assets/deep-loop.yaml:41
- iteration 3 injection_or_spoofing (ruled_out): splitMarkdownRow unescapes (loop.cjs:56-58), probe confirmed; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:56
- iteration 3 injection_or_spoofing (ruled_out): ID_PATTERN enforced (loop.cjs:11,260); evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:56
- iteration 3 injection_or_spoofing (ruled_out): JSON-escaped quotes cannot match; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:56
- iteration 3 injection_or_spoofing (ruled_out): mirrors carry no own command text; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:56
- iteration 5 registry_wiring (ruled_out): verified by direct read; evidence=.skilled/skills/system-deep-loop/command-metadata.json:99
- iteration 6 brittle_tests (ruled_out): deliberate lock on quoting and exit rules; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:691
- iteration 7 state_transition (ruled_out): already recorded as R1-P1-001, reconfirmed at P1; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625, .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625
- iteration 7 contract_parity (ruled_out): already recorded as R2-P1-001 and R6-P2-006; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:12, .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:63
- iteration 7 mirror_drift (ruled_out): already recorded as R5-P1-001, reconfirmed at P1; evidence=.dsh/SYNC.md:38
- iteration 7 error_handling (ruled_out): no wrong stop value or silent pass reachable; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:813, .skilled/commands/deep/assets/deep-loop.yaml:38, .skilled/commands/deep/assets/deep-loop.yaml:61
- iteration 7 boundary_value (ruled_out): loop.test.cjs:429-430 asserts capped for 0 rotations; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:429
- iteration 8 trust_boundary (ruled_out): caller can equally misreport --exit; cmd matching adds no boundary; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:739, .skilled/skills/system-deep-loop/deep-loop/SKILL.md:65
- iteration 8 path_traversal (ruled_out): no capability beyond deep-loop.yaml:50 verify execution; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:487-492, .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:801
- iteration 8 state_transition (ruled_out): every continue state had a ready item; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:674-710

### Clean Search Proof
- iteration 1 off_by_one (ruled_out): verified by direct read; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:563
- iteration 2 shell_quoting (ruled_out): verified by direct read; evidence=.skilled/commands/deep/assets/deep-loop.yaml:54
- iteration 2 state_transition (ruled_out): rounds complete on repeat units only; deps resolve on verified rows; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:553, .skilled/commands/deep/assets/deep-loop.yaml:41
- iteration 3 injection_or_spoofing (ruled_out): splitMarkdownRow unescapes (loop.cjs:56-58), probe confirmed; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:56
- iteration 3 injection_or_spoofing (ruled_out): ID_PATTERN enforced (loop.cjs:11,260); evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:56
- iteration 3 injection_or_spoofing (ruled_out): JSON-escaped quotes cannot match; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:56
- iteration 3 injection_or_spoofing (ruled_out): mirrors carry no own command text; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:56
- iteration 5 registry_wiring (ruled_out): verified by direct read; evidence=.skilled/skills/system-deep-loop/command-metadata.json:99
- iteration 6 brittle_tests (ruled_out): deliberate lock on quoting and exit rules; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:691
- iteration 7 state_transition (ruled_out): already recorded as R1-P1-001, reconfirmed at P1; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625, .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625
- iteration 7 contract_parity (ruled_out): already recorded as R2-P1-001 and R6-P2-006; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:12, .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:63
- iteration 7 mirror_drift (ruled_out): already recorded as R5-P1-001, reconfirmed at P1; evidence=.dsh/SYNC.md:38
- iteration 7 error_handling (ruled_out): no wrong stop value or silent pass reachable; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:813, .skilled/commands/deep/assets/deep-loop.yaml:38, .skilled/commands/deep/assets/deep-loop.yaml:61
- iteration 7 boundary_value (ruled_out): loop.test.cjs:429-430 asserts capped for 0 rotations; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:429
- iteration 8 trust_boundary (ruled_out): caller can equally misreport --exit; cmd matching adds no boundary; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:739, .skilled/skills/system-deep-loop/deep-loop/SKILL.md:65
- iteration 8 path_traversal (ruled_out): no capability beyond deep-loop.yaml:50 verify execution; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:487-492, .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:801
- iteration 8 state_transition (ruled_out): every continue state had a ready item; evidence=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:674-710

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: none (final iteration). Synthesis next.
- Focus area: synthesis should carry four active P1s and 23 P2s, verdict CONDITIONAL.
- Reason: max-iterations stop policy reached at 10 of 10.
- Rotation status: all four dimensions complete.
- Blocked/productive carry-forward: live compiled-router probes and scratch-packet reprobes stay productive for remediation verification.
- Required evidence: remediation must rerun the R1 probe, the R2 cap matrix, the dsh and Vibe `--check` and the hub-only router prompts.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 4 active P1 finding(s) — required before release; not a P0 but still blocks PASS.

<!-- /ANCHOR:active-risks -->
