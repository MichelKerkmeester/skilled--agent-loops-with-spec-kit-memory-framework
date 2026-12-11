# Iteration 4: Scheduled slots held by needs-you items

**Recorded at:** 2026-12-09 22:08:18 UTC

## Focus
Frontier node F-1-004 (depth 1, scope runtime/lib (installer, systemd-seams, systemd-render, plist-render, event-intake, event-adapters, routine, delivery, status)): Which triggers (launchd and systemd backends, event intake for ClickUp, GitHub and Linear, routines, the post-commit hook) can stop or differ silently with no operator-visible notice? Covers plan Q7, Q8 and Q18.

The strategy selected this node. This pass narrowed to a scheduled fire held by an open needs-you item.

## Actions Taken
- Traced the runner's open-item and awaiting-resume checks through scheduled slot accounting and refusal recording.
- Checked the local status and activity surfaces, delivery rules, and the resume/slot tests.
- Read the current lineage config, state and strategy, confirmed steer.md is absent, and ran the frontier block.

## Findings
1. An open needs-you item does not leave a scheduled hold wholly silent: the runner counts the fired slot as held, records an `awaiting-decision-hold` refusal with a `bots inbox` remedy, then writes a run record [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1326-1339,516-535`]. `bots status` shows the bot's held item id and `bots activity` renders the refusal reason and detail [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:406,411-423,979-985`; `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:159-165,326-338`]. The original run that parks a question creates a notice for its needs-you item on configured delivery targets, while the terminal reads open needs-you items itself [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:54,148-176`]. Channel delivery is conditional on a configured target; the later held slot itself is a refusal that tells nobody, so no separate per-slot alert is sent [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:152-154,171-179`]. No change is recommended because the open item and run history already expose the blocker locally, and repeating notices for each held slot would add noise without new information.

## Questions Answered
- None. The broad Q18 also asks about event intake, scheduler backends, and other routine stops.

## Questions Remaining
- Does each configured delivery surface make a needs-you item visible when its send is queued, uncertain, or fails?
- Where do event-intake and scheduler backend failures appear in status or operator channels?
- What operator-facing record explains the runner's other refusal and exit paths?

## Ruled Out
- A separate alert for every scheduled slot held by the same unanswered item; the existing item and recorded refusal expose the blocker.

## Dead Ends
- None.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: none for source inspection.
- Partial success: channel-specific delivery success and failure behavior remains unreviewed.
- Scope boundary: all artifacts remain lineage-local as required by the dispatcher.

## Sources Consulted
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:516-535,1278-1339,1372-1385
- .skilled/skills/system-skilled-bots/runtime/lib/status.ts:109-147,406,411-423,979-985
- .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:159-165,255-273,326-338
- .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:54,148-179
- .skilled/skills/system-skilled-bots/runtime/tests/resume.vitest.ts:130-160
- .skilled/skills/system-skilled-bots/runtime/tests/slot-accounting.vitest.ts:145-194
- specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md:150-152

## Assessment
- New information ratio: 1.00 (one new end-to-end trace shows the hold is recorded, visible in local status/activity, and does not send an extra per-slot alert).
- Questions addressed: Q18 scheduled hold surface (partial).
- Questions answered: none.

## Reflection
- What worked and why: following the hold branch through record creation and both read surfaces showed where the missed slot and open item remain visible.
- What did not work and why: the local code proves delivery routing intent, but channel-specific send outcomes still need a separate pass.
- What I would do differently: next follow the channel notice from queueing through sender outcome and status.

## Recommended Next Focus
For a needs-you notice, which queued, uncertain, or failed channel-send states remain visible to the operator?

