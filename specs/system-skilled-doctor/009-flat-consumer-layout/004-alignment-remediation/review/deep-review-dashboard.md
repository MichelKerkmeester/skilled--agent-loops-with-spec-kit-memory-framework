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
- Review Target: .skilled/commands/doctor/scripts/overlay-engine.cjs (files)
- Started: 2026-12-08T17:29:46.897Z
- Status: COMPLETE
- Iteration: 10 of 10
- Provisional Verdict: CONDITIONAL
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: 2026-12-08T17:29:46.897Z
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
| P2 (Suggestions) | 9 |
| Resolved | 1 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness | correctness | 1.00 | 0/2/2 | complete |
| 2 | traceability | traceability | 0.41 | 0/1/1 | complete |
| 3 | security | security | 0.18 | 0/0/1 | complete |
| 4 | maintainability | maintainability | 0.04 | 0/0/1 | complete |
| 5 | correctness | correctness | 0.06 | 0/0/1 | complete |
| 6 | cross-reference closure (all dimensions complete; security re-read as a lens) | security/correctness/traceability | 0.16 | 0/1/0 | complete |
| 7 | traceability | traceability | 0.03 | 0/0/1 | complete |
| 8 | maintainability (strict-write and drift-audit region, re-entry; blocked carry-forward cleared) | maintainability | 0.06 | 0/0/2 | complete |
| 9 | cross-reference closure: remediation packet shape and rank, plus the R2-P1-001 remediation-class question | correctness/traceability | 0.00 | 0/0/0 | complete |
| 10 | security closure: re-confirm the four active P1 rows against current content, adjudicate escalation of R6-P1-001 on the skipped verification gate, and close the last unread security direction | security | 0.00 | 0/0/0 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 9 |
| security | covered | 1 |
| traceability | covered | 2 |
| maintainability | covered | 1 |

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
- Last 3 ratios: 0.06 -> 0.00 -> 0.00
- convergenceScore: 1.00
- openFindings: 13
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
- candidateCoverage: covered=18, ruledOut=21, deferred=0, blocked=0

### Search Debt
[None yet]

### Ruled-Out Candidates
- iteration 1 path_containment_escape (ruled_out): verified by direct read of both the plan-time read and the write-time guard; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:3567, .skilled/commands/doctor/scripts/overlay-engine.cjs:3703, .skilled/commands/doctor/scripts/overlay-engine.cjs:337
- iteration 1 race_condition (ruled_out): verified by direct read; the takeover protocol is race-safe by construction; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:5142, .skilled/commands/doctor/scripts/overlay-engine.cjs:5180
- iteration 1 glob_or_pattern_match (ruled_out): verified by direct read of the escape class; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:7875
- iteration 2 destructive_prune (ruled_out): the gate is present and threaded, the unguarded removal only fires on a folder the plan's own deletes emptied, and no path creates a folder without content; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:485, .skilled/commands/doctor/scripts/overlay-engine.cjs:500, .skilled/commands/doctor/scripts/overlay-engine.cjs:3477
- iteration 3 secret_file_exposure (ruled_out): verified by direct read of the guard, the leaf test and the existing assertions; evidence=overlay-engine.cjs:4373, overlay-engine.cjs:4341, overlay-engine.cjs:270, overlay-engine.cjs:6135, overlay-engine.cjs:6142, overlay-engine.cjs:6143, .skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:406, .skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs:558
- iteration 3 symlink_escape (ruled_out): verified by direct read of the plan-time problem push and capture's state gate; evidence=overlay-engine.cjs:2679, overlay-engine.cjs:2685, overlay-engine.cjs:2689, overlay-engine.cjs:3435, overlay-engine.cjs:3436, overlay-engine.cjs:6150
- iteration 4 duplicate_test_helper (ruled_out): verified by reading both ends of the file and the export list; evidence=.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs:26, .skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs:209
- iteration 5 state_transition (ruled_out): verified by reading the composer's head/tail preservation; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:3004, .skilled/commands/doctor/scripts/overlay-engine.cjs:3014, .skilled/commands/doctor/scripts/overlay-engine.cjs:2957
- iteration 5 destructive_write (ruled_out): verified by direct read of the record lookup; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:6022
- iteration 5 protected_path_bypass (ruled_out): guard is a superset of the read guard; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:4374
- iteration 6 backup_completeness (ruled_out): the skip is reported twice and covers exactly the paths the engine refuses to read; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:9282, .skilled/commands/doctor/scripts/overlay-engine.cjs:9326, .skilled/commands/doctor/scripts/overlay-engine.cjs:8976
- iteration 6 state_roundtrip (ruled_out): the dropped field set is closed at two, both already filed; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:974, .skilled/commands/doctor/scripts/overlay-engine.cjs:6179
- iteration 6 state_transition (ruled_out): the downgrade trigger does not fire, so R5-P2-001 stays P2; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:2763, .skilled/commands/doctor/scripts/overlay-engine.cjs:6524
- iteration 7 documentation_gap (ruled_out): documented as an internal workflow step run by the workflow itself with the same upstream, to and root values, so allowed_flags correctly omits it; evidence=.skilled/commands/doctor/overlay.md:110
- iteration 7 policy_drift (ruled_out): both flag sets match the declared engine surface for those targets with no cross-target leak; evidence=.skilled/commands/doctor/_routes.yaml:650, .skilled/commands/doctor/_routes.yaml:672
- iteration 7 guard_class_mismatch (ruled_out): the manifest never carries the field, so the frontmatter is the single binding site; evidence=.skilled/commands/doctor/overlay.md:6
- iteration 8 contract_divergence (ruled_out): the fourth consumer is a read-only audit, so the comment's three is correct; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:7861, .skilled/commands/doctor/scripts/overlay-engine.cjs:8435, .skilled/commands/doctor/scripts/overlay-engine.cjs:8478
- iteration 8 policy_drift (ruled_out): no case could be named inside the iteration budget; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:7994, .skilled/commands/doctor/scripts/overlay-engine.cjs:8324
- iteration 8 documentation_gap (ruled_out): one stranded block, not two live contracts; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:8423, .skilled/commands/doctor/scripts/overlay-engine.cjs:8486
- iteration 9 false_positive_finding (ruled_out): R2-P1-001 withdrawn: the checker runs under its declared interpreter and exits 0 on the exact inputs T011 names.; evidence=.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:1, specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md:60, .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs
- iteration 9 state_transition (ruled_out): Any separate case would be R1-P1-001 or R6-P1-001 restated; the literal field set is unchanged and the writer set is fully enumerated.; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:998, .skilled/commands/doctor/scripts/overlay-engine.cjs:1016, .skilled/commands/doctor/scripts/overlay-engine.cjs:6179-6185
- iteration 9 untested_contract (ruled_out): It is the missing evidence of two filed rows, not an independent defect.; evidence=.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:1647, .skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:1530, .skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs:212, .skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs:220
- iteration 9 wrong_remediation_class (ruled_out): A correct row and a working script leave no fix to classify.; evidence=specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md:60, .skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:42
- iteration 10 command_injection (ruled_out): runCommand splits argv before spawnSync with no shell option, and the manifest is a project-local authored file whose trust boundary the reference states; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:67, .skilled/commands/doctor/scripts/overlay-engine.cjs:4157-4161, .skilled/commands/doctor/scripts/overlay-engine.cjs:824, .skilled/skills/system-skilled-doctor/references/overlays.md:486
- iteration 10 authz_gate_bypass (ruled_out): isEnvName short-circuits to refusal before the token substring test, so the credential direction fails closed; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:4371-4375

