---
title: "Graph Teachings for the Loop Mode: Synthesis"
description: "Integrated two-wave findings from the graph-engineering studies, context repositories and live trials on small improvements to the /deep:loop contract, runner and command."
trigger_phrases:
  - "graph teachings synthesis"
  - "deep loop improvement findings"
importance_tier: normal
contextType: research
---

# Graph Teachings for the Loop Mode: Synthesis

> **Initial final synthesis, pending the final pass.** Integrates wave 1 (iterations 1 to 10) and wave 2 (iterations 11 to 20). A fresh final-pass agent writes the final synthesis from this document and `research/final-pass-brief.md`.

All 20 iterations ran on `cli-opencode` with `opencode-go/deepseek-v4.1-flash` at effort max, in one session (`2026-12-10T21:00:03Z`, generation 1). Wave 2 was a `--extend=10` continuation steered by `research/steering-wave-2.md`. The wave 1 synthesis is kept as `research/synthesis-wave-1.md`.

## 1. Executive Summary

The graph-engineering program hands the loop mode no runtime to adopt. Its index says the P1-P8 artifacts are proposed, unimplemented schemas and the authority plane runs dark [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/context-index.md:42]. What it supplies is a short list of checkable rules. Wave 2 tested them against the program's own verification files and against the loop mode's live trials, and the trials changed the ranking more than the studies did.

The single most valuable change came from a failure that actually happened. In the run-2 review rotation, two fix rows were recorded `verified` with `FIXED 0`, because the fix row's verify was the runner's unit-test suite, which passes whether or not the round's findings were fixed [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop.md:6]. A later correction row records the error [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/loop-state.jsonl:10]. A verify that cannot fail when its evidence bar is unmet makes every other guarantee hollow.

The integrated plan, by layer:

- **Contract** (`loop-contract.md`): a verify must be one runnable command that can fail when the evidence bar is unmet; the evidence bar is the row's competency question; `after` is legal on every shape when a real artifact flows; a row is a claim, not an observation.
- **Command** (`deep-loop.yaml`): draft the loop from three intake questions and a prefilled skeleton; read findings counts from the executor's `COUNTS` and `FIXED` lines and never default an absent count to zero.
- **Runner** (`loop.cjs`): delete before adding. Remove `--diff-read` and the five-branch shape agreement, gate the cap and no-progress exit on rotations, then add `reason` to `next`, verify equality, the open-items list in `status`, `status --expect` for child loops, one retry before `blocked` and a warn-only contract digest.

Packet 1 (the deletions, the contract rules and the command changes) re-measures at about +16 product lines net, with all five stop values intact (iteration 20).

## 2. Method

- **Wave 1** worked the ten questions in `spec.md`. Every iteration returned findings with a cost, a four-axis rating (operator UX, automation, reliability, effectiveness) and a verdict.
- **Steering.** The orchestrator found wave 1 thin on six counts: no verification file read, study 004 and four reference sources barely touched, one answer on automation, no evidence from our own trials, conflicting costs, and deletions found only by accident. Eight focused questions (W1 to W8) went into `research/inbox.jsonl` and every wave 2 prompt.
- **Wave 2** answered W1 to W8 in iterations 11 to 17, merged and deduplicated the list in iteration 18, and re-measured the costs against the runner in iterations 19 and 20.
- Every iteration passed `verify-iteration.cjs` on its first dispatch. Each of the 20 `iteration_start` rows and 40 dispatch receipts names `opencode-go/deepseek-v4.1-flash`.
- A concurrent trial fixer edited `loop.cjs` during the run (864 to 877 lines), so line citations into `loop.cjs` drift. This document cites the runner by function name.

## 3. Q10 and W8: What to Reject, and When a Graph Is Not Needed

The decision guide uses a graph only when the work is complex and materially concurrent, with at least three independent verification steps and complex routing [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:13]. The primer's "when not to use a graph" list says to prefer a plain loop when the task is linear and low-state, has no meaningful parallelism, or is one pass with a clear output [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/01-graph-engineering-primer.md:810]. The runner never spawns and serializes mutating work, so the `graph` shape is the guide's staged loop, sequential with real dependencies [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:235]. It buys ordering, not concurrency.

