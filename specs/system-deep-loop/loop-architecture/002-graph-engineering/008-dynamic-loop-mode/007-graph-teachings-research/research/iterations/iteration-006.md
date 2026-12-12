# Iteration 6: Q4 Event-Sourced State and the Minimal Contract Fingerprint

## Focus

What event-sourced state with replay buys over the loop's latest-row-wins `loop-state.jsonl`, and which minimal fields prevent wrong state after a `loop.md` edit or a restart (G6). The dispatched focus line was truncated after "the parent `--expect` claim chain in finding 3 m...", so the exact Q4 text in `research/deep-research-strategy.md` was used as the narrowest evidence-backed interpretation. Study 002 (graphene) is the named study; graph-arch is the not-yet-cited context repository used for the fingerprint precedent.

## Actions Taken

1. Read the research config, state log, and strategy to establish iteration 6, remaining questions, exhausted approaches, and the Q4 focus.
2. Read `loop-contract.md` for the declared state-row schema and the five stop values.
3. Read study 002's plain-language findings and synthesis for the fold, projection-cut, and checkpoint-identity lessons.
4. Read `loop.cjs` `readState`, `latestUnitRow`, `completedRounds`, `getStatus`, `validateRecordOptions`, and the record row construction.
5. Read graph-arch's README (trace as audit), CHANGELOG (reused run-id weld), ROADMAP (replay reconstruction limits), and approval tests (stale fingerprint decisions) from the context repository at absolute paths.
6. Wrote this narrative, the delta, and the canonical iteration record; recorded the record through the append gateway; verified the refreshed projection.

## Findings

1. **The loop already has the half of event sourcing that matters: state is derived, not authoritative.** `readState` parses the full `loop-state.jsonl` on every command, and `getStatus` folds the rows into round, progress, and stop; there is no materialized projection file, no cache, and no compaction. Study 002's event fold is likewise deterministic, ordered by store sequence, independent of wall time, and rebuildable, and its checkpoint is disposable. A dedicated replay command here would re-derive exactly what `status` already derives. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:505-531] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-659] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:103-111] [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/README.md:23]

2. **Replay cannot repair what the row did not record.** graph-arch's replay is a reconstruction that calls no model, tool, or node, but its two limits are inherited from the recording side: long strings were truncated at write time, and the trace does not record which fields have reducers, so a reduced field replays last-write-wins unless the caller supplies the reducer. Applied to the loop: replaying old rows under a new `loop.md` cannot recover the contract that produced them. The only moment that can capture the contract is `record`, so the identity must be written with the row. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/ROADMAP.md:420-426]

3. **The gap is contract identity, not event granularity.** Study 002 accepts a checkpoint only under exact reducer, upcaster, and canonicalizer identity, and discards it on an unknown version or same-version code drift, replaying from genesis. The loop's equivalent reducer is `loop.cjs` plus the current contract, and a row records `packet_path`, `worktree`, `round`, `item`, `area`, `status`, `verify`, `findings`, `repair`, and `note` but no contract identity. The documented schema likewise has no such field, so an edit changes how old rows are read without changing a byte of them. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:145] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:789-813] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:66-80]

4. **Smallest fix: one `contract` digest over the runner-relevant contract, with stale rows excluded from the fold.** Compute a SHA-256 over canonical text of `shape`, `cap`, each item's `id`/`after`/`mutates`/`verify`, and the `repeat` items/areas; exclude `executor` and `evidence bar` because the runner never reads them for closure. Stamp `contract` on every row at record time. At read time, ignore a row whose `contract` is present and differs from the current digest (treat a missing field as current for upgrade), and append the ignored count to `status.reason` so nothing is silent. Estimated cost: roughly 40-50 lines in `loop.cjs` and 12-15 lines of contract documentation; no new file, command, layer, or dependency. Old rows remain as audit history, and reverting the edit restores their digest match. [INFERENCE: based on findings 1-3 and the fold at .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-659 and the row writer at 789-816] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:789-816]

5. **Identity failure is a known weld, and the source fixes it with a guard, not a ledger.** graph-arch's reused `--run-id` silently welded two runs into one record: metrics summed both runs, viz drew the second path onto the first, and replay reconstructed a chimera. The fix refuses a reused explicit id at the start, fail-closed, because "a run id is the name an operator will look the run up under later". The loop analogue: editing `loop.md` between rounds, or starting a fresh loop in the same packet, welds rows from two contracts into one progress count. The digest is the row-level identity and the stale-row filter is the guard. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/CHANGELOG.md:23]

6. **An old completion must not pre-approve a new contract, and restart alone needs no new field.** graph-arch discards a decision that names a different proposal fingerprint and refuses even a matching decision written before the request: the answer must follow the question. A `verified` row is an answer to the contract's question, so it must not count under a changed contract; a warning without filtering leaves the old answer in force. A restart is different: rows are self-contained and packet/worktree bound, so a restart re-reads the same log and computes the same status. The only indistinguishable case is a second loop with an identical contract in the same packet, which is a named boundary rather than a field to add now. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/tests/test_approval.py:137-150] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:505-531]

