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
- Review Target: system-skilled-bots CLI UX: the bots CLI (.skilled/bin/bots.cjs) and the runtime text it prints: help and usage lines, refusal and error messages, exit codes, and the first-run and guided setup flow (runtime/lib/first-run-setup.ts, setup-steps.ts, secrets.ts, channel-setup.ts) (files)
- Started: 2026-12-04T02:59:18Z
- Status: COMPLETE
- Iteration: 2 of 2
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: true
- hasAdvisories: false
- Session ID: fanout-luna-1796352779668-mi7o2a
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
| P2 (Suggestions) | 3 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness | correctness | 1.00 | 0/0/1 | complete |
| 2 | security | security | 0.67 | 0/0/2 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 1 |
| security | covered | 2 |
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
- Last 3 ratios: 1.00 -> 0.67
- convergenceScore: 0.33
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
- candidateCoverage: covered=6, ruledOut=8, deferred=1, blocked=0

### Search Debt
- iteration 1 cross_verb_flag_consistency (deferred): Complete cross-verb flag and exit consistency review in a later iteration.; evidence=.skilled/bin/bots.cjs:35

### Ruled-Out Candidates
- iteration 1 guided_setup_command_validity (ruled_out): Direct comparison with parseArgs, parseChannel, and the command usage text found no unsupported sampled command.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:744, .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:405, .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:531
- iteration 1 help_parser_exit_code (ruled_out): No exit-code mismatch was found in the tested help/refusal and setup outcome paths.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:89, .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:479, .skilled/bin/bots.cjs:3315, .skilled/bin/bots.cjs:3291, .skilled/bin/bots.cjs:3315
- iteration 2 secret_value_output (ruled_out): Direct reads show secret input and listing do not print the value.; evidence=.skilled/bin/bots.cjs:2492, .skilled/bin/bots.cjs:2528, .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:886, .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:904
- iteration 2 whatsapp_handshake_token_leak (ruled_out): Direct source inspection shows the handshake error omits the query and redacts token copies.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:623, .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:641, .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:647

### Clean Search Proof
- iteration 1 guided_setup_command_validity (ruled_out): Direct comparison with parseArgs, parseChannel, and the command usage text found no unsupported sampled command.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:744, .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:405, .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:531
- iteration 1 help_parser_exit_code (ruled_out): No exit-code mismatch was found in the tested help/refusal and setup outcome paths.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:89, .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:479, .skilled/bin/bots.cjs:3315, .skilled/bin/bots.cjs:3291, .skilled/bin/bots.cjs:3315
- iteration 2 secret_value_output (ruled_out): Direct reads show secret input and listing do not print the value.; evidence=.skilled/bin/bots.cjs:2492, .skilled/bin/bots.cjs:2528, .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:886, .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:904
- iteration 2 whatsapp_handshake_token_leak (ruled_out): Direct source inspection shows the handshake error omits the query and redacts token copies.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:623, .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:641, .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:647

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: traceability
- Focus area: Reconcile the five-file CLI UX review with the packet’s spec and checklist evidence.
- Reason: The iteration cap is reached with traceability protocols partial and two configured dimensions still uncovered.
- Rotation status: correctness and security reviewed; traceability next if extended.
- Blocked/productive carry-forward: source-level secret-path review was productive; no live backend probe was needed.
- Required evidence: packet spec, acceptance rows, checklist records, and exact file/line links.
- Recovery note: this lineage is capped at two iterations; a later extension or parent review must carry the traceability work forward.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 1 search-debt obligation(s) remain deferred or blocked. Verdict is CONDITIONAL until they are covered or ruled out.

<!-- /ANCHOR:active-risks -->
