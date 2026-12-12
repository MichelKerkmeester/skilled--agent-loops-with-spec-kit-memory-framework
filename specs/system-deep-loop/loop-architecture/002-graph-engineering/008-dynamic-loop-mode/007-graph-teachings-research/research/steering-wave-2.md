---
title: "Steering for Wave 2"
description: "What wave 1 settled, where it is thin against the operator priorities, and the focused questions wave 2 works."
trigger_phrases:
  - "wave 2 steering"
importance_tier: normal
contextType: research
---

# Steering for Wave 2

Wave 2 is iterations 11 to 20 of the same lineage. It supplements wave 1 and does not repeat it. Read `research/synthesis-wave-1.md` before starting any iteration.

## 1. Settled in wave 1 (do not re-research)

- **Q10 rejection list.** No graph runtime, P1-P8 artifact, authority plane, event-sourced ledger, lease, fence, policy compiler, coverage graph, dashboard, table generator, sixth stop value or token, wall-clock, hierarchical or concurrency budget.
- **Q2 shapes.** `after` is legal on every shape. One rule, rotation if and only if a `repeat:` line exists, replaces five agreement branches.
- **Q3 and Q7 stops and budgets.** Keep the five stop values. The cap and no-progress exit are dead for lists and graphs. A rotation whose rows omit findings stops `done` after round one. One evidence-bearing retry before `blocked` is the only new budget.
- **Q1 child loops.** A child folder with its own cap, closed by the parent verify `loop.cjs status --packet <child> --expect done`.
- **Q6 trust.** `record` should refuse a `--verify-cmd` that differs from the declared verify. The evidence bar stays descriptive.
- **Q9 status.** `next` should print `reason`, and `status` should print the open items.

## 2. Where wave 1 is thin

| Gap | Why it matters |
|-----|----------------|
| No verification file was read. Each study from 002 on has `research/verification-deepseek-v4-pro.md`, and study 003 was sent back for rework | An adopt-now recommendation may lean on a claim the verifier corrected |
| Study 004 was cited once; `handover.md`, `reference/01` and `reference/03` not at all; `007-expansive-depth-mode` once | Criterion: every study and source must be mined, not just touched |
| The automation axis got one answer, "author from the shape example" | The operator asked for a loop that drafts, runs and stops itself with less effort |
| Effectiveness was argued from sources, never from our own trials | `006-live-trials/scratch/trials/` holds real loop runs with their friction |
| Costs disagree or are guesses: the contract digest is 6 lines in iteration 1 and 40 to 50 in iteration 6; the retry is "15 to 20 lines" with no status design | The ranking is by value per cost, so a wrong cost reorders it |
| Deletion was found only by accident (`--diff-read`, dead cap) | The operator prefers deleting and simplifying over adding |
| The equality check has an unexamined UX cost: the bots trials wrote prose in the verify column | A check that refuses every prose verify could make authoring harder, not easier |

## 3. Wave 2 questions

Each iteration works one or two of these. Cite the runner by function name (`getStatus`, `validateRecordOptions`, `parseLoop`, `parseGoal`, `getReadyItems`, `runRunner`), because a concurrent trial fixer edits `loop.cjs` and its line numbers drift. Cite context repository files by absolute path.

- **W1. Counter-check.** Read the verification files of studies 002 to 006 and the tensions in `006-cross-study-integration/research/research.md`. Does any wave 1 adopt-now recommendation rest on a claim the verifier corrected, weakened or contradicted? Name each and say whether its verdict changes.
- **W2. Automation.** How can `/deep:loop` draft the goal `Loop:` row and `loop.md` from the situation, and fill the `--p0`, `--p1` and `--fixed` counts from the executor's output, with fewer operator steps? Mine `context/graph-engineering-master` (SKILL, WORKFLOWS), `context/agent-swarms` templates, the blog posts on building the whole pipeline in one sitting and on running a fleet, and `reference/03-graph-primitives-and-snippets.md`. Give the exact change to `deep-loop.yaml` or `loop.md` (the command) and its cost.
- **W3. Effectiveness from our own trials.** Read, never edit, `008-dynamic-loop-mode/006-live-trials/scratch/trials/` (`contracts-run.md`, `run-1-verify-build/` and `run-2-review-rotation/` goal, loop, state and logs). Which friction actually happened, and which wave 1 change would have prevented it? Re-rank the wave 1 list by observed failure.
- **W4. Deletion pass.** What can be removed from the contract, runner or command without losing a stop or a guarantee: the `repaired` status, `--diff-read`, the `fixed` count, the `executor` column's role, the shape word, the mandatory cap? Price each removal in lines.
- **W5. Retry design.** Specify the one retry exactly: which row shape marks the first failure, what counts as new evidence, how it interacts with `repaired` and with rotation rounds, and the true line cost after reading `getStatus` and `validateRecordOptions`.
- **W6. Settle two costs.** The contract digest: warn-only or exclude stale rows, and its real cost. The claim row for double dispatch: is there a cheaper alternative, such as `status` naming the last unrecorded dispatch, or does it stay adopt-later?
- **W7. Equality versus prose verify.** Given the bots trials' prose verify cells, should the contract require a runnable verify command, allow a marked manual verify, or keep prose and skip equality for it? Use study 004's competency-question method and study 005's evaluation layers. Pick the option with the best UX at the lowest cost.
- **W8. Unmined sources.** Mine study 004, `handover.md`, `reference/01`, `reference/03` and `007-expansive-depth-mode` for any teaching wave 1 missed, for example competency questions as an evidence bar or frontier admission as a child-loop rule. Apply the anti-overengineering rule.

## 4. Rules that still bind

The operator priorities and the anti-overengineering rule in the topic still decide every verdict. Every recommendation carries a cost in lines or files, a four-axis rating and an adopt-now, adopt-later or reject verdict. Overengineering is a reason to reject.
