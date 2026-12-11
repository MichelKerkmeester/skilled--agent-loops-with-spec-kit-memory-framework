# Iteration 2: Trigger failures and operator visibility

**Recorded at:** 2026-12-09 21:58:46 UTC

## Focus
Frontier node F-1-004 (depth 1, scope runtime/lib (installer, systemd-seams, systemd-render, plist-render, event-intake, event-adapters, routine, delivery, status)): Which triggers (launchd and systemd backends, event intake for ClickUp, GitHub and Linear, routines, the post-commit hook) can stop or differ silently with no operator-visible notice? Covers plan Q7, Q8 and Q18.

The strategy selected this node. This pass narrowed to the post-commit enqueue leg and routine fatigue because the research plan explicitly asks where their stop notices are written.

## Actions Taken
- Traced post-commit enqueue handling, the enqueue failure result, its manual triage instructions and cycle 04 history.
- Traced the routine fatigue transition order and the inbox surface that lists needs-you items.
- Read the current lineage state and strategy, checked for steer.md (absent), and ran the frontier block for F-1-004.

## Findings
1. **Recommendation (P2):** A concrete failure is that an opted-in commit can produce no queued bot request when enqueue fails, while the hook redirects both CLI streams to /dev/null and ends the leg with `|| true` [SOURCE: .skilled/scripts/git-hooks/post-commit:151-155]; the queue can return `enqueue-write-failed` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:199-210], and the manual playbook's zero-inbox triage requires an operator to inspect the hook after the fact [SOURCE: .skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/commit-enqueues-request.md:104-108]. The current non-blocking commit contract is not enough because it also hides a missed trigger. Smallest change: capture the enqueue exit status and print a concise stderr warning while preserving post-commit's successful exit. Decision check: 004 cycle 04 lists a commit-trigger check among held items [SOURCE: specs/system-skilled-bots/004-continuous-improvement/cycles.md:23], and ADR-008 changes queue refusal into `enqueue-write-failed` while retaining the at-most-once design [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:714]. This recommendation adds a warning while preserving post-commit's successful exit.
2. Routine fatigue has a local notice path: `evaluateFatigue` documents and implements the needs-you item before recording fatigue and disabling the bot [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:480-487] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:509-545], and the architecture maps `bots inbox` to listing needs-you items [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:98]. This means the fatigue stop is not wholly invisible in the local operator surface; whether that item reaches a configured channel was not checked.

## Questions Answered
- None. The broad Q18 asks about multiple trigger classes, and this pass checked only the post-commit failure signal plus the local fatigue notice path.

## Questions Remaining
- Does a failed post-commit enqueue have a safe, idempotent retry path for the same commit?
- Where do event intake and launchd/systemd failures appear in status or operator channels?
- Does an open needs-you item that suppresses scheduled slots expose the reason to the operator?

## Ruled Out
- The hypothesis that routine fatigue only flips a hidden switch: the code writes a needs-you item before setting the fatigue state and disabled switch.

## Dead Ends
- The post-commit test harness covers the normal enqueue, disabled and no-Node paths, but no failure injection for a nonzero enqueue command result was found in the reviewed test cases.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none. The hook's non-blocking behavior is explicit; the visibility gap is separate from whether it should block commits.
- Missing dependencies: none for the two paths reviewed.
- Partial success: event-intake and scheduler backends were deferred, so Q18 remains open.
- Scope boundary: all artifacts remain lineage-local as required by the dispatcher; no parent packet file was changed.

## Sources Consulted
- .skilled/scripts/git-hooks/post-commit:120-155
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:199-210
- .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:429-436,480-545
- .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh:87-163
- .skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/commit-enqueues-request.md:98-108
- .skilled/skills/system-skilled-bots/ARCHITECTURE.md:98
- specs/system-skilled-bots/004-continuous-improvement/cycles.md:23
- specs/system-skilled-bots/004-continuous-improvement/decision-record.md:701-714
- specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md:150-152

## Assessment
- New information ratio: 0.75 (one partially new failure trace and one new confirmation of the local fatigue notice path).
- Questions addressed: post-commit enqueue failure visibility (partial); routine fatigue notice location (partial).
- Questions answered: none.

## Reflection
- What worked and why: following the enqueue result from queue code to the hook exposed that the hook discards the exact failure signal the CLI produces.
- What did not work and why: the test and playbook evidence establish expected behavior and manual triage, but do not cover a failed enqueue command with no request written.
- What I would do differently: next inspect event-intake health reporting and compare the status surface against the listener and event failure paths.

## Recommended Next Focus
Can a failed post-commit enqueue for a commit SHA be retried safely without creating duplicate requests?

