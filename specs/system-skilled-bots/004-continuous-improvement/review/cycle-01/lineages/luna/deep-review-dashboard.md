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
- Review Target: system-skilled-bots runtime logic and the bots CLI front door: .skilled/bin/bots.cjs, runtime/lib/request-queue.ts, runtime/lib/request-drain.ts, runtime/lib/request-record.ts, runtime/lib/first-run-setup.ts, runtime/lib/setup-steps.ts (files)
- Started: 2026-12-03T23:20:37Z
- Status: INITIALIZED
- Iteration: 3 of 3
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: true
- hasAdvisories: false
- Session ID: fanout-luna-1796339596530-y6lz3k
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none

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
| 1 | correctness — CLI parsing, lazy loading, empty drain and queue outcomes | correctness | 0.00 | 0/0/0 | complete |
| 2 | security — request target binding and first-run setup undo safety | security | 1.00 | 0/1/1 | complete |
| 3 | traceability — spec_code and checklist_evidence for the bound CLI, queue, and setup focus | traceability | 0.00 | 0/1/1 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 0 |
| security | covered | 2 |
| traceability | covered | 0 |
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
- Last 3 ratios: 0.00 -> 1.00 -> 0.00
- convergenceScore: 1.00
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
- graphCoverageMode: graphless_fallback
- candidateCoverage: covered=3, ruledOut=8, deferred=0, blocked=2

### Search Debt
- iteration 3 spec_code_alignment (blocked): Problem/purpose and REQ-001/REQ-002 are template placeholders.; evidence=specs/system-skilled-bots/004-continuous-improvement/spec.md:35, specs/system-skilled-bots/004-continuous-improvement/spec.md:83, specs/system-skilled-bots/004-continuous-improvement/spec.md:89, .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:388
- iteration 3 checklist_evidence (blocked): AC-001 and the task checklist entries are unfinished placeholders.; evidence=specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:56, specs/system-skilled-bots/004-continuous-improvement/tasks.md:36, specs/system-skilled-bots/004-continuous-improvement/tasks.md:47, specs/system-skilled-bots/004-continuous-improvement/tasks.md:59

### Ruled-Out Candidates
- iteration 1 cli_argument_parsing (ruled_out): No bypass or incorrect parse result was evident in the scoped source review.; evidence=.skilled/bin/bots.cjs:549, .skilled/bin/bots.cjs:667
- iteration 1 lazy_module_loading (ruled_out): No missing dependency or unintended full-runtime load was established.; evidence=.skilled/bin/bots.cjs:692, .skilled/bin/bots.cjs:741
- iteration 1 empty_drain_fast_path (ruled_out): No skipped claimed or queued work was evident in the reviewed branches.; evidence=.skilled/bin/bots.cjs:862, .skilled/bin/bots.cjs:868
- iteration 1 request_claim_transition (ruled_out): No duplicate-claim path was found in the scoped claim transition.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:385, .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:415
- iteration 1 outcome_exit_mapping (ruled_out): No incorrect exit mapping was established from the inspected cases.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:169, .skilled/bin/bots.cjs:870
- iteration 2 request_record_validation (ruled_out): No concrete additional security bypass was confirmed within the six-file boundary.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:259, .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:316
- iteration 2 queue_claim_ownership (ruled_out): No duplicate dispatch through a concurrent claim was established.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:385, .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:371
- iteration 2 checkout_path_confinement (ruled_out): No in-scope path escape was established in the reviewed removal planner.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:234, .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1211

### Clean Search Proof
- iteration 1 cli_argument_parsing (ruled_out): No bypass or incorrect parse result was evident in the scoped source review.; evidence=.skilled/bin/bots.cjs:549, .skilled/bin/bots.cjs:667
- iteration 1 lazy_module_loading (ruled_out): No missing dependency or unintended full-runtime load was established.; evidence=.skilled/bin/bots.cjs:692, .skilled/bin/bots.cjs:741
- iteration 1 empty_drain_fast_path (ruled_out): No skipped claimed or queued work was evident in the reviewed branches.; evidence=.skilled/bin/bots.cjs:862, .skilled/bin/bots.cjs:868
- iteration 1 request_claim_transition (ruled_out): No duplicate-claim path was found in the scoped claim transition.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:385, .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:415
- iteration 1 outcome_exit_mapping (ruled_out): No incorrect exit mapping was established from the inspected cases.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:169, .skilled/bin/bots.cjs:870
- iteration 2 request_record_validation (ruled_out): No concrete additional security bypass was confirmed within the six-file boundary.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:259, .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:316
- iteration 2 queue_claim_ownership (ruled_out): No duplicate dispatch through a concurrent claim was established.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:385, .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:371
- iteration 2 checkout_path_confinement (ruled_out): No in-scope path escape was established in the reviewed removal planner.; evidence=.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:234, .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1211

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: maintainability remains unreviewed; the configured iteration cap has been reached.
- Focus area: review the six bound files for safe follow-on change cost only if an authorized continuation increases the cap.
- Reason: preserve the uncovered dimension without implying coverage in this run.
- Rotation status: correctness, security, and traceability reviewed once; maintainability not reviewed.
- Blocked/productive carry-forward: traceability blocked on unfinished packet sources; direct code-path tracing was productive for the two active findings.
- Required evidence: completed packet requirements and checklist evidence before a maintainability extension can close.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 1 active P1 finding(s) — required before release; not a P0 but still blocks PASS.
- 2 search-debt obligation(s) remain deferred or blocked. Verdict is CONDITIONAL until they are covered or ruled out.

<!-- /ANCHOR:active-risks -->
