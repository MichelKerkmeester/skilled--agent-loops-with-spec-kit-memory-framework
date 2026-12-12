# Iteration 14: W5 — The One Evidence-Bearing Retry, Specified and Re-Costed

## Focus

W5 is binding: specify the one retry exactly — which row shape marks the first failure, what counts as new evidence, how it interacts with `repaired` and with rotation rounds, and the true line cost after reading `getStatus` and `validateRecordOptions` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:43].

The strategy names 6 to 10 lines for a second-failure block [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/research.md:189]; wave 1 names 15 to 20 lines for the retry [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:113]. Steering asks which is true and notes the retry has "no status design" [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:31]. Answering that is the iteration. The wave-1 rejection list, the shape rule, the five stop values and the Q10 rejections stay settled and were not re-researched.

## Actions Taken

1. Read the config, the state log (13 iteration records), the strategy, the wave-2 steering, and iterations 11 to 13's retry, trust and counts findings before choosing a focus.
2. Read the runner's state machinery end to end: `latestRowsByItem`, `latestUnitRow`, `isRepeatUnitDone`, `isRoundComplete`, `completedRounds`, `countValue`, `roundFindings`, `isNonRepeatDone`, `getStatus`, `dependencyIsDone`, `getReadyItems`, `validateRecordOptions` and the record row builder [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:544-818].
3. Read the contract's row schema, record requirements and stop order [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:76-110].
4. Read the command's dispatch and record step, including the counts and status rules [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:44-61].
5. Read the run-2 trial's `goal.md`, `loop.md` and all 17 state rows without editing them, and numbered the two rows that decide this question: the `fixed: 0` verified row (line 6) and the `failed` to `repaired` to `verified` sequence (lines 9 to 13) [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:6-13].
6. Priced two designs against the actual functions — the manual-repair variant (block on first failure, one hand-written `repaired` row, block again) and the automatic variant (first failure continues, second blocks) — and rejected the mechanical counts guard.

## Findings

### The mechanism today

1. **The contract already allows a retry, but it is unbounded, not absent.** `repaired` needs only `--old-cmd`, `--reason` and `--new-cmd` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:761-763 (validateRecordOptions)]. Once a `repaired` row is appended, `latestUnitRow` returns it and the `failedItem` scan no longer matches, so `blocked` falls away [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:626-635 (getStatus)] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:641-643 (getStatus)]. Nothing counts how many times that happened, so `failed` then `repaired` can repeat without limit. The missing piece is a first-failure rule plus a count, not a new row shape. This is partially new: iteration 11 established that the trial's sequence worked, not that the loop permits it forever.

2. **The retry needs no dispatch change; only `getStatus` decides it.** `getReadyItems` returns any unit whose latest status is not `verified` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:713-714 (getReadyItems)], and `next` returns an empty list only because it gates on `stop` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:701 (getReadyItems)]. So if `getStatus` returns `continue` after a first failure, the same unit is ready again in the same round with the same dependencies already satisfied. The whole automatic retry is a branch in `getStatus`; no new subcommand, flag or row status is needed.

3. **The failure count must be scoped to the round in progress.** Rotation rows carry the round being worked, and a failed row keeps the round incomplete, so the retry lands in the same round [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:575-586 (completedRounds)] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:636-637 (getStatus)]. A run-scoped count would block round two's fresh attempt on a round-one failure. A single `row.round === status.round` filter serves both shapes because a non-rotation row is always round one. The order inside `getStatus` must change: `completed` and `round` are computed after the failed scan today, so they must move above it.

### The row shape and the evidence

4. **The first failure is a `failed` row with a mandatory `--note`, and the gate evidence rides the existing `verify` object.** `failed` currently requires nothing [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:753-763 (validateRecordOptions)], and the record builder already writes `verify.cmd`, `verify.exit` and a note, with `null` for what the caller omitted [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:802-806 (runRunner)]. The trial's failed rows carry `verify` null because the executor never ran [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:9-10], so requiring a gate on every failure would refuse the observed case. Requiring `--note` instead is satisfiable in both cases and is the source-backed evidence rule: a retry without new evidence hides the failure longer [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:59].

