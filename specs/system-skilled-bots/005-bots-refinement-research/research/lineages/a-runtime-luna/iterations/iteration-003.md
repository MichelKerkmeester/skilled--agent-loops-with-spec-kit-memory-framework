# Iteration 3: Queue key collisions and checkout ownership

**Recorded at:** 2026-12-09 22:04:58 UTC

## Focus
Frontier node F-1-001 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/lib (routine-state, run-record, slot-accounting, state-root, request-queue, request-drain, chain, runner)): Where can state-file rewrites, queue moves, runner exit paths or unbounded stores lose, repeat or hide work? Covers plan Q2, Q3, Q6, Q9 and Q10.

The strategy selected this node. This pass followed the two queue questions that 004 left open: a caller key colliding with a resume key and a drain running from another checkout.

## Actions Taken
- Compared the 004 held-question notes with the current CLI validation, request key derivation, seen-marker write and drain context.
- Checked the resume and enqueue tests plus runtime test names for a cross-checkout drain case.
- Did not run the CLI sequence or tests because that would mutate queue state or execute repository test tooling; the reproduction below is a code-path inference.

## Findings
1. The held resume-key collision remains reachable by code: after an open needs-you item for bot `<bot-id>` is answered with `bots answer <item-id> merge`, `bots enqueue <bot-id> --source webhook --key <item-id>` supplies the same raw key, so workflow ID plus key produces the same request ID and seen marker; the second run request is returned as a duplicate instead of queued [INFERENCE: explicit caller keys are returned unchanged by `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:146-164,253-270`, and the existing marker returns duplicate at `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:211-219`]. The answer path queues a resume for the item [`.skilled/skills/system-skilled-bots/runtime/tests/resume.vitest.ts:38-61`], while the CLI blocks only `--source answer`, leaving another source available [`.skilled/bin/bots.cjs:451-459`]. This is not a new recommendation: 004 records the namespace change as operator question 17 and still lists the collision as a limitation [`specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:150-151,185`].
2. Cross-checkout drain ownership remains an unresolved behavior, not a proven wrong outcome: enqueue records the originating checkout path [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:261-270], but a drain resolves its current checkout's context [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:116-130] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:587-599] and runs the request using the drain's `input.checkoutRoot` after checking target identity only [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:708-727]. 004 held this question because an identity-wide queue may be intentional for worktrees [SOURCE: specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:151]; current repo evidence does not establish a harmful result when same-identity checkouts differ.

## Questions Answered
- None. The first Q10 sub-question has a code-derived reproduction, but the second remains unresolved and the broad key question includes both.

## Questions Remaining
- Does a same-identity drain from a checkout with a different bot definition produce an operator-visible wrong run?
- Which runner exit or refusal paths leave no useful status record?
- Which state stores lack a bounded retention path?

## Ruled Out
- A new recommendation to namespace resume request IDs: the current behavior matches the held 004 limitation, and no new evidence overturns its operator-question status.

## Dead Ends
- No direct cross-checkout drain test surfaced in the searched runtime test files; the held behavior remains unverified as a failure.

## Edge Cases
- Ambiguous input: whether an identity-wide queue should execute under the checkout that enqueued the request or the checkout that drains it remains unsettled.
- Contradictory evidence: none.
- Missing dependencies: none for source inspection.
- Partial success: the key-collision path is supported by code and existing tests, while the cross-checkout impact was not executed or proven.
- Scope boundary: all artifacts remain lineage-local as required by the dispatcher.

## Sources Consulted
- .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:146-164,241-276
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:199-219,239-263
- .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:587-599,708-727
- .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:116-130
- .skilled/bin/bots.cjs:441-459,875-897
- .skilled/skills/system-skilled-bots/runtime/tests/resume.vitest.ts:38-65
- .skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts:412-424
- specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:150-151,185
- specs/system-skilled-bots/004-continuous-improvement/decision-record.md:714
- specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md:100-104

## Assessment
- New information ratio: 0.50 (both findings recheck held 004 questions against current code; the collision is confirmed by the present key/marker path, while cross-checkout impact remains unproven).
- Questions addressed: resume key collision (confirmed by code path); cross-checkout drain identity behavior (observed, impact unresolved).
- Questions answered: none.

## Reflection
- What worked and why: following the source key through request construction, hashing and the exclusive seen marker exposed the exact duplicate sequence.
- What did not work and why: code proves which checkout the drain runs from, but repository evidence does not establish whether that checkout mismatch is a user-visible error in the held worktree case.
- What I would do differently: next inspect runner exit recording and queue-lifecycle recovery for a current failure not already held by 004.

## Recommended Next Focus
Which runner exit paths can leave a concrete refusal or failure without a distinct status explanation?

