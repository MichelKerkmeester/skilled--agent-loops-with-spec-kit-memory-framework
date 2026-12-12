# Iteration 19: Bounded Verification of Packet 1 Costs

## Focus

Wave 2 steering is binding, and every W1 to W8 box is already ticked. The only open item is the closing recommendation of iteration 18: re-check the three highest-risk totals in the 13-row packet 1 against the current files — the runner shrink, the contract growth and the test work — rather than open new research [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-018.md:105-107]. This iteration measures those three totals line by line in `loop.cjs`, `loop-contract.md`, `deep-loop.yaml` and `loop.test.cjs`, and records every disagreement with iteration 18's published prices. No question was reopened; the Q10 rejection list and W1 to W8 stay settled [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:14-21].

## Actions Taken

1. Re-read the config, the 18-record state log, the strategy, `steering-wave-2.md` and iteration 18 before choosing focus.
2. Counted the current sizes: `loop.cjs` is 882 lines, `loop-contract.md` 122, `deep-loop.yaml` 74 and `loop.test.cjs` 770 [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:1] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:1] [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:1] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:1].
3. Priced rank 3 (`--diff-read` deletion) from `parseRunnerArgs` and `runRunner`, then from the contract, the YAML and the test that exercises it.
4. Priced rank 4 (shape rewrite) from `checkPacket`, rank 5 (`next` reason) from `runRunner`, rank 6 (verify equality) from `validateRecordOptions`, and rank 12 (cap gating) from `parseGoal` plus the only `cap` read in `getStatus`.
5. Re-summed packet 1's product and test deltas and checked whether any verdict or rank moves.

## Findings

1. **Rank 3's runner shrink is -7 lines, not -8, and the deletion is atomic with the YAML edit.** The flag costs one allowed-flag entry [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:418 (parseRunnerArgs)], a four-line boolean branch [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:430-433 (parseRunnerArgs)], one options field [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:448 (parseRunnerArgs)] and one row field [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:805 (runRunner)]: exactly -7. The contract references are in-place edits, not removals — the field list at [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:77] and the usage line at [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:94] stay one line each. The command's `record_command` passes `--diff-read` [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:52], so deleting the flag without that same edit makes every command-issued `record` fail as an unknown-flag usage error before a row is written. The earlier "-8 product" counted these edits as removed lines; the true product shrink is -7 with three mandatory in-place edits.

2. **Rank 4's -16 is confirmed, but the literal one-line rule silently loses a diagnostic.** `checkPacket`'s shape agreement is 17 lines [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:370-386 (checkPacket)], so replacing it with one line is -16. However, the five current branches emit five distinct messages, and the tests assert them individually [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:268-302]. A two-branch rule that keeps "rotation requires a repeat line" and "a non-rotation shape does not allow a repeat line" costs 2 to 3 lines, so the honest band is **-14 to -16**, and the test block then shrinks from five cases to two rather than being rewritten case by case. The verdict is unchanged; only the price band and the test description change.

3. **Rank 5's contract cost is 0, not +1.** `next` already computes `status` and prints one object [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:785 (runRunner)], so adding `reason: status.reason` is +1 runner line. The contract sentence already lists `round`, `ready` and `stop` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:88], so adding the word `reason` is an in-place edit with no new line. Total +1, not +2.

4. **Rank 6's equality is 3 to 4 runner lines, not 4 to 6.** A trimmed comparison plus one refusal is three lines inside `validateRecordOptions`, beside the existing verified check [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:735-766 (validateRecordOptions)]; normalizing internal whitespace adds one more. The contract sentence is +1. This makes rank 6 slightly cheaper than published, but its rank does not move because rank 5's cost also fell by one; the two are close enough that order is a tie on cost and rank 1's observed-failure fix still leads.

5. **Rank 12 is 0 net runner lines, not -1 or -2.** Gating means adding `shape === 'rotation' &&` to two existing conditions in `parseGoal` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:128-143 (parseGoal)], which adds no line. `cap` stays `null` for list and graph, and `getStatus` reads `contract.cap` only inside the rotation branch [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:652 (getStatus)], so nothing downstream breaks. Contract growth for this row is -1 to 0, not -2 to 0.

