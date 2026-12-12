---
title: "Graph Teachings for the Loop Mode: Final Synthesis"
description: "Final synthesis of the two-wave research over the graph-engineering studies, context repositories and live trials, with five small adopt-now changes to the /deep:loop contract, runner and command."
trigger_phrases:
  - "graph teachings synthesis"
  - "deep loop improvement findings"
  - "graph teachings final synthesis"
importance_tier: normal
contextType: research
---

# Graph Teachings for the Loop Mode: Final Synthesis

> **Final synthesis.** Written by the final pass over `research/synthesis-initial-final.md`, `research/final-pass-brief.md` and all 20 iteration files. The final pass re-read the cited lines, re-measured every runner cost against the current `loop.cjs` (882 lines) and applied the parent decision D6 strictly. The ranking with costs and ratings is in `../implementation-summary.md`.

All 20 iterations ran on `cli-opencode` with `opencode-go/deepseek-v4.1-flash` at effort max, in one session, in two waves of ten. Wave 2 was an `--extend=10` continuation steered by `research/steering-wave-2.md`. The wave 1 synthesis is kept as `research/synthesis-wave-1.md`.

## 1. Executive Summary

The graph-engineering program hands the loop mode no runtime to adopt. Its index says the P1-P8 artifacts are proposed, unimplemented schemas and that the authority boundary runs dark [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/context-index.md:42]. What it supplies is a short list of checkable rules. The live trials in `006-live-trials` decide which of those rules earn a change, because the parent decision D6 rejects any change that prevents no failure seen in a real loop.

Five changes pass that test. Together they remove about 20 runner lines and add about 10 lines of contract and command text, so the mode gets smaller.

1. **A verify must be able to fail.** Two `fix` rows were recorded `verified` with `FIXED 0` while the round's findings were still open, because their verify was a test suite that passes whether or not anything was fixed [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:6] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:8]. The contract's own rotation example teaches the same mistake with `git diff --check` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:49].
2. **Never write a missing findings count as zero.** The run-2 review found this as a P0 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.md:1121]. The runner now refuses a verified rotation row without counts [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:753], but the command still says "Use 0 for each count that is absent" [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:51], which fills the gap the refusal closed.
3. **One shape rule instead of five branches.** A real list could not encode a prerequisite because the list shape forbids `after` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/contracts-run.md:12].
4. **Delete `--diff-read`.** It recorded `true` on both false `verified` rows and nothing reads it.
5. **A cycle inside one item becomes a child loop, closed by a grep over `status`.** A real list hid a six-area review cycle inside one row [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/contracts-run.md:13]. The parent verify needs no runner change.

Nine recommendations are adopt-later, each with the observed failure that would promote it. Fourteen are rejected. The five adopt-now items come from draft rows 1, 2, 4, 5 and 7 and from the child-loop part of rows 8 and 12. Draft rows 3, 10, 11, 13 and 14, the `--expect` flag and the rest of row 8 become adopt-later. Draft rows 6 and 9 are rejected, and so is the adopt-later `Within:` deadline (sections 5 to 7).

## 2. Method and What the Final Pass Re-Checked

- **Wave 1** worked the ten questions in `spec.md`. **Wave 2** worked eight steering questions (W1 to W8), merged the list in iteration 18 and re-measured costs in iterations 19 and 20.
- **D6 test.** For every recommendation the final pass asked one question: which failure in a real loop does it prevent? The real loops are the 006 trials: `run-1-verify-build`, `run-2-review-rotation`, and the three bots contracts checked in `contracts-run.md`.
- **Runner re-measure.** `loop.cjs` grew from 864 to 882 lines during and after the run because the run-2 fixers edited it. One edit matters: `validateRecordOptions` now refuses a verified rotation repeat row without `--p0`, `--p1` and `--fixed` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:753]. Iteration 11 had recorded "no rotation findings requirement", so this landed mid-run, from the run-2 fix [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/2-packet-docs.fix.md:7]. Every cost below uses the current line numbers.
- **Citation re-check.** The final pass read more than 40 cited lines across the studies, the references, the context repositories, the trials and the live code. Section 9 lists the corrections.
- **Executed checks** (scratch packets outside the repository, current runner): a list with an `after` edge fails `check` with `list shape does not allow after edges`, exit 1. `next` on the run-2 trial prints `{"round":3,"ready":[],"stop":"capped"}` with no `reason`. `status ... | grep -q '"stop":"done"'` exits 1 on the capped run-2 trial and 0 on a done child. Iteration 16's exclusion claim holds: dropping the pre-edit rows of a capped rotation turns `capped` at round 3 into `continue` at round 1 and re-dispatches the verified unit. The runner suite passed 51 of 51 before any of this.