## Recommendations

| Recommendation | Rough cost | UX | Automation | Reliability | Effectiveness | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `contract` digest on each row + stale-row filter + reason line | ~40-50 lines `loop.cjs`, 12-15 doc lines | 4/5: automatic, no new command | 4/5: loop re-dispatches what the edit invalidated | 5/5: no row is read under a contract it did not satisfy | 3/5: costs a rerun after a runner-field edit | **adopt-now** |
| Typed event ledger with registry, upcasters, projection cuts, checkpoints | ~250-400 lines, 1-2 new modules | 1/5: more concepts | 2/5: no new automation | 4/5: only for large multi-writer projections | 1/5: no failure here the digest does not cover | **reject** (cheaper: digest + filter) |
| Contract snapshot stored per row or per version | 1+ files, ~20-30 lines | 2/5: files accumulate | 2/5: none | 3/5: duplicates git history | 1/5: git already holds old contract bytes | **reject** (cheaper: digest names, git recovers) |
| `replay` subcommand | ~60-90 lines duplicating `status` | 2/5: a second way to ask | 2/5: none | 3/5: same fold, second implementation | 1/5: no new consumer | **reject** (cheaper: `status`) |
| `run_id` column in `loop-state.jsonl` | ~20-30 lines + authoring | 3/5: one more thing to name | 3/5: mild | 4/5: separates identical-contract loops | 2/5: only the identical-contract case needs it | **adopt-later** (observe first) |

## Ruled Out

- **A full event-sourced ledger for the loop.** The log is already append-only and fully folded on every read; there is no cache, compaction, multi-writer cut, or versioned event registry to justify the machinery. The digest covers the one demonstrated failure. Rejected as a layer with no failure behind it.
- **Contract snapshots per row or per version.** The digest names the contract and git history holds the bytes; storing copies adds files and a second truth. Rejected as duplication.
- **A `replay` subcommand.** It would be a second implementation of the same fold `status` performs, with no consumer and a new drift surface. Rejected as duplication.
- **Hard refusal at `record` when the digest changes.** It would wedge the loop with no in-contract escape, because deleting or moving state is not supported. Filtering is self-healing and keeps the audit rows.
- **A `run_id` column now.** Only two identical-contract loops in one packet need it; the edit failure is covered by the digest. Deferred as adopt-later.

## Dead Ends

- graphene's projection-cut and checkpoint machinery depends on two independently sequenced ledgers and versioned reducers; the loop has neither, so only the identity rule transfers.
- Treating replay as the repair path: graph-arch's own replay explicitly cannot reconstruct reducers it did not record, which closes that route for `loop-state.jsonl` too.

## Edge Cases

- **Ambiguous input:** the dispatched focus line was truncated after "finding 3 m..."; the exact Q4 strategy text was selected and the rest deferred.
- **Contradictory evidence:** none. Study 002 and graph-arch agree that identity must be recorded at write time; graph-arch adds that replay cannot supply it later.
- **Missing dependency:** the `graph-engineering-master` context repository was not queried this iteration; Q4's named sources (study 002, graphene-main) and graph-arch supplied sufficient evidence, so this is a coverage choice, not a blocker.
- **Partial success:** none; all planned reads succeeded.

## Sources Consulted

- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20-32,64-110`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:483-531,544-586,623-690,735-816`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:103-111,145`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/findings-plain-language.md:25-44`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/README.md:23`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/CHANGELOG.md:23`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/ROADMAP.md:420-426`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/tests/test_approval.py:137-150`

## Questions Answered

- Q4: What does event-sourced state with replay buy over our latest-row-wins jsonl, and what minimal fields prevent wrong state after a loop.md edit or restart? (G6; study 002, graphene-main repo)

## Questions Remaining

The strategy list shows seven open after Q4 ticks. Two earlier answers (Q2 in iteration 3, Q10 in iteration 1) remain unticked because their records omitted the `Q2: `/`Q10: ` prefix the reducer matches exactly; those are visibility defects, not missing research, and the reducer-owned list was left untouched.

## Assessment

- New information ratio: 0.92
- Questions addressed: Q4
- Questions answered: Q4

## Reflection

- **What worked and why:** reading the runner's fold before the sources reframed the question. Once `status` was shown to recompute from the full log, event sourcing could only add identity; graph-arch then supplied the concrete weld and replay-limit evidence.
- **What did not work and why:** the dispatched focus line was truncated, so the first pass had an incomplete sentence; resolving it against the strategy's exact Q4 text removed the ambiguity without guessing.
- **What I would do differently:** read the replay implementation's stated limits before the general fold literature; the limit sentence was the decisive evidence, not the architecture description.

## Recommended Next Focus

Q5: How do claim-and-fence and leases compare with our one-writer rule, and is a dispatched row the cheapest fix for double dispatch after a crash? (G5; studies 002 and 003, graph-arch repo). Iteration 6's digest is record-time identity only; it cannot stop two sessions from dispatching the same ready item, which is the next reliability gap.
