---
title: "Graph Teachings for the Loop Mode: Synthesis"
description: "Consolidated findings from the graph-engineering studies and context repositories on small improvements to the /deep:loop contract, runner and command."
trigger_phrases:
  - "graph teachings synthesis"
  - "deep loop improvement findings"
importance_tier: normal
contextType: research
---

# Graph Teachings for the Loop Mode: Synthesis

Wave 1 synthesis: iterations 1 to 10, executor `cli-opencode` with `opencode-go/deepseek-v4.1-flash` at effort max. The orchestrator spot-checked the citations marked in section 15.

## 1. Executive Summary

The graph-engineering program does not hand the loop mode a runtime to adopt. Its own index calls the P1-P8 artifacts proposed, unimplemented schemas and says the authority plane runs dark, so nothing in the loop mode can cite them as a capability [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/context-index.md:42]. What the program and its source repositories do supply is a set of small, checkable rules, and most of them cost a handful of lines.

The wave 1 answer, by gap:

- **G1 (hidden prerequisite):** allow `after` on every shape and replace the five shape-agreement branches with one rule, rotation if and only if a `repeat:` line exists. Net about minus 14 lines.
- **G2 (nested loop):** a child loop is its own folder with its own `goal.md` cap. The parent item's verify is `loop.cjs status --packet <child> --expect done`, which needs one new `--expect` flag (about 12 to 14 lines).
- **G3 and G8 (stops and budgets):** keep the five stop values. Make the cap and the no-progress exit optional where they cannot fire, add exactly one evidence-bearing retry before `blocked`, and require findings counts on rotation rows so the cap can fire. Reject token, wall-clock, hierarchical and concurrency budgets.
- **G4 and G7 (trust):** bind the recorded `--verify-cmd` to the declared `verify` cell by equality (about 4 to 6 lines). Keep the evidence bar descriptive and say in the contract that a row is a claim, not an observation.
- **G5 (double dispatch):** a `dispatched` row with a claim id is the cheapest fix the sources support, but it costs about 75 lines with tests and no loop has failed this way yet. Adopt later.
- **G6 (contract drift):** stamp a short contract digest on each row and warn on mismatch. Reject event sourcing and replay.
- **G9 (authoring and status):** print the open items as a resume pointer in `status`, print `reason` from `next`, and author from the contract's shape examples. Reject a table generator and a dashboard.

## 2. Method

Ten iterations ran under `--stop-policy=max-iterations`, each reading the tracked studies in the worktree and the gitignored context repositories by absolute path. Every iteration returned findings with a cost, a four-axis rating (operator UX, automation, reliability, effectiveness) and a verdict, as the topic required. All ten passed `verify-iteration.cjs` on the first dispatch. The intent and completion receipts in `dispatch-receipts/` all name `opencode-go/deepseek-v4.1-flash`.

`loop.cjs` was edited by a concurrent trial fixer while this run read it, growing from 864 to 877 lines. Line citations into `loop.cjs` in the iteration files are therefore approximate. This synthesis cites the runner by function name.

## 3. Q10: What to Reject, and When a Graph Is Not Needed

The decision guide sets the graph threshold: use a graph when the work is complex and materially concurrent, with at least three independent verification steps and complex routing, and keep a loop otherwise [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:13]. The runner serializes mutating work and never spawns, so the contract's `graph` shape is the guide's staged loop, sequential with real dependencies, not graph engineering [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:235]. Study 001 puts the chain case on its not-a-graph list [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/findings-plain-language.md:76].

The capstone's single invariant, "a proposal is never permission", already exists here in its smallest useful form: `verified` requires a verify command and exit 0 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/findings-plain-language.md:23]. Study 003 shows why the heavier version does not pay at this scale: a graph's "passed the checks" object is ordinary in-process data that anything can forge [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/findings-plain-language.md:13].

## 4. Q2: Shapes

The sources express a prerequisite as an edge justified by a consumed artifact: an edge is real only when the downstream step needs the upstream result [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:81]. Readiness in `loop.cjs` (`getReadyItems`, `dependencyIsDone`) already uses `after` for every shape, so the checks "list shape does not allow after edges" and "graph shape requires an after edge" in `parseLoop` validate nothing the edges do not say. They manufactured the live trial's G1 failure.

