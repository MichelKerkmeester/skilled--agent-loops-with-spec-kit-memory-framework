---
title: Deep Research Dashboard
description: Auto-generated reducer view over the research packet.
---

# Deep Research Dashboard - Session Overview

Auto-generated from JSONL state log, iteration files, findings registry, and strategy state. Never manually edited.

<!-- ANCHOR:overview -->
## 1. OVERVIEW

Reducer-generated observability surface for the active research packet.

<!-- /ANCHOR:overview -->
<!-- ANCHOR:status -->
## 2. STATUS
- Topic: Research five fixes that an audit proposed after a /deep:review remediation loop ran 25 rounds without converging. For EACH fix, establish: feasibility, a concrete design, the exact files it would change (verify every path and line in the repository before citing it), the risks, and whether something in the deep-loop system already covers it in whole or in part. Test each fix against counterarguments and failure cases, not only evidence in its favour, and end with a verdict of adopt, adapt or drop plus a confidence level. Fix 1: a re-review mode for /deep:review that owns "review until clean": it stops after a set number of rounds (3 by default), looks only at what changed since the last round plus the files of earlier P0 and P1 findings, and stops to ask when the count of active P1s stops falling. Fix 2: a goal lint rule in .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs that rejects any "until 0 P1" criterion without a round cap and a stall exit. Fix 3: two scope rules: keep a round's own write-ups (the packet's implementation summary, acceptance criteria and continuity docs) out of the next round's review scope, and in round 1 sweep every doc that describes the changed screens or code. Fix 4: a runner fix in .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs: once a reviewer lineage has written its review report and logged its terminal stop, end its process after a short grace wait and count it as succeeded instead of failed. Fix 5: a severity rule: a wrong sentence in a doc is P2 unless it is a step or an expected value that someone will actually run. EVIDENCE (read these, sample the large ones): the audit report /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md; the audited run in /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/ (implementation-summary.md and its "Deep review round" sections, goal.md amendment log near lines 86-91, acceptance-criteria.md row AC-006, and review-archive/ with one folder per round whose lineage folders are large, so sample them); the deep-loop code and docs under .skilled/skills/system-deep-loop/ and .skilled/commands/deep/ in this repository (the 661 worktree holds uncommitted edits to fanout-run.cjs, so the audit's fanout-run.cjs line numbers may not match this repository). Also report anything the five fixes miss.
- Started: 2026-12-09T07:17:00.034Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: 2026-12-09T07:17:00.034Z
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Fix 1, a bounded re-review mode for /deep:review (round cap of 3, delta scope plus prior P0/P1 files, stop-and-ask when active P1s stop falling): is it feasible, how would it be designed, which files change, what are its risks, and what in deep-review already covers part of it (restart lineage, commit-range delta scope, fixCompletenessReplayGate, convergence)? | architecture | 0.70 | 5 | complete |
| 2 | Fix 2, a lint rule in sk-create-goal lint-goal-criteria.cjs that rejects an "until 0 P1" criterion with no round cap and no stall exit: can the lint detect it reliably, what would it false-positive on, and where else (acceptance-criteria templates, authoring standards) must the rule live? | governance | 0.80 | 5 | complete |
| 3 | Fix 3, the two scope rules: inspect deep-review scope discovery, determine how to exclude packet-owned round write-ups from later review scope, and test the first-round sibling-describer sweep against the audit's late-entering docs. | - | 0.63 | 4 | complete |
| 4 | Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its review report and logged its terminal stop: inspect close, stall and timeout behavior, design a safe grace-period reap and determine how merge should classify it. | - | 0.63 | 4 | complete |
| 5 | Fix 5: verify the current deep-review and sk-code-review severity tables against the audited prose findings, then assess whether the five proposals together still leave duplicate finding aggregation and archive retention gaps. | severity | 0.75 | 4 | complete |

- iterationsCompleted: 5
- keyFindings: 26
- openQuestions: 0
- resolvedQuestions: 5

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 5/5
- [x] Fix 1, a bounded re-review mode for /deep:review (round cap of 3, delta scope plus prior P0/P1 files, stop-and-ask when active P1s stop falling): is it feasible, how would it be designed, which files change, what are its risks, and what in deep-review already covers part of it (restart lineage, commit-range delta scope, fixCompletenessReplayGate, convergence)?
- [x] Fix 2, a lint rule in sk-create-goal lint-goal-criteria.cjs that rejects an "until 0 P1" criterion with no round cap and no stall exit: can the lint detect it reliably, what would it false-positive on, and where else (acceptance-criteria templates, authoring standards) must the rule live?
- [x] Fix 3, the two scope rules (exclude a round own write-ups from the next round scope; sweep every doc that describes the changed screens or code in round 1): where does deep-review scope discovery live, how would each rule be implemented, and what real findings would each rule hide or catch?
- [x] Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its report and logged its terminal stop: what does the runner do today on close, stall and timeout, how would a grace-period reap be designed safely, and how should the merge classify a reaped lineage?
- [x] Fix 5, the severity rule that a wrong doc sentence is P2 unless it is a step or expected value someone will run: what do the current severity tables say, would the rule have changed the audited run outcome, and what do all five fixes together still miss?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▄▅▆▆▇█▆▅▃▂▁▁▁▁▁▂▃▄▅▆
- score sparkline: ▄▅▆▆▇█▆▅▃▂▁▁▁▁▁▂▃▄▅▆
- Last 3 ratios: 0.63 -> 0.63 -> 0.75
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.75
- coverageBySources: {"code":70,"other":11}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Treating maxIterations as the generation cap. It limits iterations inside one generation. (iteration 1)
- Using --restart alone as the re-review controller. It increments the generation but does not repeat the workflow or impose a cross-generation cap. (iteration 1)
- None. The linter's existing advisory behavior is a real implementation boundary, not a failed research source. (iteration 2)
- Treating a per-lineage `maxIterations` value as the cap on repeated review generations. (iteration 2)
- Recursive enumeration of every archived lineage artifact was too noisy to inspect. Direct scope snapshots and selected summary sections supplied usable evidence. (iteration 3)
- Treating any process kill as success. The current runner correctly fails generic signal kills and incomplete closeout; only an internally requested reap after validated completion should bypass that failure classification. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:6093-6118,6239-6264] (iteration 4)
- Using a stall warning, missing stdout or an idle queue as evidence that a lineage is complete. These signals do not prove synthesis or report integrity. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3280-3318] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs:587-642] (iteration 4)
- A blanket downgrade for every incorrect sentence. The final round includes observable UI expectations and a review-scope omission, which can still affect a real user or the correctness of the review. [SOURCE: file:///Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md] (iteration 5)
- The first severity search used guessed paths that did not exist. The prompt template named the actual review-core path, which supplied the shared contract. [SOURCE: .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl:32] (iteration 5)

<!-- /ANCHOR:dead-ends -->
<!-- ANCHOR:divergent-pivots -->
## 6A. DIVERGENT PIVOTS
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergent-pivots -->
<!-- ANCHOR:next-focus -->
## 7. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 8. ACTIVE RISKS
- None active beyond normal research uncertainty.

<!-- /ANCHOR:active-risks -->
<!-- ANCHOR:blocked-stops -->
## 9. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 10. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: [Not recorded]
- graphBlockers: none recorded

<!-- /ANCHOR:graph-convergence -->
