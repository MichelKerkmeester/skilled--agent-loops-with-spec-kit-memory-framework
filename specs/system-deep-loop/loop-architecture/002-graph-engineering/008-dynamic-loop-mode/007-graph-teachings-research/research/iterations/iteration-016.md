# Iteration 16: W6 — The Digest and the Dispatch Identity

## Focus

W6 is binding: should the contract digest warn about or exclude stale rows, and is there a cheaper alternative to a claim row for double dispatch [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:44]. Both costs are priced against the current `record` and `getStatus` code, not the wave-1 sketch. W8 is left for a later iteration, as the steering and the reducer both direct. Wave-1 settled items were not re-researched: the Q10 rejection list, the `after` and rotation rule, the five stops, the one-retry design and the `record` verify-equality change stand as written [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:15-27]. W4's deletion ledger is also treated as settled: keep `fixed`, `executor`, the shape word and `repaired`; delete `--diff-read` and the shape-agreement block [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-015.md:52-60].

The selected interpretation of the second half: "status naming the last unrecorded dispatch" means status reports a dispatch that left no row. That is the only reading that addresses G5's crash case; the wider reading, status naming an in-flight item, is the dispatch-marker design that the first reading requires.

## Actions Taken

1. Read the config's lineage identity, the state log (15 `type:"iteration"` records plus the iteration 16 start row), the strategy's key questions and exhausted approaches, the wave-2 steering and the wave-1 synthesis before choosing the focus.
2. Read the current fold and write path: `getStatus` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-690 (getStatus)], `completedRounds` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:575-586 (completedRounds)], `latestRowsByItem` and `latestUnitRow` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:544-560 (latestRowsByItem, latestUnitRow)], `getReadyItems` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:700-733 (getReadyItems)], `validateRecordOptions` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:735-765 (validateRecordOptions)], `runRunner` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:767-836 (runRunner)], `readState` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:505-532 (readState)] and the row builder [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:794-818 (runRunner record)].
3. Read the contract's record and status sections [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:92-110] and the command's next and dispatch steps [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:32-61].
4. Read study 004's identity, digest and competency-question doctrine [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:62-77] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:168] and the handover's authority reality [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/handover.md:45].
5. Confirmed the trial logs' row vocabulary: neither `run-1-verify-build/loop-state.jsonl` nor `run-2-review-rotation/loop-state.jsonl` contains a `dispatched` row or a `claim` field [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/loop-state.jsonl] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl].
6. Re-read iteration 15's W4 ledger and iteration 7's claim-row design so the W6 prices stay additive and do not reopen settled verdicts [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-015.md:52-60] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-007.md:29].

## Findings

### 1. Warn-only digest: about 13 runner lines, not 6; warn on the latest row per unit

The wave-1 estimate of "about 6 lines" counted only the digest helper. With the current code the honest warn slice is:

- `contractDigest(contract)`: a `node:crypto` require plus a SHA-256 over the canonical parsed contract (`shape`, `cap`, `items`, `repeat`), sliced to 12 hex characters. The contract is already normalized by `parseLoop`, so field order is stable and no raw-file whitespace enters the hash. **5 lines** [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:225-330 (parseLoop)] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:394-400 (checkPacket)].
- The record row gains `contract: contractDigest(contract)`. **1 line** [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:794-818 (runRunner record)].
- `getStatus` builds a last-row-per-unit map (`item` plus `area`), compares each latest row's `contract` to the current digest, and appends one clause to `reason` when any latest row is stale. **6 lines** [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-690 (getStatus)].
- Contract documentation: one paragraph naming the field and the warning. **3 to 4 lines** [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:92-98].
- Tests: one stale-row warning, one matching-row silence. **about 15 test lines.**

Total: **about 13 product lines, 3 to 4 contract lines and about 15 test lines, across three files, with no new file, command, schema or dependency.** The "latest row per unit" choice is the honest one: a superseded old row is audit history, and warning on every stale row would make the warning permanent after the first edit. The dangerous row is the one that still closes a unit under an old contract. **Rating** (UX/automation/reliability/effectiveness): M/H/H/M. **Verdict: adopt-now** (warn-only). This supersedes wave 1's 6-line figure with the record, status, doc and test cost included.

