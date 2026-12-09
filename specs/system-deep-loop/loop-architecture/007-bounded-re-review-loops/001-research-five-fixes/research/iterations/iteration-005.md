# Iteration 5: Severity Calibration and Cross-Cutting Gaps

## Focus

Fix 5: verify the current deep-review and sk-code-review severity tables against the audited prose findings, then assess whether the five proposals together still leave duplicate finding aggregation and archive retention gaps.

## Actions Taken

- Read the current severity tables in deep-review and the shared sk-code-review severity contract.
- Compared them with the audited packet's goal amendment, AC-006 and rounds twenty through twenty-four.
- Sampled the final archived findings registry and checked the current fan-out merge and restart paths.
- Compared the five proposals with the audit's remaining recommendations on duplicate findings and archive size.

## Findings

1. The severity rule is feasible and mostly matches current policy, but it needs a sharper boundary. Deep-review already assigns documentation gaps to P2, while sk-code-review assigns documentation polish to P2 and spec mismatches to P1. The shared contract also treats a failed documented promise as a correctness issue when the code says it rejects an input class. Keep generic descriptive drift at P2. Keep a documented step or accepted contract at P1. Also keep a testable expected result at P1 when a real caller or reviewer will act on it. The rule should live in review-core.md, with the deep-review table and iteration prompt kept in sync. The risk is that a broad exception keeps every user-facing description at P1, while a narrow command-only exception hides wrong guidance and expected UI behavior. Verdict for Fix 5: ADAPT, confidence 0.83. [SOURCE: .skilled/skills/system-deep-loop/deep-review/SKILL.md:141-152] [SOURCE: .skilled/skills/sk-code/sk-code-review/references/review-core.md:39-56] [SOURCE: .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl:32,55-57,75-79]

2. The proposed rule would likely lower some prose-only P1 counts, but the evidence does not show that it would have made AC-006 pass. Round twenty-four ended with three P1 findings. Two concern observable UI states: the user guide's send-in-flight caption and a screen reference's caption threshold. The third is two changed files missing from review scope. The first two describe observable UI states. Under a broad reading of the exception, they remain P1 when reviewers verify them by running the app. The scope omission also remains P1. The summary records those issues as fixed after that round, while AC-006 remains unmet pending a qualifying post-fix merge. No alternate-severity replay establishes that the rule alone would change the final outcome. [SOURCE: file:///Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md] [SOURCE: file:///Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/acceptance-criteria.md]

3. The five proposals still leave duplicate aggregation exposed. The current synthesis contract computes a content hash and falls back to file plus normalized title. The fanout merge's near-duplicate option defaults off, and the deep-review caller does not pass it. The audit's round fourteen had four identical AC-003 rows because their content hashes were null. This is partial coverage, not a reliable count for a cross-generation stall rule. Make stable content identity available before the P1 trend is calculated, then preserve separate findings when their locations or claims differ. A too-broad text match could collapse distinct bugs. [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:2074-2083,2150-2162] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs:332-360,505-516] [SOURCE: .skilled/skills/system-deep-loop/deep-review/references/state/state-reducer-registry.md:68-83] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:49-55]

4. The five proposals also leave archive growth without a policy. On restart, the workflow moves every packet child except the lock into the archive. The audited archive reached 7.7 GB, with about 74 MB of containment data per lineage. Keep the reports and registry alongside the state record, then set a retention window for bulky baselines after the review's evidence is no longer needed. Removing baselines too early would weaken later replay and audit work. [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:691-698] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:26-30,67-68]

## Questions Answered

- Fix 5, the severity rule that a wrong doc sentence is P2 unless it is a step or expected value someone will run: what do the current severity tables say, would the rule have changed the audited run outcome, and what do all five fixes together still miss?

## Questions Remaining

- The final outcome under the proposed severity rule is unknown without replaying the archived findings against a precise definition of an expected value someone will run.
- A follow-up should decide how long full containment baselines must remain before archive pruning is safe.

## Ruled Out

- A blanket downgrade for every incorrect sentence. The final round includes observable UI expectations and a review-scope omission, which can still affect a real user or the correctness of the review. [SOURCE: file:///Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md]

## Dead Ends

- The first severity search used guessed paths that did not exist. The prompt template named the actual review-core path, which supplied the shared contract. [SOURCE: .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl:32]

## Edge Cases

- Ambiguous input: the phrase expected value someone will run can mean a command result or a UI state checked by running the application. This assessment counts an observable UI state when a reviewer or operator uses it as a verification target.
- Contradictory evidence: none. The tables differ in wording but can be reconciled by separating descriptive prose from operative promises.
- Missing dependencies: none.
- Partial success: none. The current tables, final round summary and workflow paths were available.

## Sources Consulted

- .skilled/skills/system-deep-loop/deep-review/SKILL.md:141-152
- .skilled/skills/sk-code/sk-code-review/references/review-core.md:39-56
- .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl:32,55-57,75-79
- .skilled/commands/deep/assets/deep-review.yaml:691-698,2074-2083,2150-2162
- .skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs:332-360,505-516
- .skilled/skills/system-deep-loop/deep-review/references/state/state-reducer-registry.md:68-83
- /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:19,26-30,49-55,66-68
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md:295-334
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/acceptance-criteria.md:59
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T055901Z/deep-review-findings-registry.json

## Assessment

- New information ratio: 0.75 (2 fully new findings, 2 partially new findings, 0 redundant findings)
- Questions addressed: the severity tables, the likely effect on the audited round and the remaining duplicate and archive gaps
- Questions answered: Fix 5 and the cross-cutting gaps

## Reflection

- What worked and why: comparing the contract owner with the review prompt exposed where the P2 table and P1 spec-mismatch rule need a shared boundary.
- What did not work and why: no alternate-severity replay exists, so the effect on AC-006 remains a counterfactual.
- What I would do differently: before implementation, replay a sample prose error, a runnable instruction, an expected UI state and a scope error against the revised rule.

## Recommended Next Focus

No sixth iteration is available in this run. For follow-up, define the severity boundary, then address stable duplicate identity and archive retention before using P1 counts to control a re-review stall.