5. **Equality is what keeps the retry honest.** `record` refuses a `--verify-cmd` that differs from the declared verify (Q6, settled), so a retry cannot move the goalposts; if the gate itself was wrong, the declared cell in `loop.md` must change, which is W6's digest territory, not the retry's [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:20]. The retry can therefore change only the executor or the attempt, and both are already recordable.

6. **`repaired` is the optional evidence row for a changed executor, and it must not reset the count.** When the retry swaps the executor — the trial's exact case, codex hit its usage limit and DeepSeek replaced it [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:11-13] — the `repaired` row is the audit and stays as specified. A retry that only reruns a flaky gate records `failed` with a note and no repair row, because `--old-cmd` and `--new-cmd` would be a fiction. After the retry is spent, a further `repaired` row still unblocks through latest-row-wins; the contract should name that as a manual override whose `reason` is the audit, never a second automatic attempt.

### The true cost

7. **The true cost of the automatic retry is 14 to 18 runner lines, and 6 to 10 was the price of the manual variant.** The manual variant keeps `blocked` on the first failure and only refuses a second automatic attempt; it saves the failure-count pass and the reason branch, and it still costs the operator one hand-written `repaired` row per failure — no automation gain. The automatic variant adds a `failedCount(rows, item, area, round)` helper (about 5 lines), moves `completed` and `round` above the failed scan (2 lines moved, no net growth), replaces the single `failedItem` find with a block that names a twice-failed unit for `blocked` and a once-failed unit for `continue` (about 8 to 10 lines), a `continue` reason (2 to 3 lines), the mandatory `--note` (3 lines) and the `reason` on `next`'s payload (1 line, riding wave 1's settled Q9 change) [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:626-643 (getStatus)] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:786 (runRunner)]. Contract: about 8 to 10 lines for the retry paragraph, the `failed` note requirement and the rewritten stop item [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:94-110]. Command: about 6 to 8 YAML lines [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:51-59]. Tests: two cases, about 25 lines. Zero new files, zero new fields, zero new status values.

### What must not be built

8. **A mechanical `fixed >= 1` guard on fix rows is rejected.** The trial's own evidence bar says "every P0 and P1 in the round's findings file is fixed or rejected with a reason" [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:6], so a fix round that rejects every finding with reasons legitimately reports `fixed: 0`. The runner cannot read the rejection reasons, so the guard would false-reject a correct round — the same Goodhart shape that ruled out the evidence-bar lint. The trial's row 6, a `verified` fix row with `fixed: 0` beside a review row reporting P0 1 and P1 3 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:5-6], is fixed at the command layer instead: the workflow records `failed` when the fix report fixes none of the open findings and records no rejection reason for them, and the one retry then applies. Cost: about 3 YAML lines, zero runner lines.

9. **A sixth status value is rejected.** A second `failed` row on the same unit in the same round carries the whole signal; a new value would touch `validateRecordOptions`, the row schema, `getStatus`, the contract and the command for a state the count already encodes, and wave 1 already settled the five stop values [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:76] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:106].

### The recommendation

