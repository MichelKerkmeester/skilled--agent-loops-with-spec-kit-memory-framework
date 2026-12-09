# Iteration 4: Finished-Lineage Reaping

## Focus

Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its review report and logged its terminal stop: inspect close, stall and timeout behavior, design a safe grace-period reap and determine how merge should classify it.

## Actions Taken

- Confirmed the packet state has three recorded iterations and this iteration’s narrative and delta paths were absent.
- Traced the current runner’s close, timeout, stall-watchdog, artifact-validation and completion-validation paths, then checked the pool lag ceiling, merge trust rule and existing completion tests.
- Sampled the archived ocgo-2 lineage from the audited round. Its state log records passing terminal gates and synthesis completion; its report records the same session, five iterations and a converged stop. The audit records that the process was later killed after the report and terminal stop were present.
- Read the audited worktree’s uncommitted fanout-run.cjs diff. It changes provider-output redaction and quota reporting, not lineage completion or reaping.

## Findings

1. **The runner waits for process close, even after useful artifacts exist.** runLineageProcess resolves only from the child close event, which occurs after process exit and stdio closure. Its timeout sends SIGTERM to the process group; the close handler then records the run as timed out. The caller treats any signal kill as failure before it checks the required artifacts and legal-stop evidence. The audited round supplies a concrete case: ocgo-2 had a review report and terminal synthesis evidence, yet the manual kill made the merge mark its lineage untrusted. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3449-3453,3502-3518,6066-6118] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:24] [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T030819Z/lineages/ocgo-2/deep-review-state.jsonl:13,15] [SOURCE: /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T030819Z/lineages/ocgo-2/review-report.md:3-5]

2. **The stall signal is diagnostic, not proof of failure or completion.** The lineage watchdog appends stall_detected with warning severity and stops watching; it does not terminate the child. Artifact writes separately refresh liveness for non-streaming executors. The pool’s pending-lag metric is only defined while queued work is waiting for a slot. Silence or an idle queue therefore cannot safely trigger a successful reap. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3280-3318,5736-5752] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs:575-642] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:24]

3. **A safe reaper is feasible in fanout-run.cjs, with completion gates preserved.** Start the grace timer only after this invocation’s state log passes the existing legal-stop check, synthesis is complete, the required review report exists and terminal gates pass. Bind the evidence to the current session/run and slot window, and require the artifact signature to stay unchanged through the grace period so a stale report or active synthesis cannot qualify. Then signal the detached process group, wait for close, and run the existing missing-artifact, stop-policy and completion checks before returning a fulfilled worker result. Add cases to runtime/tests/unit/fanout-run.vitest.ts for a completed lineage that hangs, synthesis_incomplete, a stale report, and an artifact that changes during grace. Current code already rejects missing artifacts and a missing or incomplete terminal event; existing tests cover accepted synthesis_complete and rejected synthesis_incomplete. The necessary production edit is fanout-run.cjs. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:1239-1261,6154-6193,6239-6264] [SOURCE: .skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run.vitest.ts:7903-7921] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:65]

4. **Map only validated reaps to success in the merge contract.** fanout-merge.cjs withholds coverage and labels findings untrusted when runnerStatus is failed; the audited manual kill produced runner_failed:exit. If fanout-run returns a validated reaped lineage through its normal success path and preserves a reaped-after-closeout diagnostic, no merge change is needed. If the implementation introduces a distinct runnerStatus value, fanout-merge.cjs must explicitly recognize it only with the same completion evidence. Its current predicate accepts every status other than failed, so a new status alone would be too permissive. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs:1118-1155] [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:24]

**Verdict: ADAPT, confidence 0.86.** Use a short bounded grace period, about 120 seconds as proposed by the audit, after verified terminal synthesis and report artifacts. A plain report-plus-stop check is too weak: it must match the current run and pass the existing completion gates. The material risk is terminating a lineage that is still writing or has a stale report; the evidence checks and stability window address that. Confidence would fall if another archived case showed required synthesis work continuing after those conditions.

### Gaps Fix 4 Does Not Address

Reaping frees a slot but does not bound repeated review generations, prevent packet records from re-entering scope, sweep sibling documentation in round one, or recalibrate descriptive-document severity. The broader audit also identifies finding deduplication and archive growth as separate gaps. [SOURCE: /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:49-55,67-70]

## Ruled Out

- Using a stall warning, missing stdout or an idle queue as evidence that a lineage is complete. These signals do not prove synthesis or report integrity. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3280-3318] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs:587-642]
- Treating any process kill as success. The current runner correctly fails generic signal kills and incomplete closeout; only an internally requested reap after validated completion should bypass that failure classification. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:6093-6118,6239-6264]

## Dead Ends

None. The current runner, pool, merge and test sources all supplied evidence for the focused question.

## Edge Cases

- Ambiguous input: none.
- Contradictory evidence: none found between the current runner and the sampled audited lineage.
- Missing dependencies: none for Fix 4.
- Partial success: none; Fix 5 remains the next iteration’s focus.

## Questions Answered

- Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its report and logged its terminal stop: what does the runner do today on close, stall and timeout, how would a grace-period reap be designed safely, and how should the merge classify a reaped lineage?

## Questions Remaining

- Fix 5, the severity rule that a wrong doc sentence is P2 unless it is a step or expected value someone will run: what do the current severity tables say, would the rule have changed the audited run outcome, and what do all five fixes together still miss?

## Sources Consulted

- .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3280-3318,3416-3519,6058-6264
- .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs:575-642
- .skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs:1118-1155
- .skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run.vitest.ts:7903-7921
- /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md:24,65
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T030819Z/lineages/ocgo-2/deep-review-state.jsonl:13,15
- /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T030819Z/lineages/ocgo-2/review-report.md:3-5

## Assessment

- New information ratio: 0.63.
- Questions addressed: Fix 4 runner close, stall and timeout behavior; safe reap design; merge classification.
- Questions answered: Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its report and logged its terminal stop: what does the runner do today on close, stall and timeout, how would a grace-period reap be designed safely, and how should the merge classify a reaped lineage?

## Reflection

- What worked and why: following the lifecycle from process spawn through close, artifact checks and merge trust distinguished process completion from evidence completion.
- What did not work and why: the sampled archive proves one delayed process, but does not show what that process was doing during the full interval after synthesis.
- What I would do differently: inspect another archived delayed lineage and its process or artifact timeline before choosing the final grace duration.

## Recommended Next Focus

Fix 5: verify the current deep-review and sk-code-review severity tables against the audited prose findings, then assess whether the five proposals together still leave duplicate finding aggregation and archive retention unresolved.