The capstone's one invariant, "a proposal is never permission", already lives here as verify-required closure [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/findings-plain-language.md:23]. The heavier forms (authority planes, gate stacks, event-sourced ledgers, policy compilers) are rejected; the table in "Eliminated Alternatives" names each cheaper alternative.

## 4. W1: The Counter-Check Against the Verification Files

No wave 1 adopt-now verdict flips (iteration 11). Five claims were reweighted:

- Study 003's verifier returned REWORK and its fixes were applied before closeout [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/verification-deepseek-v4-pro.md:7]. Wave 1 had called the forgeability of a "passed the checks" object decisive; it is a mundane reason, not the main one.
- Verify equality is a consistency check, not "the only honest catch". It cannot tell a weak verify from a strong one, which is exactly the trial's failure.
- The retry's blog source is weaker than wave 1 implied; the trial's `failed`, `repaired`, `verified` sequence is the stronger evidence.
- Study 002's verifier corrected a mislabeled contradiction target about lease sufficiency [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/verification-deepseek-v4-pro.md:27]. The contract-digest recommendation does not rest on that row and survives.
- Study 001 has no verification file, so the child-loop recommendation carries that residual risk.

## 5. W3: What Actually Went Wrong in Our Trials

The trials show trust and authoring friction, not shape or stop friction (iteration 11):

1. **False closure.** Fix rows passed a verify that could not fail on their evidence bar (section 1).
2. **Hand-copied counts.** The orchestrator copied `COUNTS p0= p1=` and `FIXED n` into three flags on every row. The command tells it to "Use 0 for each count that is absent" [SOURCE: .skilled/commands/deep/assets/deep-loop.yaml:51], and `roundFindings` already treats a missing `findings` object as zero, so a rotation whose rows omit counts stops `done` after round one.
3. **Manual stop and resume.** When the codex fixer hit its usage limit, the driver recorded `failed` correction rows, then `repaired` rows naming the executor swap, then `verified`. That validates keeping `repaired` and building the retry around it.
4. **Decorative flag.** `--diff-read` was always true and nothing read it.
5. **List prerequisite (G1).** Real in the contracts run, never observed at runtime.

## 6. Q2 and W4: Shapes and Deletions

An edge is real only when the downstream job consumes something the upstream produced [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:81]. Readiness (`getReadyItems`, `dependencyIsDone`) already uses `after` for every shape, so the list and graph agreement checks in `checkPacket` add only failure. Replace the five-branch block with one rule, `(shape === 'rotation') === hasRepeatLine`, at about minus 16 lines. Keep the shape word: without it a rotation that forgot its `repeat:` line would run once and report `done` (iteration 3). Iteration 19 notes the literal one-line rule loses a diagnostic, so the message must name both fixes.

The deletion pass keeps every stop (iteration 15). Delete `--diff-read` (about minus 7 runner lines, atomic with the YAML edit). Gate the cap and no-progress requirements in `parseGoal` on the rotation shape, because `completedRounds` returns 0 for lists and graphs and neither can ever fire there. Keep `fixed` (the `no_progress` signal), `executor` (what `next` dispatches), the shape word and `repaired` (the executor-swap audit).

## 7. Q3, Q7 and W5: Stops, Budgets and the Retry

A real stop has three parts, an iteration ceiling, a measurable quality bar and a cost or time ceiling, enforced as logic [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/How to Build a Self-Correcting AI Loop That Catches Its Own Mistakes Before You See Them.md:82]. The five stop values cover the first two; the executor owns time. GraphARC's budget names four hard limits and only the iteration dimension maps to a runner that never spawns [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/runtime/budget.py:48].

