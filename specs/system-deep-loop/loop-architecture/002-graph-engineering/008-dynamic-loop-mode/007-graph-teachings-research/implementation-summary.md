---
title: "Implementation Summary"
description: "Final ranking of small /deep:loop improvements from a 20-iteration two-wave research run over the graph-engineering studies, context repositories and live trials. Five adopt-now items, nine adopt-later, fourteen rejected."
trigger_phrases:
  - "graph teachings research implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research"
    last_updated_at: "2026-12-10T23:48:00Z"
    last_updated_by: "final-pass"
    recent_action: "Wrote the final synthesis and the final ranking"
    next_safe_action: "Build the five adopt-now items in 008-teachings-build, in the build-sheet order"
    packet_purpose: "Purpose: Find the teachings in past graph-engineering research and its source repositories that improve the loop's operator experience, automation, reliability and effectiveness through small changes, and reject the heavy ones with a cheaper alternative."
    blockers: []
    key_files:
      - "research/research.md"
      - "research/final-pass-brief.md"
      - "implementation-summary.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-007-graph-teachings-research"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 007-graph-teachings-research |
| **Completed** | 2026-12-11, final pass over the research run that ended 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

You now have a final, costed ranking of changes to the `/deep:loop` mode. Five are adopt-now, and together they make the mode smaller: about 20 runner lines go and about 10 lines of contract and command text arrive. Each one prevents a failure that happened in a real loop in `006-live-trials`. The first fixes the worst of them: two `fix` rows closed as `verified` on a test suite that could not fail while the findings stayed open.

### Phase 7: graph-teachings-research

The final pass re-read the cited lines, re-measured every cost against the current `loop.cjs` (882 lines) and applied the parent decision D6: a change that prevents no failure seen in a real loop is rejected or held for later. The full reasoning is in `research/research.md`.

### Adopt-now build sheet

Build these in order, one worker at a time, because items 1, 3, 4 and 5 all edit `loop-contract.md` and items 3 and 4 both edit `loop.cjs` and `loop.test.cjs`. Paths are from the worktree root. `C` is `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`, `R` is `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`, `T` is `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` and `Y` is `.skilled/commands/deep/assets/deep-loop.yaml`. Every item ends with `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` passing (51 of 51 before the build).