### 2. Exclude stale rows loses the cap and re-runs verified work: reject, not adopt-later

A naive exclusion is cheap: filter rows at `runRunner` after `readState` with `contractDigest`, then pass the filtered list to `getStatus`, `getReadyItems` and the record-time status — about **8 lines** plus the digest work. But the filter breaks two guarantees:

1. **The cap stops bounding the run.** `completedRounds` derives its maximum round from the rows it is given and returns 0 when no row is complete [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:575-586 (completedRounds)]. Exclude the rows produced before a `loop.md` edit and `completed` resets to 0, so `getStatus` reports `round: 1` and `capped` cannot fire for the rounds already spent [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:636-655 (getStatus)]. A one-cell edit then extends the loop's only budget. Preserving the cap requires counting stale rows' maximum round separately while denying them completion, which adds **10 to 15 lines** and a new "rounds before the edit" rule; per-unit invalidation adds more. The correct filter is the 40 to 50 lines wave 1 priced, and the naive one is a budget bypass.
2. **Every verified item re-dispatches.** `getReadyItems` keys readiness off the latest row per item [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:700-733 (getReadyItems)]; filtered rows make a verified item look unfinished. Run 1's five rows and run 2's seventeen rows are all verified, failed or repaired, with no dispatch marker [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/loop-state.jsonl] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl]. Editing one verify cell would re-run the whole table, spending the cap and the operator's time to prove work already done.

Study 004's doctrine points the same way: every result must identify the accepted version or digest it depends on, a schema change must classify affected artifacts, and "Historical evidence remains associated with the version under which it was produced" [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:77]. Identify and keep, not identify and delete. **Rating:** L/H/M/L (low UX because of the rerun, high automation, medium reliability because the cap is no longer a budget, low effectiveness). **Verdict: reject.** The cheaper alternative is the warn-only digest in finding 1 plus the already-adopted `record` verify equality, which stops an old command from being recorded under a new contract [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:24]. Wave 1's "adopt-later (exclude)" is reclassified **reject**, not deferred.

### 3. `status` cannot name an unrecorded dispatch; the cheapest working slice is a marker without a claim id, about 25 to 30 lines, adopt-later

There is no data to name. `next` returns before any write [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:784-788 (runRunner next)], `record` is the only append path [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:820-822 (runRunner record)], and `readState` reads only existing rows [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:505-532 (readState)]. A crash between `next` and `record` leaves zero bytes, so `status` has nothing to compare. Printing the last recorded row is not printing an unrecorded dispatch; it is the state the crashed dispatch did not change.

The minimum that works is a write at dispatch time. The leanest version:

- `next --claim` appends one row with `status: "dispatched"`, reusing the existing binding, round and append path. **about 12 lines** [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:480-532 (parseRunnerArgs, readState)].
- `getReadyItems` skips a unit whose latest row is `dispatched`. **about 4 lines** [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:700-733 (getReadyItems)].
- `status` prints the in-flight item and its round. **about 5 lines** [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:779-783 (runRunner status)].
- Contract and command text: **about 8 to 10 lines** [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:92-110] [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:43-61].
- Tests: **about 20 to 25 lines.**

Total: **about 25 to 30 product lines, 3 files.** Iteration 7's 40 runner lines plus 12 contract lines plus 35 test lines also bought the `record --claim` identity match [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-007.md:29]. One writer per worktree already forbids two concurrent writers, so the id match is defense-in-depth; the marker alone removes the double dispatch by making the unit not ready and makes the crash visible. Keep the match as a follow-up only if a second writer is ever allowed. **Rating:** M/M/H/L. **Verdict: adopt-later**, trigger = the first observed crash or double dispatch. Neither trial log contains a `dispatched` row or a `claim` field, so the value remains preventive, not demonstrated [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/loop-state.jsonl] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl].

