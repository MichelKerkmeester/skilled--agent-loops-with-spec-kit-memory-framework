# Iteration 7: Scheduler job multiplicity and slot snapshots

**Recorded at:** 2026-12-09 22:27:23 UTC

## Focus
Frontier node F-2-005 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/installer.ts, systemd-seams.ts, runner.ts and slot-accounting.ts): Can two unattended launchd or systemd launches for one bot race the slot snapshot write before the per-bot lease is acquired?

The reducer selected this focused question. The exhausted approach blocks a blanket lock recommendation based only on short write windows, so this pass instead checked how the schedulers represent the bot's merged calendar starts and what the repository proves about invocation overlap.

## Actions Taken
- Traced how one bot's cron starts become launchd labels and systemd service/timer units.
- Compared slot snapshot read/write order with per-bot lease acquisition.
- Reviewed the atomic state writer and existing scheduler/slot test coverage for evidence of concurrent scheduled launches.

## Findings
1. A cron bot is installed under one label with `scheduleIndex: 0`; all routine cron starts are merged into that job. The systemd renderer turns the same label into one timer with multiple `OnCalendar` entries, all pointing to one service [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:819-829,1339-1351,1484-1486`; `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:371-398`; `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:248-270`]. Within that service invocation, the scheduled fire reads and replaces the slot snapshot before the runner attempts the per-bot lease [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278-1299,1408-1428`; `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:223-238`; `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/atomic-state.ts:413-415,624-641`]. Atomic replacement prevents a torn snapshot, but the reviewed call path does not serialize the read-modify-write with the later lease. Repository evidence does not establish that either scheduler can start the same scheduled service a second time during this window, so the specific unattended duplicate-fire failure remains UNKNOWN and does not justify a lock recommendation [INFERENCE: the installer and renderers establish one job per bot with merged starts, while the lease is acquired after the snapshot; runtime overlap semantics are not established by these repository sources].

## Questions Answered
- None. The code confirms the slot snapshot precedes the lease, but the question asks whether unattended launches can overlap at the scheduler boundary.

## Questions Remaining
- Does launchd or systemd read-back expose a failed or repeated scheduled service invocation in `bots status`?
- Which documented systemd calendar, restart, disabled-hold and catch-up behaviors intentionally differ from launchd?
- Can repository tests or documentation establish same-job scheduler overlap without relying on external platform assumptions?

## Ruled Out
- Recommending a blanket snapshot lock solely because `recordScheduledFire` is a synchronous read-modify-write; the strategy marks that approach BLOCKED without a proven unattended collision.
- Treating multiple routine cron starts as multiple scheduler jobs; they are merged into one bot label and one systemd service/timer pair.

## Dead Ends
- No repository evidence found that simulates launchd or systemd starting the same scheduled job twice while its slot snapshot is being written.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: scheduler overlap semantics remain unavailable from repository sources, so no external platform claim is made.
- Partial success: the state-write window and one-job schedule shape are confirmed, but actual unattended overlap remains unproven.
- Scope boundary: all artifacts remain lineage-local as required by the dispatcher.

## Sources Consulted
- `specs/system-skilled-bots/005-bots-refinement-research/research/lineages/a-runtime-luna/deep-research-strategy.md:120-127,255-256`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:819-829,1339-1351,1484-1486`
- `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:371-398`
- `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:248-270`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278-1299,1408-1428`
- `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:215-238`
- `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/atomic-state.ts:405-415,624-641`
- `.skilled/skills/system-skilled-bots/runtime/tests/slot-accounting.vitest.ts:90-205`
- `.skilled/skills/system-skilled-bots/runtime/tests/runner-kill.vitest.ts:45-70`
- `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:2340-2368`

## Assessment
- New information ratio: 0.50 (the merged one-job scheduler shape is partly new; the snapshot-before-lease ordering was already known, and actual scheduler overlap remains unverified).
- Questions addressed: Q2 scheduled slot race (partial).
- Questions answered: none.

## Reflection
- What worked and why: comparing the installer and both renderers showed multiple cron expressions share one job, which narrows the race question without assuming scheduler behavior outside the repository.
- What did not work and why: atomic replacement only guarantees complete files; the repository does not demonstrate whether a second scheduled invocation can reach the same read-modify-write window.
- What I would do differently: inspect the remaining Q8 scheduler read-back and catch-up behavior rather than infer an unattended collision from the write order alone.

## Recommended Next Focus
Compare launchd and systemd read-back, missed-fire and disabled-hold behavior, and whether the status command exposes scheduler failures.