1. **Verify rule.** Files: `C`, `Y`. Change: in `C`, after the paragraph that ends "must contain text." (line 28), add this paragraph: "The `verify` cell is one shell command that the AI runs exactly as written. It must exit nonzero when the evidence bar is unmet. A test suite that passes whether or not the row's work was done is not a verify for that row. Write the evidence bar as the yes or no question the row answers, and the verify as the command that answers it. An item done by hand gets a verify that checks what the operator left behind, such as `rg -n 'approved' decision-record.md`. Write a pipe inside a cell as `\|`." In the rotation example at line 49, change the `repair` row's evidence bar to `no P0 or P1 finding remains in the area` and its verify from `git diff --check` to `node inspect.cjs --fail-on p0,p1`. In `Y`, add this line under `step_draft_packet` requirements after line 9: `- "Write each verify cell as one command that exits nonzero when the row's evidence bar is unmet, as loop-contract.md requires."`. Proof: `grep -c 'must exit nonzero when the evidence bar is unmet' C` prints 1, `grep -c 'git diff --check' C` prints 0 and `grep -c "exits nonzero when the row's evidence bar is unmet" Y` prints 1. Cost: +6 contract lines, +1 YAML line, 0 runner, 2 files.
2. **Counts rule.** File: `Y`. Change: replace the `finding_counts:` value on line 51 with `"Read each count from the line the executor prints for it: p0_count and p1_count from its final COUNTS p0=<n> p1=<n> line, fixed_count from its FIXED <n> line. A count the item's role never prints, such as fixed_count on a review-only item, is 0. When a line the item must print is missing, record the row as failed with a note naming the missing line, never as 0."`. Proof: `grep -c 'Use 0 for each count that is absent' Y` prints 0, `grep -c 'never as 0' Y` prints 1, and the workflow test at `T` line 691 still passes. Cost: one line rewritten, 0 net, 1 file.
3. **One shape rule.** Files: `R`, `C`, `T`. Change: in `R`, replace the 19-line shape block in `checkPacket` (lines 370 to 388) with two branches. When `goal.shape === 'rotation' && !loop.hasRepeatLine`, add the error `rotation shape requires a repeat line`. Otherwise, when `goal.shape !== null && goal.shape !== 'rotation' && loop.hasRepeatLine`, add the error `goal.shape + ' shape does not allow a repeat line. Declare Loop: rotation or remove the repeat line'`. In `C` line 32, replace the last three sentences with "A `rotation` shape requires a `repeat:` line, and a `list` or `graph` shape must not have one. Any shape may use `after` edges." In `T`, turn the test at line 275 into `accepts after edges for list shape` and the test at line 290 into `accepts a graph shape without after edges`, each asserting `checkPacket(packetDir).ok === true`. Keep the tests at lines 268, 283 and 297. Proof: the suite passes, and `grep -c 'does not allow after edges' R` prints 0. Cost: -14 runner lines, 0 contract lines (in place), 2 tests rewritten, 3 files.
4. **Delete `--diff-read`.** Files: `R`, `Y`, `C`, `T`. Change: in `R`, drop `'--diff-read'` from the flag list on line 418, delete the boolean branch on lines 430 to 433, the `diffRead` option on line 448 and the `diff_read` row field on line 805. In `Y` line 52, delete ` --diff-read` from `record_command`. In `C`, change line 77 to "An object with `cmd` and `exit`" and delete ` [--diff-read]` from line 94. In `T`, delete `diff_read: false` from the helper on line 64, the `'--diff-read',` argument on line 563 and `diff_read: true` from the expectation on line 571. Proof: `grep -n -e diff-read -e diff_read -e diffRead R Y C T` prints nothing, the suite passes, and `node R status --packet specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation` still prints `"stop":"capped"`. Cost: -6 runner lines, the rest in place, 4 files.
5. **Child loop sentence.** File: `C`. Change: after the stop list that ends with "`continue` in every other case." (line 110), add: "When one item hides its own repeated cycle, such as a review that repeats over several areas until it is clean, make that cycle a child loop: its own folder with its own `goal.md`, `loop.md` and cap. The parent row's verify is `node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet <child> | grep -q '"stop":"done"'`, which exits 1 for every stop other than `done`." Proof: `grep -c 'make that cycle a child loop' C` prints 1, and `node R status --packet specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation | grep -q '"stop":"done"' || echo not-done` prints `not-done`. Cost: +2 contract lines, 1 file.

Packet total: runner -20, contract +8, YAML +1, net about -11 product lines, plus 2 rewritten and 3 edited tests.

### Final ranking

Ratings are operator UX / automation / reliability / effectiveness (H high, M medium, L low, N neutral). Costs are product lines unless marked, measured against the current files. "Prevents" names the failure seen in a real loop (O1 to O7, defined in `research/research.md` section 3).

