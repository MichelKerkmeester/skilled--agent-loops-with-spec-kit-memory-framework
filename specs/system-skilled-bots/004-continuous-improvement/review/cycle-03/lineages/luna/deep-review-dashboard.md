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
- Review Target: system-skilled-bots slash commands and their assets: /bots:create, /bots:run, /bots:schedule, /bots:status and /doctor:bots command docs, their auto/confirm workflow YAML and presentation assets, and the command metadata, checked against .skilled/bin/bots.cjs, runtime/ and the mode packets (files)
- Started: 2026-12-04T01:51:09Z
- Status: COMPLETE
- Iteration: 2 of 2
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: true
- hasAdvisories: false
- Session ID: fanout-luna-1796348560447-gbirdp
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
| P2 (Suggestions) | 2 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness: /bots:create and /bots:run command behavior parity | correctness | 1.00 | 0/0/1 | complete |
| 2 | security: schedule, status and doctor read-only boundaries, confirm gates and command contract parity | security | 0.50 | 0/0/2 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 1 |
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
- graphConvergenceScore: 0.88
- graphDecision: STOP_BLOCKED
- graphBlockers: {"count":2,"description":"Dimension coverage (50%) is below threshold (80%). 2 gap(s) found. STOP is blocked until all required dimensions have meaningful coverage.","severity":"blocking","type":"uncovered_dimensions"}

<!-- /ANCHOR:graph-convergence -->
<!-- ANCHOR:trend -->
## 8. TREND
- Last 3 ratios: 1.00 -> 0.50
- convergenceScore: 0.50
- openFindings: 2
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
- candidateCoverage: covered=1, ruledOut=4, deferred=1, blocked=0

### Search Debt
- iteration 1 remaining_command_families (deferred): Review scheduled for iteration 2 before terminal gates.; evidence=specs/system-skilled-bots/004-continuous-improvement/review/cycle-03/lineages/luna/review-scope-files.txt:7

### Ruled-Out Candidates
- iteration 1 workflow_parity (ruled_out): Direct comparison found no divergence in create auto/confirm behavior.; evidence=.skilled/commands/bots/assets/bots-create-auto.yaml:21, .skilled/commands/bots/assets/bots-create-confirm.yaml:23, .skilled/commands/bots/assets/bots-create-confirm.yaml:48, .skilled/commands/bots/assets/bots-create-presentation.txt:54
- iteration 1 confirm_gate (ruled_out): The checkpoint precedes the first CLI command.; evidence=.skilled/commands/bots/run.md:43, .skilled/commands/bots/assets/bots-run-confirm.yaml:50, .skilled/commands/bots/assets/bots-run-confirm.yaml:59, .skilled/commands/bots/assets/bots-run-presentation.txt:59
- iteration 1 exit_code_mapping (ruled_out): Direct line comparison found no exit-code mismatch.; evidence=.skilled/commands/bots/assets/bots-run-auto.yaml:57, .skilled/commands/bots/assets/bots-run-confirm.yaml:68, .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:75
- iteration 1 metadata_alignment (ruled_out): Direct comparison found exact string equality.; evidence=.skilled/commands/bots/run.md:2, .skilled/commands/bots/run.md:3, .skilled/skills/system-skilled-bots/command-metadata.json:50, .skilled/skills/system-skilled-bots/command-metadata.json:53

### Clean Search Proof
- iteration 1 workflow_parity (ruled_out): Direct comparison found no divergence in create auto/confirm behavior.; evidence=.skilled/commands/bots/assets/bots-create-auto.yaml:21, .skilled/commands/bots/assets/bots-create-confirm.yaml:23, .skilled/commands/bots/assets/bots-create-confirm.yaml:48, .skilled/commands/bots/assets/bots-create-presentation.txt:54
- iteration 1 confirm_gate (ruled_out): The checkpoint precedes the first CLI command.; evidence=.skilled/commands/bots/run.md:43, .skilled/commands/bots/assets/bots-run-confirm.yaml:50, .skilled/commands/bots/assets/bots-run-confirm.yaml:59, .skilled/commands/bots/assets/bots-run-presentation.txt:59
- iteration 1 exit_code_mapping (ruled_out): Direct line comparison found no exit-code mismatch.; evidence=.skilled/commands/bots/assets/bots-run-auto.yaml:57, .skilled/commands/bots/assets/bots-run-confirm.yaml:68, .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:75
- iteration 1 metadata_alignment (ruled_out): Direct comparison found exact string equality.; evidence=.skilled/commands/bots/run.md:2, .skilled/commands/bots/run.md:3, .skilled/skills/system-skilled-bots/command-metadata.json:50, .skilled/skills/system-skilled-bots/command-metadata.json:53

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: traceability
- Focus area: reconcile the remaining cross-references across the 21 command files, CLI and mode packets.
- Reason: traceability and maintainability remain unreviewed, but the configured two-iteration cap is reached after this pass.
- Rotation status: correctness and security completed; traceability next; maintainability remains unreviewed.
- Blocked/productive carry-forward: direct command-to-handler tracing was productive; the max-iteration stop prevents another pass.
- Required evidence: command-file line plus contradicting CLI or mode-packet line for every reported mismatch.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 1 search-debt obligation(s) remain deferred or blocked. Verdict is CONDITIONAL until they are covered or ruled out.

<!-- /ANCHOR:active-risks -->
