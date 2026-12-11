# Iteration 8: Post-commit retry semantics

**Recorded at:** 2026-12-09 22:30:58 UTC

## Focus
Frontier node F-2-006 (depth 2, scope .skilled/scripts/git-hooks/post-commit and runtime/lib/request-queue.ts): Can a failed post-commit enqueue for a commit SHA be retried safely without creating duplicate requests?

The reducer selected this question. The earlier blocked approach was a search for failure-injection coverage; this pass instead traced the commit SHA through request construction and each queue write boundary.

## Actions Taken
- Traced the hook's commit SHA argument through `enqueueCommit`, request-key construction and the queue's seen-marker path.
- Compared failures before and after the marker write to determine whether retry requeues or returns a duplicate.
- Checked the held 004 decision so the iteration would report the current at-most-once behavior without reopening it.

## Findings
1. A post-commit retry with the same SHA is safe only when the earlier attempt failed before writing its seen marker. The hook passes the current commit SHA to `enqueue --git-commit`, and `enqueueCommit` uses it as the event ID under source `git-commit`; the request ID and seen marker are therefore stable for that commit and bot [SOURCE: `.skilled/scripts/git-hooks/post-commit:151-154`; `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:290-315`; `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:146-164`]. The queue writes the temp request first, then creates the exclusive marker, then renames the temp request into `inbox/`. A temp or marker-write failure removes the temp and leaves no marker, so a same-SHA retry may enqueue normally [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:199-220`; `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts:71-83`]. If the final rename fails after the marker lands, the code removes the temp but deliberately retains the marker; a retry then returns `duplicate` with no inbox path and does not restore the request [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:211-229`; `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts:61-69`]. So the retry is not uniformly safe: the post-marker failure preserves at-most-once behavior but loses the request. The 004 decision explicitly holds this marker behavior as the documented at-most-once design, so no change is recommended here [SOURCE: `specs/system-skilled-bots/004-continuous-improvement/decision-record.md:701-716`; `specs/system-skilled-bots/004-continuous-improvement/cycles.md:25`].

## Questions Answered
- Can a failed post-commit enqueue for a commit SHA be retried safely without creating duplicate requests? No, not for every failure window: a failure after the marker write returns a duplicate on retry while the request is absent.

## Questions Remaining
- Which documented systemd calendar, restart, disabled-hold and catch-up behaviors intentionally differ from launchd?
- Does the scheduler status surface expose failed or repeated scheduled jobs?
- Does each configured delivery surface make a needs-you notice visible when its send is queued, uncertain or failed?

## Ruled Out
- Treating every enqueue failure as retryable; the post-marker rename failure leaves a dedupe marker without an inbox request.
- Recommending that the marker be removed or replayed after a failed rename; the 004 at-most-once decision still governs that behavior.

## Dead Ends
- The queue test covers a failure writing the temp request and a normal duplicate resend, but no failure injection for the marker-then-rename window was found.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: none for the code-path trace.
- Partial success: the retry result is established for pre-marker and post-marker failures, while changing the post-marker policy remains outside this pass because of the held 004 decision.
- Scope boundary: all artifacts remain lineage-local as required by the dispatcher.

## Sources Consulted
- `specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md:100-104`
- `.skilled/scripts/git-hooks/post-commit:151-155`
- `.skilled/bin/bots.cjs:900-918`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:199-229,290-315`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:141-164`
- `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts:61-83`
- `specs/system-skilled-bots/004-continuous-improvement/decision-record.md:701-716`
- `specs/system-skilled-bots/004-continuous-improvement/cycles.md:25`

## Assessment
- New information ratio: 0.50 (the failure-window distinction is partly new; stable commit-key construction and the held at-most-once decision were already established).
- Questions addressed: F-2-006 post-commit retry behavior.
- Questions answered: F-2-006, with the post-marker rename window explicitly unsafe for recovery.

## Reflection
- What worked and why: following the same SHA through the queue's ordered writes distinguished a retry that can enqueue from one that only returns duplicate.
- What did not work and why: the existing queue tests do not inject the final rename failure, so this boundary is established from the implementation and the held 004 decision rather than a failure test.
- What I would do differently: move to the open scheduler-backend and delivery-status questions rather than revisiting the same test-gap search.

## Recommended Next Focus
Compare launchd and systemd read-back, missed-fire and disabled-hold behavior, then inspect whether the status command exposes those scheduler outcomes.