The retry (iteration 14): the contract already allows retrying, but without a bound, because a later `verified` row clears a `failed` one. Bound it in `getStatus` alone. A `failed` row with a mandatory `--note` and its real gate evidence is failure one, and the unit stays ready in the same round. A second `failed` row in the same round is `blocked`, with a reason naming the unit. `repaired` stays the optional audit row for an executor swap and does not reset the count. Equality forbids changing the verify. Retries without new evidence hide failures for longer [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Harness, Loop, or Graph? Building Reliable Agent Systems at the Right Layer.md:107]. True cost: 30 to 36 product lines with two tests, not the 15 to 20 wave 1 guessed.

## 8. Q1: Child Loops

Study 001 models a loop node with nine fields and terminal verdicts, and never accepts a textual `DONE` as authority [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/research.md:69]. The agent-swarms repository clamps a loop node to 3 iterations by default and 6 at most [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/swarmGraph.ts:50] but stops on any line reading `DONE` [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/swarmRuntime.ts:468]. Graphene makes an expanded parent unclaimable because its children are the work [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/specs/04-execution.md:311].

The smallest change: a child loop is its own folder whose `goal.md` cap bounds it. The parent item's verify is `loop.cjs status --packet <child> --expect done`, and `--expect` exits 1 when the computed stop is not in the list (12 to 14 runner lines). Today `status` exits 0 even for `blocked`. Nest only a real convergence boundary: a hidden prerequisite is `after` and a one-off failure is the retry. A capped rotation that still has open findings continues as a child loop rather than a cap edit (iteration 17).

## 9. Q4 and W6: State, Digest and Double Dispatch

The loop already derives state: `readState` reads the whole log and `getStatus` folds it. The gap is contract identity; study 002 accepts a checkpoint only under exact reducer identity [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:145]. Wave 2 settled the form: a warn-only digest of the runner-relevant contract, compared on the latest row per item and area, about 13 runner lines (iteration 16). Excluding stale rows was rejected: the simple filter resets `completedRounds` to zero, so `capped` loses pre-edit rounds and `getReadyItems` re-dispatches verified items.

For double dispatch, GraphARC ships a claim, not a lease, and nothing reclaims a dead runner's claim [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/session/runtime.py:52]. `status` cannot name an unrecorded dispatch because `next` writes nothing. The cheapest working form is an opt-in `next --claim` marker row, about 25 to 30 lines, adopt-later until a trial shows a crash or a double dispatch.

## 10. Q6 and W7: Verify Cells and Evidence Bars

Study 004's method puts competency questions first: they are the specification and the test suite [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/findings-plain-language.md:38]. Applied here, the evidence bar is the row's question and the verify is its executable answer (iteration 12). So the verify cell must be one runnable command; prose expectations belong in the evidence bar, and a pipe inside a cell is escaped as `\|`. The trial's prose verify cells were partly a workaround for that escape, not a preference. A marked manual verify (20 to 28 lines for an unchecked self-report) and a prose exemption (needs the rejected lint) are both rejected.

Trimmed equality between the recorded `--verify-cmd` and the declared cell then becomes a meaningful consistency check, 3 to 4 runner lines in `validateRecordOptions`. Study 005 separates admitting a return from accepting its evidence, and equality lives only in the first layer [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/research.md:46]. The eval-engineering course adds the guard against shape-based checks: no points for length, keyword presence or citation count [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Eval Engineering: build the gate that lets your agents merge without you (full 6-step course).md:131].

## 11. Q9 and W2: Automation and Operator UX

The automation answer is command-layer, not runner-layer (iteration 18). `step_draft_packet` asks three intake questions, the way graph-engineering-master asks exactly three and waits [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md:7]. It then writes a prefilled skeleton in the order evidence bar, verify, executor and mutates, with the cap stated as a default of three. The counts rule reads `COUNTS p0=<n> p1=<n>` for review rows and `FIXED <n>` for fix rows and never defaults an applicable count to zero. `next` already prints a copyable dispatch; the missing instruction is "record the exact command `next` printed".

A run view must answer what happened, why, and where to resume [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/New/Graph Engineering: from 1 prompt to 100 agents running in one system (full 8-step course).md:130]. `next` should print `reason`, and `status` should print the open items, which makes resume `status` then `next`.