10. **Adopt-now, and it is the same adopt-now wave 1 ranked ninth — now specified and re-priced.** The design is: `failed` (note mandatory, gate evidence when a gate ran) is failure one; `getStatus` returns `continue` with reason `retry available for <id>`; the unit is redispatchable once in the same round; a second `failed` in that round returns `blocked`; `repaired` records a changed executor and does not reset the count; `verified` closes. Cost 30 to 36 product lines across three files, zero new files. Rating: operator UX High (a failure no longer needs a hand-written repair row before the loop moves), automation High (the loop retries itself), reliability High (bounded at two automatic attempts per unit per round, no wedge, manual override still auditable), effectiveness Medium (it rescues environmental failures such as the trial's usage limit; a semantic gate failure repeats and correctly blocks). Verdict: **adopt-now**.

## Questions Answered

- **W5: What is the exact design and true line cost of one evidence-bearing retry before blocked?** **Answer: the retry is a `getStatus` count, not a new row or status. A `failed` row with a mandatory `--note` and its real gate evidence marks failure one; `getStatus` returns `continue` and the unit stays ready in the same round; a second `failed` in that round returns `blocked` with a reason naming the unit; `repaired` is the optional audit row for a changed executor and does not reset the count; equality forbids changing the verify. The count is round-scoped. True cost is 14 to 18 runner lines, 8 to 10 contract lines, 6 to 8 YAML lines and two tests — 30 to 36 product lines, not 6 to 10, which was the manual-repair variant with no automation gain. A mechanical `fixed >= 1` guard and a sixth status value are rejected.**

## Questions Remaining

- **W4:** Deletion pass. Start from `--diff-read` (iteration 11 finding 11) and the `executor` column's role; W5 keeps `repaired`.
- **W6:** Digest warn versus exclude stale rows, and the cheaper double-dispatch alternative.
- **W8:** Unmined sources in study 004, `handover.md`, `reference/01`, `reference/03` and `007-expansive-depth-mode`.
- **Q10:** Content is settled; the strategy box remains unticked from the iteration 1 question-text mismatch.

## Ruled Out

- **A mechanical `fixed >= 1` guard on verified fix rows.** The trial's evidence bar permits rejection-only passes and the runner cannot read rejection reasons; the command layer makes the judgement instead.
- **A sixth `retry` status value.** The second `failed` row already encodes the state and the vocabulary cost buys nothing.
- **Requiring a `repaired` row before every retry.** A flaky or environmental failure would have to state a command change that did not happen; the note is the honest evidence and the repair row is preserved for real executor changes.
- **A run-scoped failure count.** It blocks round two's fresh attempt on a round-one failure; the round filter is one parameter on the helper.
- **Keeping `blocked` on the first failure and only refusing a second retry (the 6 to 10 line variant).** It preserves the manual repair step per failure and therefore delivers none of the automation the operator asked for.

## Dead Ends

None new this iteration. The three rejected shapes above are delta `ruled_out` rows for reducer promotion.

## Edge Cases

- **Ambiguous input:** none. W5 names its own scope; the selected interpretation is "automatic retry with a bounded count" because the operator priority is fewer steps.
- **Contradictory evidence:** the reducer's focus frames a fix row reporting `FIXED 0` as the case the retry must cover, while the trial's evidence bar makes `fixed: 0` legitimate when every finding is rejected with a reason [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:6]. Resolution: the runner stays keyed on `failed`; the FIXED-0 judgement moves to the command layer where the fix report is readable. Unresolved remainder: whether the workflow can reliably read rejection reasons from free-text reports — W7's runnable fix-row verify is the mechanical backstop.
- **Missing dependencies:** none. All state files were present and readable.
- **Partial success:** none. All five planned source groups were read.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:31-43`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:59,113`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/research.md:189`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:29,33,49-50,126`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:544-818`
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:76-110`
- `.skilled/commands/deep/assets/deep-loop.yaml:44-61`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/goal.md`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5-6`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:5-13`

## Assessment

- New information ratio: 0.83
- Questions addressed: W5.
- Questions answered: W5. Six findings are new; findings 1, 5 and 9 apply or re-confirm settled facts (the unbounded repair cycle, equality, the five stop values).

## Reflection

- **What worked and why:** reading the exact functions before pricing turned the cost question into a code question. `getReadyItems` already re-exposes a failed unit, and `latestUnitRow` already lets `repaired` unblock, so the automatic retry collapsed to a count in `getStatus` — the price difference from the manual variant is legible instead of guessed.
- **What did not work and why:** the first instinct was to make `failed` require a gate (`--verify-cmd` and a nonzero exit), which the trial's own rows refuse: the executor never ran, so there was nothing to record. Requiring a note instead fits both the ran-and-failed and never-ran cases.
- **What I would do differently:** read the trial's row numbers before reading the runner, not after, because the `fixed: 0` row decided the counts question and the `failed` rows' null `verify` decided the evidence question.

## Recommended Next Focus

Work **W4** next: the deletion pass. W5 has now fixed `repaired` as the kept audit row, so W4 can price the other candidates without re-litigating it: `--diff-read` (always true, never read in the trial), the `executor` column's role, the `fixed` count, the shape word and the mandatory cap. Price each removal in lines and name the stop or guarantee it would lose.
