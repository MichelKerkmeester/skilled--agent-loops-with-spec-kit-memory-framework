---
title: Deep Research Dashboard
description: Auto-generated reducer view over the research packet.
---

# Deep Research Dashboard - Session Overview

Auto-generated from JSONL state log, iteration files, findings registry, and strategy state. Never manually edited.

<!-- ANCHOR:overview -->
## 1. OVERVIEW

Reducer-generated observability surface for the active research packet.

<!-- /ANCHOR:overview -->
<!-- ANCHOR:status -->
## 2. STATUS
- Topic: Design research for a new system-deep-loop mode with its own command: a DYNAMIC loop that is set up on the spot from the situation (iterative improvement, refinement, review, research, or a mix shaped as a graph of work items), nests easily inside a spec-kit packet, phase child or goal, and does NOT need the large pre-defined machinery of /deep:research and /deep:review. The loop's shape (stages, rotation, executors, evidence bar, stop rule) is decided per run, not hard-coded per mode. Operator words: "Create on the fly graph loop style or iterative graph improvement, refinement, review, research loops, etc. through goals or something else that can be nested easily within our speckit system without needing a lot of pre-defined systems and logic like deep review and deep research but be more dynamic and able to create on the spot based on the situation."

Answer these ten questions, each with [SOURCE: path:line] evidence from this repository. Do not modify any file outside your own iteration artifacts.

1. PRIMITIVES. What already exists that a dynamic loop can compose instead of rebuilding? For each say what it gives and what it lacks: goal.md and the goal hooks (goal.cjs packet; .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs and its loop_cap rule), phase children, cycles.md-style logs, the deep-loop runtime JSONL state and convergence code (.skilled/skills/system-deep-loop/runtime/), CLI fan-out (runtime/scripts/fanout-run.cjs), validate.sh, generate-context.js continuity.
2. CONTRACT. What is the smallest loop spec a run can be created from on the spot: nodes or stages, edges or order, executor per node, evidence bar, per-round verify step, round cap, no-progress exit, convergence? Should it be a section in goal.md, a small YAML or JSON file in the packet, or command arguments?
3. GRAPH VS ROTATION. When is a dependency graph of work items right, when an area rotation (the bots 004 cycle pattern), when a plain list? Can one shape cover all three?
4. RETIRED MODES. specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes removed agent-improvement and model-benchmark. What made them costly, and how does a dynamic mode avoid the same fate?
5. BOUNDING. How do the fixes in specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops (stable finding identity, round caps, scope rules, lineage reaping, the rest) apply to a loop whose shape is invented per run?
6. VERIFICATION OWNERSHIP. Workers report "complete" while defects remain (in the bots build, one worker's guard fix would have re-queued a run on every later answer; the orchestrator caught it only by reading the diff). How does the mode make orchestrator-side verification the default rather than optional?
7. NESTING. How does a loop started inside a packet, phase child or goal record its state, survive compaction and session hand-over, and close cleanly? Cover the continuity writer (generate-context.js), session-handover (.skilled/hooks/session-handover/) and the goal posture rule.
8. CONCURRENCY. Several workers in one shared worktree made each other's scope checks lie (git status showed other phases' files). Serial, isolated worktrees or per-node file locks: what is the smallest rule that works?
9. WIRING COST. Adding a mode touches mode-registry.json, hub-router.json, ROUTER.md, command-metadata.json, the advisor and every runtime's command mirror. What is the minimum honest set, per .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md and /create:skill-parent's rules?
10. FIT. Name the command (for example /deep:loop) and its modes (:auto, :confirm). How does it differ from /deep:research and /deep:review without duplicating them? Should those two eventually become presets of the new mode, or stay separate?

Read first: .skilled/skills/system-deep-loop/ (SKILL.md, ROUTER.md, mode-registry.json whose extensions.runtime-loop block allows custom backends with a null runtimeLoopType, hub-router.json, runtime/); .skilled/commands/deep/research.md, review.md and assets/deep-research.yaml (the machinery to avoid copying); specs/system-deep-loop/loop-architecture/ 001-deep-loop-innovation, 002-graph-engineering (graph-shaped dispatch, still in progress), 003-deprecate-improvement-modes, 007-bounded-re-review-loops; specs/system-deep-loop/z_archive/ 023-deep-loop-workflows, 029-deep-loop-runtime, 030-deep-loop-unification, 004-sk-deep-agent-improvement, 006-deep-skill-evolution; .skilled/skills/sk-doc/sk-create-goal/SKILL.md and references/authoring-standards.md section 4 (review loops, round caps, no-progress exits).

