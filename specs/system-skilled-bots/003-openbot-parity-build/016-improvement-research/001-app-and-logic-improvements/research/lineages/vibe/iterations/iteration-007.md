# Iteration 7: the routine surface as the operator sees it

## Focus
Broadened angle. The iteration asked what the routine surface actually shows the operator through `bots routines` and `bots activity`, what the routine state file records, and whether a missed fire is ever caught up. Scope read: `routine.ts`, `routine-state.ts`, the `routines` verb in `.skilled/bin/bots.cjs`, and OpenBot's `docs/routines.md`.

## Actions Taken
1. Read OpenBot's routines document for the row model, the ordering rule and the edit path.
2. Read `routine.ts` for the routine keys, the does values and the floor.
3. Read `routine-state.ts` for the state fields, the fatigue threshold and the switch vocabulary.
4. Read the `routines` verb for how a row is built, printed and serialised.
5. Searched the routine modules for a missed-run or catch-up token and found none.

## Findings
1. No missed-run catch-up exists: `RoutineState` carries only `untilMetAt`, `fatiguedAt`, `fatigueItemId` and `enabledAt`, and a search across the routine modules finds no missed, catch-up or backfill token, so a fire launchd skipped while the machine slept is lost and the operator is never told. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44]
2. The routine state file records only four facts: there is no last-run time, no last outcome and no fire count, so the `routines` verb has to recompute the failure streak from run records on every call. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44]
3. The `routines` verb recomputes the streak per bot per call: `failureStreak` is invoked inside the per-bot loop, so a repository with twenty routine bots reads the run records twenty times for one screen. [SOURCE: .skilled/bin/bots.cjs:1950]
4. The text output drops the `what` field: the tab-separated row is the bot id, the first start summary, does, until, untilMetAt, switch and streak, so the routine's own instruction — the field OpenBot puts first — never appears in the text form and survives only under `--json`. [SOURCE: .skilled/bin/bots.cjs:1963]
5. Only the first start is shown: the text row prints `row.starts[0].summary`, so a routine with several starts shows one and hides the rest while the JSON form carries them all. [SOURCE: .skilled/bin/bots.cjs:1963]
6. Fatigue is a fixed threshold with a fixed question: `FATIGUE_THRESHOLD` is 10 and `FATIGUE_QUESTION` is the literal sentence "This bot failed 10 runs in a row. Enable it again?", so the threshold cannot be tuned per repository and the question cannot say which failure dominated. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38]
7. A damaged routine state file is reported but the row still prints: the verb writes a stderr note and then pushes a row built from the empty state, so a damaged file reads as `enabled` with a zero streak rather than as unknown. [SOURCE: .skilled/bin/bots.cjs:1942]
8. OpenBot merges routines, goals and check-ins into one list with a four-part sentence: every row is What, Starts, Does and Until, working rows come first, and a goal's row carries the routine that runs it, which is a richer row model than the skilled bots keys of `what`, `starts`, `does`, `until` and `until_check`. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:16] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:22]
9. OpenBot lets the operator change a routine by asking the bot and has no edit form, while skilled bots has no edit path at all: the routine block lives in `BOT.md`, so changing a schedule means editing the file and re-approving the definition. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:57]
10. The 013 run confirms the fatigue path works end to end: BOT-039 records an eleventh record whose `exit.reason` reads `routine-fatigued` and a twelfth record as the dispatched run after the enable. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:30]

## Ruled Out
- Adding a missed-run catch-up that fires the skipped runs: that would let a bot start work on its own schedule, which the parent goal's frozen decision forbids, so the opportunity is to report the miss rather than to replay it.
- Reading the fatigue threshold as a defect: the 013 run confirms it fires as designed, so the opportunity is configurability and a better question, not a fix.

## Dead Ends
- Looking for a last-run field in the routine state: the state file has no time field other than the three event stamps, so the last-run time has to come from the run records.

## Edge Cases
- Ambiguous input: the broadened focus was chosen by this lineage; the alternative was to stop early, which the max-iterations policy forbids.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:22`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44`
- `.skilled/bin/bots.cjs:1942`
- `.skilled/bin/bots.cjs:1950`
- `.skilled/bin/bots.cjs:1963`
- `specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:16`
- `specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:57`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:30`

## Assessment
- New information ratio: 0.95
- Questions addressed: What does the routine surface show the operator through bots routines and bots activity, what does the routine state file record, and is a missed fire ever caught up?
- Questions answered: What does the routine surface show the operator through bots routines and bots activity, what does the routine state file record, and is a missed fire ever caught up?

## Reflection
- What worked and why: reading the state interface before the verb made the missing last-run field obvious, and the verb then showed exactly what it costs — a per-bot streak recomputation.
- What did not work and why: the missed-run question could only be answered by absence, so the finding rests on the state shape rather than on a line that says no.
- What I would do differently: read the verb's text formatter before the JSON path, because the dropped `what` field is the operator-visible loss and it was found last.

## Recommended Next Focus
Broadened angle: answering an approval from a chat, covering the channel-approval path, the roster check and what an answer from a chat records compared with an answer from the terminal.
