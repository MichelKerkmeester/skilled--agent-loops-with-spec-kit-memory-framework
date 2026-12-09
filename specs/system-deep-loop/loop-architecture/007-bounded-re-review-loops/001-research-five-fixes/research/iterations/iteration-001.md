# Iteration 1: Bounded Re-review Mode

## Focus
Fix 1, a bounded re-review mode for /deep:review (round cap of 3, delta scope plus prior P0/P1 files, stop-and-ask when active P1s stop falling): is it feasible, how would it be designed, which files change, what are its risks, and what in deep-review already covers part of it (restart lineage, commit-range delta scope, fixCompletenessReplayGate, convergence)?

## Actions Taken
- Read the research config, state log, strategy and registry before choosing focus. The strategy selects Fix 1, the state has no completed iterations and no approaches are exhausted.
- Read the audit report, the audited goal and AC-006, the round twenty to twenty-four summary sections and one archived round twenty-two lineage.
- Read the current deep-review command, workflow YAML, restart helper, lifecycle contract, scope logic and convergence gate.

## Findings
1. **Feasible, but no current owner bounds generations.** The command's restart flag opens a new generation and archives the prior review packet. The workflow reads the prior session ID and generation before that archive. The current restart contract does not start another review after synthesis or cap the number of generations. Per-generation maxIterations and convergence remain inner-loop controls. [SOURCE: .skilled/commands/deep/review.md:110] [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:313] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs:36] [SOURCE: .skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md:626]

2. **Useful pieces exist, but each covers only part of re-review.** Commit-range scope discovery writes changed files into reviewScopeFiles. Spec-folder discovery includes canonical packet docs, then discovers implementation files and their tests. fixCompletenessReplayGate blocks STOP only when the workflow marks the run security-sensitive and the required replay rows do not pass. The current helper that binds prior lineage does not load a prior finding set. Keep the existing legal-stop gates in any new mode. [SOURCE: .skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md:467] [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:745] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs:1009] [SOURCE: .skilled/skills/system-deep-loop/deep-review/references/convergence/convergence.md:472] [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:1227] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs:36]

3. **The audited case needs an outer bound and a coverage-aware stop.** The goal amendment changed a request to rerun after remediation into an uncapped rule to rerun until active P0 and P1 counts reach zero. The audit reports 25 generations. Round twelve reached 0/0 but failed coverage, and later rounds still found active P1s. Scope grew from 29 to 86 files, while 45% of raw active P0/P1 rows targeted packet-owned docs. These observations mean a zero count alone cannot end the run as clean. [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:7] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:13] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:31] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:34] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:55]

4. **Recommended design: an outer generation loop with the existing review run inside it.**
   - Add a re-review entry point such as --rereview-of=<prior-generation>. Default the cap to three total generations, including the first review. An explicit override may raise the cap.
   - Before each generation, record a snapshot of the reviewed tree. Include tracked, dirty and untracked paths so a later comparison does not depend on a commit range. Build scope as the changed paths since the previous snapshot, unioned with files named by prior active P0/P1 findings.
   - Run the normal review, merge and synthesis path for every generation. Stop clean only when merged active P0 and P1 counts are zero and the existing legal-stop and coverage gates pass.
   - Compare deduplicated, adjudicated active P1s after each generation. If that count does not fall, stop with a durable stalled result and ask whether to continue. Stop at the cap with remaining findings recorded as follow-ups, never as a clean pass.

   The outer decision belongs after phase_synthesis because fan-out goes straight from spawn to synthesis and merges its findings there. The shared lifecycle taxonomy and review ledger schema also constrain new stop reasons. A generation-cap or stalled status needs an explicit representation in those contracts or it risks being refused or mislabeled. [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:424] [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:2070] [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs:45] [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-review-ledger-schema/deep-review-ledger-schema.ts:363] [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:2113]

5. **The main risks are metric noise, a dirty baseline and a scope blind spot.** Round fourteen reported 11 P1 rows but only six distinct findings, and the audit says several P1s were later refuted. Use stable finding identity and count distinct active findings, not raw rows. A commit-range diff alone misses uncommitted changes, which this audited spec-folder run used. A changed-files-plus-prior-findings scope can also miss related docs that were not changed yet. The initial full sweep proposed in Fix 3 is still needed. Restart archives also grow: the audited archive reached 7.7 GB, so the new automatic loop needs a retention policy. [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:17] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:29] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:31] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:50] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:51] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:68]

## Proposed Change Surface
- .skilled/commands/deep/review.md:110 for the mode entry point and cap flag.
- .skilled/commands/deep/assets/deep-review.yaml:313 for lifecycle setup, :428 for fan-out scope setup, :745 for scope resolution and :2070 for the outer post-synthesis decision.
- .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs:36 for the prior generation and tree snapshot data.
- .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs:1009 for generalizing replay requirements beyond security-sensitive reruns.
- .skilled/skills/system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs:45 and .skilled/skills/system-deep-loop/runtime/lib/deep-review-ledger-schema/deep-review-ledger-schema.ts:363 for typed cap and stall outcomes.
- .skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md:617 for the lifecycle contract and scope rules.