| Rank | Change | Source | Cost | Rating | Value per cost | Verdict | Prevents |
|------|--------|--------|------|--------|----------------|---------|----------|
| 1 | A verify exits nonzero when its evidence bar is unmet, is one runnable command, and a hand-done item checks what it left. The rotation example stops using `git diff --check` | `006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:6`, `004-graph-engineering-master/research/findings-plain-language.md:38` | +7 lines, 2 files | H/M/H/H | Very high | adopt-now | O1, O4 |
| 2 | Read counts from `COUNTS` and `FIXED` lines, never write a missing applicable count as 0 | `006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.md:1121`, `.skilled/commands/deep/assets/deep-loop.yaml:51` | 0 net, 1 file | H/H/H/M | Very high | adopt-now | O2 |
| 3 | One shape rule: rotation iff a `repeat:` line, `after` legal on every shape | `006-live-trials/scratch/trials/contracts-run.md:12`, `reference/02-loops-vs-graphs-decision-guide.md:81` | -14 lines, 3 files | H/M/H/M | Very high, removes code | adopt-now | O3 |
| 4 | Delete `--diff-read` | `006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:8`, `loop.cjs:805` | -6 lines, 4 files | M/N/M/L | High, removes code | adopt-now | O5 |
| 5 | A cycle inside one item is a child loop, closed by `status` piped to `grep -q '"stop":"done"'` | `006-live-trials/scratch/trials/contracts-run.md:13`, `001-agent-swarms/research/research.md:69` | +2 lines, 1 file | M/M/H/M | High | adopt-now | O6 |
| 6 | `next` prints `reason` beside `stop` | `context/blog-posts/How to Build a Self-Correcting AI Loop That Catches Its Own Mistakes Before You See Them.md:161` | +1 runner, 1 file | M/M/L/L | Medium | adopt-later: `phase_close` already reads the reason from `status` (`deep-loop.yaml:68`) | none seen |
| 7 | `status` prints the open items as the resume pointer | `context/blog-posts/New/Graph Engineering: from 1 prompt to 100 agents running in one system (full 8-step course).md:130` | 10 to 15 runner, 2 files | H/M/M/M | Medium | adopt-later: promote when a final report misnames open items | none seen |
| 8 | `status --expect <stops>` exits 1 on mismatch | `001-agent-swarms/research/research.md:69` | 12 to 14 runner, 3 tests, 2 files | M/H/H/M | Low, rank 5 does it with no code | adopt-later: promote if the grep proves brittle | none seen |
| 9 | One evidence-bearing retry before `blocked`, `repaired` does not reset the count | `context/blog-posts/Harness, Loop, or Graph? Building Reliable Agent Systems at the Right Layer.md:107` | 30 to 36, 2 tests, 4 files | M/H/M/M | Low | adopt-later: O7 was a usage limit and `repaired` already lifted `blocked` | none seen |
| 10 | Warn-only digest of the verify and evidence bar cells on the latest row per unit | `002-graphene-main/research/research.md:145` | about 13 runner, +4 contract, tests, 3 files | M/H/H/M | Low | adopt-later: promote when a verify cell edited mid-run closes a unit under the old gate | none seen |
| 11 | Opt-in `next --claim` dispatch marker row | `context/graph-arch/grapharc/session/runtime.py:52` | 25 to 30, 3 files | M/M/H/L | Low | adopt-later: promote on a crash or double dispatch | none seen |
| 12 | `record` derives the command from the cell, with `<round>` and `<area>` substitution | `iteration-005.md:19` | 6 to 8 plus substitution, 2 files | M/M/M/M | Low | adopt-later: promote when a recorded command drifts and hides a failure | none seen |
| 13 | Three intake questions and a prefilled skeleton in `step_draft_packet` | `context/graph-engineering-master/WORKFLOWS.md:23` | +5 to 7 YAML, 1 file | H/H/L/M | Medium | adopt-later: the trial drafting defects are fixed by ranks 1, 3 and 5 | none seen |
| 14 | Remaining contract sentences: fake-edge test, a row is a claim, a graph is serial order, a capped rotation continues as a child, the child cap is the child's ceiling | `reference/01-graph-engineering-primer.md:261` | about 6 to 8 contract, 1 file | M/L/M/M | Medium | adopt-later: promote when `after` is overused or a cap is raised in place | none seen |
| 15 | Verify equality between `--verify-cmd` and the declared cell | `005-noaa-paper-and-blog-theory/research/research.md:105` | 3 to 4 runner, 2 tests | L/L/M/L | Negative | reject: refuses every run-2 review row (`<round>-<area>` cell) and would not have caught O1 | none |
| 16 | Cap and no-progress exit optional for lists and graphs | `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:63` | 0 runner plus a lint change in another skill | L/N/L/L | Negative | reject: the goal lint blocks a capless `Loop:` row, and no loop failed on a cap | none |
| 17 | Optional `Within: N hours` deadline | `context/blog-posts/How to Build a Self-Correcting AI Loop That Catches Its Own Mistakes Before You See Them.md:82` | about 8 runner | L/M/L/L | Low | reject: the one interruption was a usage limit, the executor timeout is cheaper | none |
| 18 | `LoopSubgraphSpecV1` child graph runtime | `001-agent-swarms/research/research.md:67` | a graph runtime | L/L/M/L | Very low | reject: needs a runtime and causation model, rank 5 is enough | none |
| 19 | Event-sourced ledger, replay, exclude stale rows | `context/graph-arch/ROADMAP.md:420` | 8 to 23 plus a new fold | L/H/M/L | Negative | reject: exclusion resets the cap and re-dispatches verified work (executed in `research/research.md` section 2) | none |
| 20 | Lease, fence and version triad, lock file | `context/graph-arch/grapharc/session/runtime.py:52` | 75 or more | L/L/M/L | Very low | reject: the lease creates the stale-holder failure the fence repairs | none |
| 21 | Token, wall-clock, hierarchical and concurrency budgets | `context/graph-arch/grapharc/runtime/budget.py:48` | new telemetry | L/L/L/L | Very low | reject: no usage telemetry and no fan-out | none |
| 22 | Authority plane, gate stack, policy compiler, P1-P8 | `context-index.md:42` | unimplemented schemas | L/L/L/L | Very low | reject: the boundary runs dark | none |
| 23 | `IterationResultV1` envelope, evidence-bar lint, manual verify marker | `context/blog-posts/Eval Engineering: build the gate that lets your agents merge without you (full 6-step course).md:131` | 20 to 28 for the marker alone | L/L/L/L | Negative | reject: shape checks are gameable, rank 1 covers manual items | none |
| 24 | Textual `DONE` exit and a nesting depth field | `context/agent-swarms/src/lib/swarmRuntime.ts:468` | 10 or more | L/L/L/L | Negative | reject: a self-declared stop | none |
| 25 | Table generator, loop dashboard, `record --from-findings` | `reference/02-loops-vs-graphs-decision-guide.md:649` | 10 to 15 runner or a new tool | L/M/L/L | Low | reject: rank 2 reads the counts in the command | none |
| 26 | A sixth stop or status value, a `fixed >= 1` guard | `iteration-014.md:42` | 15 to 25 | L/L/L/L | Negative | reject: a round that rejects every finding with reasons legitimately fixes 0 | none |
| 27 | Delete `fixed`, `executor`, the shape word or `repaired` | `iteration-015.md:44` | -4 to -18 | L/L/L/L | Negative | reject: each loses a stop or a guarantee, and O7 used `repaired` | none |
| 28 | Frontier admission, per-row dimension coverage, an acceptance-criteria coverage check, an approval stop | `007-expansive-depth-mode/011-review-frontier-mode/decision-record.md:44` | 20 to 100 or more | L/L/L/L | Very low | reject: built for dynamic fan-out the loop does not have | none |