Two hand-rolled loops the mode must be able to express are copied read-only into specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/ (see its README.md): 004/ is an overnight area-rotation loop (runtime, docs, commands, CLI UX, tests) with a review fan-out and fixes per cycle and one cycles.md row per cycle; 005/ is a 30-iteration research fan-out with two 5-iteration follow-ups as child packets (because --extend is refused on a fan-out run), a combined synthesis, and eight build phases run as dependency waves of DeepSeek workers verified by the orchestrator; 005-011/ is the open-work loop that closes open items, updates playbook and catalog, tests through scenarios, then refines by area rotation until convergence.

Hypotheses from the operator's last session, VERIFY each before relying on it: fan-out refuses --extend (step_reject_extend_with_fanout in deep-research.yaml); a recursion guard refuses cli-claude-code while a Claude session is an ancestor (override SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1); a Vibe worker in the read-only sandbox cannot write, a build needs --add-dir plus --auto-approve; worker briefs with literal line numbers go stale after an earlier wave edits the file, so briefs should name symbols; verify commands can misfire, so a loop needs a way to repair a check without hiding a real failure; answer-recording hooks wrote operator answers into unrelated packets in the session's start checkout, so a nested loop must bind state to the right packet and checkout.

Evidence bar for every recommendation (five parts): a concrete failure; path:line evidence; why the current guard misses it; the smallest change; a check against the decision records. Anything short of that is an OBSERVATION, not a recommendation. No overengineering: a mode that only renames /deep:research fails, and so does a new framework where goals plus a small loop spec would do. Prefer composing existing primitives.
- Started: 2026-12-10T17:33:32.359Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: fanout-a-opencode-go-1796923822082-1a8tdu
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | PRIMITIVES and CONTRACT: which existing primitives a dynamic loop can compose, and what the smallest loop spec is | architecture | 0.83 | 8 | complete |
| 2 | GRAPH VS ROTATION and RETIRED MODES: shape selection for list, rotation and dependency graph, and the cost that retired two modes | architecture | 0.78 | 8 | complete |
| 3 | BOUNDING and VERIFICATION OWNERSHIP: how bounded re-review fixes and orchestrator verification apply to a shape invented per run | verification | 0.80 | 9 | complete |
| 4 | NESTING and CONCURRENCY: state, compaction and hand-over survival for a nested loop, and the smallest honest worktree rule | continuity | 0.82 | 9 | complete |
| 5 | WIRING COST and FIT: the minimum honest surface set for a new mode and the command's place beside research and review | wiring | 0.80 | 9 | complete |

