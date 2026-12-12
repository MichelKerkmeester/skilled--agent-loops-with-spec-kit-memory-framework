# Iteration 12: W7 — Equality Versus Prose Verify

## Focus

Wave 2 steering is binding and the reducer named **W7** first, because iteration 11 found the only observed-failure fix in the run: a verify that cannot fail on its evidence bar. W7 asks: given the prose verify cells in the `006-live-trials` runs, should the contract require a runnable verify, allow a marked manual verify, or keep prose and skip equality for it? This iteration reads study 004's competency-question method and study 005's three evaluation layers, then chooses the option with the best operator UX at the lowest cost [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:45].

The selected interpretation of "prose verify cell" is a `verify` cell that states an expectation in words rather than one command, as both cells do in the run-2 trial [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5-6]. A multi-command line joined by `&&` counts as one command and is not the question here. W2, W4, W5, W6 and W8 are deferred; the Q10 rejection list stays settled.

## Actions Taken

1. Read the run config, state, strategy, wave-1 synthesis, wave-2 steering and the previous iteration before choosing a focus.
2. Read study 004's competency-question finding and its research statement, and study 005's P5 three-layer evaluation section.
3. Read the current `loop.cjs` record path (`validateRecordOptions`, `runRunner`), the `splitMarkdownRow` cell parser, `parseRunnerArgs`, and the contract's table and record sections.
4. Read the run-2 trial `loop.md` and all seventeen state rows without editing them, to compare each declared verify cell with the command actually recorded.
5. Classified the one contradiction this iteration found and recorded it rather than smoothing it over.

## Findings

1. **The trial's prose verify cells are partly a table-syntax workaround, not an authoring preference.** The review cell says `tail -1 findings/<round>-<area>.md matches ^COUNTS p0=[0-9]+ p1=[0-9]+$` and the fix cell says `node --test ... exits 0 and the diff was read` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5-6]. The commands actually recorded are the pipe form `tail -1 ... | grep -Eq '^COUNTS ...'` and the bare `node --test ...` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:1-2]. A literal `|` splits a markdown table cell, which is why the review cell was written in words. The runner already unescapes `\|` back to `|` in a cell [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:55-58 (splitMarkdownRow)], but the contract never documents the escape and only requires the cell to contain text [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:26-28]. So one contract line plus a runnable-cell rule lets the declaration and the record be the same string; no new parser is needed.

2. **Study 004's competency-question method makes the verify the executable form of the evidence bar, not a second prose column.** GEM's doctrine is that ten to twenty real questions are simultaneously the specification and the test suite, and the minimal schema is derived from the questions that must be answered [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/findings-plain-language.md:38] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:73]. Applied to a loop row: the evidence bar is the row's competency question ("what must be true to close it?") and the verify is the test that answers it. A prose verify is a specification with no test. The trial shows the exact split GEM warns against: the fix cell put "and the diff was read" in the verify column while the command tested an unrelated suite, so the declared test did not answer the declared question [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:6].

3. **Study 005 separates return admission from evidence acceptance, and record equality lives only in the first layer.** Layer A checks schema, route, artifact existence, digest and append discipline; layer B checks citation resolution, claim/source agreement, honest coverage and contradiction retention; layer C is the authority decision [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/research.md:99-108]. Record equality is layer A: it proves the recorded command is the declared one, not that the command answers the evidence bar. A `manual` marker would let layer A pass while layer B has no evaluator at all. Study 005 prohibits a generic `validated` boolean and requires scoped names such as `shapeValid` and `evidenceAccepted` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/research.md:116]. A scoped `manual` flag is legal vocabulary, but it records an acceptance nothing checked; it buys a label, not a gate.

4. **Requiring one runnable command costs three to four contract lines and zero runner lines, and turns `next` into a copyable dispatch.** `next` already returns each ready item's `verify` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:88], `parseRunnerArgs` already accepts `--verify-cmd` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:414-448 (parseRunnerArgs)], and `splitMarkdownRow` already unescapes `\|` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:55-58 (splitMarkdownRow)]. The workflow becomes: write one command in the cell, `next` prints it exactly, run it, record the same string, equality passes. That is fewer hand translations than today and gives the executor a verbatim command, which also serves W2's automation question.

