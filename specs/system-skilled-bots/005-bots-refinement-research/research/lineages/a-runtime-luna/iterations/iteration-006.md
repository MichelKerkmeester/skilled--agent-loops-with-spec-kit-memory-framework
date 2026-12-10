# Iteration 6: Scheduled intake failure visibility

**Recorded at:** 2026-12-09 22:22:48 UTC

## Focus
Frontier node F-1-004 (depth 1, scope runtime/lib (installer, systemd-seams, systemd-render, plist-render, event-intake, event-adapters, routine, delivery, status)): Which triggers (launchd and systemd backends, event intake for ClickUp, GitHub and Linear, routines, the post-commit hook) can stop or differ silently with no operator-visible notice? Covers plan Q7, Q8 and Q18.

The strategy selected this node. This pass followed a scheduled event listener that fails before it can accept requests, without repeating the earlier post-commit and held-slot checks.

## Actions Taken
- Traced intake startup refusal through the CLI and its scheduled job log path.
- Compared the status report's bot and listener rows with the installed intake record and its regression test.
- Checked launchd and systemd stdout/stderr routing to distinguish a status gap from a fully silent failure.

## Findings
1. A scheduled intake that cannot bind its port exits with an explicit refusal: `startIntake` returns `intake-listen-failed` with the OS error code, and `bots intake listen` prints that refusal to stderr and exits with the refused code [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:392-395`; `.skilled/bin/bots.cjs:2719-2730`]. The scheduler stores stdout and stderr together in the intake job's identity-local `agent-logs` file on launchd, and systemd appends both streams to that same log path [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1271,1310-1323`; `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:657-664`; `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:386-398`; `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:242-243`]. The failure is therefore recoverable from a file, but `bots status` omits `intake:<provider>` from bot rows and only reports health for configured chat listeners; a status test explicitly expects an installed intake job to produce no bot row [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:158-164`; `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:613-629`; `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:756-767`; `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:929-963`]. An operator using the main status view cannot distinguish an installed intake that is failing from one that is absent without finding and reading its log. Smallest change: add a separate intake status row that reuses the recorded install check and scheduler state, and prints the existing log path for the refusal detail.

## Questions Answered
- None. This answers part of Q18's event-intake visibility question, but does not cover scheduler-backend failures or channel delivery states.

## Questions Remaining
- Which launchd and systemd scheduler differences can cause a missed or repeated run under the documented calendar, restart, hold and read-back behaviors?
- Where do scheduler backend failures appear in `bots status` or another operator-facing surface?
- Does each configured delivery surface make a needs-you notice visible when its send is queued, uncertain or failed?

## Ruled Out
- Treating event-intake startup failures as fully silent; the CLI writes the refusal to the job's stdout/stderr log path.
- Treating the existing channel listener health row as coverage for event intake; status only iterates configured chat channels.

## Dead Ends
- No intake-specific health row or persistent startup result is present in the status report shape inspected; the existing failure evidence is the scheduler's log file.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: none for source inspection.
- Partial success: the scheduled intake path is traced, while scheduler-backend semantics and other delivery routes remain open.
- Scope boundary: all artifacts remain lineage-local as required by the dispatcher.

## Sources Consulted
- `specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md:82-93`
- `.skilled/bin/bots.cjs:2719-2730`
- `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:303-317,392-410`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1271,1310-1323`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:657-664`
- `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:386-398`
- `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:238-243`
- `.skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts:173-179`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:158-164`
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:613-629`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:756-767`
- `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:929-963`

## Assessment
- New information ratio: 1.00 (one new end-to-end finding distinguishes the existing log evidence from the missing primary status row).
- Questions addressed: Q18 event-intake visibility (partial).
- Questions answered: none.

## Reflection
- What worked and why: following the failure to both its scheduler log and the status projection showed that the event is not lost, but its health is absent from the primary operator view.
- What did not work and why: the current status model intentionally separates non-bot service jobs, so it does not expose intake state as a bot row.
- What I would do differently: next compare the exact systemd and launchd calendar, restart and disabled-hold semantics, then check whether the existing scheduler state read can support an intake row without another health store.

## Recommended Next Focus
Compare the documented launchd and systemd scheduler semantics for missed calendar fires, kept-alive jobs, disabled holds, pinned environments and read-back.
