# Iteration 9: the run record as the operator's audit surface

## Focus
Broadened angle. The iteration asked what a run record carries, what it omits, and whether the operator can reconstruct a day of work from the records alone. Scope read: `run-record.ts` (every interface), the `status` and `activity` verbs in `.skilled/bin/bots.cjs`, 013's `verb-and-record-map.md`, and two web sources on agent audit trails. It also re-read the `channel list` implementation to settle a claim iteration 8 made.

## Actions Taken
1. Read `run-record.ts` for the record's interfaces: identity, request, dispatch, budget, posture, exit, evidence, delivery and the three optional fields.
2. Read the `status` verb for what it prints and what `--rebuild` and `--unregister` do.
3. Read the USAGE block for every verb that could print a run history.
4. Read 013's `verb-and-record-map.md` for which record each verb reads back.
5. Re-read the `channel list` implementation to check iteration 8's claim that the non-approver count is never surfaced.
6. Searched the web for what an agent audit log should carry.

## Findings
1. The record has no end timestamp: `DispatchSnapshot` carries `scheduledAt`, `dispatchedAt` and `latenessSeconds` but no `endedAt`, so a wall-clock duration cannot be computed from the record and `budget.measured.elapsedMinutes` is the only duration, itself nullable. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1]
2. The budget block is the packet's best honesty pattern: `measured` documents that "an unknown cost is null, never zero, so it never reads as a free run", which is the shape every other optional field should copy. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1]
3. The record names the actor twice and the surface never: `actor` is who the run was recorded as and `answeredBy` is who answered the item it continues, so a resumed run names both people and still cannot say which surface either used. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1]
4. Three fields are optional and absent reads as none: `actor`, `answeredBy` and `postRunCauses` all document "absent on a record written before the field", so a run with no post-run causes and a run recorded before the field existed are the same bytes. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1]
5. No verb prints a run history: the USAGE block offers `status` for "every installed bot, its last run and delivery" and `activity` for a grouping, so a per-run list has to be read from `$W/state/*/records/` by hand. [SOURCE: .skilled/bin/bots.cjs:116] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verb-and-record-map.md:40]
6. The index is derived and the records are the source of truth: `status --rebuild` rebuilds the index from run records and reports how many files "did not read and was left out", so a stale index is invisible until someone rebuilds. [SOURCE: .skilled/bin/bots.cjs:1836]
7. `status --unregister` hides rather than deletes: the printed line reads "its rows are hidden from status; nothing was deleted", so a hidden identity's records still count in any hand count of the records folder. [SOURCE: .skilled/bin/bots.cjs:1826]
8. The evidence block is a pointer set, not a summary: six locations plus an optional worktree block, so the operator must open each path to learn what a run actually produced. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1]
9. The posture block records skills by name and digest and secrets by name only, never a value or a body, which is the right shape for a record that may be shared. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1]
10. A comparable audit log captures five things per action — what the agent did, the exact arguments, the decision, who approved it and which surface — and the run record carries the first four and drops the fifth. [SOURCE: https://pushary.com/blog/ai-agent-audit-log-compliance]
11. The same source frames the goal as "a per-session receipt you can hand to a teammate or an auditor" rather than a log dump, which is the standard the record's pointer-set evidence block falls short of. [SOURCE: https://pushary.com/blog/ai-agent-audit-log-compliance]
12. Correction to iteration 8: `channel list` does print one `notApprover <actor> <failures>` line per actor a chat refused, so iteration 8's finding that the count is never surfaced is wrong and is withdrawn here. [SOURCE: .skilled/bin/bots.cjs:1186]
13. The same verb reads the approval index and uses only its `notApprover` section, so the held prompts are loaded on every `channel list` call and then discarded, which makes the missing held-prompt line a one-line omission rather than a missing read. [SOURCE: .skilled/bin/bots.cjs:1163]

## Ruled Out
- Reading the absent `endedAt` as a data-loss bug: `dispatchedAt` plus `elapsedMinutes` reconstructs the end well enough for a single run, so the opportunity is a printed duration rather than a new stored field.
- Reading `--unregister` as a delete: the printed line is explicit that nothing was deleted, so the opportunity is a count of hidden rows, not a change to the verb.

## Dead Ends
- Looking for a verb that lists run records: the USAGE block has no such verb, and `status` and `activity` both read the derived index rather than the records folder.

## Edge Cases
- Ambiguous input: the broadened focus was chosen by this lineage; the alternative was to stop early, which the max-iterations policy forbids.
- Contradictory evidence: iteration 8's finding 8 claimed the non-approver count is never surfaced; the `channel list` implementation prints it at bots.cjs:1186, so the earlier finding is withdrawn and the correction is recorded as finding 12 here.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1`
- `.skilled/bin/bots.cjs:116`
- `.skilled/bin/bots.cjs:1163`
- `.skilled/bin/bots.cjs:1186`
- `.skilled/bin/bots.cjs:1826`
- `.skilled/bin/bots.cjs:1836`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verb-and-record-map.md:40`
- `https://pushary.com/blog/ai-agent-audit-log-compliance`

## Assessment
- New information ratio: 0.92
- Questions addressed: What does a run record carry, what does it omit, and can the operator reconstruct a day of work from the records alone?
- Questions answered: What does a run record carry, what does it omit, and can the operator reconstruct a day of work from the records alone?

## Reflection
- What worked and why: reading the record's interfaces in full before any verb made the omissions visible as absences in a closed list, which is stronger evidence than a search that finds nothing.
- What did not work and why: iteration 8's non-approver claim survived because the USAGE text was read before the implementation; re-reading the implementation this iteration caught it, so the lesson is to read the implementation before the help text.
- What I would do differently: check the USAGE block against the implementation for every claim about what a verb prints, because the help text and the code disagreed once already.

## Recommended Next Focus
Broadened angle: the operator's day-one journey across the CLI, the terminal screen and the approvals surface, with a web search on agent-console onboarding, to feed the ranked opportunity table.