Tests should cover the cap boundary, a flat P1 trend, duplicate findings, a dirty and untracked worktree, and a zero-count result with failed coverage. The mode should preserve synthesis and the merged report for each generation.

## Ruled Out
- Using --restart alone as the re-review controller. It increments the generation but does not repeat the workflow or impose a cross-generation cap.
- Treating maxIterations as the generation cap. It limits iterations inside one generation.

## Edge Cases
- Ambiguous input: none in the selected research question.
- Contradictory evidence: none found in the Fix 1 sources.
- Missing dependencies: none for the current-state analysis.
- Partial success: the design is evidence-grounded, but the tree snapshot format and exact stop-reason representation need implementation tests.

## Questions Answered
Fix 1, a bounded re-review mode for /deep:review (round cap of 3, delta scope plus prior P0/P1 files, stop-and-ask when active P1s stop falling): is it feasible, how would it be designed, which files change, what are its risks, and what in deep-review already covers part of it (restart lineage, commit-range delta scope, fixCompletenessReplayGate, convergence)?

## Questions Remaining
- Fix 2, a lint rule in sk-create-goal lint-goal-criteria.cjs that rejects an "until 0 P1" criterion with no round cap and no stall exit: can the lint detect it reliably, what would it false-positive on, and where else (acceptance-criteria templates, authoring standards) must the rule live?
- Fix 3, the two scope rules (exclude a round own write-ups from the next round scope; sweep every doc that describes the changed screens or code in round 1): where does deep-review scope discovery live, how would each rule be implemented, and what real findings would each rule hide or catch?
- Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its report and logged its terminal stop: what does the runner do today on close, stall and timeout, how would a grace-period reap be designed safely, and how should the merge classify a reaped lineage?
- Fix 5, the severity rule that a wrong doc sentence is P2 unless it is a step or expected value someone will run: what do the current severity tables say, would the rule have changed the audited run outcome, and what do all five fixes together still miss?

## Assessment
- New information ratio: 0.70, with two fully new findings, three partly new findings and no redundant findings.
- Questions addressed: Fix 1 feasibility, current coverage, design, change surface and risks.
- Questions answered: Fix 1.

## Reflection
- What worked and why: reading the workflow boundary beside the archived run separated per-generation convergence from cross-generation ownership.
- What did not work and why: the audit does not settle whether a WIP commit or a content-hash snapshot is the best baseline. A content-hash manifest is the safer fit for dirty and untracked files, but that choice remains a design judgment.
- What I would do differently: next, test whether the goal linter can recognize bounded convergence language without rejecting ordinary one-time review criteria.

## Verdict
**ADAPT**, confidence 0.84. Add a bounded outer re-review mode, then keep the existing coverage gates. Use distinct adjudicated P1s for the stall check and make cap or stall exits explicit, durable outcomes. This verdict is a design judgment grounded in the inspected workflow and audit. It would change if the current workflow were shown to persist an outer generation cap and prior finding set, which the inspected lifecycle contract does not.

## Recommended Next Focus
Fix 2, a lint rule in sk-create-goal lint-goal-criteria.cjs that rejects an "until 0 P1" criterion with no round cap and no stall exit: can the lint detect it reliably, what would it false-positive on, and where else (acceptance-criteria templates, authoring standards) must the rule live?

## Verification
- The iteration file has all required sections and each of its five findings has a source tag. The delta has one canonical iteration row and five finding rows with source lists.
- The append gateway returned exit 0 with a receipt. The refreshed state projection has exactly one iteration row for iteration 1.
- The strict packet validator returned exit 2 with RESULT: FAILED. SOURCE_TAGS now passes for all 31 citations.
- The remaining validator errors are GENERATED_METADATA_INTEGRITY for graph-metadata.json and GENERATED_METADATA_DRIFT for description. Its suggested repair writes those packet files, outside this iteration's write scope, so I left them unchanged.

## Sources Consulted
- .skilled/commands/deep/review.md:110
- .skilled/commands/deep/assets/deep-review.yaml:313, 428, 745, 1227, 2070, 2113
- .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs:36
- .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs:1009
- .skilled/skills/system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs:45
- .skilled/skills/system-deep-loop/runtime/lib/deep-review-ledger-schema/deep-review-ledger-schema.ts:363
- .skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md:467, 617, 626
- .skilled/skills/system-deep-loop/deep-review/references/convergence/convergence.md:472
- /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:7, 13, 17, 29, 31, 34, 50, 51, 55, 62, 68
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/goal.md:48
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/acceptance-criteria.md:59
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md:304, 306
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T030819Z/lineages/ocgo-2/deep-review-config.json
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T030819Z/lineages/ocgo-2/review-report.md

