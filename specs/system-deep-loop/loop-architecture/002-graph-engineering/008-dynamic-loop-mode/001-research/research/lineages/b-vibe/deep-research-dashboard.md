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
- Topic: Design research for a new system-deep-loop mode with its own command: a DYNAMIC loop that is set up on the spot from the situation (iterative improvement, refinement, review, research, or a mix shaped as a graph of work items), nests easily inside a spec-kit packet, phase child or goal, and does NOT need the large pre-defined machinery of /deep:research and /deep:review. The loop's shape (stages, rotation, executors, evidence bar, stop rule) is decided per run, not hard-coded per mode. Operator words: "Create on the fly graph loop style or iterative graph improvement, refinement, review, research loops, etc. through goals or something else that can be nested easily within our speckit system without needing a lot of pre-defined systems and logic like deep review and deep research but be more dynamic and able to create on the spot based on the situation." Answer these ten questions, each with [SOURCE: path:line] evidence from this repository. Do not modify any file outside your own iteration artifacts. 1. PRIMITIVES. What already exists that a dynamic loop can compose instead of rebuilding? For each say what it gives and what it lacks: goal.md and the goal hooks (goal.cjs packet; .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs and its loop_cap rule), phase children, cycles.md-style logs, the deep-loop runtime JSONL state and convergence code (.skilled/skills/system-deep-loop/runtime/), CLI fan-out (runtime/scripts/fanout-run.cjs), validate.sh, generate-context.js continuity. 2. CONTRACT. What is the smallest loop spec a run can be created from on the spot: nodes or stages, edges or order, executor per node, evidence bar, per-round verify step, round cap, no-progress exit, convergence? Should it be a section in goal.md, a small YAML or JSON file in the packet, or command arguments? 3. GRAPH VS ROTATION. When is a dependency graph of work items right, when an area rotation (the bots 004 cycle pattern), when a plain list? Can one shape cover all three? 4. RETIRED MODES. specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes removed agent-improvement and model-benchmark. What made them costly, and how does a dynamic mode avoid the same fate? 5. BOUNDING. How do the fixes in specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops (stable finding identity, round caps, scope rules, lineage reaping, the rest) apply to a loop whose shape is invented per run? 6. VERIFICATION OWNERSHIP. Workers report "complete" while defects remain (in the bots build, one worker's guard fix would have re-queued a run on every later answer; the orchestrator caught it only by reading the diff). How does the mode make orchestrator-side verification the default rather than optional? 7. NESTING. How does a loop started inside a packet, phase child or goal record its state, survive compaction and session hand-over, and close cleanly? Cover the continuity writer (generate-context.js), session-handover (.skilled/hooks/session-handover/) and the goal posture rule. 8. CONCURRENCY. Several workers in one shared worktree made each other's scope checks lie (git status showed other phases' files). Serial, isolated worktrees or per-node file locks: what is the smallest rule that works? 9. WIRING COST. Adding a mode touches mode-registry.json, hub-router.json, ROUTER.md, command-metadata.json, the advisor and every runtime's command mirror. What is the minimum honest set, per .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md and /create:skill-parent's rules? 10. FIT. Name the command (for example /deep:loop) and its modes (:auto, :confirm). How does it differ from /deep:research and /deep:review without duplicating them? Should those two eventually become presets of the new mode, or stay separate? Read first: .skilled/skills/system-deep-loop/ (SKILL.md, ROUTER.md, mode-registry.json whose extensions.runtime-loop block allows custom backends with a null runtimeLoopType, hub-router.json, runtime/); .skilled/commands/deep/research.md, review.md and assets/deep-research.yaml (the machinery to avoid copying); specs/system-deep-loop/loop-architecture/ 001-deep-loop-innovation, 002-graph-engineering (graph-shaped dispatch, still in progress), 003-deprecate-improvement-modes, 007-bounded-re-review-loops; specs/system-deep-loop/z_archive/ 023-deep-loop-workflows, 029-deep-loop-runtime, 030-deep-loop-unification, 004-sk-deep-agent-improvement, 006-deep-skill-evolution; .skilled/skills/sk-doc/sk-create-goal/SKILL.md and references/authoring-standards.md section 4 (review loops, round caps, no-progress exits). Two hand-rolled loops the mode must be able to express are copied read-only into specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/ (see its README.md): 004/ is an overnight area-rotation loop (runtime, docs, commands, CLI UX, tests) with a review fan-out and fixes per cycle and one cycles.md row per cycle; 005/ is a 30-iteration research fan-out with two 5-iteration follow-ups as child packets (because --extend is refused on a fan-out run), a combined synthesis, and eight build phases run as dependency waves of DeepSeek workers verified by the orchestrator; 005-011/ is the open-work loop that closes open items, updates playbook and catalog, tests through scenarios, then refines by area rotation until convergence. Hypotheses from the operator's last session, VERIFY each before relying on it: fan-out refuses --extend (step_reject_extend_with_fanout in deep-research.yaml); a recursion guard refuses cli-claude-code while a Claude session is an ancestor (override SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1); a Vibe worker in the read-only sandbox cannot write, a build needs --add-dir plus --auto-approve; worker briefs with literal line numbers go stale after an earlier wave edits the file, so briefs should name symbols; verify commands can misfire, so a loop needs a way to repair a check without hiding a real failure; answer-recording hooks wrote operator answers into unrelated packets in the session's start checkout, so a nested loop must bind state to the right packet and checkout. Evidence bar for every recommendation (five parts): a concrete failure; path:line evidence; why the current guard misses it; the smallest change; a check against the decision records. Anything short of that is an OBSERVATION, not a recommendation. No overengineering: a mode that only renames /deep:research fails, and so does a new framework where goals plus a small loop spec would do. Prefer composing existing primitives.
- Started: 2026-12-10T17:34:11.800Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: fanout-b-vibe-1796923822082-1a8tdu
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
| 1 | Primitives a dynamic loop can compose, and the smallest on-the-spot loop spec | architecture | 0.90 | 10 | complete |
| 2 | Graph versus rotation versus plain list, and the cost that retired two modes | architecture | 0.92 | 9 | complete |
| 3 | Bounding fixes applied to an invented shape, and who owns node verification | architecture | 0.88 | 11 | complete |
| 4 | Nesting across compaction and hand-over, and the smallest honest concurrency rule | architecture | 0.86 | 9 | complete |
| 5 | Wiring cost, fit, and the operator hypotheses verified one by one | wiring | 0.90 | 11 | complete |

