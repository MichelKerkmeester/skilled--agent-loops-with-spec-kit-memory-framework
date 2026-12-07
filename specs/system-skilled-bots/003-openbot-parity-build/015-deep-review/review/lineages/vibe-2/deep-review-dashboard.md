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
- Started: 2026-11-29T09:01:34Z
- Status: COMPLETE
- Iteration: 13 of 24
- Provisional Verdict: CONDITIONAL
- hasSearchDebt: false
- hasAdvisories: false
- Session ID: fanout-vibe-2-1795942815799-kltu0c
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
| P1 (Required) | 7 |
| P2 (Suggestions) | 10 |
| Resolved | 2 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | Frontier node F-1-002: correctness | correctness | 1.00 | 0/3/2 | complete |
| 2 | Frontier node F-1-002: security | security | 1.00 | 0/1/1 | complete |
| 3 | Frontier node F-1-007: correctness | correctness | 1.00 | 0/0/1 | complete |
| 4 | Frontier node F-1-007: security | security | 1.00 | 0/0/1 | complete |
| 5 | Frontier node F-1-002: traceability | traceability | 1.00 | 0/1/1 | complete |
| 6 | Frontier node F-1-007: traceability | traceability | 1.00 | 0/0/1 | complete |
| 7 | Frontier node F-1-007: maintainability | maintainability | 1.00 | 0/0/1 | complete |
| 8 | Cross-reference fallback: the remaining seeded rows | traceability | 1.00 | 0/1/0 | complete |
| 9 | Cross-reference fallback: the remaining seeded rows | traceability/maintainability | 1.00 | 0/1/3 | complete |
| 10 | Cross-reference fallback: closing pass on the seeded input | traceability | 0.00 | 0/0/0 | complete |
| 11 | Frontier node F-1-002: maintainability | maintainability | 0.00 | 0/0/0 | complete |
| 12 | Cross-reference fallback: traceability of the operator-surface corpus | traceability | 1.00 | 0/1/0 | complete |
| 13 | Cross-reference fallback: scope conformance of the active finding registry | traceability | 0.00 | 0/0/0 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 9 |
| security | covered | 3 |
| traceability | covered | 4 |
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
- Last 3 ratios: 0.00 -> 1.00 -> 0.00
- convergenceScore: 1.00
- openFindings: 17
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
- candidateCoverage: covered=38, ruledOut=26, deferred=0, blocked=0

### Search Debt
[None yet]

