# Iteration 11: Wave 2 Counter-Check — Verification Reports and Live-Trial Friction

## Focus

Wave 2 steering is binding, so this iteration works **W1** and **W3** together because both re-test wave-1 recommendations against evidence wave 1 did not read. W1 asks whether an adopt-now recommendation rests on a claim that a study verification file corrected, weakened or contradicted. W3 asks which friction actually happened in the `006-live-trials` runs and which wave-1 change would have prevented it. W2 and W4 to W8 are deferred. The Q10 rejection list is treated as settled per steering and is not re-researched [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:14-22].

The selected interpretation of "adopt-now recommendation" is the sixteen-row ranked table in the wave-1 synthesis, not every sentence in its narrative. The deferred alternatives were read but not re-ranked because they were already rejected or adopt-later [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:103-121].

## Actions Taken

1. Read the run state, config, strategy, wave-1 synthesis and wave-2 steering before choosing a focus.
2. Read all five study verification files (`002` to `006`) end to end, then read the specific study lines wave 1 leaned on: the `002` checkpoint paragraph, the `003` refusal-diagnostics block, and the `006` "Tensions Resolved" table.
3. Read the current runner functions to separate a wave-1 recommendation from a change already in the working tree: `parseGoal` (cap and exit still mandatory for every shape), `checkPacket` (list still forbids `after`, graph still requires one), `getStatus` (reason already computed for `status`, not printed by `next`), `validateRecordOptions` (no verify equality, no rotation findings requirement), and `runRunner` (records only the flags it is given).
4. Read the `006-live-trials` set without editing it: `contracts-run.md`, `run-1-verify-build/` (goal, loop, state, log) and `run-2-review-rotation/` (goal, loop, state, log). This is the first iteration in the run to use the trials as effectiveness evidence.
5. Classified the one contradiction this iteration found and recorded it rather than smoothing it over.

## Findings

### W1 — Verification counter-check

1. **No wave-1 adopt-now verdict flips.** Each verification file lists the corrections it applied, and every correction targets a study-level overclaim about its subject corpus, not a runner behavior claim that a wave-1 recommendation depends on. The five corrections are: Graphene's completeness and Decision-2 mapping [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/verification-deepseek-v4-pro.md:7], GraphARC's "decisive" admission finding [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/verification-deepseek-v4-pro.md:7], the GEM completion and convergence wording [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/verification-deepseek-v4-pro.md:7], the NOOA/036 present-tense framing [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:7], and the capstone's "concrete" artifacts [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/verification-deepseek-v4-pro.md:7]. None of the sixteen wave-1 rows cites one of those corrected claims as its load-bearing fact.

2. **The Q10 rejection list sits on the corrected record, not on the overclaims.** Wave 1 rejects the graph runtime, the authority plane, the P1-P8 schemas, event sourcing, leases, budgets and the rest [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:122-137]. Verification 005 confirms that 036 is in progress and runs dark, so "only 036 may admit" is a target-state contract, not current enforcement [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:19]. Verification 006 confirms the eight artifacts are proposed nominal schemas, not shipped code [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/verification-deepseek-v4-pro.md:36]. The `006` tension table resolves "target authority versus 036-dark reality" by keeping current and target modes separate [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/research.md:454]. The rejection list is therefore strengthened, not weakened.

3. **One wave-1 evidence claim is downgraded from "decisive" to "mundane".** Wave 1 used study 003's finding that a graph's "passed the checks" object is ordinary in-process data anything can forge [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/findings-plain-language.md:13]. The verifier calls that property mundane for an in-process library and says the "decisive" framing was unearned [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/verification-deepseek-v4-pro.md:15-16]. The heavy-platform rejection survives on the 036-dark status and the absence of a runtime, but the contract must not call forgeability decisive. Verdict unchanged; wording changes.

4. **The equality check is a consistency check, not "the only honest catch".** Wave 1 says a prose verify cell cannot be caught by a lint and "the equality check is the only honest catch" [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:93]. The live trial contradicts that at the evidence layer: the fix row declared `node --test ... exits 0 and the diff was read` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:6], the recorded command was the runnable prefix `node --test ...` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:8], and the row was still false: the unchanged suite passed while the open findings were not fixed [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:10]. Equality would have refused that recorded command because the cell carries prose, and it would then have pushed the author to delete the prose requirement instead of strengthening the gate. The equality recommendation stays adopt-now, but it is demoted below the evidence-bar rule in finding 8 and its reliability rating drops from H to M.

