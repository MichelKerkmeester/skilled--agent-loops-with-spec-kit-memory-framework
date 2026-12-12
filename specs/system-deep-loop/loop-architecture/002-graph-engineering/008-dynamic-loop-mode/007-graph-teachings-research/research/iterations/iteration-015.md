# Iteration 15: W4 — The Deletion Pass, Priced Against the Runner

## Focus

W4 is binding: what can be removed from the loop contract, runner or command without losing a stop or a guarantee, and what does each removal save? The steering names the candidates — the `repaired` status, `--diff-read`, the `fixed` count, the `executor` column's role, the shape word and the mandatory cap — and asks for a line price for each [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:42]. W5 has already fixed `repaired` as the kept audit row for a changed executor, so this iteration prices it for completeness but does not reopen the verdict [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-014.md:34]. The wave-1 rejection list, the shape rule, the five stop values and the Q10 rejections were not re-researched.

The selected interpretation: each candidate is priced twice — the full deletion, and the narrowest safe trim where the full deletion loses a stop. "Nothing lost" means no stop value changes and no guarantee that `getStatus`, `validateRecordOptions` or the command actually reads disappears.

## Actions Taken

1. Read the config, the state log (14 iteration records), the strategy, the wave-2 steering and iteration 14's W5 result before choosing a focus.
2. Read the runner's contract parser and state fold: `parseGoal` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:109-146], `parseLoop` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:225-330], the shape-agreement block in `checkPacket` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:366-388], and `getStatus` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-658].
3. Read the record path: `parseRunnerArgs` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:414-481], `validateRecordOptions` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:735-765], the row builder and `getReadyItems` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:715-733] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:794-818].
4. Read the contract and the command: the six-column table, the state fields, the record usage and the stop order [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:26-32] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:64-110] [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:43-61].
5. Confirmed every `--diff-read` touch point with a repository search and read the runner tests that assert the field [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:563-571].
6. Read the live trial rows again, this time for what each candidate recorded: five run-1 verified rows all carry `diff_read: true` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/loop-state.jsonl:1-5], the false verified fix row in run 2 also carries `true` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:6], and the executor switch is recorded only in the two `repaired` rows [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:11-12].

## Findings

### 1. `--diff-read` is a write-only boolean and deletes cleanly: about -8 product lines, no stop lost

The flag is parsed into `options.diffRead` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:448 (parseRunnerArgs)] and written into every row as `verify.diff_read` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:805 (runRunner)]. Nothing reads it back: `getStatus` never touches it [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-699 (getStatus)], and the `status` payload does not name it [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:102]. It is also written on rows with no verify at all, where it records `false` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:9-10], so it is not even a reliable "a diff was read" bit.

Price of full deletion: one entry in the allowed-flag array, the four-line boolean branch, the options key and the row field — 7 runner lines [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:418-448] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:805 (runRunner)]; one state-field row and one usage flag — 2 contract lines [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:77] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:94]; one YAML line edited [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:52]; one test edit [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:563-571]. Old rows keep the extra field and the fold ignores it, so no migration is needed. Lost guarantee: none mechanical. The prose constraint "read the resulting diff" survives in the command [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:49]. Verdict: **adopt-now**, upgrading wave 1's adopt-later and confirming iteration 11's estimate with the contract cost included.

### 2. The `fixed` count is the `no_progress` stop's only signal; deleting it loses a stop

`fixed` is required on every verified rotation repeat row [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:753-756 (validateRecordOptions)] and summed per completed round. `getStatus` then uses exactly three findings values: `p0 + p1 === 0` yields `done`, `fixed === 0` with open findings yields `no_progress`, and the cap yields `capped` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:644-655 (getStatus)]. Delete `fixed` and a round that leaves P0/P1 open while fixing nothing is neither `done` nor `no_progress`; it falls through to `continue` and repeats the same failing rows until the cap. That converts the loop's only "stuck" stop into wasted rounds.

Price of deletion: the counts flag and range check (~2 lines), the `--fixed` requirement (~3 lines), the row field (~1), the stop branch (~3), the contract field and record clause (~2) and the command counts rules (~2) — about -11 to -13 lines. Lost guarantee: `no_progress`. Verdict: **reject**; keep at roughly 5 runner lines. This is not the mechanical `fixed >= 1` guard W5 rejected; that guard judged a passing fix round, while this count is the round-level stuck signal the runner already owns [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-014.md:42].

### 3. The `executor` column is read by `next` and dispatched by the command; deleting it loses the handoff

Unlike `diff_read`, the executor cell is live. `parseLoop` requires it non-empty and stores it [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:263-265 (parseLoop)] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:285-292 (parseLoop)], `getReadyItems` prints it in every ready item [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:721-728 (getReadyItems)], and the command dispatches `item.executor` [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:45]. It is also the field the trial's executor switch changed, preserved across the `repaired` rows [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:11-12].

