# Iteration 18: Wave 2 Reconciliation and Synthesis

## Focus

Wave 2 steering is binding. The reducer directed two jobs: reconcile the three unticked strategy boxes (W2, W4, W7) by matching their exact text to the records of iterations 12, 13 and 15, then run the wave 2 synthesis pass — merge the adopt-now changes from iterations 11 to 17 into one ranked list, re-price each against the current runner, and name the smallest complete set for a single implementation packet [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:35-46].

No new question was opened. The Q10 rejection list is settled and is not re-researched [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:16].

## Actions Taken

1. Read `deep-research-config.json`, the 17-record state log, `deep-research-strategy.md`, `steering-wave-2.md` and `synthesis-wave-1.md` before choosing focus.
2. Compared the exact strategy question text of W2, W4 and W7 against the `answeredQuestions` text stored by iterations 12, 13 and 15.
3. Re-read the current runner: `parseRunnerArgs` (`loop.cjs:418-448`), `checkPacket` (`loop.cjs:370-386`), `validateRecordOptions` (`loop.cjs:735-766`), `getStatus` (`loop.cjs:623-689`) and the `next` branch of `runRunner` (`loop.cjs:784-788`), plus the contract's record and status sections.
4. Merged the adopt-now rows from iterations 11 to 17, deduped them, and re-priced each against the current 882-line runner.
5. Named the smallest complete implementation packet and the packet deferred behind it.

## Findings

1. **The three unticked boxes are a recorded-text defect, not missing research.** The strategy lines carry a `W<n>: ` prefix: `W2: How can /deep:loop draft ...` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:49], `W4: What can be deleted ...` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:51] and `W7: Given prose verify cells ...` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:54]. The stored records dropped that prefix: iteration 12 answered "Given prose verify cells ..." [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-state.jsonl:46], iteration 13 answered "How can /deep:loop draft ..." [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-state.jsonl:49] and iteration 15 answered "What can be deleted ..." [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-state.jsonl:55]. The reducer ticks only on exact text, so all three stayed open. This iteration re-emits the strategy text verbatim in `answeredQuestions`; the boxes themselves are reducer-owned and are not edited directly. The content was already answered: W7 at [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-012.md:99-101], W2 at [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-013.md:107-113] and W4 at [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-015.md:62-64].

2. **Merging and deduping iterations 11 to 17 yields 17 distinct adopt-now changes.** The merged ranked list is the table below. It supersedes the individual iteration tables where they disagree: `next` reason is still 1 runner line because `getStatus` already computes the reason string; the shape rewrite is -16, not wave 1's -14; `--diff-read` is -8 product lines, not -6; the digest is about 32 total lines, not 6; the retry is 30 to 36, not 15 to 20 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:122-132] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-017.md:20-22].