- iterationsCompleted: 5
- keyFindings: 43
- openQuestions: 0
- resolvedQuestions: 10

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 10/10
- [x] PRIMITIVES: What already exists that a dynamic loop can compose instead of rebuilding, and what does each primitive give and lack?
- [x] CONTRACT: What is the smallest loop spec a run can be created from on the spot, and where should it live?
- [x] GRAPH VS ROTATION: When is a dependency graph right, when an area rotation, when a plain list, and can one shape cover all three?
- [x] RETIRED MODES: What made agent-improvement and model-benchmark costly, and how does a dynamic mode avoid the same fate?
- [x] BOUNDING: How do the bounded re-review-loop fixes apply to a loop whose shape is invented per run?
- [x] VERIFICATION OWNERSHIP: How does the mode make orchestrator-side verification the default rather than optional?
- [x] NESTING: How does a loop inside a packet, phase child or goal record state, survive compaction and hand-over, and close cleanly?
- [x] CONCURRENCY: What is the smallest rule that keeps scope checks honest when several workers share a worktree?
- [x] WIRING COST: What is the minimum honest set of registry, router, command metadata, advisor and mirror changes for a new mode?
- [x] FIT: What should the command be called, and how does it differ from /deep:research and /deep:review without duplicating them?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: █▇▅▄▂▁▂▂▃▄▄▅▅▆▆▆▆▅▄▄
- score sparkline: █▇▅▄▂▁▂▂▃▄▄▅▅▆▆▆▆▅▄▄
- Last 3 ratios: 0.80 -> 0.82 -> 0.80
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.80
- coverageBySources: {"code":61,"other":49}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Reusing `deep-research-config.json` as the generic loop spec: rejected because it is reducer-owned, mode-bound, and has no field for nodes, edges or executor-per-node; copying it would recreate the machinery the operator asked to avoid. (iteration 1)
- Searching for an existing generic loop-spec file under `.skilled/skills/system-deep-loop/`: the registry has only `research` and `review` modes, and `runtimeLoopType` is validated against exactly those two. A new generic file has to be introduced, not found. (iteration 1)
- Treating `goal.md` alone as the loop contract: rejected because the durable slice is capped at 4,000 characters and the Log is explicitly volatile, so per-round state cannot be read back reliably. (iteration 1)
- Always using a dependency graph: rejected because the repository's graph research explicitly bounds graphs to complex/high-concurrency work and the bots Stage 1 closure is a plain list. (iteration 2)
- Looking for a generic graph executor already wired into `system-deep-loop`: the runtime exposes only `research` and `review`; no generic graph runner exists, so the graph must be expressed in the loop contract. (iteration 2)
- Modeling the area rotation as an arbitrary graph cycle: rejected because a rotation is a bounded repeat over a stage list; a cycle edge forces a counter and an exit anyway, so the `repeat` block is the smaller contract. (iteration 2)
- Registering one mode per shape (`/deep:graph`, `/deep:rotation`, `/deep:list`): rejected by the deprecation evidence, which prices each extra mode at hundreds of files and a multi-phase retirement. (iteration 2)
- Applying the bounded re-review fixes by copying the review workflow: rejected because the fixes are contracts (identity, cap, scope, reap, retention), not review-only code; a dynamic loop needs them per shape, not a second review workflow. (iteration 3)
- Relying on the worker's own `status: complete`: rejected by the exit-0-with-nothing-written case and by the leaf fix the orchestrator had to refute. (iteration 3)
- Searching the deep-research workflow for a semantic verification step: `post_dispatch_validate` is artifact-and-schema only, so there is no existing hook to reuse for defect-level verification. (iteration 3)
- Searching this checkout for the operator's exact "guard fix would re-queue a run on every later answer" defect: no matching record in the copied loops or the packet. It remains an unverified observation, not evidence. (iteration 3)
- Treating the goal lint as sufficient bounding: rejected because it only scans goal Decisions and Completion Criteria; a packet-file contract can bypass it unless the mode validates the contract itself. (iteration 3)
- Carrying loop state only in the goal: rejected because the goal durable slice is capped and the goal carry-over deliberately carries only the packet goal, not run history. (iteration 4)
- Looking for a conflict-safety substrate in the fan-out runtime: the explicit rejection messages and the forced flat pool show there is none, so a dynamic mode must not assume one. (iteration 4)
- Per-file locks as the isolation rule: rejected because `git status` and the scope check are worktree-wide; a lock cannot stop an unrelated file from appearing. (iteration 4)
- Trusting the process cwd to bind state to the packet: rejected by the decision-capture worktree behavior, which queues in the start checkout while the save runs elsewhere. (iteration 4)
- A new `runtimeLoopType`: rejected because the registry already documents `null` for a custom backend and `convergence.cjs` accepts only `research|review`. (iteration 5)
- Adding the mode as a fourth lexical identity with its own advisor entry: rejected by the one-identity rule and the retired-mode cost. (iteration 5)
- Looking for a command-mirror generator that writes every runtime in one call: the reference names separate sync scripts per runtime, so the build must run each or the CI check will report the missing trees. (iteration 5)
- Making `/deep:research` and `/deep:review` presets in the first build: rejected because their migration cost matches the retired-mode program and gains nothing a user can see. (iteration 5)
- Registering the loop as `lexical`: rejected because it adds permanent advisor projection and drift-guard maintenance for no routing benefit; `metadata` is the documented default for new hubs and surfaces. (iteration 5)

<!-- /ANCHOR:dead-ends -->
<!-- ANCHOR:divergent-pivots -->
## 6A. DIVERGENT PIVOTS
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergent-pivots -->
<!-- ANCHOR:next-focus -->
## 7. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 8. ACTIVE RISKS
- None active beyond normal research uncertainty.

<!-- /ANCHOR:active-risks -->
<!-- ANCHOR:blocked-stops -->
## 9. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 10. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: [Not recorded]
- graphBlockers: none recorded

<!-- /ANCHOR:graph-convergence -->