Price of deletion: the column entry, the destructure, the non-empty check, the stored field and the emitted field — about -6 runner lines — plus 3 example tables and one contract sentence [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:26-28]. Lost guarantee: `next` can no longer say who runs the item, so the command must guess or default to one executor; that removes the W2 automation handoff. Verdict: **reject**. The cell costs one word per item and is the only per-item dispatch instruction.

### 4. The shape word stays; the 19-line agreement block around it is the deletion

The full word and the `after` agreement checks are already separated in the strategy: deleting the word with the checks lets a rotation that forgot its `repeat:` line run once and report `done`, because rounds, cap and no-progress never evaluate [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:337-340]. The current agreement block spends 19 lines enforcing three shape rules, including two that block valid contracts: list forbids `after` and graph requires one [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:370-388 (checkPacket)].

Price of full word deletion: about -4 to -6 lines (the shape regex and its error, the agreement residue), with no branch savings in `getStatus` because the rotation branches can key on `contract.repeat` instead of `contract.shape` — the same number of lines. Lost guarantee: the forgotten-`repeat:` catch. Price of the wave-1 alternative: one rule, `(shape === 'rotation') === hasRepeatLine`, replaces all 19 agreement lines, net about **-16 lines** while keeping the word and the catch [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:45]. Verdict: **reject** full deletion; adopt the 19-line agreement deletion (wave 1 #4, adopt-now) as the shape-word saving.

### 5. The mandatory cap is dead for lists and graphs: gate the requirement on rotation, -0 lines but two dead phrases removed

`parseGoal` requires a cap and a no-progress exit for every shape [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:128-143 (parseGoal)]. The stop machinery uses both only inside the rotation branch: `completedRounds` returns 0 unless the shape is a rotation [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:576 (completedRounds)], and `capped` and `no_progress` are evaluated only there [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:644-655 (getStatus)]. So a list or graph contract is forced to author a cap and a no-progress exit that can never fire — the G9 hand-authoring cost and the dead input wave 1 found.

Price of the scoped change: two conditions gain `&& shape === 'rotation'` and the error text is reworded — about 2 to 4 lines edited, net **-0 to -2 lines** — plus one contract sentence [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20]. It removes two required phrases from every list and graph contract. Price of full deletion for all shapes: about -10 parse lines, but it loses `capped`, the only budget the loop has. Verdict: **adopt-now scoped** (wave 1 #5); **reject** full removal.

### 6. `repaired` deletes for about -15 lines but takes the executor-swap audit and the manual unblock with it

`repaired` requires `--old-cmd`, `--reason` and `--new-cmd` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:761-763 (validateRecordOptions)] and writes a repair object [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:812-816 (runRunner)]. The trial used exactly that shape twice to record the codex-to-DeepSeek switch [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:11-12].

Price of deletion: the status branch (~3), the repair object (~5), the state field row (~1), three contract mentions (~3) and three command lines (~3) — about -15 to -18 lines. Lost guarantees: the only in-contract record of a mid-loop executor change, and, after the retry is spent, the only audited manual unblock, because a `repaired` row lifts `blocked` by latest-row-wins [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-014.md:34]. Deleting a state file to unblock is outside the contract. Verdict: **reject** (settled by W5).

### 7. The deletion ledger: three removals save about -22 to -24 product lines and keep every stop

Accepted: `--diff-read` (-8), the shape-agreement rewrite (-16) and the cap gating (0 to -2). That is about **-22 to -26 lines**, with every stop value and every mechanical check intact. Against W5's +30 to +36 product lines for the retry, the wave-2 net growth falls to roughly +6 to +14 lines, and the deletions should land first so the retry is added to a smaller runner. Rejected: `fixed`, `executor`, the shape word and `repaired`, each because a named stop or dispatch guarantee goes with it.

| Candidate | Full deletion price | Guarantee lost | Rating UX/Automation/Reliability/Effectiveness | Verdict |
|---|---|---|---|---|
| `--diff-read` | -7 runner, -2 contract, 1 YAML edit, 1 test | none mechanical | M/L/L/L | adopt-now |
| Shape-agreement block (keep the word) | -16 lines | none; keeps the repeat cross-check | H/H/H/M | adopt-now (wave 1 #4) |
| Mandatory cap + no-progress for list/graph | 2-4 edits, -0 to -2 net | none; they never fire there | M/N/M/L | adopt-now scoped |
| `fixed` count | -11 to -13 | `no_progress` | — | reject |
| `executor` column | -6 runner + examples | dispatch handoff and retry audit | — | reject |
| Shape word (full) | -4 to -6 | forgotten-`repeat:` catch | — | reject |
| `repaired` | -15 to -18 | executor-swap audit and manual unblock | — | reject |

## Questions Answered

- **W4: What can be deleted from the loop contract, runner or command without losing a stop or a guarantee, and what does each removal save?** **Answer: delete `--diff-read` (about -8 product lines, no stop), replace the 19-line shape-agreement block with the one-line repeat rule (about -16 lines, keeping the shape word), and gate the cap and no-progress requirements on the rotation shape (0 to -2 net, two dead phrase requirements removed). Keep `fixed` because it is the `no_progress` signal, keep `executor` because `next` and the command dispatch it, keep the shape word as the forgotten-`repeat:` cross-check, and keep `repaired` as the executor-swap audit and last manual unblock. Accepted deletions total about -22 to -26 product lines while keeping all five stops.**

## Questions Remaining

- **W6:** Digest warn versus exclude stale rows, and whether `status` naming the last unrecorded dispatch is cheaper than a claim row.
- **W8:** What wave 1 missed in study 004, `handover.md`, `reference/01`, `reference/03` and `007-expansive-depth-mode`.
- **Q10:** Content is settled; the strategy box remains unticked from the iteration 1 question-text mismatch.

## Ruled Out

- **Deleting the `fixed` count.** It is the only signal that separates a stuck rotation round from a productive one; removal silently converts `no_progress` into extra rounds until the cap.
- **Deleting the `executor` column.** `getReadyItems` prints it and the command dispatches `item.executor`; removal loses the per-item handoff and the W5 executor-swap audit.
- **Deleting the `list`/`rotation`/`graph` word entirely.** A rotation whose author forgot `repeat:` would run once and could report `done`; already blocked at iteration 3.
- **Deleting the mandatory cap for every shape.** The cap is the loop's only budget; the safe deletion is the dead requirement for non-repeat shapes.
- **Deleting `repaired`.** It is the only record of a mid-loop executor change and the only audited manual unblock after a spent retry.

## Dead Ends

None new. The rejected deletions above are delta `ruled_out` rows for reducer promotion.

## Edge Cases

- **Ambiguous input:** "the shape word" could mean full removal or keeping it as the repeat cross-check. Selected the narrow reading: price full removal (rejected) and price the 19-line agreement rewrite (accepted) separately.
- **Contradictory evidence:** iteration 11 priced `--diff-read` at -6 runner lines and rated it adopt-now [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:43]; wave 1 ranked it adopt-later at -6 lines [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:119]. Resolution: the runner price is 7 lines when the options key is counted, the contract adds 2, and the direction is deletion, so iteration 11's adopt-now stands and wave 1's rank is superseded by evidence.
- **Missing dependencies:** none. All state, contract, runner, command and trial files were present and readable.
- **Partial success:** none. All six candidates were priced.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:31-45`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:113-120,45`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:33,39,43`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-014.md:34,42`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:109-146,225-330,366-388,414-481,576,623-658,721-733,735-765,794-818`
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20-32,64-110`
- `.skilled/commands/deep/assets/deep-loop.yaml:43-61`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:15,226-230,563-571`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/loop-state.jsonl:1-5`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:6,9-12`

## Assessment

- New information ratio: 0.81
- Questions addressed: W4.
- Questions answered: W4. Three findings are fully new (`fixed` as the stop signal, `executor` as a live handoff, the combined deletion ledger); four refine settled or previously priced ground (`--diff-read`, the shape rewrite, the cap gating, `repaired`).

## Reflection

- **What worked and why:** pricing each candidate by grepping its every touch point turned "decorative" and "load-bearing" into count differences. The split between a full deletion and the narrowest safe trim kept the accepted deletions from being rejected with the unsafe ones.
- **What did not work and why:** the first pass treated the shape word and its agreement block as one candidate; the strategy's prior block is specifically about deleting them together, which would remove the forgotten-`repeat:` catch. Separating the word from the 19-line block produced the largest safe deletion of the iteration.
- **What I would do differently:** read the trial rows for each candidate before the runner, because the false verified fix row with `diff_read: true` is the strongest single argument for the flag's deletion, stronger than the line count.

## Recommended Next Focus

Work **W6** next: settle the contract digest's warn-versus-exclude cost with the current `record` and `getStatus` code, then price `status` naming the last unrecorded dispatch against the claim row, and leave W8 for the final iteration. The deletion ledger here should ride with the retry change so the runner grows by roughly +6 to +14 lines instead of +30 to +36.

## SCOPE VIOLATIONS

None. No file outside the iteration, delta and `research.md` write scope was created, edited or deleted; the runner, contract, command, tests and trial folders were read only.