## 12. Ranked Recommendations (integrated, draft)

Ranked by value per cost. Ratings are UX / automation / reliability / effectiveness. Costs are product lines unless marked.

| Rank | Change | Where | Cost | Rating | Verdict |
|------|--------|-------|------|--------|---------|
| 1 | A fix row's verify must fail when its evidence bar is unmet, with one worked example | `loop-contract.md` | +4 to 6 contract, 0 runner | H/H/H/H | adopt-now |
| 2 | Counts rule: read `COUNTS` and `FIXED`, never default an applicable count to zero | `deep-loop.yaml` line 51, contract | +4 to 6 YAML, +2 contract | H/H/H/M | adopt-now |
| 3 | `next` prints `reason` beside `stop` | `runRunner` next branch | +1 runner, +1 contract | H/H/M/L | adopt-now |
| 4 | Delete `--diff-read` | `parseRunnerArgs`, row writer, YAML | about -8 | M/L/L/L | adopt-now |
| 5 | One rotation-iff-repeat rule replaces five agreement branches; `after` legal everywhere | `checkPacket` | about -16 | H/H/H/M | adopt-now |
| 6 | Cap and no-progress required only for rotations | `parseGoal` | 0 to -2 | M/N/M/L | adopt-now |
| 7 | Verify cell is one runnable command; prose goes in the evidence bar; escape `\|` | contract | +3 to 4 contract | H/H/M/M | adopt-now |
| 8 | Contract sentences: evidence bar as competency question, fake-`after` test, capped rotation continues as a child, a row is a claim, graph is serial order, child cap is the child's ceiling | contract | about 10 contract | M/L/M/M | adopt-now |
| 9 | Trimmed verify equality plus "record the command `next` printed" | `validateRecordOptions` | 3 to 4 runner, 2 tests | M/M/H/M | adopt-now |
| 10 | Three-question intake and prefilled skeleton | `deep-loop.yaml` `step_draft_packet` | +5 to 7 YAML | H/H/M/M | adopt-now |
| 11 | `status` prints open items as the resume pointer | `getStatus`, `runRunner` | 10 to 15 runner | H/H/M/M | adopt-now |
| 12 | `status --expect <stops>` closes child loops | `parseRunnerArgs`, `runRunner` | 12 to 14 runner, 3 tests | M/H/H/H | adopt-now |
| 13 | One evidence-bearing retry before `blocked` | `getStatus`, `validateRecordOptions`, contract, YAML | 30 to 36, 2 tests | H/H/H/H | adopt-now |
| 14 | Warn-only contract digest on the latest row per unit | `record`, `getStatus` | about 13 runner, +4 contract, tests | M/H/H/M | adopt-now |
| 15 | Opt-in `next --claim` dispatch marker | `loop.cjs`, contract | 25 to 30 | M/M/H/L | adopt-later, on an observed double dispatch |
| 16 | Optional `Within:` dispatch deadline | `parseGoal`, `getStatus` | about 8 | M/M/M/L | adopt-later, for unattended runs |
| 17 | Derive the recorded command instead of comparing it | `record`, YAML | 6 to 8 | M/M/H/M | adopt-later |

Ranks 1 to 10 form packet 1: about runner -16 to -19, contract +20 to +24, YAML +9 to +13, roughly +16 product lines net (iteration 20). Deletions land before additions (iteration 18).

## 13. What Wave 2 Changed