5. **Runnability fixes the form, not the content; it does not prevent the observed false `verified` row.** The fix row's `node --test ...` was runnable and exited 0 while the round's P1 findings were still open, so the row was recorded `verified` and corrected with `failed` rows later [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:7-10]. Iteration 11's bar-matching rule — the fix verify must assert the round's findings gate — is the content fix [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:37]. W7 settles the form; finding 8 of iteration 11 settles the content. Both are needed, and W7's effectiveness rating is M, not H.

6. **A marked manual verify is rejected on cost and on layer honesty.** There is no observed manual gate: both trial cells had a mechanical check available (the pipe command and the test command), and their prose duplicated or exceeded the evidence bar [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5-6]. A marker would cost roughly 20 to 28 lines: about 4 to 6 in `parseLoop` for detection, 4 to 6 in `validateRecordOptions` for the manual path, 3 to 5 in `getStatus` to report manual rows, 3 contract lines and 6 to 8 test lines. It would also add a vocabulary item for a self-report, which is exactly what the verify-required closure exists to avoid. [INFERENCE: based on study 004's spec/test unity and study 005's layer split] The cheaper alternative is the evidence bar, which is already descriptive, plus the nearest mechanical proxy; if no proxy exists, the item is not a loop item.

7. **Skipping equality for prose is rejected as unimplementable.** There is no mechanical prose test that is not the keyword or sentence-shape lint already blocked in the strategy [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:176-179]. If equality is skipped for prose, it can only check cells that are already commands, so it loses its target exactly where the trial shows drift: a prose cell declared, a pipe command recorded [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:1]. Under the runnable-cell rule there is no prose cell left to exempt.

8. **Equality's rating returns to M/M/H/M once the cell is runnable.** Iteration 11 demoted equality to M/M/M/M because it would have refused the trial's prose cell [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:27] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:123]. That refusal is an artifact of a form W7 now forbids. With the runnable-cell rule, a correctly authored row's recorded command equals its cell, so equality's reliability contribution returns; its meaning stays "command consistency", not "evidence", per iteration 11.

## Questions Answered

- **W7:** Given prose verify cells in real trials, should the contract require a runnable verify, allow a marked manual verify, or skip equality for prose? **Answer: require one runnable command in the `verify` cell, document the `\|` escape, and move prose expectations to the evidence bar.** Keep trimmed equality (it becomes a meaningful command-consistency check). Reject the manual marker (20 to 28 lines for an unchecked self-report with no observed need) and reject the prose exemption (unimplementable without the blocked lint). Runnability does not replace the bar-matching gate rule; it removes the prose loophole around it.

## Questions Remaining

- **W2:** Draft the goal `Loop:` row, `loop.md` and the findings counts from the situation and executor output with fewer operator steps. The blocked `draft`/`init` generator must not be re-proposed [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:136-139]; the answer lives in `deep-loop.yaml` and the command's fix step.
- **W4:** Deletion pass, starting from `--diff-read` (iteration 11 finding 11) and `repaired` (finding 7).
- **W5:** Exact one-retry design and its true line cost.
- **W6:** Digest warn-versus-exclude, and the cheaper double-dispatch alternative.
- **W8:** Unmined sources in study 004, `handover.md`, `reference/01`, `reference/03` and `007-expansive-depth-mode`.
- **Q10:** Content is settled; the strategy box remains open because of a question-text mismatch artifact from iteration 1, not because the rejection list is unresolved.

## Ruled Out

- **A marked manual verify (`manual:` cell marker or record flag).** 20 to 28 lines across parser, record, status, contract and tests, plus a new vocabulary item, for an unchecked self-report that no trial needed. The cheaper alternative is the descriptive evidence bar plus a mechanical proxy.
- **Skipping equality for prose cells.** It cannot distinguish prose from a command without the blocked lint, and it disables the check on the very cells where the trial shows declaration/record drift.
- **Treating the trial's prose verify as an authoring preference.** The review cell was written in words because a literal pipe splits the table; the parser already supports `\|`, so the problem is an undocumented escape plus an unstated cell rule.

