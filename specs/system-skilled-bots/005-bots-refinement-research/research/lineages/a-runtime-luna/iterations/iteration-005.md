# Iteration 5: Retention bounds for terminal queue records

**Recorded at:** 2026-12-09 22:16:27 UTC

## Focus
Frontier node F-1-001 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/lib (routine-state, run-record, slot-accounting, state-root, request-queue, request-drain, chain, runner)): Where can state-file rewrites, queue moves, runner exit paths or unbounded stores lose, repeat or hide work? Covers plan Q2, Q3, Q6, Q9 and Q10.

The strategy selected this node. This pass narrowed to Q6's completed and quarantined queue records, plus the related seen-marker policy.

## Actions Taken
- Compared the queue lifecycle and state paths with the existing retention configuration and retention pass.
- Traced how conversation deletion handles request payloads in `done/` and `quarantine/`, and checked what status exposes for quarantined requests.
- Checked seen-marker pruning against provider timestamp declarations and the 004 at-most-once decision.

## Findings
1. A completed request remains as a JSON record under the identity's `done/` folder: the record includes its prompt, and the drain moves every completed request there. The current retention config bounds index rows, run folders, skipped slots and closed needs-you items, while `planRetention` only plans those index, run-folder and item deletions; conversation clearing rewrites prompts in `done/` but does not prune those files [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:55-68`; `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:583-587`; `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:770-778`; `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:31-39,94-101`; `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:538-548,586-594`; `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:958-986`]. A recurring daily workflow therefore adds a persistent request file for each completed request, so this store grows with run count and can increase disk use and the time spent scanning requests when a conversation is cleared [INFERENCE: each successful drain leaves one file in `done/`, and the reviewed retention pass has no deletion for that folder]. Smallest change: add a per-identity completed-request bound to the existing retention config and remove the oldest `done/` records in its existing retention pass.
2. Quarantine is also unbounded: each quarantine writes a reason record and moves the request payload into the identity's `quarantine/` folder. Status groups quarantine entries by reason and request ID, while conversation clearing only rewrites their prompts; neither path prunes them [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:681-697,712-730`; `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:631-636`; `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:958-986`]. The queued payload may still be useful to recover a failed request, so a count or age cap could silently discard work; no safe deletion rule is evidenced. No automatic quarantine-pruning recommendation until an operator recovery or archive policy is established.
3. Seen-marker retention is deliberately source-dependent. The default `seenMarkerDays` is `null`, so intake does not run pruning by default; even when configured, pruning only removes old markers from sources that sign timestamps. ClickUp and GitHub declare no timestamp field, while Linear declares `webhookTimestamp` [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:37-38,94-101`; `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:319-328`; `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:334-378`; `.skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:88-118,127-133`]. The 004 decision explicitly rejected changing the at-most-once marker behavior, so this pass does not recommend pruning markers for timestamp-free sources [SOURCE: `specs/system-skilled-bots/004-continuous-improvement/decision-record.md:701-714`].

## Questions Answered
- None. Q6 remains only partially covered because other stores and safe quarantine recovery still need inspection.

## Questions Remaining
- Which other stores named in Q6, including conversations, memory, activity, channel queues and agent logs, lack a bound and prune caller?
- Is there a supported operator recovery or removal path for a quarantined request before any retention policy is chosen?
- Which runner exit or refusal paths leave no useful status record?

## Ruled Out
- Automatically pruning seen markers from timestamp-free sources; the marker is their only replay defense and the 004 decision holds that at-most-once behavior.
- A blind quarantine cap; the request may remain useful for recovery, and the code evidence does not establish a safe deletion point.

## Dead Ends
- No direct quarantine recovery or prune API surfaced in the runtime and CLI paths searched; status currently groups quarantine records for reporting.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: none for source inspection.
- Partial success: Q6's remaining stores and quarantine recovery semantics are not covered by this pass.
- Scope boundary: all artifacts remain lineage-local as required by the dispatcher.

## Sources Consulted
- `specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md:76-80`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:56-65,134-152`
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:31-39,94-101`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:55-68,81-85`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:334-378,583-587,681-730`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:770-778`
- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:538-548,586-594`
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:631-636`
- `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:958-986`
- `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:319-328`
- `.skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:88-118,127-133`
- `specs/system-skilled-bots/004-continuous-improvement/decision-record.md:701-714`

## Assessment
- New information ratio: 0.67 (one finding fully establishes the unbounded done archive; two findings add queue-retention detail while preserving the existing marker decision and quarantine recovery uncertainty).
- Questions addressed: Q6 queue retention (partial).
- Questions answered: none.

## Reflection
- What worked and why: following each folder from its writer to its readers and the shared retention planner separated a safely prunable completed archive from quarantine records that may still represent recoverable work.
- What did not work and why: the code exposes quarantine summaries but no supported recovery or pruning workflow, so it cannot establish a safe retention horizon.
- What I would do differently: inspect the remaining Q6 stores and verify whether quarantine has an operator recovery path before proposing any deletion policy.

## Recommended Next Focus
Continue Q6 across conversations, memory, activity, channel queues and agent logs, and verify whether quarantined requests can be recovered or removed safely.