6. **Packet 1 re-measures to a stable band, and its test work is a net deletion.** Runner: -7 (rank 3) -16 (rank 4) +1 (rank 5) +3..4 (rank 6) +0 (rank 12) = **-18 to -19**. Contract: +4-6 (rank 1) +3-4 (rank 2) +0 (rank 5) +2 (rank 7) +2 (rank 9) +2 (rank 10) +2 (rank 11) -1..0 (rank 12) +4 (rank 17) = **+18 to +21**. YAML: +4-6 (rank 7) +5-7 (rank 8) = **+9 to +13**. Product total: **+9 to +15**, versus iteration 18's +12 to +14. Tests are three edit locations — the diff-read test and its row-shape helper [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:64] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:563] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:571], the shape block [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:268-302] and two new equality cases — and they **shrink** the test file by roughly 5 to 13 lines net, because the shape rewrite removes three assertions and the diff-read test loses a flag and an expectation.

7. **No verdict changes and no rank moves follow from the re-measurement.** Every correction is one or two lines inside a band that was already published; the largest is rank 4's -16 becoming -14 to -16, which does not alter its value-per-cost position. The 13-row packet 1 remains the smallest shippable set and the one observed-failure fix (rank 1) still leads [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-018.md:23-41].

## Questions Answered

No strategy question was open, and none was re-answered. This iteration verifies the cost half of W4's answer (deletion savings) for packet 1 only; the W4 box stays ticked on its iteration 15 and 18 records.

## Questions Remaining

None. Q1 to Q10 and W1 to W8 are content-answered. The only remaining step is iteration 20's closure check — confirm the reducer ticked W2, W4 and W7 after iteration 18's exact-text re-emission, and hand the packet to implementation.

## Ruled Out

- **Re-pricing all 17 rows.** Packet 2 is not in the shipping set; pricing it now would spend the iteration on numbers no current decision uses.
- **Counting in-place contract and YAML edits as removed lines.** They cost three edits but remove no line, which is why the "-8 product" figure overstated the `--diff-read` saving.
- **Keeping rank 4 as a literal one-liner at any price.** The one-line form is only honest at -16 if a single generic message is acceptable; the two-message form at -14 to -15 is the better UX for one extra line.
- **Opening a new research question from the ranking tie between ranks 5 and 6.** A one-line cost difference does not change the verdict or the order; recording it is enough.

## Dead Ends

None newly confirmed. The three disputed totals are settled with measured line counts, so later iterations should not re-derive them.

## Edge Cases

- **Ambiguous input:** "the three highest-risk totals" could mean any subset of packet 1. Selected the three named by iteration 18's own recommendation — runner net, contract growth, test edits — and left packet 2 untouched.
- **Contradictory evidence:** iteration 18 reports "-8 product" for `--diff-read` where the current file yields -7. Resolution: iteration 18 counted the two contract references and the YAML line as removed lines; they are in-place edits that remove nothing. The later, measured count supersedes, and both figures stay cited.
- **Missing dependencies:** none. Every function, contract line, YAML line and test line read succeeded.
- **Partial success:** none. All three totals were re-measured.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-config.json`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-state.jsonl`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-018.md`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` (`parseRunnerArgs`, `checkPacket`, `parseGoal`, `getStatus`, `validateRecordOptions`, `runRunner`)
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`
- `.skilled/commands/deep/assets/deep-loop.yaml`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs`

## Assessment

- New information ratio: 0.79
- Questions addressed: packet 1 cost verification (W4's deletion savings)
- Questions answered: none new

## Reflection

- **What worked and why:** measuring against the current bytes instead of the prior table caught three in-place edits that had been priced as removals. The runner is the only file in rank 3 that actually shrinks, which is why the published -8 was one line too generous.
- **What did not work and why:** iteration 18's total-cost rule counted every touched line as growth or shrink. That is right for a new sentence but wrong for a one-word edit, so it inflated both the deletion saving and rank 5's contract cost.
- **What I would do differently:** price edits as `lines removed / lines added / in-place edits`, the way rank 3 now reads. A single net-line number hides the atomic coupling between the runner flag, the YAML command string and the test expectation.

## Recommended Next Focus

Iteration 20 should be a closure pass only: confirm the reducer ticked W2, W4 and W7 after iteration 18's exact-text re-emission, state the final packet-1 price as runner -18 to -19, contract +18 to +21, YAML +9 to +13, and stop. Do not reopen Q10, W1 to W8 or any packet-2 price; implementation is a separate follow-up step.

## SCOPE VIOLATIONS

None. No file outside the iteration file, the delta file and `research.md` was written; the runner, contract, command, tests and prior iteration files were read only.