The shape word still earns one job. If it were deleted, a rotation whose author forgot the `repeat:` line would run once and report `done` with no round, cap or no-progress evaluation (iteration 3). So keep the word as a cross-check on the repeat axis only, with the rule `(shape === 'rotation') === hasRepeatLine`.

Rotations need per-instance identity, which study 003 found missing in repeated fan-out [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:219]. The `repeat:` line plus the `area` field already supply it.

## 5. Q3: Stops and Convergence

A real stop condition has three parts: an iteration ceiling, a mechanically measurable quality bar and a cost or time ceiling, enforced as logic rather than prompt text [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/How to Build a Self-Correcting AI Loop That Catches Its Own Mistakes Before You See Them.md:82]. The five stop values already cover the first two, and no source offers a sixth value with a new signal behind it.

Three defects sit inside the current stops:

1. **The cap is dead input for lists and graphs.** `parseGoal` requires a cap for every shape, but `completedRounds` returns 0 unless the shape is a rotation, so `capped` can never fire there.
2. **The no-progress exit is the cap's dead twin** for the same reason (iteration 9).
3. **A rotation can stop `done` without evidence.** `roundFindings` counts a missing `findings` object as zero P0 and zero P1, so a rotation whose rows omit `--p0`, `--p1` and `--fixed` reports `done` after round one. The orchestrator confirmed this reading against `getStatus` and `roundFindings`.

One retry is source-backed: the self-correcting loop stops after the third failed verdict and requires the manager to remember what it tried [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/How to Build a Self-Correcting AI Loop That Catches Its Own Mistakes Before You See Them.md:91]. A retry without new evidence hides the failure for longer [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Harness, Loop, or Graph? Building Reliable Agent Systems at the Right Layer.md:107]. So the retry must carry a note or a changed command.

## 6. Q1: Child Loops

Study 001 models a loop node as `LoopSubgraphSpecV1` with nine fields and terminal verdicts `converged|exhausted|blocked|failed|cancelled`, and treats a textual `DONE` as input, never authority [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/research.md:67] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/research.md:69]. The agent-swarms repository is the concrete case: it clamps a loop node to a default of 3 and a ceiling of 6 iterations [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/swarmGraph.ts:50] and then breaks on any line that reads `DONE` [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/swarmRuntime.ts:468]. The bound is real and the stop is not.

Graphene's expansion makes the parent unclaimable once its children exist, because the children are the work [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/specs/04-execution.md:311].

Of the nine fields only the parent continuation mapping is missing here. The smallest change: the child is its own folder whose `goal.md` cap bounds it, and the parent item's verify is `loop.cjs status --packet <child> --expect done`. Today `status` exits 0 for any valid contract, `blocked` included, so a bare status verify would close a parent over an unfinished child. One contract line limits nesting to a real convergence boundary: a hidden prerequisite is `after`, and a single failure is the retry.

## 7. Q4: State and Replay

The loop already has the useful half of event sourcing: `readState` parses the whole log on every command and `getStatus` folds it, with no materialized projection. Replay cannot repair what a row did not record, as graph-arch's own roadmap admits for truncated strings [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/ROADMAP.md:420]. The real gap is contract identity: study 002 accepts a checkpoint only under exact reducer identity [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:145].

The fix is a short digest of the runner-relevant contract stamped on each row. The cheapest form warns in `status` when the latest rows carry a stale digest (about 6 lines, iteration 1). The fuller form excludes stale rows from the fold and reports the count (about 40 to 50 lines, iteration 6).

## 8. Q5: One Writer and Double Dispatch

`next` writes nothing, so one writer per worktree holds only while one orchestrator drives the loop. GraphARC ships a claim, not a lease: "One runner at a time is a claim, not a lease", and nothing reclaims a session whose runner died [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/session/runtime.py:52]. Graphene's lease is what creates the stale-holder failure its fence then repairs (iteration 7).

The cheapest safe slice is an opt-in `next --claim` that appends a `dispatched` row with a claim id, plus a `record --claim` match. It costs about 40 runner lines, 12 contract lines and 35 test lines. No trial has shown a double dispatch, so the value is preventive.

## 9. Q6: Typed Returns and Evidence

A typed return buys one mechanical check here: the recorded `--verify-cmd` must equal the declared `verify` cell, because `item.verify` is already in scope inside `validateRecordOptions` and unused. Study 005's typed iteration return and its two shape-repair turns are already free in this design, because a refused `record` writes nothing and the refusal is the repair prompt [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/research.md:46].