### Ruled-Out Candidates
- iteration 1 prompt_composition (ruled_out): verified by direct read of both sides; evidence=.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:463-508
- iteration 1 env_allowlist (ruled_out): verified by direct read; evidence=.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1515, .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1520-1534
- iteration 2 secret_exposure (ruled_out): verified by direct read; evidence=.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:338, .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:447-460
- iteration 2 path_escape (ruled_out): verified by direct read; evidence=.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:437, .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:688
- iteration 2 secret_exposure (ruled_out): verified by direct read; evidence=.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:100-106
- iteration 3 doc_code_drift (ruled_out): verified by mechanical extraction and direct read; evidence=.skilled/crates/bots-tui/src/README.md:75-85, .skilled/crates/bots-tui/src/keys.rs:45
- iteration 3 doc_code_drift (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/lib.rs:108-114, .skilled/crates/bots-tui/src/lib.rs:178-197
- iteration 3 cross_phase_copy_drift (ruled_out): verified by diff; evidence=.github/workflows/bots-runtime.yml:186-190
- iteration 3 misclassified_error (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/cli.rs:521-524, .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:134-141
- iteration 4 argv_injection (ruled_out): verified by direct read of both parsers; evidence=.skilled/crates/bots-tui/src/cli.rs:100, .skilled/crates/bots-tui/src/cli.rs:127, .skilled/bin/bots.cjs:227
- iteration 4 terminal_escape_injection (ruled_out): verified by call-site sweep; evidence=.skilled/crates/bots-tui/src/theme.rs:257-267, .skilled/crates/bots-tui/src/view/footer.rs:78
- iteration 4 signal_handler_safety (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/terminal.rs:194-196, .skilled/crates/bots-tui/src/terminal.rs:204
- iteration 5 cross_phase_copy_drift (ruled_out): verified by diff; evidence=.github/workflows/bots-runtime.yml:186-187
- iteration 5 stale_test_shape (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/tests/panes/chat.rs:32
- iteration 6 stale_key_table (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/keys.rs:244, .skilled/crates/bots-tui/src/keys.rs:1312
- iteration 6 doc_names_absent_code (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/view/overlay.rs:145-152, .skilled/crates/bots-tui/src/keys.rs:335
- iteration 6 stale_exit_table (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/lib.rs:178-197, .skilled/crates/bots-tui/src/main.rs:9
- iteration 7 missing_module_header (ruled_out): verified by exact search; evidence=.skilled/crates/bots-tui/src/lib.rs:2, .skilled/crates/bots-tui/src/main.rs:2
- iteration 7 undocumented_unsafe (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/terminal.rs:207, .skilled/crates/bots-tui/src/cli.rs:198
- iteration 8 checker_id_lost (ruled_out): verified by direct read; evidence=.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:300-301
- iteration 8 second_install_path (ruled_out): verified by exact search; evidence=.skilled/bin/bots.cjs:1780
- iteration 10 seeded_input_integrity (ruled_out): verified by direct read and count; evidence=specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1
- iteration 11 stale_import_claim (ruled_out): verified by mechanical extraction; evidence=.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120
- iteration 11 omitted_import_claim (ruled_out): verified by mechanical extraction; evidence=.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120
- iteration 11 inconsistent_structure (ruled_out): verified by exact search; evidence=.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:138-141
- iteration 12 doc_omits_code (ruled_out): verified by exact search; evidence=.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:26
- iteration 12 missing_scenario (ruled_out): verified by exact search; evidence=.skilled/bin/bots.cjs:91
- iteration 12 doc_omits_code (ruled_out): verified by exact search; evidence=.skilled/bin/bots.cjs:140, .skilled/bin/bots.cjs:184
- iteration 13 out_of_scope_finding (ruled_out): verified by exact search; evidence=deep-review-config.json:1
- iteration 13 doc_omits_code (ruled_out): verified by exact search; evidence=.skilled/skills/system-skilled-bots/graph-metadata.json:1
- iteration 13 out_of_scope_finding (ruled_out): verified by exact search; evidence=deep-review-findings-registry.json:1

### Clean Search Proof
- iteration 1 prompt_composition (ruled_out): verified by direct read of both sides; evidence=.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:463-508
- iteration 1 env_allowlist (ruled_out): verified by direct read; evidence=.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1515, .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1520-1534
- iteration 2 secret_exposure (ruled_out): verified by direct read; evidence=.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:338, .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:447-460
- iteration 2 path_escape (ruled_out): verified by direct read; evidence=.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:437, .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:688
- iteration 2 secret_exposure (ruled_out): verified by direct read; evidence=.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:100-106
- iteration 3 doc_code_drift (ruled_out): verified by mechanical extraction and direct read; evidence=.skilled/crates/bots-tui/src/README.md:75-85, .skilled/crates/bots-tui/src/keys.rs:45
- iteration 3 doc_code_drift (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/lib.rs:108-114, .skilled/crates/bots-tui/src/lib.rs:178-197
- iteration 3 cross_phase_copy_drift (ruled_out): verified by diff; evidence=.github/workflows/bots-runtime.yml:186-190
- iteration 3 misclassified_error (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/cli.rs:521-524, .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:134-141
- iteration 4 argv_injection (ruled_out): verified by direct read of both parsers; evidence=.skilled/crates/bots-tui/src/cli.rs:100, .skilled/crates/bots-tui/src/cli.rs:127, .skilled/bin/bots.cjs:227
- iteration 4 terminal_escape_injection (ruled_out): verified by call-site sweep; evidence=.skilled/crates/bots-tui/src/theme.rs:257-267, .skilled/crates/bots-tui/src/view/footer.rs:78
- iteration 4 signal_handler_safety (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/terminal.rs:194-196, .skilled/crates/bots-tui/src/terminal.rs:204
- iteration 5 cross_phase_copy_drift (ruled_out): verified by diff; evidence=.github/workflows/bots-runtime.yml:186-187
- iteration 5 stale_test_shape (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/tests/panes/chat.rs:32
- iteration 6 stale_key_table (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/keys.rs:244, .skilled/crates/bots-tui/src/keys.rs:1312
- iteration 6 doc_names_absent_code (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/view/overlay.rs:145-152, .skilled/crates/bots-tui/src/keys.rs:335
- iteration 6 stale_exit_table (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/lib.rs:178-197, .skilled/crates/bots-tui/src/main.rs:9
- iteration 7 missing_module_header (ruled_out): verified by exact search; evidence=.skilled/crates/bots-tui/src/lib.rs:2, .skilled/crates/bots-tui/src/main.rs:2
- iteration 7 undocumented_unsafe (ruled_out): verified by direct read; evidence=.skilled/crates/bots-tui/src/terminal.rs:207, .skilled/crates/bots-tui/src/cli.rs:198
- iteration 8 checker_id_lost (ruled_out): verified by direct read; evidence=.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:300-301
- iteration 8 second_install_path (ruled_out): verified by exact search; evidence=.skilled/bin/bots.cjs:1780
- iteration 10 seeded_input_integrity (ruled_out): verified by direct read and count; evidence=specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1
- iteration 11 stale_import_claim (ruled_out): verified by mechanical extraction; evidence=.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120
- iteration 11 omitted_import_claim (ruled_out): verified by mechanical extraction; evidence=.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120
- iteration 11 inconsistent_structure (ruled_out): verified by exact search; evidence=.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:138-141
- iteration 12 doc_omits_code (ruled_out): verified by exact search; evidence=.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:26
- iteration 12 missing_scenario (ruled_out): verified by exact search; evidence=.skilled/bin/bots.cjs:91
- iteration 12 doc_omits_code (ruled_out): verified by exact search; evidence=.skilled/bin/bots.cjs:140, .skilled/bin/bots.cjs:184
- iteration 13 out_of_scope_finding (ruled_out): verified by exact search; evidence=deep-review-config.json:1
- iteration 13 doc_omits_code (ruled_out): verified by exact search; evidence=.skilled/skills/system-skilled-bots/graph-metadata.json:1
- iteration 13 out_of_scope_finding (ruled_out): verified by exact search; evidence=deep-review-findings-registry.json:1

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
- Frontier node: none; `F-1-002` and `F-1-007` are complete on all four dimensions
- Focus area: none; the loop is ready for the stop gate
- Reason: the scope conformance pass cleared the last failing terminal gate, and every active finding now cites a file inside the declared scope.
- Rotation status: complete.
- Blocked/productive carry-forward: productive — checking the registry against the config's own scope record found the one row the review could not claim.
- Required evidence: file:line for every finding; each seeded row reached cited by its F id.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 7 active P1 finding(s) — required before release; not a P0 but still blocks PASS.

<!-- /ANCHOR:active-risks -->
