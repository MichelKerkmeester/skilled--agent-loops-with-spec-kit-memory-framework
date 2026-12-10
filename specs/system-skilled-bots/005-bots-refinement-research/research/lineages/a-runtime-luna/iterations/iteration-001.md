# Iteration 1: State rewrite concurrency

## Focus
Frontier node F-1-001 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/lib (routine-state, run-record, slot-accounting, state-root, request-queue, request-drain, chain, runner)): Where can state-file rewrites, queue moves, runner exit paths or unbounded stores lose, repeat or hide work? Covers plan Q2, Q3, Q6, Q9 and Q10.

This pass narrows the broad frontier to the held state rewrite question. It checks routine state and scheduled slot snapshots. Queue moves, chain recovery, runner exits and retention remain open.

## Actions Taken
1. Read the plan's five-part recommendation bar and the required cycle history.
2. Traced routine-state read-modify-write helpers and their runner and operator callers.
3. Compared the atomic state writer with the run record and slot snapshot writers.
4. Checked where scheduled slot accounting occurs relative to the runner's per-bot lease.
5. Searched the 003 decision record for state rewrite, slot snapshot and lock decisions. No matching decision row appeared.
6. Captured this iteration at 2026-12-09T21:51:18.000Z from the system clock.

## Findings
1. **Observation, no recommendation:** Routine state, run records and slot snapshots use temp-file replacement, which avoids exposing a partially written JSON file. The read-modify-write helpers still have no shared lock. The 004 decision record held a routine-state lock because it had not shown unattended overlap. This pass found one new boundary to verify: runner.ts records a scheduled slot before acquiring its per-bot lease. Two overlapping scheduled launches could therefore race the slot snapshot, but scheduler overlap is not established by this pass. The five-part bar is not met for a lock recommendation. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:172] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:214] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:231] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1394] [INFERENCE: scheduled slot snapshot is written before per-bot lease acquisition] [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:714] [SOURCE: specs/system-skilled-bots/004-continuous-improvement/cycles.md:25]

## Questions Answered
None. This pass narrows F-1-001 but does not answer its full question.

## Questions Remaining
- Can two unattended scheduler launches for one bot reach slot accounting before either holds the per-bot lease?
- Which queue and chain failure windows remain after cycle 06?
- Which run-record, routine and registered-root writers can overlap without an operator?
- Which stores lack a bounded retention path?

## Recommended Next Focus
Check launchd and systemd service behavior for overlapping fires against the pre-lease slot write, then trace queue and chain recovery.

## Ruled Out
- A blanket lock recommendation based only on short synchronous read-modify-write windows. No unattended collision was proven in this pass.

## Dead Ends
- The 003 decision-record search found no state rewrite, slot snapshot or lock decision that supersedes the 004 hold.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none yet. The code exposes a possible pre-lease snapshot race, but the scheduler overlap needed to make it real is still unknown.
- Missing dependencies: none.
- Partial success: parent spec.md write-back and its targeted validation are outside this lineage's write boundary, so they were skipped. Research continued within the lineage.

## SCOPE VIOLATIONS
- The packet's file table names the parent research folder, and the YAML includes pre-init and post-synthesis steps that can write to the parent spec.md. This dispatch limits writes to this lineage. Those parent writes and their validation were skipped. No file outside the lineage was changed. [SOURCE: specs/system-skilled-bots/005-bots-refinement-research/spec.md:66]

## Sources Consulted
- specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md
- specs/system-skilled-bots/004-continuous-improvement/cycles.md
- specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md
- specs/system-skilled-bots/004-continuous-improvement/decision-record.md
- specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/research.md
- specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md
- specs/system-skilled-bots/003-openbot-parity-build/decision-record.md
- .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:172
- .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:574
- .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:215
- .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:271
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1394

## Assessment
- New information ratio: 0.50.
- Questions addressed: the state rewrite concurrency slice of F-1-001.
- Questions answered: none.

## Reflection
- What worked and why: following each writer to its call site separated atomic replacement from serialization and exposed that scheduled slot accounting precedes the run lease.
- What did not work and why: the scheduler-specific overlap is not established by the state writer alone.
- What I would do differently: inspect launchd and systemd overlap behavior before proposing a slot snapshot lock.

## Edge Case Classification
- Status: partial-success because the external spec write-back branch was outside the lineage boundary.