The evidence bar stays a target, not a checked field. The eval-engineering course says never to reward the shape of an answer: no points for length, keyword presence or citation count [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Eval Engineering: build the gate that lets your agents merge without you (full 6-step course).md:131]. The contract should say the row is a claim, so a parent `--expect` inherits that claim honestly.

## 10. Q7: Budgets

GraphARC's budget names four hard limits, and only the iteration dimension maps to a runner that never spawns [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/runtime/budget.py:48]. Token and cost budgets are counters unless the caller reports usage, and no row carries usage. A finite acyclic list or graph is bounded structurally at two attempts per item once the retry exists. The rotation keeps its cap. Exhaustion must never read as `done`, and `capped` already guarantees that, but `next` hides the reason.

## 11. Q8: Validation and Mutants

The `rejects ...` fixtures in the runner tests already are the mutant corpus the sources ask for. Two validated rules have no fixture, so a refactor that deleted them would pass. GraphARC's bench caught a run that reported `goal_met` while every row had failed [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/bench/README.md:64]. The matching test here is a verdict-parity mutant: drive one state through `status` and `next` and require the same stop. A prose verify cell cannot be caught by a lint without guessing. The equality check is the only honest catch.

## 12. Q9: Authoring, Status and Resume

A run view must say what happened, why and where to resume [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/New/Graph Engineering: from 1 prompt to 100 agents running in one system (full 8-step course).md:130]. `status` gives the first two. Printing the open items it already computes gives the third, and resume is then `status` followed by `next`. Authors should start from the contract's shape examples, the way the graph-engineering-master workflows start from one anchor block the others build on [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md:7].

## 13. Ranked Recommendations (wave 1)

Ranked by value per cost. Ratings are UX / automation / reliability / effectiveness.