## 3. The Failures That Actually Happened

These are the failures seen in real loops. Each adopt-now item prevents at least one of them.

| ID | Failure | Evidence | Prevented by |
|----|---------|----------|--------------|
| O1 | False closure: `fix` rows recorded `verified` with `FIXED 0` while P0 and P1 findings stayed open. The correction rows name it a driver error | `run-2-review-rotation/loop-state.jsonl` lines 6 and 8, corrected at lines 9 and 10. The verify cell is at `loop.md` line 6 | Adopt-now 1 |
| O2 | Silent zero: rotation rows without counts read as zero findings, so a rotation stops `done` after round one. Found as a P0 by the loop's own review | `findings/1-command.md:1121`, fixed into the "absent counts set to zero" wording at `findings/1-command.fix.md:5` | Adopt-now 2 |
| O3 | A list could not encode "only after T012 through T014 pass" | `contracts-run.md:12` | Adopt-now 3 |
| O4 | Prose in verify cells: the run-2 cells and most bots-005-011 cells are sentences, so the driver translated them and the weak gate was hidden behind "and the diff was read" | `run-2-review-rotation/loop.md:5` and `:6`, `bots-005-011-list/loop.md:3` | Adopt-now 1 |
| O5 | A recorded assurance that meant nothing: `diff_read: true` on both false rows | `loop-state.jsonl:6` and `:8` | Adopt-now 4 |
| O6 | A list row hid a six-area review cycle with its own convergence rule | `contracts-run.md:13`, row at `bots-005-011-list/loop.md:38` | Adopt-now 5 |
| O7 | The fixer hit a usage limit. The driver recorded `failed`, then `repaired` with the executor swap, then `verified` | `loop-state.jsonl:9` to `:13`, `run-log.md:95` and `:96` | Nothing new. The existing `repaired` row handled it |

The supporting citations: [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:6] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:10] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.fix.md:5] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-011-list/loop.md:3] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-011-list/loop.md:38] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/run-log.md:95].

O7 matters for what it rules out. When the latest row of a unit is `repaired`, `getStatus` no longer finds a `failed` latest row, so `blocked` clears and the unit is ready again [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:626]. The loop already recovered from the only failure it met. A retry rule adds nothing the trial needed.

## 4. The Five Adopt-Now Changes

Build them in this order, one worker at a time, because items 1, 3, 4 and 5 all touch `loop-contract.md` and items 3 and 4 both touch `loop.cjs` and its tests.

### 4.1 A verify must exit nonzero when its evidence bar is unmet (O1, O4)

Studies 004, 006 and the NVIDIA paper agree on the rule. Competency questions are the specification and the test suite at once [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/findings-plain-language.md:38]. A passing test is only a typed input that must be re-checked, never permission by itself [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/findings-plain-language.md:23]. NOOA ends a task only on a validated result that carries evidence and a verification command, which "prevents unsupported declarations" [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/research-paper/NVIDIA-labs-OO-Agents.md:309]. The pipeline course puts it in one line: the verifier is written before the action, and the loop cannot pass it [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/LOOP ⭢ GRAPH ⭢ HARNESS: build the whole pipeline in one sitting.md:44].

The change: one paragraph in the `loop.md` table section of `loop-contract.md`. The `verify` cell is one shell command run as written. It must exit nonzero when the evidence bar is unmet. A suite that passes whether or not the row's work was done is not that row's verify. The evidence bar is the yes or no question, and the verify is the command that answers it. An item done by hand gets a verify that checks what the operator left behind. A pipe inside a cell is written `\|`. The rotation example's `repair` row stops using `git diff --check` and re-runs the inspection so it fails on any open P0 or P1. One requirement line in `step_draft_packet` points the drafting step at the rule.

### 4.2 Read the counts, never invent them (O2)

