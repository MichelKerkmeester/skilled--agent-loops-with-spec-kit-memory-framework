# Iteration 9: Needs-you delivery-state visibility

## Focus
Frontier node F-2-007 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts, channel queue and configured adapters): For needs-you notices, which queued, uncertain, or failed channel-send states remain visible to the operator?

## Actions Taken
- Traced a needs-you notice from the run record into the channel queue and its terminal outcome back to the run record.
- Compared the per-run delivery projection in `bots status` with the item details in `bots inbox` and the channel drain output.
- Searched the 004 decision record, cycles and implementation summary for a delivery-state visibility decision. No matching decision text surfaced; this finding does not change delivery retry behavior.
- The first two file-write calls used absolute paths that resolved inside this lineage despite the required repository-relative tool paths; subsequent writes use the mandated relative path. No write escaped the lineage.

## Findings
1. For a chat needs-you notice, the queue entry carries the item and run ids; `unknown` represents an uncertain send, and terminal `failed` or `unknown` states can be written back to the originating run record [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:408-431] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:504-537]. `bots status` exposes delivery states only on the bot's last run, while its needs-you row contains no delivery field; `bots inbox` text and JSON also omit delivery state [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:319-331,411-423,964-978] [SOURCE: .skilled/bin/bots.cjs:3098-3124]. The status item row points operators to the inbox, where the per-item queued, unknown or failed notice outcome is not shown. The smallest change is to include the originating run's existing delivery states on each inbox item's text and JSON output, keyed by its run id. This exposes stored state without changing the at-most-once send decision [INFERENCE: based on delivery.ts:408-431, channel-queue.ts:517-537, status.ts:319-331,411-423 and bots.cjs:3098-3124].

## Questions Answered
- For needs-you notices, which queued, uncertain, or failed channel-send states remain visible to the operator? `bots status` shows the latest run's channel state and `bots channel drain` prints queue outcomes, but the needs-you item and inbox surfaces do not attach the outcome to the item. `unknown` is the stored state for uncertain sends.

## Questions Remaining
- Does the Rust terminal screen or chat flow expose delivery outcomes for the specific needs-you item it displays?
- How do the documented systemd calendar, restart, disabled-hold and catch-up behaviors differ from launchd?

## Ruled Out
- Reopening or changing send retry and at-most-once behavior. This pass found a visibility gap and no delivery-state decision in the targeted 004 decision-record search.
- Treating `unknown` as a separate stored state named `uncertain`; the queue records uncertain outcomes as `unknown`.

## Dead Ends
- None. The code and CLI paths answered the state mapping question.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: the Rust terminal screen and chat presentation were not inspected in this CLI-focused pass.
- Partial success: the per-item CLI visibility gap is established; coverage of the Rust terminal screen and chat remains open.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:54-71,171-197,408-436`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:45-48,504-537,704-716,907-924`
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:319-331,411-423,964-978`
- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:330-349`
- `.skilled/bin/bots.cjs:1839-1856,3071-3124`
- `specs/system-skilled-bots/004-continuous-improvement/decision-record.md` (targeted delivery-state search; no matching decision surfaced)
- `specs/system-skilled-bots/004-continuous-improvement/cycles.md:22-24`
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-queue.vitest.ts:146-158` (read-only search hit; not run)

## Assessment
- New information ratio: 0.5 (one partially new finding; prior work established delivery routing but had not mapped item-level CLI visibility).
- Questions addressed: the visibility of queued, uncertain and failed needs-you notice sends.
- Questions answered: which CLI surfaces expose queue state and which item surfaces omit it.

## Reflection
- What worked and why: following the item and run ids across the queue, run record and status output showed where the outcome was retained and where the item view dropped it.
- What did not work and why: the terminal screen and chat frontend were outside this pass, so their item-level presentation remains unknown.
- What I would do differently: inspect the Rust screen and chat refresh payload alongside the next operator-facing visibility question.

## Recommended Next Focus
Compare the documented systemd calendar, restart, disabled-hold and catch-up behaviors with launchd. This carried-forward question remains distinct from the blocked same-job overlap hypothesis.

## Recorded
2026-12-09 22:36:02 UTC