Source paths in the table are shortened. Study and reference paths are under `specs/system-deep-loop/loop-architecture/002-graph-engineering/`, trial paths are under its `008-dynamic-loop-mode/`, iteration files are under this folder's `research/iterations/`, and `context/` paths are the gitignored repositories in the primary checkout. `research/research.md` cites each with its full path.

Counts: 5 adopt-now, 9 adopt-later, 14 reject.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `spec.md`, `plan.md`, `tasks.md`, `goal.md` | Modified | Status, task evidence, completion criteria and the generated findings fence |
| `implementation-summary.md` | Modified | This final ranking |
| `graph-metadata.json` | Modified | Derived status set to complete |
| `research/research.md` | Rewritten | The final synthesis |
| `research/` | Created during the run | Run state, 20 iterations, `synthesis-wave-1.md`, `steering-wave-2.md`, `synthesis-initial-final.md`, `final-pass-brief.md` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The orchestrator followed `/deep:research` in `:auto` mode and drove each iteration's workflow steps from a driver script: render the prompt pack, write the executor audit row, dispatch through `dispatch-iteration.cjs --executor cli-opencode`, check with `verify-iteration.cjs`, then reduce, upsert the graph and record the heartbeat. Wave 1 ran iterations 1 to 10 and closed with a synthesis. The orchestrator wrote `research/steering-wave-2.md` and eight wave 2 questions into `research/inbox.jsonl`, then extended the session by 10 iterations. A fresh final pass then re-read the citations, re-measured the runner, ran the scratch checks listed in `research/research.md` section 2, decided the four open tensions and wrote this ranking.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Apply D6 strictly: adopt-now only for a change that prevents a failure seen in a 006 trial | The parent goal calls any other change overengineering. Six draft adopt-now rows and part of a seventh moved to adopt-later, and two moved to reject |
| Equality versus derivation: build neither now. Equality is rejected, derivation is adopt-later | Equality would refuse every run-2 review row, whose cell holds `<round>-<area>`, and would not have caught the false closure |
| Manual items use a command that checks what the operator left behind | The bots trial already does this (`bots-005-011-list/loop.md:6`). No marker is needed |
| The retry bound that ignores `repaired` is the intended bound, but the retry waits | The only observed failure was a usage limit that a same-executor retry could not clear, and `repaired` already lifted `blocked` |
| Cap gating is rejected | `lint-goal-criteria.cjs` blocks a `Loop: list.` row with no cap (run on a sample row, it reports `round cap, no-progress exit`) |
| Child loops close with a grep over `status`, not a new flag | `status ... \| grep -q '"stop":"done"'` exits 1 on the capped run-2 trial and 0 on a done child, with no runner change |
| Delete before adding | Ranks 3 and 4 remove 20 runner lines, so the adopt-now packet shrinks the mode |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Iterations and executor | `grep -c '"type":"iteration"' research/deep-research-state.jsonl` prints 20, and all 20 records name `opencode-go/deepseek-v4.1-flash` |
| Per-iteration gate | `verify-iteration.cjs` exited 0 on the first dispatch for all 20 iterations |
| Final-pass citation re-check | More than 40 cited lines read. Corrected: `swarmGraph.ts` back to line 48, `005/research.md:46` to lines 105 and 106, `WORKFLOWS.md:7` to 23, the run-2 correction rows to lines 9 and 10, and three cost claims |
| Runner baseline | `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` printed `pass 51`, `fail 0` before any build |
| Scratch checks | A list with an `after` edge fails `check` with exit 1. `next` prints no `reason`. The child-loop grep exits 1 on `capped` and 0 on `done`. Excluding pre-edit rows turns `capped` into `continue` at round 1 |
| Source coverage | `research/research.md` cites a path and line from all six studies and all six context repositories |
| Wave 2 closeout | FAIL: `count_only_state_findings_not_reconstructed`, recorded under Known Limitations |
| `validate.sh --strict` | Recorded in `tasks.md` T010 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The deep-research closeout did not complete, and the research was not rerun.** The deep-research closeout halted with `count_only_state_findings_not_reconstructed` because iterations 15 and 17 wrote findings as `### N.` subheadings that `reduce-state.cjs` does not parse. The config stays `initialized`, no wave 2 stage or save ran, and the research was deliberately not rerun. The findings themselves are in the iteration files. The parser gap belongs to the deep-research tool.
2. **Reducer tick mismatch.** Q10 stayed unticked after wave 1 because its recorded text did not match exactly. Iteration 18 re-recorded the texts and iteration 20 confirmed all 18 ticks.
3. **Out-of-scope metadata refresh.** The wave 1 continuity save refreshed `graph-metadata.json` in the `008-dynamic-loop-mode` and `002-graph-engineering` parents (child list and `last_active_*` fields). That breaks goal decision D4. This pass left them as they are, because reverting them would be a second write outside this folder.
4. **Containment copies.** `research/containment/quarantine/` holds copies of files that other sessions changed during dispatches (run-2 findings, `008-teachings-build/`). The originals were left untouched.
5. **Costs are measured against a file that has moved before.** `loop.cjs` was 882 lines at the final pass and the `deep-loop/` folder is untracked, so there is no git baseline. If the runner changes before the build, re-read each line number in the build sheet first.
6. **Rank 5 rests on an unverified study and no runtime trial.** Study 001 has no verification file, and no trial has run a child loop. The grep verify was run on scratch packets only.
7. **Unresolved citations.** Context repository citations that use a `context-repo:` prefix or contain spaces do not resolve under `validate.sh`'s `SOURCE_TAGS` rule, because the repositories are gitignored. The rule is a warning.
<!-- /ANCHOR:limitations -->

---
