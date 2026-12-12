---
title: "Resource Map — Design research for a new system-deep-loop mode with its own command: a DYNAMIC loop that is set up on the spot from the situation (iterative improvement, refinement, review, research, or a mix shaped as a graph of work items), nests easily inside a spec-kit packet, phase child or goal, and does NOT need the large pre-defined machinery of /deep:research and /deep:review. The loop's shape (stages, rotation, executors, evidence bar, stop rule) is decided per run, not hard-coded per mode. Operator words: \"Create on the fly graph loop style or iterative graph improvement, refinement, review, research loops, etc. through goals or something else that can be nested easily within our speckit system without needing a lot of pre-defined systems and logic like deep review and deep research but be more dynamic and able to create on the spot based on the situation.\" Answer these ten questions, each with [SOURCE: path:line] evidence from this repository. Do not modify any file outside your own iteration artifacts. 1. PRIMITIVES. What already exists that a dynamic loop can compose instead of rebuilding? For each say what it gives and what it lacks: goal.md and the goal hooks (goal.cjs packet; .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs and its loop_cap rule), phase children, cycles.md-style logs, the deep-loop runtime JSONL state and convergence code (.skilled/skills/system-deep-loop/runtime/), CLI fan-out (runtime/scripts/fanout-run.cjs), validate.sh, generate-context.js continuity. 2. CONTRACT. What is the smallest loop spec a run can be created from on the spot: nodes or stages, edges or order, executor per node, evidence bar, per-round verify step, round cap, no-progress exit, convergence? Should it be a section in goal.md, a small YAML or JSON file in the packet, or command arguments? 3. GRAPH VS ROTATION. When is a dependency graph of work items right, when an area rotation (the bots 004 cycle pattern), when a plain list? Can one shape cover all three? 4. RETIRED MODES. specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes removed agent-improvement and model-benchmark. What made them costly, and how does a dynamic mode avoid the same fate? 5. BOUNDING. How do the fixes in specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops (stable finding identity, round caps, scope rules, lineage reaping, the rest) apply to a loop whose shape is invented per run? 6. VERIFICATION OWNERSHIP. Workers report \"complete\" while defects remain (in the bots build, one worker's guard fix would have re-queued a run on every later answer; the orchestrator caught it only by reading the diff). How does the mode make orchestrator-side verification the default rather than optional? 7. NESTING. How does a loop started inside a packet, phase child or goal record its state, survive compaction and session hand-over, and close cleanly? Cover the continuity writer (generate-context.js), session-handover (.skilled/hooks/session-handover/) and the goal posture rule. 8. CONCURRENCY. Several workers in one shared worktree made each other's scope checks lie (git status showed other phases' files). Serial, isolated worktrees or per-node file locks: what is the smallest rule that works? 9. WIRING COST. Adding a mode touches mode-registry.json, hub-router.json, ROUTER.md, command-metadata.json, the advisor and every runtime's command mirror. What is the minimum honest set, per .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md and /create:skill-parent's rules? 10. FIT. Name the command (for example /deep:loop) and its modes (:auto, :confirm). How does it differ from /deep:research and /deep:review without duplicating them? Should those two eventually become presets of the new mode, or stay separate? Read first: .skilled/skills/system-deep-loop/ (SKILL.md, ROUTER.md, mode-registry.json whose extensions.runtime-loop block allows custom backends with a null runtimeLoopType, hub-router.json, runtime/); .skilled/commands/deep/research.md, review.md and assets/deep-research.yaml (the machinery to avoid copying); specs/system-deep-loop/loop-architecture/ 001-deep-loop-innovation, 002-graph-engineering (graph-shaped dispatch, still in progress), 003-deprecate-improvement-modes, 007-bounded-re-review-loops; specs/system-deep-loop/z_archive/ 023-deep-loop-workflows, 029-deep-loop-runtime, 030-deep-loop-unification, 004-sk-deep-agent-improvement, 006-deep-skill-evolution; .skilled/skills/sk-doc/sk-create-goal/SKILL.md and references/authoring-standards.md section 4 (review loops, round caps, no-progress exits). Two hand-rolled loops the mode must be able to express are copied read-only into specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/ (see its README.md): 004/ is an overnight area-rotation loop (runtime, docs, commands, CLI UX, tests) with a review fan-out and fixes per cycle and one cycles.md row per cycle; 005/ is a 30-iteration research fan-out with two 5-iteration follow-ups as child packets (because --extend is refused on a fan-out run), a combined synthesis, and eight build phases run as dependency waves of DeepSeek workers verified by the orchestrator; 005-011/ is the open-work loop that closes open items, updates playbook and catalog, tests through scenarios, then refines by area rotation until convergence. Hypotheses from the operator's last session, VERIFY each before relying on it: fan-out refuses --extend (step_reject_extend_with_fanout in deep-research.yaml); a recursion guard refuses cli-claude-code while a Claude session is an ancestor (override SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1); a Vibe worker in the read-only sandbox cannot write, a build needs --add-dir plus --auto-approve; worker briefs with literal line numbers go stale after an earlier wave edits the file, so briefs should name symbols; verify commands can misfire, so a loop needs a way to repair a check without hiding a real failure; answer-recording hooks wrote operator answers into unrelated packets in the session's start checkout, so a nested loop must bind state to the right packet and checkout. Evidence bar for every recommendation (five parts): a concrete failure; path:line evidence; why the current guard misses it; the smallest change; a check against the decision records. Anything short of that is an OBSERVATION, not a recommendation. No overengineering: a mode that only renames /deep:research fails, and so does a new framework where goals plus a small loop spec would do. Prefer composing existing primitives."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 75
- **By category**: READMEs=5, Documents=3, Commands=4, Agents=0, Skills=28, Specs=32, Scripts=2, Tests=0, Config=0, Meta=1
- **Missing on disk**: 6
- **Scope**: research convergence output for 001-research
- **Generated**: 2026-12-10T17:54:06.960Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 1. READMEs

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/hooks/completion-evidence/README.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/decision-capture/lib/README.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/git-worktree-guard/README.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/goal/README.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/session-handover/README.md | Cited | OK | Citations=1; Iterations=1 |