### 4. Digest identity and claim identity are different; keep them separate

The digest answers "which contract produced this row"; a claim id answers "which handoff produced this row". Study 004 separates identity proposal from evidence fusion and truth admission, and states that identity confidence must never authorize a transition [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:62-69]. It also prefers stable curated identifiers over fuzzy resolution when explicit links exist [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:168]. The loop analogue: a deterministic contract digest is a content identifier, not authority, and a dispatch marker is a handoff identifier, not a lease.

This is why the digest can be warn-only while the marker remains a separate opt-in row: folding them into one field would make a contract edit look like an abandoned dispatch, and an abandoned dispatch look like a contract change. Iteration 7 already rejected reusing the digest as the dispatch identity; that decision stands [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:162-165]. **Cost:** 0 lines, a design rule for both changes. **Rating:** -/-/M/L. **Verdict: adopt as a constraint.**

### 5. Source-gap closure: study 004 and `handover.md` support the lean verdicts

Study 004 says every extraction, fusion, competency-test and serving result must identify the accepted ontology version or digest on which it depends, and that historical evidence remains associated with the version under which it was produced [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:77]. That is exactly the warn-only design: stamp the digest, keep the old rows, name the mismatch. It is not the exclusion design, which detaches old rows from the fold rather than associating them with their version.

The handover keeps the ceiling low: 036 runs dark, and "every authority claim is target-state, not enforced" [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/handover.md:45]. A dispatch row is therefore a log row an operator can read, not a claim service, lease or authority plane. This closes two of the source gaps the steering names, study 004 (cited once in wave 1) and `handover.md` (not cited at all), without reopening W8's full sweep [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:28].

## Questions Answered

- **W6: Should the contract digest warn or exclude stale rows, and is there a cheaper alternative to a claim row for double dispatch?** **Answer: warn only, at about 13 runner lines, comparing the latest row per item and area. Exclude is rejected because the naive filter resets `completedRounds` to 0, so `capped` cannot count pre-edit rounds, and `getReadyItems` re-dispatches every verified item; the cap-preserving filter is the 40 to 50 lines wave 1 priced. `status` cannot name an unrecorded dispatch because `next` writes nothing and a crash before `record` leaves no row; the cheapest working alternative is an opt-in `next --claim` dispatch marker without the `record --claim` match, about 25 to 30 product lines, adopt-later until a trial shows a crash or double dispatch.**

## Questions Remaining

- **Q10:** content settled; the strategy box remains open from the iteration 1 question-text mismatch.
- **W2 and W4:** answered by iterations 13 and 15, but their boxes remain open because those records omitted the `W2: ` and `W4: ` prefixes the reducer matches.
- **W7:** answered by iteration 12 (one runnable command per cell); its box remains open for the same prefix reason.
- **W8:** the unmined sources remain for the next iteration.

## Cost Ledger for W6

| Item | Product lines | Test and doc lines | Verdict |
|---|---|---|---|
| Warn-only digest, latest row per unit | +13 | +15 test, +4 contract | adopt-now |
| Exclude stale rows, naive | +8 | +5 test | reject: resets the cap and re-runs verified items |
| Exclude stale rows, cap-preserving | +40 to +50 | +10 to +15 | reject: same rerun cost, more code |
| Dispatch marker without claim id | +25 to +30 | +20 to +25 test, +8 to +10 contract | adopt-later |
| Claim-id match at record | +10 to +12 | +10 test | adopt-later, only if a second writer is allowed |

W4's accepted deletions save about 22 to 26 lines and W5's retry adds about 30 to 36, so wave 2 stood at roughly +6 to +14 lines [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-015.md:60]. W6's digest adds about 13, bringing the contract's net growth to roughly +19 to +27 lines. The marker remains out until a trial shows the failure.

## Ruled Out