5. **The retry's source basis is weaker than wave 1 implied; the trial is stronger.** Wave 1 rests the retry on one author-reported blog line ("stops after the third failed verdict") [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:59]. Verification 005 warns that blog agreement is not independent replication and flags the near-perfect novelty series as executor-generated telemetry [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:33] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:38]. The trial supplies better evidence: one unit went `failed` to `repaired` to `verified`, with the repair carrying `old_cmd`, `reason` and `new_cmd` after the codex usage limit [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:10-13]. The retry verdict stands; its justification should cite the trial, not the blog.

6. **The digest claim survives the Decision-2 correction.** Verification 002 corrects the synthesis table row that said "CONTRADICTS lease sufficiency" and reattributes the contradiction to Graphene's revoked-claim guarantee [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/verification-deepseek-v4-pro.md:27]. Wave 1's digest recommendation does not use that row. It uses the checkpoint-acceptance paragraph, which requires exact reducer/upcaster/canonicalizer identity and discards the checkpoint on same-version code drift [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:145]. That paragraph was not corrected. The digest verdict stands; W6 still owns warn-versus-exclude and the true cost.

7. **`repaired` earned its place in a real run.** The two failed rows were followed by two `repaired` rows that record the executor switch from `cli-codex` to DeepSeek after the usage limit [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:11-12]. `validateRecordOptions` already requires `--old-cmd`, `--reason` and `--new-cmd` for that status [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:756-757 (validateRecordOptions)]. Deleting `repaired` in the W4 deletion pass would remove the only in-contract record of a mid-loop executor change. Keep it.

### W3 — Live-trial friction

8. **The observed failure is a verify that cannot fail on the evidence bar; that is the change to adopt first.** A fix row's gate must be able to fail when the row's evidence bar is unmet. In the trial, the fix gate was an unrelated test suite that passed while P0/P1 findings remained, so the loop recorded a false `verified` fix row [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:6] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:10]. A fix verify that asserts the round's findings file is closed (for example `tail -1 findings/<round>-<area>.md | grep -Eq '^COUNTS p0=0 p1=0$'`) would have failed. This is a contract sentence plus one worked example, roughly 4 to 6 lines and one row, with zero runner lines. It is the only wave-1 or wave-2 change that would have prevented a failure that actually happened. Rating H/H/H/H, adopt-now. W7 still owns the prose-versus-runnable choice; this finding narrows it to "the verify must gate the evidence bar".

9. **The findings counts are hand-copied from the `COUNTS` line into three flags on every row.** The review verify already asserts the last line matches `^COUNTS p0=[0-9]+ p1=[0-9]+$` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5], and the state rows carry the corresponding `p0`, `p1` and `fixed` values [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:1-2]. The runner writes `findings` only from the flags it is given [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:790-805 (runRunner)], so the numbers travel by hand: two rows per area, three areas, two rounds. The cheapest automation is for the command's fix step to read the `COUNTS` line and pass the three flags, about 3 to 5 YAML lines; a runner flag such as `record --from-findings <file>` would cost about 10 to 15 lines plus tests. Either is smaller than the hand-entry it removes. Rating H/H/M/M, adopt-now candidate; W2 owns the placement and exact shape.

10. **The list prerequisite defect is real but was not runtime-observed.** The 42-row list trial has `after: []` on every row [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/contracts-run.md:72], and the contract-run notes record that the source task's "only after T012 through T014 pass" prerequisite could not be encoded [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/contracts-run.md:12-13]. No run failed because no one attempted the edge. Wave 1's `after`-on-every-shape rule would allow it [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:108]; keep it adopt-now but rank it below the observed trust failures, and note that the runner still forbids the edge today [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:374-386 (checkPacket)].

11. **`--diff-read` is decorative and now has trial evidence for deletion.** Every verified row in run 1 records `diff_read: true` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/loop-state.jsonl:1-5], and the false verified fix row in run 2 also records `true` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:8]. The runner writes the flag [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:798-800 (runRunner)], and the state fold never reads it [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-699 (getStatus)]. A flag that is always true and never consulted adds a field and a false assurance. Deleting it saves about 6 runner lines and one row field. Rating L/L/M/L, adopt-now rather than adopt-later.