Replace `deep-loop.yaml` line 51. Review counts come from the executor's `COUNTS p0=<n> p1=<n>` line and the fixed count from its `FIXED <n>` line. A count the item's role never prints, such as `fixed` on a review-only item, is 0. When a line the item must print is missing, the row is recorded `failed` with a note, never as 0. Without this, the runner's refusal at line 753 is satisfied by a fabricated `--p0 0 --p1 0`, and the O2 failure comes back through the command layer. The runner half of the draft recommendation, changing `roundFindings`, is not needed: `countValue` still reads a missing count as 0 [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:588], but only legacy rows and non-repeat rows can reach it now.

### 4.3 One shape rule (O3)

An edge is real only when the downstream job consumes something produced upstream [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:81]. That is a property of the edge, not of the shape. Readiness already honors `after` on every shape, so the agreement checks in `checkPacket` only refuse valid contracts. Replace the 19-line block at `loop.cjs` lines 370 to 388 with two branches: a rotation needs a `repeat:` line, and a list or graph must not have one. Keep the shape word, because without it a rotation that forgot its `repeat:` line would run one pass and report `done`. Cost: about -14 runner lines. Two tests flip from rejection to acceptance. The two repeat-line tests keep passing because `assertContractError` matches a substring.

### 4.4 Delete `--diff-read` (O5)

The flag is parsed at `loop.cjs` lines 418, 430 to 433 and 448 and written at line 805. Nothing reads it. It recorded `true` on the two false rows, so it is an assurance that never held. Remove it from the runner, the record command at `deep-loop.yaml:52`, the contract at lines 77 and 94, and three test lines. Old rows that carry `diff_read` still parse, because `readState` keeps unknown fields. Cost: -6 runner lines, the rest are in-place edits.

### 4.5 A cycle inside one item is a child loop (O6)

Study 001 never accepts a textual `DONE` as authority [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/research.md:69], while the agent-swarms repository stops on any line that reads `DONE` [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/swarmRuntime.ts:468]. Graphene makes an expanded parent unclaimable because its children are the work [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/specs/04-execution.md:311]. The loop already computes its stop, so the parent only needs to read it. Two sentences in the status section of `loop-contract.md`: a cycle hidden inside one item becomes its own folder with its own `goal.md`, `loop.md` and cap, and the parent row's verify is `loop.cjs status --packet <child> | grep -q '"stop":"done"'`. The grep exits 1 for every other stop. No runner flag is needed, so `status --expect` waits (section 6).

## 5. The Four Open Tensions, Decided

1. **Equality versus derivation: neither is built now.** Equality would refuse every review row of the only real rotation, because the declared cell holds `<round>-<area>` placeholders and prose while the recorded command is the filled-in pipe [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:5]. It would also not have caught O1, because the false rows recorded the declared runnable prefix. Study 005 places such a check in return admission, not in evidence acceptance [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/research.md:105] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/research.md:106]. Equality is rejected. If a later trial shows a recorded command drifting from its cell in a way that hid a failure, derivation is the one to build, with `<round>` and `<area>` substitution, because it also removes the hand copying and the quoting rule.
2. **Runnable verify versus manual work: a manual item uses a command that checks what the operator left.** The bots trial already does this. Its operator rows verify with `git branch --show-current` and with `rg -n 'delivery' ... decision-record.md` [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-011-list/loop.md:6]. No manual marker is needed, and the contract paragraph in 4.1 says so in one sentence.
3. **Retry versus `repaired`: the bound as designed is intended, but the retry is not built.** Counting `failed` rows per round and ignoring `repaired` does leave one attempt after an executor swap. That is the honest bound if a retry is ever built, because a swap is a new attempt, not new evidence. The retry itself prevents no observed failure. O7 was a usage limit, so a same-executor retry would have failed again, and the `repaired` row already lifted `blocked`. Retries without new evidence hide failures for longer [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Harness, Loop, or Graph? Building Reliable Agent Systems at the Right Layer.md:107]. Adopt-later.
4. **Cap gating versus the goal lint: the lint rejects a capless list row, so cap gating is rejected.** The lint treats any `Loop:` row as a loop and requires a cap and an exit [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:63] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:316]. Run on `Loop: list.` alone it reports `missing: round cap, no-progress exit`. Gating the runner would need a second change in another skill, and no loop failed because a list carried a cap.

## 6. Adopt-Later, With What Would Promote Each