- **`status` naming the last unrecorded dispatch with no marker.** There is no byte to name: `next` is read-only, and a crash before `record` appends nothing. The cheaper-looking alternative has zero detection power, so it is not cheaper.
- **Digest over the raw `goal.md` and `loop.md` bytes.** Whitespace, table alignment and typo fixes would churn the digest and warn on edits the runner never reads. The parsed-contract projection is stable and costs no extra parsing.
- **Warning on every stale row.** After the first edit the warning would persist forever, because superseded rows stay in the log. The latest row per unit is the row that can still close work.
- **Merging the digest and the claim id.** Already rejected in iteration 7; not retried [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:162-165].

## Dead Ends

- **Excluding stale rows from the fold.** Candidate for the reducer's "Exhausted Approaches": it resets `completedRounds`, makes `capped` unable to count pre-edit rounds, and re-dispatches every verified item after a one-cell edit. The cheaper alternative is the warn-only digest plus `record` equality. Do not retry exclusion as an adopt-later item.

## Edge Cases

- **Ambiguous input:** "status naming the last unrecorded dispatch" has two readings. The selected reading is a dispatch that left no row, which is unknowable without a dispatch write; the wider reading, status naming an in-flight item, is the marker design and is priced in finding 3.
- **Contradictory evidence:** Wave 1 priced exclusion at 40 to 50 lines, but the current code admits an 8-line naive filter. The contradiction is resolved by separating the naive filter (cheap but breaks the cap and re-runs work) from the cap-preserving filter (the 40-to-50-line estimate). The reject verdict holds for both.
- **Missing dependencies:** none; every file and line needed was available.
- **Partial success:** none; all reads and writes succeeded.
- **Question-text format contradiction:** the iteration prompt says `keyQuestions` carries no id prefix, but the strategy line includes `W6: ` and the reducer's observed ticks split on the prefix: W1, W3 and W5 were ticked when recorded with their prefixes, while W2, W4 and W7 stayed open when recorded without them. This record uses the prefixed exact strategy text so the box can tick.

## Sources Consulted

- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:505-532` (`readState`)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:544-560` (`latestRowsByItem`, `latestUnitRow`)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:575-586` (`completedRounds`)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-690` (`getStatus`)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:700-733` (`getReadyItems`)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:735-765` (`validateRecordOptions`)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:767-836` (`runRunner`)
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:92-110`
- `.skilled/commands/deep/assets/deep-loop.yaml:32-61`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:62-77`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:168`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/handover.md:45`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/loop-state.jsonl`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:28-46`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:15-27`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-007.md:29`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-015.md:52-60`

## Assessment

- New information ratio: 0.80
- Questions addressed: W6
- Questions answered: W6

Three findings are fully new (the corrected warn cost and latest-row semantics, the exclusion guarantee loss, the unrecorded-dispatch impossibility and marker price); two are partial synthesis (the identity separation and the study 004 and handover source closure). 3 + 0.5 + 0.5 = 4.0 / 5 = 0.80.

## Reflection

- **What worked and why:** Pricing at all three `getStatus` call sites (status, next, record) exposed that exclusion changes `round`, not just the done flags. Testing the "status names it" alternative for whether the data exists at all collapsed it in one step: no dispatch write means no unrecorded-dispatch fact.
- **What did not work and why:** Wave 1's 6-line digest estimate counted the helper only. The row field, status clause, contract paragraph and tests triple the change, though it remains the cheapest reliability item after equality.
- **What I would do differently:** Read `runRunner`'s call sites before pricing exclusion. The round reset at the `record` path is the decisive fact, and pricing the filter before that read would have produced a cheap and wrong number.

## Recommended Next Focus

**W8: the unmined sources.** Mine study 004's competency-question method as an evidence-bar option, plus `handover.md`, `reference/01`, `reference/03` and `007-expansive-depth-mode`, under the anti-overengineering rule. W7 (prose verify) is second if W8 leaves budget. The reducer should also reconcile the still-open W2, W4 and W7 boxes: their iterations answered the questions, but the records omitted the `W2: `, `W4: ` and `W7: ` prefixes that the reducer matches.