### Clean Search Proof
- iteration 1 path_containment_escape (ruled_out): verified by direct read of both the plan-time read and the write-time guard; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:3567, .skilled/commands/doctor/scripts/overlay-engine.cjs:3703, .skilled/commands/doctor/scripts/overlay-engine.cjs:337
- iteration 1 race_condition (ruled_out): verified by direct read; the takeover protocol is race-safe by construction; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:5142, .skilled/commands/doctor/scripts/overlay-engine.cjs:5180
- iteration 1 glob_or_pattern_match (ruled_out): verified by direct read of the escape class; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:7875
- iteration 2 destructive_prune (ruled_out): the gate is present and threaded, the unguarded removal only fires on a folder the plan's own deletes emptied, and no path creates a folder without content; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:485, .skilled/commands/doctor/scripts/overlay-engine.cjs:500, .skilled/commands/doctor/scripts/overlay-engine.cjs:3477
- iteration 3 secret_file_exposure (ruled_out): verified by direct read of the guard, the leaf test and the existing assertions; evidence=overlay-engine.cjs:4373, overlay-engine.cjs:4341, overlay-engine.cjs:270, overlay-engine.cjs:6135, overlay-engine.cjs:6142, overlay-engine.cjs:6143, .skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:406, .skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs:558
- iteration 3 symlink_escape (ruled_out): verified by direct read of the plan-time problem push and capture's state gate; evidence=overlay-engine.cjs:2679, overlay-engine.cjs:2685, overlay-engine.cjs:2689, overlay-engine.cjs:3435, overlay-engine.cjs:3436, overlay-engine.cjs:6150
- iteration 4 duplicate_test_helper (ruled_out): verified by reading both ends of the file and the export list; evidence=.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs:26, .skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs:209
- iteration 5 state_transition (ruled_out): verified by reading the composer's head/tail preservation; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:3004, .skilled/commands/doctor/scripts/overlay-engine.cjs:3014, .skilled/commands/doctor/scripts/overlay-engine.cjs:2957
- iteration 5 destructive_write (ruled_out): verified by direct read of the record lookup; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:6022
- iteration 5 protected_path_bypass (ruled_out): guard is a superset of the read guard; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:4374
- iteration 6 backup_completeness (ruled_out): the skip is reported twice and covers exactly the paths the engine refuses to read; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:9282, .skilled/commands/doctor/scripts/overlay-engine.cjs:9326, .skilled/commands/doctor/scripts/overlay-engine.cjs:8976
- iteration 6 state_roundtrip (ruled_out): the dropped field set is closed at two, both already filed; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:974, .skilled/commands/doctor/scripts/overlay-engine.cjs:6179
- iteration 6 state_transition (ruled_out): the downgrade trigger does not fire, so R5-P2-001 stays P2; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:2763, .skilled/commands/doctor/scripts/overlay-engine.cjs:6524
- iteration 7 documentation_gap (ruled_out): documented as an internal workflow step run by the workflow itself with the same upstream, to and root values, so allowed_flags correctly omits it; evidence=.skilled/commands/doctor/overlay.md:110
- iteration 7 policy_drift (ruled_out): both flag sets match the declared engine surface for those targets with no cross-target leak; evidence=.skilled/commands/doctor/_routes.yaml:650, .skilled/commands/doctor/_routes.yaml:672
- iteration 7 guard_class_mismatch (ruled_out): the manifest never carries the field, so the frontmatter is the single binding site; evidence=.skilled/commands/doctor/overlay.md:6
- iteration 8 contract_divergence (ruled_out): the fourth consumer is a read-only audit, so the comment's three is correct; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:7861, .skilled/commands/doctor/scripts/overlay-engine.cjs:8435, .skilled/commands/doctor/scripts/overlay-engine.cjs:8478
- iteration 8 policy_drift (ruled_out): no case could be named inside the iteration budget; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:7994, .skilled/commands/doctor/scripts/overlay-engine.cjs:8324
- iteration 8 documentation_gap (ruled_out): one stranded block, not two live contracts; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:8423, .skilled/commands/doctor/scripts/overlay-engine.cjs:8486
- iteration 9 false_positive_finding (ruled_out): R2-P1-001 withdrawn: the checker runs under its declared interpreter and exits 0 on the exact inputs T011 names.; evidence=.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:1, specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md:60, .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs
- iteration 9 state_transition (ruled_out): Any separate case would be R1-P1-001 or R6-P1-001 restated; the literal field set is unchanged and the writer set is fully enumerated.; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:998, .skilled/commands/doctor/scripts/overlay-engine.cjs:1016, .skilled/commands/doctor/scripts/overlay-engine.cjs:6179-6185
- iteration 9 untested_contract (ruled_out): It is the missing evidence of two filed rows, not an independent defect.; evidence=.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:1647, .skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:1530, .skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs:212, .skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs:220
- iteration 9 wrong_remediation_class (ruled_out): A correct row and a working script leave no fix to classify.; evidence=specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md:60, .skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:42
- iteration 10 command_injection (ruled_out): runCommand splits argv before spawnSync with no shell option, and the manifest is a project-local authored file whose trust boundary the reference states; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:67, .skilled/commands/doctor/scripts/overlay-engine.cjs:4157-4161, .skilled/commands/doctor/scripts/overlay-engine.cjs:824, .skilled/skills/system-skilled-doctor/references/overlays.md:486
- iteration 10 authz_gate_bypass (ruled_out): isEnvName short-circuits to refusal before the token substring test, so the credential direction fails closed; evidence=.skilled/commands/doctor/scripts/overlay-engine.cjs:4371-4375

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
None. This is iteration 10 of 10 and the run stops at the iteration ceiling with the stop policy `fail-closed`, so no further iteration is admitted.

Carry-forward for the synthesis step rather than for a next iteration:

- Dimension: cross-reference closure, handed to terminal synthesis.
- Focus area: the ranked remediation packet iteration 9 wrote, unchanged in shape and rank — `R1-P1-001` (capture drops `keys`, fix at `:6179-6185`), `R6-P1-001` (capture drops `regeneratePending`, same literal, now with the verification-gate consequence documented above), `R2-REFINE-001` (the documented invariant both break, `overlays.md:75` and `:490`), `R1-P1-002` (whole-path token test at `:4374`).
- Rotation status: correctness (1, 5), traceability (2, 7), security (3, 6, 10), maintainability (4, 8). All four complete.
- Blocked carry-forward: none.
- Productive carry-forward: the two rows that share one literal should be fixed together and the fix should be pinned by a state-file assertion, which iteration 9 established does not exist today.
- Recovery note: not applicable; the iteration completed normally.
- Owed by the reducer, not by another iteration: absorb the `R2-P1-001` withdrawal recorded in iteration 9 so the registry's P1 count matches the run's four-row active set (edge case 1).

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 4 active P1 finding(s) — required before release; not a P0 but still blocks PASS.

<!-- /ANCHOR:active-risks -->
