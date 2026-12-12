---
title: "Final-Pass Brief"
description: "What the final synthesis agent should trust, re-check and resolve before writing the final research.md and ranking."
trigger_phrases:
  - "final pass brief"
importance_tier: normal
contextType: research
---

# Final-Pass Brief

You are writing the final synthesis over `research/synthesis-initial-final.md`, which integrates both waves. The draft ranking is in `../implementation-summary.md`. The goal's criterion for your output: `research/research.md` cites a path and line from each of the six graph-engineering studies and from the context repositories.

## 1. Where the evidence is strongest

- **Rank 1, the fix-row verify gate.** Backed by an observed failure, not a source argument. In `006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl`, lines 6 and 8 are `verified` fix rows with `FIXED 0`, and line 10 is the correction that names the driver error. The fix verify at `loop.md` line 6 is the runner's unit-test suite, which cannot fail on the evidence bar. The orchestrator read all three lines.
- **The silent-zero counts default.** `.skilled/commands/deep/assets/deep-loop.yaml` line 51 says "Use 0 for each count that is absent", and `roundFindings` in `loop.cjs` counts a missing `findings` object as zero, so a rotation without counts stops `done` after round one. Both read directly.
- **The deletions.** `--diff-read` is written and never read; the five shape-agreement branches are unused by readiness. Iterations 15 and 19 re-measured them.
- **The rejection list.** Rests on the program's own statement that P1-P8 are unimplemented (`context-index.md` line 42) and on iteration 11's pass over the verification files, which flipped no verdict.

## 2. Where it is weakest

- **Child loops (rank 12).** Study 001 has no verification file, and no trial has run a child loop or `status --expect`.
- **Retry (rank 13).** Its source support is one blog post; the trial's `failed`, `repaired`, `verified` sequence is the stronger evidence. The 30 to 36 line cost is an estimate.
- **Contract digest (rank 14).** No trial has edited `loop.md` mid-run, so the warn-only digest prevents a failure that has not yet been seen.
- **Every `loop.cjs` cost.** The file changed from 864 to 877 lines during the run because a trial fixer edits it. Re-measure against the version the build starts from.
- **Study 004** is cited mainly through `findings-plain-language.md`; its full `research.md` was read by iteration 17 only.

## 3. Citations not verified or found wrong

The orchestrator read 22 citations. Corrected in the syntheses:

- `context/agent-swarms/src/lib/swarmGraph.ts:48` is a comment; the iteration constants are at lines 50 and 51.
- `003-graph-arch/research/research.md:89` is about approval mechanisms; the fan-out instance-identity claim is at line 219.
- The eval-engineering blog line 131 was paraphrased wrongly in wave 1 and reworded.

Not verified by the orchestrator, and worth a second reader:

- Every `loop.cjs:<line>` citation in the iteration files (drift, see above).
- Iteration 16's claim that excluding stale rows resets `completedRounds` to zero and re-dispatches verified items. It follows from the code reading but was not run.
- Iteration 19 and 20's re-measured packet-1 envelope (runner -16 to -19, contract +20 to +24, YAML +9 to +13).
- Context-repository citations in iterations 1 and 2 use a `context-repo:` prefix or file names with colons and spaces. `validate.sh`'s `SOURCE_TAGS` rule reports them as unresolved, because the context repositories are gitignored. The rule is warning-only.

## 4. Open tensions between recommendations

- **Equality versus derivation.** Rank 9 compares the recorded command with the declared cell; rank 17 (adopt-later) derives it. Doing both is wasted work. Decide which one the build takes.
- **Runnable verify versus manual work.** Rank 7 requires one runnable command per row. Some loop items are inherently manual (an operator approval in the bots 005-011 list). The waves rejected a manual marker on cost; confirm that such items should simply use a command that checks the recorded artifact.
- **Retry versus `repaired`.** The retry counts `failed` rows in a round and does not reset on `repaired`. A legitimate executor swap after one failure then leaves only one attempt. Check whether that is the intended bound.
- **Cap gating versus the goal lint.** Rank 6 makes the cap optional for lists and graphs. The `sk-create-goal` lint was widened to require a `Loop:` row with a cap. Confirm the lint accepts a capless list row.

## 5. Run defects to report, not fix

- **Closeout refusal.** `synthesis-closeout.cjs` refused the wave 2 close with `count_only_state_findings_not_reconstructed`. Iterations 15 and 17 wrote findings as `### N.` subheadings, which `reduce-state.cjs` does not parse. The config is left `initialized`. This is a reducer and leaf-format gap in the deep-research tool.
- **Reducer tick mismatch.** Q10 stayed unticked after wave 1 because its record text did not match exactly; iteration 18 re-recorded the texts and iteration 20 confirmed all 18 ticks.
- **Out-of-scope metadata refresh.** The wave 1 continuity save refreshed `graph-metadata.json` in the 008 and 002-graph-engineering parents (child list and `last_active_*` fields).
- **Containment copies.** `research/containment/quarantine/` holds copies of files that other sessions changed during dispatches (run-2 findings, `008-teachings-build/`). The originals were left untouched.