12. **The trial's stop and resume were manual and outside the loop.** The run log records "stopped 22:30:54: codex usage limit; two false verified fix rows corrected with failed rows" and "resumed 22:37:10: fixer switched to DeepSeek" [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/run-log.md:95-96]. The record is a run-log note, not a `status` read; the trial artifacts contain no `status` output, and `next` never printed a reason because `runRunner`'s next branch prints only `round`, `ready` and `stop` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:778-782 (runRunner)] while `getStatus` already computes `reason` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:639-658 (getStatus)]. Wave 1's `next`-reason and `status`-open-items rows are not refuted, but the trial gives them no effectiveness evidence: they remain code-gap fixes, not observed-failure fixes.

## Questions Answered

- **W1:** Does any wave 1 adopt-now recommendation rest on a claim that the verification files of studies 002 to 006 corrected, weakened or contradicted? **Answer: no adopt-now verdict flips.** Five claims need correction or reweighting: equality's "only honest catch" becomes a consistency check; forgeability is downgraded from decisive to mundane; the retry's blog source is replaced by the trial as primary evidence; the status/open-items row keeps only a single-blog inference; and the child-loop row keeps a residual risk because study 001 has no verification file. The Q10 rejections and the digest survive and are strengthened by the corrected 036-dark record.
- **W3:** Which friction actually happened in the 006 live trials, and which wave 1 change would have prevented it? **Answer: trust and authoring friction, not shape or stops.** Two false `verified` fix rows came from a test-suite verify that could not fail on the evidence bar; the only change that would have prevented them is a fix-row verify that asserts the findings gate, which wave 1 did not recommend. A manual stop/resume used `failed` and `repaired` rows after the codex usage limit, which validates keeping `repaired` and designing the retry around it. Findings counts were hand-copied from the `COUNTS` line on every row, and `--diff-read` was always true and never read.

## Questions Remaining

- W2: automation of the goal row, `loop.md` and the findings counts (finding 9 supplies the observed counts friction).
- W4: deletion pass (finding 7 answers the `repaired` candidate; finding 11 upgrades `--diff-read`).
- W5: exact retry design (finding 5 and the trial's `failed` to `repaired` to `verified` sequence inform it; not yet specified).
- W6: digest warn-versus-exclude and the claim-row alternative (finding 6 keeps the digest support; cost unresolved).
- W7: prose versus runnable verify (finding 8 narrows the requirement; the three-option choice is not yet settled).
- W8: unmined sources in study 004, `handover.md`, `reference/01`, `reference/03` and `007-expansive-depth-mode`.
- Q10's box is still open in the strategy because of a text-match artifact from iteration 1, not because its content is unresolved; wave 1 and steering both treat the rejection list as settled.

## Ruled Out

- **Re-litigating the Q10 rejection list.** Steering marks it settled, and the verification files confirm the corrected 036-dark basis rather than reopening it [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:16].
- **Using the blog's "third failed verdict" line as the retry design source.** It is one author-reported source; the trial's repaired-row sequence is stronger local evidence [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:33].
- **Treating the verification files as audits of `loop.cjs`.** They audit the studies; runner behavior had to be re-read directly, which is why findings 4, 8, 11 and 12 cite the runner and the trials rather than a verification file.

## Dead Ends

- **A verdict flip in study 004.** Its verification corrections concern completion, convergence and "prefer newer" wording; none touches a loop recommendation. No further counter-check value there for W1 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/verification-deepseek-v4-pro.md:19-23].
- **A prose-verify lint.** Already blocked in the strategy and confirmed here: the trial's failure was semantic (the gate tested the wrong thing), not syntactic, so a lint would not catch it. Do not retry.
- **Reading the studies again in full for W1.** Wave 1 already mined them; the verification files are the delta this question asks for.

## Edge Cases