| Rank | Change | Where | Cost | Rating | Verdict |
|------|--------|-------|------|--------|---------|
| 1 | `next` prints `reason` beside `stop` | `loop.cjs` `runRunner` next branch | 1 line + 1 contract sentence | H/H/M/L | adopt-now |
| 2 | Error messages name the fix | `loop.cjs` `addError` call sites | text only | H/M/L/L | adopt-now |
| 3 | `record` refuses a `--verify-cmd` that differs from the declared verify (trimmed equality) | `validateRecordOptions` | 4-6 lines + 2 tests | M/M/H/M | adopt-now |
| 4 | `after` legal on every shape; one rotation-iff-repeat rule replaces five branches | `parseLoop` agreement block, contract table section | net -14 lines | H/H/H/M | adopt-now |
| 5 | Cap and no-progress exit optional for non-repeat shapes | `parseGoal`, contract Loop section | ~4 lines + 1 sentence | H/N/M/L | adopt-now |
| 6 | Rotation rows must carry findings counts | `validateRecordOptions` | ~4 lines + 1 sentence | M/M/H/H | adopt-now |
| 7 | `status` prints the open items as the resume pointer | `getStatus`, `runRunner` | 10-15 lines | H/H/M/M | adopt-now |
| 8 | Child loop: `status --expect <stops>` exits 1 on mismatch | `parseRunnerArgs`, `runRunner` status branch | 12-14 lines + 3 tests | M/H/H/H | adopt-now |
| 9 | One evidence-bearing retry before `blocked` | `getStatus`, `validateRecordOptions` | 15-20 lines | H/H/H/H | adopt-now |
| 10 | Contract sentences: graph means serial dependency order; a row is a claim; evidence bar is descriptive; nest only real convergence; child cap is the child's ceiling | `loop-contract.md` | ~6 lines | M/L/M/M | adopt-now |
| 11 | Tests: fixtures for the two uncovered rules and a status/next parity mutant | `scripts/tests/` | ~20 test lines | L/L/H/M | adopt-now |
| 12 | Author from the shape example | `deep-loop.yaml` `step_draft_packet` | 1-2 lines | H/M/L/M | adopt-now |
| 13 | Contract digest on rows, warn on mismatch | `record`, `getStatus` | ~6 lines (warn) | M/M/H/M | adopt-now (warn); adopt-later (exclude stale rows, 40-50 lines) |
| 14 | Opt-in `next --claim` dispatched row with `record --claim` match | `loop.cjs`, contract | ~40 + 12 + 35 lines | M/M/H/L | adopt-later, when a double dispatch is observed |
| 15 | Delete the self-reported `--diff-read` flag | `parseRunnerArgs`, row writer | -6 lines | L/L/M/L | adopt-later |
| 16 | Optional `Within:` dispatch deadline | `parseGoal`, `getStatus` | ~8 lines | M/M/M/L | adopt-later, only for unattended runs |

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|----------|-------------------|----------|--------------|
| `LoopSubgraphSpecV1` and a child graph runtime | Assumes a graph runtime and parent/child causation that do not exist; only the continuation mapping is missing | `001-agent-swarms/research/research.md:67` | 4 |
| A seventh `child` column in `loop.md` | 50-70 lines and a format break for a link `status --expect` already gives | `graphene-main/specs/04-execution.md:311` | 4 |
| A textual `DONE` exit and a nesting depth field | Self-declared stop; child folders are authored, not spawned | `agent-swarms/src/lib/swarmRuntime.ts:468` | 4 |
| Event-sourced ledger and replay plane | The fold already derives state; replay cannot repair unrecorded data | `graph-arch/ROADMAP.md:420` | 1, 6 |
| Lease, fence/version triad, separate lock file | The lease creates the failure the fence repairs; a claim row is enough | `graph-arch/grapharc/session/runtime.py:52` | 7 |
| Hierarchical, concurrency, token and wall-clock budgets | No fan-out, no usage telemetry, executor owns time | `graph-arch/grapharc/runtime/budget.py:48` | 2, 8 |
| A sixth stop value | No new signal behind it | blog self-correcting loop:82 | 2, 8 |
| `IterationResultV1` envelope and repair budget | A refused record already writes nothing | `005-noaa-paper-and-blog-theory/research/research.md:46` | 5 |
| Evidence-bar lint or prose verify lint | Goodhart risk; equality is the only honest check | eval-engineering blog:131 | 5, 9 |
| Typed error code registry and promotion ladder | Fix-in-message wording gives the value | `003-graph-arch/research/research.md:101` | 9 |
| Loop dashboard, table generator, coverage graph, dynamic topology | One status line, shape examples and `after` already cover them | `reference/02-loops-vs-graphs-decision-guide.md:649` | 1, 10 |
| Policy compiler lint for `loop.md` | Trust-domain build the study warns against | `003-graph-arch/research/findings-plain-language.md:13` | 1 |

## Divergence Map

No divergent pivots ran. Saturated directions: none recorded. Remaining frontier: none; wave 2 is steered by `steering-wave-2.md`.

## 14. Open Questions

- Is the contract digest worth the fuller exclude-stale-rows form, or does a warning suffice?
- Should `next --claim` wait for an observed double dispatch?
- Does the retry need a distinct status value, or does a second `failed` row on the same unit suffice?
- Wave 1 cited study 004, `handover.md`, `reference/01` and `reference/03` thinly or not at all.

## 15. Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 10
- Questions answered: 10 / 10 by content. The reducer ticked 9 / 10: iteration 1 answered Q10 (section 3 here), but its record's question text did not match the strategy line exactly, so the box stayed open. The closeout event was recorded with 10.
- newInfoRatio by iteration: 0.86, 0.92, 0.80, 0.83, 0.83, 0.92, 0.83, 0.81, 0.81, 0.90
- Orchestrator spot-check: `reference/02` line 13, `001-agent-swarms/research/research.md` lines 67 and 69, `swarmRuntime.ts` line 468, graphene `04-execution.md` lines 302 and 311, GraphARC `session/runtime.py` line 52 and `bench/README.md` line 64 match their claims. `swarmGraph.ts:48` is a comment line; the constants are at lines 50 and 51, corrected above. `003-graph-arch/research/research.md:89` describes approval mechanisms, not fan-out identity; the identity claim is at line 219, corrected above. The eval-engineering line 131 paraphrase was reworded to its actual text. `loop.cjs` line citations in the iteration files drift because the file changed during the run.

## 16. References

- Iteration files: `research/iterations/iteration-001.md` to `iteration-010.md`.
- Resource map: `research/resource-map.md`.
- Built mode: `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`, `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`, `.skilled/commands/deep/assets/deep-loop.yaml`.