| Rank | Change | Where | Cost | Rating (UX/Auto/Rel/Eff) | Verdict | Source iteration |
|------|--------|-------|------|--------------------------|---------|-----------------|
| 1 | Fix-row verify must assert the findings gate | `loop-contract.md` + one example row | +4-6 contract, +1 example row | H/H/H/H | adopt-now | 11 |
| 2 | `verify` cell is one runnable command; prose goes in the evidence bar; escape a pipe as `\|` | `loop-contract.md` table section | +3-4 contract | H/H/M/M | adopt-now | 12 |
| 3 | Delete `--diff-read` | `parseRunnerArgs`, row writer, contract, YAML, test | -7 runner, -2 contract, 1 YAML edit, 1 test (about -8) | M/L/L/L | adopt-now | 15 |
| 4 | Replace the five-branch shape agreement with `(shape === 'rotation') === hasRepeatLine` | `checkPacket` | -16 lines | H/H/H/M | adopt-now | 15 |
| 5 | `next` prints `reason` beside `stop` | `runRunner` next branch + contract | +1 runner, +1 contract | H/H/M/L | adopt-now | 11 (wave 1 #1) |
| 6 | Trimmed equality between recorded `--verify-cmd` and the declared cell, plus "record the command `next` printed" | `validateRecordOptions`, contract | 4-6 runner, +1 contract, 2 tests | M/M/H/M | adopt-now (demoted below #1) | 12 |
| 7 | Counts rule: review reads `COUNTS p0= p1=`, fix reads `FIXED n`, never default an applicable count to zero | `deep-loop.yaml`, contract | +4-6 YAML, +2 contract | H/H/H/M | adopt-now | 13 |
| 8 | Three-question intake and prefilled skeleton in `step_draft_packet` | `deep-loop.yaml` | +5-7 YAML | H/H/M/M | adopt-now | 13 |
| 9 | Evidence bar is the row's competency question; the verify is its answer | `loop-contract.md` | 2 lines | H/L/M/M | adopt-now | 17 |
| 10 | Fake-`after` test: an edge is legal only when the downstream row consumes an upstream artifact or needs its completion | `loop-contract.md` | 2 lines | H/L/M/M | adopt-now | 17 |
| 11 | A capped rotation with open findings continues as a child loop, not a cap edit | `loop-contract.md` | 2 lines | M/M/H/M | adopt-now | 17 |
| 12 | Gate cap and no-progress requirements on the rotation shape | `parseGoal`, contract | 2-4 edits, 0 to -2 net | M/N/M/L | adopt-now scoped | 15 |
| 13 | `status` prints the open items as the resume pointer | `getStatus`, `runRunner` | 10-15 runner | H/H/M/M | adopt-now | 11 (wave 1 #7) |
| 14 | Child loop closed by `status --packet <child> --expect <stops>` | `parseRunnerArgs`, `runRunner` status branch | 12-14 runner, 3 tests | M/H/H/H | adopt-now | 11 (wave 1 #8) |
| 15 | Warn-only contract digest, latest row per unit | `record`, `getStatus`, contract | 13 runner, +4 contract, 15 tests (about 32) | M/H/H/M | adopt-now (warn only) | 16 |
| 16 | One evidence-bearing retry before `blocked` | `getStatus`, `validateRecordOptions`, contract, YAML | 30-36 product + 2 tests | H/H/H/H | adopt-now | 14 |
| 17 | Remaining contract sentences: a row is a claim; a graph is serial dependency order; nest only real convergence; the child cap is the child's ceiling | `loop-contract.md` | ~4 lines | M/L/M/M | adopt-now | 11 (wave 1 #10) |

3. **None of the 17 rows is already implemented in the current runner.** `--diff-read` is still in the allowed-flag array [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:418 (parseRunnerArgs)], still parsed as a boolean [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:430 (parseRunnerArgs)], still carried in the options [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:448 (parseRunnerArgs)] and still written into the row [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:805 (runRunner)]. The five-branch shape agreement is still present [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:370-386 (checkPacket)]. `validateRecordOptions` checks counts on rotation records and `--verify-cmd` plus exit 0, but never compares the recorded command with the declared cell [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:735-766 (validateRecordOptions)]. `next` prints `{round, ready, stop}` without `reason` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:784-788 (runRunner)], although `getStatus` already returns `reason` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:641-663 (getStatus)] and the contract says `status` prints it [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:102]. `getStatus` returns counts and stop, not the open items [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:681-689 (getStatus)]. So the costs are measured against the 882-line file, not wave 1's 864-line version.

4. **Three published cost disagreements resolve by superseding with total cost.** The digest is about 32 lines across product and tests, not 6: 13 runner + 4 contract + about 15 tests [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-016.md:30]. The retry is 30 to 36 product lines plus two tests, not 15 to 20, because it needs the `getStatus` round-scoped failed count, the `validateRecordOptions` note rule, contract text and a YAML rule [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-014.md:48]. `--diff-read` deletion is about -8 product lines because the contract field and the YAML line are part of the change [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-015.md:62]. The ranking above uses the total, tests included; the earlier figures priced only the code slice.

5. **The smallest complete implementation packet is 13 rows and roughly +12 to +14 product lines.** Adopt-now packet 1: ranks 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12 and 17. It fixes the one observed failure, closes the prose-verify loophole, makes authoring three questions plus two counts lines, and shrinks the runner by about 17 to 19 lines (the -7 diff-read, -16 shape rewrite and -1 cap gating against +1 reason and +5 equality). Contract grows by about 18 to 20 lines and the command by about 11 to 12 YAML lines. Tests: two edits. The net is about +12 to +14 product lines and three test edits, with no new file, no new field and no new dependency. Packet 2 holds ranks 13 to 16 (status open items, child `--expect`, digest, retry) at roughly +71 product lines and about 20 test lines, because each adds a new state rule; that is why they are not in the smallest shippable set [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:122-132] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-013.md:107-113] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-015.md:62-64] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:370-386] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:735-766].

6. **Deletions should land before the additions.** The accepted deletions are about -22 to -26 product lines, so the retry's +30 to +36 nets to roughly +4 to +14 instead of +30 to +36 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-015.md:62-64]. This re-confirms iteration 15 and adds no new evidence; it is carried into the packet ordering only.

7. **The automation answer is command-layer, not runner-layer.** The whole automation gain is the three-question intake, the prefilled skeleton, the two counts lines and the record-the-printed-command line: about 10 to 15 YAML lines plus 2 to 3 contract lines, zero runner lines [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-013.md:107-113]. A `loop.cjs draft`/`init` generator stays blocked at 60 to 80 lines, and `record --from-findings` stays blocked at 10 to 15 runner lines plus tests [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:145-158].

## Questions Answered