- **Contradictory evidence:** wave 1 says equality is "the only honest catch"; the run-2 false verified row shows a runnable verify that still admitted a false claim. Resolution: both are true at different layers. Equality catches a recorded command that differs from the declared cell; it cannot catch a gate that tests the wrong evidence. The trial wins for G4, the equality row stays adopt-now at a lower rating, and the evidence-bar rule (finding 8) outranks it.
- **Ambiguous input:** none. W1 and W3 have single reasonable readings.
- **Missing dependency:** study 001 has no verification file. The child-loop recommendation rests on study 001 plus one graphene line, so it keeps a residual risk that W1 cannot discharge. Its verdict is unchanged; the risk is recorded.
- **Partial success:** none. All planned reads succeeded.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:14-46`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/synthesis-wave-1.md:59,93,103-121`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/verification-deepseek-v4-pro.md:7,27`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:145`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/verification-deepseek-v4-pro.md:7,15-16`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/findings-plain-language.md:13`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/verification-deepseek-v4-pro.md:7,19-23`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:7,19,33,38`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/verification-deepseek-v4-pro.md:7,36`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/research.md:446-454`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/contracts-run.md:12-13,72`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/loop-state.jsonl:1-5`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5-6`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:1-17`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/run-log.md:95-96`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:374-386 (checkPacket)`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-699 (getStatus)`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:753-757 (validateRecordOptions)`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:778-782,790-805 (runRunner)`

## Assessment

- New information ratio: 0.88
- Questions addressed: W1, W3
- Questions answered: W1, W3
- Findings: 12 (9 fully new, 3 partially new regroundings of wave-1 claims)

## Reflection

- **What worked and why:** pairing W1 and W3 in one iteration worked because both ask "is wave 1 true?" from opposite directions, documents and observed runs, and the trial immediately exposed the one wave-1 claim the documents alone would have kept. Reading the current runner between them was also necessary: it separated a recommendation from an already-implemented change, because `getStatus` already computes `reason` while `next` still drops it.
- **What did not work and why:** wave 1's paraphrase of the verification files was taken as sufficient until the files were read. The equality claim in particular read as a semantic catch when it is only a command-consistency catch, and the trial made the difference visible. The verification files themselves are corrective addenda, not rebuttals, so a reader who expects them to reverse study findings will over-read them.
- **What I would do differently:** read the live-trial state before the verification files next time. The observed false verified row is the strongest evidence in the packet for G4, and it should have set the counter-check order rather than appearing after the document pass.

## Recommendations (wave 2, costed)

Ratings are operator UX / automation / reliability / effectiveness. Costs are rough lines or files.

| Change | Where | Cost | Rating | Verdict |
|--------|-------|------|--------|---------|
| Fix-row verify must assert the findings gate (contract sentence plus worked example) | `loop-contract.md` and the command's example rows | +4-6 contract lines, +1 example row, 0 runner lines | H/H/H/H | adopt-now |
| Keep verify equality but describe it as command consistency, not evidence | `validateRecordOptions` | 4-6 lines + 2 tests (unchanged) | M/M/M/M | adopt-now, demoted below the gate rule |
| Read the `COUNTS` line into `--p0/--p1/--fixed` | command fix step or `record --from-findings` | 3-5 YAML lines, or 10-15 runner lines + tests | H/H/M/M | adopt-now; W2 picks the placement |
| Delete `--diff-read` | `parseRunnerArgs`, row writer | -6 lines | L/L/M/L | adopt-now, upgraded from adopt-later |
| Keep `repaired` and design the retry around `failed` to `repaired` to `verified` | `loop-contract.md`, `getStatus` | 0 lines to keep; 6-10 lines for a second-failure block | H/H/H/H | adopt-now; W5 owns the exact rule |
| `next` prints `reason` beside `stop` | `runRunner` next branch | 1 line + 1 contract sentence | H/H/M/L | adopt-now, code gap not trial-exercised |
| `status` prints the open items | `getStatus` | 10-15 lines | H/H/M/M | adopt-now, code gap not trial-exercised |
| `after` legal on every shape; one rotation-iff-repeat rule | `checkPacket` agreement block | net -14 lines | H/H/H/M | adopt-now, contract defect confirmed |
| Contract digest on rows, warn on mismatch | `record`, `getStatus` | ~6 lines (warn) | M/M/H/M | adopt-now (warn); W6 owns the cost |
| Opt-in `next --claim` with `record --claim` | `loop.cjs`, contract | ~75 lines with tests | M/M/H/L | adopt-later, no observed double dispatch |
| Child loop `status --expect <stops>` | `parseRunnerArgs`, `runRunner` | 12-14 lines + 3 tests | M/H/H/H | adopt-now; study 001 unverified residual risk |
| Optional `Within:` dispatch deadline | `parseGoal`, `getStatus` | ~8 lines | M/M/M/L | reject for now: the observed interruption was a provider usage limit, not elapsed time; the executor timeout is the cheaper control |

## Recommended Next Focus

Settle **W7** first, because finding 8 is the only observed-failure fix: read study 004's competency-question method and study 005's evaluation layers, then choose between a runnable verify that gates the evidence bar, a marked manual verify, and prose-with-skipped-equality using the run-2 false-verified row as the test case. Then work **W2** for the `COUNTS` automation in finding 9. W4's deletion pass should start from findings 7 and 11 rather than re-deriving them.

## SCOPE VIOLATIONS

None. No file outside the iteration, delta and `research.md` write scope was created, edited or deleted; the trial folder was read only.