- **New:** rank 1 (fix-row verify gate, from an observed failure), rank 2 (the silent-zero counts default in the command), rank 7 (runnable verify cell), rank 10 (intake questions), and three contract sentences (competency question, fake-`after` test, capped rotation as child loop).
- **Dropped or reshaped:** wave 1's runner refusal of rotation rows without findings became the command-layer counts rule. Wave 1's "error messages name the fix" and "add fixtures" folded into each change. "Author from the shape example" became the intake and skeleton. The exclude-stale-rows digest moved from adopt-later to rejected. The claim row shrank to a marker without the `record --claim` match.
- **Reranked:** deletions moved up to land first. Verify equality fell from 3 to 9 because it checks consistency, not strength. The retry fell from 9 to 13 because its true cost is 30 to 36 lines, about double the wave 1 estimate.

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|----------|-------------------|----------|--------------|
| `LoopSubgraphSpecV1`, a `child` column, a depth field, a textual `DONE` exit | Graph runtime we do not have; `--expect` gives the link | `001-agent-swarms/research/research.md:69`; `swarmRuntime.ts:468` | 4 |
| Event-sourced ledger, replay plane, exclude-stale-rows digest | The fold already derives state; the filter breaks `capped` and re-dispatches | `graph-arch/ROADMAP.md:420`; iteration 16 | 1, 6, 16 |
| Lease, fence and version triad, lock file, `record --claim` match | A claim marker is enough, and only when a failure is observed | `graph-arch/grapharc/session/runtime.py:52` | 7, 16 |
| Token, wall-clock, hierarchical and concurrency budgets; attempt ledger | No usage telemetry, no fan-out; executor owns time | `graph-arch/grapharc/runtime/budget.py:48` | 2, 8 |
| A sixth stop or status value; a `fixed >= 1` guard | No new signal; the gate belongs in the verify | iteration 14 | 2, 8, 14 |
| `IterationResultV1` envelope, evidence-bar lint, prose-verify lint | A refused record writes nothing; shape checks are gameable | `005-noaa-paper-and-blog-theory/research/research.md:46` | 5, 9 |
| Marked manual verify, prose exemption from equality | Unchecked self-report; needs the rejected lint | iteration 12 | 12 |
| `record --from-findings`, a table generator, a loop dashboard | Command-layer parse and one status line give the value | iteration 13 | 10, 13 |
| Typed error code registry, policy-compiler lint, coverage graph, dynamic topology | Fix-in-message wording and `after` already cover them | `reference/02-loops-vs-graphs-decision-guide.md:649` | 1, 9 |

## Divergence Map

No divergent pivots ran. Saturated directions: none recorded. Remaining frontier: the items in Open Questions.

## 14. Open Questions

- Study 001 has no verification file, so the child-loop design rests on an unverified study.
- No trial has exercised `status --expect`, the retry bound or the digest warning; their costs are estimates against the current runner.
- `loop.cjs` was changing during the run. Every runner cost should be re-measured against the version the build phase starts from.

## 15. Convergence Report

- Stop reason: maxIterationsReached
- Closeout: `synthesis-closeout.cjs` refused the wave 2 close with `count_only_state_findings_not_reconstructed` (exit 2) and recorded `synthesis_incomplete`. Iteration records count 139 findings; the reducer parsed 135, because iterations 15 and 17 wrote their findings as `### N.` subheadings, which its parser skips, while 14, 16 and 20 over-parse. The findings themselves are present in the iteration files. The config stays `initialized` and the lock is released.
- Total iterations: 20 (wave 1: 1 to 10; wave 2: 11 to 20)
- Questions answered: 18 / 18 by content (Q1 to Q10, W1 to W8). Iteration 20 confirms the reducer ticked the boxes that iteration 18 re-recorded with exact text.
- newInfoRatio, wave 2: 0.88, 0.88, 0.81, 0.83, 0.81, 0.80, 0.79, 0.81, 0.71, 0.60
- Orchestrator spot-checks: 22 citations read against their files. Corrected: `swarmGraph.ts:48` to line 50, `003-graph-arch/research/research.md:89` to line 219, and the eval-engineering line 131 paraphrase. Noted: the trial's false `verified` rows are `loop-state.jsonl` lines 6 and 8, while iteration 11 cites the correction at line 10.

## 16. References

- Iterations: `research/iterations/iteration-001.md` to `iteration-020.md`.
- Wave 1 synthesis: `research/synthesis-wave-1.md`. Steering: `research/steering-wave-2.md`. Final-pass brief: `research/final-pass-brief.md`.
- Resource map: `research/resource-map.md`.
- Built mode: `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`, `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`, `.skilled/commands/deep/assets/deep-loop.yaml`.