---

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/hooks/goal/lib/goal-core.cjs:200-250,689-760 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/hooks/session-handover/goal-carry-over.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/session-handover/handoff-protocol.md | Cited | OK | Citations=1; Iterations=1 |

---

## 3. Commands

> `.skilled/commands/**` and any runtime-specific command surfaces.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/commands/deep/assets/deep-research.yaml | Cited | OK | Citations=4; Iterations=4 |
| .skilled/commands/deep/assets/deep-research.yaml:222,245,527-545 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/commands/deep/research.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/deep/review.md | Cited | OK | Citations=2; Iterations=2 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:55-90,275-330,639-721 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-git/references/worktree-workflows.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/command-metadata.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/deep-research/references/state/state-format.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/deep-research/SKILL.md | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-deep-loop/hub-router.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/mode-registry.json | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-deep-loop/runtime/feature-catalog/executor/executor-audit.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/lib/write-set-conflict-graph/graph.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-deep-loop/runtime/scripts/frontier-admit.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/scripts/upsert.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/SKILL.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/references/structure/folder-structure.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/references/structure/phase-definitions.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/references/workflows/quick-reference.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/SKILL.md | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-spec-kit/SKILL.md:14-30,100-150 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/goal.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/research/lineages/b-vibe/invocation-metadata.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md | Cited | OK | Citations=4; Iterations=4 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/plan.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/tasks.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/combined-synthesis.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/decision-record.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/fanout-config.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/README.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/spec.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58,100 | Cited | MISSING | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/002-blocking-goal-loop-lint | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/002-blocking-goal-loop-lint/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity/implementation-summary.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/004-bounded-re-review-mode/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules/implementation-summary.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/006-finished-lineage-reap/implementation-summary.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/006-finished-lineage-reap/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/008-dispatch-gate-preamble/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/009-review-archive-retention/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/decision-record.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/spec.md:62,87 | Cited | MISSING | Citations=1; Iterations=1 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/hooks/goal/bin/goal.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/goal/lib/goal-core.cjs | Cited | OK | Citations=2; Iterations=2 |

---

## 10. Meta

> Repository-wide governance artifacts such as `AGENTS.md`, `CLAUDE.md`, `LICENSE`, and root `README.md`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| AGENTS.md | Cited | OK | Citations=2; Iterations=2 |

---

---

## Lineage Delta Sources

| Lineage | Delta |
|---------|-------|
| a-opencode-go | lineages/a-opencode-go/deltas/iter-001.jsonl |
| a-opencode-go | lineages/a-opencode-go/deltas/iter-002.jsonl |
| a-opencode-go | lineages/a-opencode-go/deltas/iter-003.jsonl |
| a-opencode-go | lineages/a-opencode-go/deltas/iter-004.jsonl |
| a-opencode-go | lineages/a-opencode-go/deltas/iter-005.jsonl |
| b-vibe | lineages/b-vibe/deltas/iter-001.jsonl |
| b-vibe | lineages/b-vibe/deltas/iter-002.jsonl |
| b-vibe | lineages/b-vibe/deltas/iter-003.jsonl |
| b-vibe | lineages/b-vibe/deltas/iter-004.jsonl |
| b-vibe | lineages/b-vibe/deltas/iter-005.jsonl |