| Change | Why not now | Promote when |
|--------|-------------|--------------|
| `next` prints `reason` (+1 runner) | `phase_close` already reads the reason from `status` [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:68] | A driver acts on a `next` stop without its reason |
| `status` prints the open items (10 to 15 runner) | `step_report` already derives them, and no trial misreported them | A final report names the wrong open items |
| `status --expect <stops>` (12 to 14 runner, 3 tests) | The grep in 4.5 does the same with no code | The grep proves brittle in a real child loop |
| One evidence-bearing retry before `blocked` (30 to 36) | Tension 3 | A transient failure that a same-executor rerun would have cleared |
| Warn-only contract digest (about 13 runner, 4 contract) | No verify cell was edited mid-run. The run-2 executor cell names the swap, so a whole-row hash would warn on a benign edit | A verify cell edited mid-run closes a unit under the old gate. Hash only the verify and evidence bar cells |
| Opt-in `next --claim` marker (25 to 30) | One runner per worktree, and no double dispatch seen | A crash or a double dispatch |
| Derive the recorded command (6 to 8 plus substitution) | Tension 1 | A recorded command drifts from its cell and hides a failure |
| Three intake questions and a prefilled skeleton (+5 to 7 YAML) | The trials' drafting defects are fixed by 4.1, 4.3 and 4.5 | A drafted loop needs rework that the questions would have caught |
| Remaining contract sentences: the fake-edge test, a row is a claim, a graph is serial order, a capped rotation continues as a child, the child cap is the child's ceiling (about 6 to 8 contract) | None prevents an observed failure yet | `after` is overused once lists allow it, or a cap is raised in place |

The intake source is real: graph-engineering-master asks exactly three things and waits [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md:23]. The resume source is real too: a run view says what happened, why, and where to resume [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/New/Graph Engineering: from 1 prompt to 100 agents running in one system (full 8-step course).md:130]. The fake-edge test is the primer's [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/01-graph-engineering-primer.md:261]. Good teachings, but D6 asks for a failure first.

## 7. Rejected

The heavy forms stay rejected on the corrected record. Study 003's verifier sent its synthesis back for rework and recast its "decisive" finding [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/verification-deepseek-v4-pro.md:7]. Its surviving lesson is that admission is not authorization [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/findings-plain-language.md:13], and the handover confirms every authority claim is target state [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/handover.md:45].

| Rejected | Reason | Cheaper alternative |
|----------|--------|---------------------|
| Verify equality | Tension 1 | Adopt-now 4.1 |
| Optional cap for lists and graphs | Tension 4 | None needed |
| Optional `Within:` deadline | The one interruption was a usage limit, not elapsed time | The executor timeout |
| `LoopSubgraphSpecV1` child runtime [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/research.md:67] | Needs a graph runtime and parent and child causation | Adopt-now 4.5 |
| Event-sourced ledger, replay, exclude stale rows [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/ROADMAP.md:420] | The fold already derives state. Exclusion resets the cap and re-dispatches verified work, as run in section 2. Study 004 keeps history with its version [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:77] | The digest, adopt-later |
| Lease, fence and version triad, lock file [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/session/runtime.py:52] | GraphARC itself ships a claim, not a lease | The claim marker, adopt-later |
| Token, wall-clock, hierarchical and concurrency budgets [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/runtime/budget.py:48] | No usage telemetry and no fan-out. Only the iteration limit maps | The round cap |
| Authority plane, gate stack, policy compiler, P1-P8 | Unimplemented schemas, and the boundary runs dark | Verify-required closure |
| `IterationResultV1` envelope, evidence-bar lint, manual verify marker | Shape checks are gameable. No points for length, keyword presence or citation count [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Eval Engineering: build the gate that lets your agents merge without you (full 6-step course).md:131] | Adopt-now 4.1 |
| Textual `DONE` exit and a nesting depth field | A self-declared stop. Child folders are authored, not spawned. The agent-swarms loop clamp of 3 by default and 6 at most [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/swarmGraph.ts:48] maps to the child's own cap | Adopt-now 4.5 |
| Table generator, loop dashboard, `record --from-findings` | More machinery than authoring needs. Dynamic structure adds failure routes when the work shape is known [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:649] | Adopt-now 4.2 |
| A sixth stop or status value, a `fixed >= 1` guard | No new signal. A fix round that rejects every finding with reasons legitimately reports 0 | Adopt-now 4.1 |
| Deleting `fixed`, `executor`, the shape word or `repaired` | Each takes a stop or a guarantee with it: `no_progress`, the dispatch handoff, the forgotten-`repeat:` catch, the executor-swap audit that O7 used | Keep them |
| Frontier admission, per-row dimension coverage, an acceptance-criteria coverage check, an approval stop | Built for dynamic fan-out the loop does not have | `check` before round one. An approval is a row whose verify fails until the operator acts |