- iterationsCompleted: 5
- keyFindings: 50
- openQuestions: 1
- resolvedQuestions: 9

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 9/10
- [x] PRIMITIVES: which existing artifacts can a dynamic loop compose instead of rebuilding (goal.md and goal hooks, phase children, cycles.md logs, deep-loop runtime state and convergence, CLI fan-out, validate.sh, generate-context.js), and what does each lack?
- [x] GRAPH VS ROTATION: when is a dependency graph of work items right, when an area rotation, when a plain list, and can one shape cover all three?
- [x] RETIRED MODES: what made agent-improvement and model-benchmark costly in specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes, and how does a dynamic mode avoid the same fate?
- [x] BOUNDING: how do the fixes in specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops apply to a loop whose shape is invented per run?
- [x] VERIFICATION OWNERSHIP: how does the mode make orchestrator-side verification the default rather than optional, given workers that report complete while defects remain?
- [x] NESTING: how does a loop started inside a packet, phase child or goal record its state, survive compaction and session hand-over, and close cleanly?
- [x] CONCURRENCY: what is the smallest rule (serial, isolated worktrees, per-node file locks) that keeps concurrent workers from making each other scope checks lie?
- [x] WIRING COST: what is the minimum honest set of registry, router, metadata and mirror files a new mode must touch, per skill-hub-routing.md and the create:skill-parent rules?
- [x] FIT: what should the command and its modes be called, how does it differ from /deep:research and /deep:review without duplicating them, and should those two become presets of the new mode?
- [ ] CONTRACT: what is the smallest on-the-spot loop spec (nodes, edges, executor per node, evidence bar, per-round verify, round cap, no-progress exit, convergence) and where should it live (goal.md section, small YAML or JSON in the packet, or command arguments)? [legacy-import]

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 1
- [ ] CONTRACT: what is the smallest on-the-spot loop spec (nodes, edges, executor per node, evidence bar, per-round verify, round cap, no-progress exit, convergence) and where should it live (goal.md section, small YAML or JSON in the packet, or command arguments)?

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▆▆▇▇██▇▆▅▄▃▃▂▂▁▂▃▄▅▆
- score sparkline: ▆▆▇▇██▇▆▅▄▃▃▂▂▁▂▃▄▅▆
- Last 3 ratios: 0.88 -> 0.86 -> 0.90
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.90
- coverageBySources: {"code":56,"other":11}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Proposing a new loop-spec file format before checking the goal lint. The lint already covers cap and (iteration 1)
- Reading `goal.md` as prose only. It is the linted durable directive, so any new loop-spec surface (iteration 1)
- Treating the deep-research YAML as the reusable substrate. Its per-iteration prompt pack, gateway (iteration 1)
- Reusing the retired modes' host pattern: a mode with its own packet and loop host is the exact shape (iteration 2)
- Treating "graph" and "rotation" as different features. They differ by one field, the declared edge, (iteration 2)
- Using the graph as the universal shape. It buys dependency ordering and coverage-based stopping, and (iteration 2)
- Reading the bounded packet's decision record for the five fixes. It holds two operator decisions about (iteration 3)
- Relying on the completion-evidence hook as the verification gate. It never blocks, so a loop that (iteration 3)
- Reusing the three-generation cap as a constant for every shape. It is a policy measured against one (iteration 3)
- Looking for a literal "posture" rule by that name. The behavior exists as the goal's durable-versus-log (iteration 4)
- Per-node file locks as the default. The failure was not two writers to one file; it was readers seeing a (iteration 4)
- Relying on the worktree guard. It warns and the incident still happened. (iteration 4)
- Converting `/deep:research` and `/deep:review` into presets of the new mode. Each owns a workflow YAML of (iteration 5)
- Looking for a gate that covers all eleven surfaces. None exists, and the reference says so explicitly: (iteration 5)
- Registering the dynamic mode as `lexical`. It would add the advisor projection maps and their drift (iteration 5)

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
None: this lineage's iteration budget is spent. The synthesis consolidates the ten answers, the recommendation ranking under the five-part evidence bar, the loop-spec contract and the later-phase proposal.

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