## Dead Ends

- **A prose-verify lint.** Reconfirmed blocked: the run-2 failure was semantic (the gate tested the wrong thing), and a shape lint would false-reject legitimate commands [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:176-179].
- **Executing the declared verify at check or record time to prove runnability.** It would make the runner the executor and break the never-spawns contract; equality plus the operator's own run is the cheaper path [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:291-294].

## Edge Cases

- **Contradictory evidence:** Wave 1 called equality "the only honest catch" [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:93]; iteration 11 showed a runnable verify that admitted a false row [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:27]. Resolution: they describe different layers. Equality is layer A command consistency; "the gate must fail on the bar" is layer B. Both claims survive with scoped names; neither is "the only catch".
- **Ambiguous input:** "prose verify" could include a multi-command chain. Selected reading: one command line, `&&` allowed, is runnable; multiple expectations written as sentences are prose. Deferred: whether a worked example should show an `&&` chain.
- **Missing dependency:** none. All reads succeeded.
- **Partial success:** none.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:33,45`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:93,107`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-011.md:27,37,123`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:136-139,176-179,291-294`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/findings-plain-language.md:38`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:73`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/research.md:99-116`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5-6`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:1-2,7-10`
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:26-28,88,94-96`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:55-58 (splitMarkdownRow), 414-448 (parseRunnerArgs), 735-764 (validateRecordOptions), 790-811 (runRunner)`

## Assessment

- New information ratio: 0.88 (8 findings: 6 fully new, 2 partially new)
- Questions addressed: W7
- Questions answered: W7
- Findings: 8

## Reflection

- **What worked and why:** comparing the declared cell with the recorded command line by line exposed the table-escape artifact in one pass. Without that comparison, the prose cells look like an authoring preference and the obvious answer is a manual marker. Reading study 004 and study 005 after the trial gave the decisive frame: the bar is the competency question, the verify is its test, and equality is only return admission.
- **What did not work and why:** the first reading treated "prose verify" as one problem. It is three: a markdown escaping problem, a cell-grammar problem and a layer-conflation problem. Separating them is what moves the verdict from "add a marker" to "require one command and document the escape".
- **What I would do differently:** read `splitMarkdownRow` before judging the trial's prose cells. The parser's escape support was the fact that changed the cost from a grammar change to one contract line.

## Recommendations (wave 2, costed)

Ratings are operator UX / automation / reliability / effectiveness. Costs are rough lines or files.

| Change | Where | Cost | Rating | Verdict |
|--------|-------|------|--------|---------|
| `verify` cell is one runnable command; prose expectations go in the evidence bar; escape a pipe as `\|` | `loop-contract.md` table section | +3-4 contract lines, 0 runner lines, 0 tests | H/H/M/M | adopt-now |
| `record --verify-cmd` is the command `next` printed for the item | `loop-contract.md` record section | +1 contract line | H/M/M/M | adopt-now |
| Trimmed equality between the recorded command and the verify cell | `validateRecordOptions` | 4-6 lines + 2 tests | M/M/H/M | adopt-now; rating restored by the runnable-cell rule |
| Marked manual verify (`manual:` marker, record flag, status line) | `parseLoop`, `validateRecordOptions`, `getStatus` | 20-28 lines + tests + vocabulary | L/L/L/L | reject |
| Skip equality for prose cells | n/a | 0 lines but unimplementable without the blocked lint | L/L/L/L | reject |

## Recommended Next Focus

Work **W2** next, using iteration 11 finding 9's observed `COUNTS` friction and finding 4's copyable `next` output as the anchor. Read the command's `deep-loop.yaml` packet-draft and fix steps, `context/graph-engineering-master/WORKFLOWS.md`, the agent-swarms templates and `reference/03-graph-primitives-and-snippets.md`. The deliverable is the exact YAML or command change that reads the `COUNTS` line into `--p0/--p1/--fixed`, not a runner generator. Then specify M5's retry around the trial's `failed` to `repaired` to `verified` sequence.

## SCOPE VIOLATIONS

None. No file outside the iteration, delta and `research.md` write scope was created, edited or deleted; the trial folder and the context repositories were read only.