## 8. When a Graph Is Not Needed

The decision guide uses a graph only for complex, materially concurrent work with at least three independent verification steps [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:13]. The primer prefers a loop when the task is linear and low-state [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/01-graph-engineering-primer.md:810]. The runner never spawns and serializes mutating work, so its `graph` shape is the guide's staged loop [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:235]. It buys ordering, not concurrency. That is why adopt-now 4.3 can let a list carry `after` without changing what a list is. Study 002's checkpoint rule shows how far the real graph machinery goes, with exact reducer identity and replay from genesis on drift [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:145]. Study 003 shows fan-out needs task-instance identity [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:219]. A loop that never fans out needs neither.

## 9. Citations Corrected by the Final Pass

| Cited as | Finding | Corrected to |
|----------|---------|--------------|
| `context/agent-swarms/src/lib/swarmGraph.ts:50` (the earlier correction from 48) | Line 50 is `FOREACH_DEFAULT_ITEMS = 25`. The loop constants are `LOOP_DEFAULT_ITERS = 3` at line 48 and `LOOP_MAX_ITERS = 6` at line 49 | `swarmGraph.ts:48`. The original citation was right |
| `005-noaa-paper-and-blog-theory/research/research.md:46` for admission versus acceptance | Line 46 is about field-shape repair turns | `research.md:105` and `:106`, the layer A and layer B rows |
| `context/graph-engineering-master/WORKFLOWS.md:7` for "asks three things" | Line 7 introduces the nine blocks | `WORKFLOWS.md:23` |
| `run-2-review-rotation/loop-state.jsonl:10` as "the correction" | Lines 9 and 10 are both corrections, for `packet-docs` and `runner` | Lines 9 and 10 |
| Draft claim "`roundFindings` counts a missing findings object as zero, so a rotation without counts stops `done`" | True of `countValue`, but `validateRecordOptions` now refuses such rows at `loop.cjs:753` | The live gap is `deep-loop.yaml:51` only |
| Iteration 19 "`--diff-read` is -7 runner lines" | Line 418 is an in-place edit of the flag list | -6 lines |
| Iteration 19 "the shape block is 17 lines" | The block is lines 370 to 388, 19 lines | -14 lines with the two-branch rule |
| `loop.cjs` line citations in iterations 11 to 20 | They drift by up to 8 lines against the 882-line file | Re-measured in section 4 and in the ranking |

Iteration 16's stale-row claim was correct and is now executed evidence (section 2). The `context-repo:` and space-containing citations in the iteration files remain unresolved by `validate.sh`'s `SOURCE_TAGS` rule, which is a warning, because the context repositories are gitignored.

## 10. Convergence Report

- Stop reason: maxIterationsReached.
- Total iterations: 20 (wave 1 iterations 1 to 10, wave 2 iterations 11 to 20). Each `iteration` record names `opencode-go/deepseek-v4.1-flash`.
- Questions answered: 18 of 18 by content (Q1 to Q10, W1 to W8).
- newInfoRatio, wave 2: 0.88, 0.88, 0.81, 0.83, 0.81, 0.80, 0.79, 0.81, 0.71, 0.60.
- Closeout: `synthesis-closeout.cjs` refused the wave 2 close with `count_only_state_findings_not_reconstructed`. Iterations 15 and 17 wrote findings as `### N.` subheadings that `reduce-state.cjs` does not parse. The config stays `initialized`. The research was deliberately not rerun. `../implementation-summary.md` records this under Known Limitations.

## 11. References

- Iterations: `research/iterations/iteration-001.md` to `iteration-020.md`.
- Wave 1 synthesis: `research/synthesis-wave-1.md`. Steering: `research/steering-wave-2.md`. Initial final synthesis: `research/synthesis-initial-final.md`. Final-pass brief: `research/final-pass-brief.md`.
- Built mode: `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`, `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`, `.skilled/commands/deep/assets/deep-loop.yaml`.
- Live trials: `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/`.