- **W2: How can /deep:loop draft the goal Loop row and loop.md from the situation and fill the findings counts from executor output, with fewer operator steps?** Three intake questions plus a prefilled skeleton in `step_draft_packet`, writing evidence bar → verify → executor/mutates, with the cap stated as a default of three; and a per-item counts rule that reads `COUNTS p0=<n> p1=<n>` for review rows and `FIXED <n>` for fix rows, never defaulting an applicable count to zero. Cost about 10-15 YAML lines plus 2-3 contract lines, zero runner lines [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-013.md:107-113].
- **W4: What can be deleted from the loop contract, runner or command without losing a stop or a guarantee, and what does each removal save?** Delete `--diff-read` (about -8 product lines), replace the 19-line shape-agreement block with the one-line repeat rule (-16), and gate the cap and no-progress requirements on the rotation shape (0 to -2 net). Keep `fixed`, `executor`, the shape word and `repaired`, each for its named guarantee. Accepted deletions total about -22 to -26 product lines with all five stops intact [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-015.md:62-64].
- **W7: Given prose verify cells in real trials, should the contract require a runnable verify, allow a marked manual verify, or skip equality for prose?** Require one runnable command per `verify` cell, move prose expectations into the evidence bar, document the pipe escape, and keep trimmed equality for every cell. Reject the manual marker and the prose exemption; the trial's prose cells were a table-escape workaround, not an authoring preference [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-012.md:99-101].

## Questions Remaining

None of the strategy's questions remain open. Q1 to Q10 and W1 to W8 are content-answered; the only remaining work is the reducer tick for W2, W4 and W7 (re-emitted this iteration) and the implementation packet, which is a separate follow-up step.

## Ruled Out

- **Treating the three unticked boxes as open research.** The records already carry answers; the failure is the missing `W<n>: ` prefix in the recorded text. Re-answering would have duplicated iterations 12, 13 and 15.
- **Editing the strategy boxes directly to reconcile them.** The strategy is reducer-owned and read-only for this agent; the safe path is re-emitting the exact text in `answeredQuestions`.
- **Re-pricing from the wave 1 tables without reading the runner.** The runner grew to 882 lines and three rows (equality, reason, open items) depend on current function bodies, so inherited prices would have been stale.
- **A fourth deletion candidate.** A fresh pass over `parseRunnerArgs`, `validateRecordOptions` and `getStatus` found no removable field beyond `--diff-read`, the shape-agreement block and the dead cap phrases; `fixed`, `executor`, the shape word and `repaired` each carry a named guarantee.

## Dead Ends

None newly confirmed. W2, W4 and W7 are content-answered and need no further research direction; their remaining work is the reducer tick and the implementation packet.

## Edge Cases

- **Ambiguous input:** "reconcile the three unticked boxes" could mean edit the boxes, re-answer the questions, or re-emit the text. Selected the narrowest in-scope interpretation: diagnose the exact-text mismatch and re-emit the strategy text in this iteration's record. Editing the strategy was deferred as reducer-owned.
- **Contradictory evidence:** three cost pairs disagree (digest 6 vs about 32; retry 15-20 vs 30-36; `--diff-read` -6 vs -8). Resolution: the later, measured, total-cost figures supersede; both sides stay cited, and the ranking uses the larger total. This is a resolved contradiction, not an open one.
- **Missing dependencies:** none. Every control file, iteration file and runner function read succeeded.
- **Partial success:** none. The merged list covers all 17 adopt-now rows produced by iterations 11 to 17.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-config.json`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-state.jsonl` (records 12, 13, 15)
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md` to `iteration-017.md`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` (`parseRunnerArgs`, `checkPacket`, `validateRecordOptions`, `getStatus`, `runRunner`)
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`
- `.skilled/commands/deep/assets/deep-loop.yaml`

## Assessment

- New information ratio: 0.81
- Questions addressed: W2, W4, W7
- Questions answered: W2, W4, W7 (exact strategy text re-emitted; content was answered in iterations 13, 15 and 12)

## Reflection

- **What worked and why:** comparing the strategy line with the stored `answeredQuestions` text found the cause in one pass. The prefix was the only difference, which turned "three open questions" into "one reporting defect" and avoided re-researching settled work.
- **What did not work and why:** the first reading assumed the boxes were open because the reducer had not refreshed. The state log shows the records themselves carried shortened text, so the reducer was correct and the record was not. The lesson is to compare recorded text before judging the reducer.
- **What I would do differently:** price every row by total cost including tests and contract text from the start. The digest's 6-line reputation came from pricing one slice; its real cost is about 32 lines, which moves it below the authoring changes in the ranking.

## Recommended Next Focus

Iteration 19 should do one bounded verification pass, not new research: re-check the three highest-risk totals in packet 1 (the -18 net runner change, the +18 to +20 contract growth and the three test edits) against the current file, then let the reducer close the run. Do not reopen Q10 or W1 to W8; their content is settled. The implementation packet is a separate follow-up step.

## SCOPE VIOLATIONS

None. No file outside the iteration file, the delta file and `research.md` was written; the runner, contract, command, trials and context repositories were read only.
