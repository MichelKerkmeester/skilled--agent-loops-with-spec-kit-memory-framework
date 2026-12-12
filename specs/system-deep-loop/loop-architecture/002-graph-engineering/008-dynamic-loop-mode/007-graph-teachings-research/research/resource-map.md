---
title: "Resource Map — Mine past graph-engineering research and its context repositories for teachings, ideas and logic that improve the /deep:loop mode of system-deep-loop through SMALL changes to its contract (.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md), its runner (.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs: check, next, record, status; never spawns; one writer per worktree; verify-required closure; packet and worktree binding; stops blocked, done, no_progress, capped, continue) or its command (.skilled/commands/deep/loop.md and .skilled/commands/deep/assets/deep-loop.yaml). The mode stores a goal.md Loop: row (list, rotation or graph, a round cap, a no-progress exit), a loop.md table (id, after, executor, mutates, evidence bar, verify, optional repeat: line) and an append-only loop-state.jsonl. Known gaps: G1 a list cannot carry a hidden prerequisite; G2 no nested or child convergence loop; G3 cap and no-progress apply only to rotations and one failed row blocks with no retry budget; G4 record trusts a self-reported verify command and exit code that need not match the declared verify; G5 nothing records a dispatched item, so a crash or second session can double-dispatch; G6 state rows carry no contract fingerprint, so a loop.md edit silently changes old rows; G7 evidence bar and findings are unchecked free text; G8 the only budget is a round cap; G9 the operator writes the goal row and table by hand and status shows counts, not open items. The ten research questions and the gap analysis are in specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/spec.md (Design Analysis and Research Plan). OPERATOR PRIORITIES: weigh every candidate on operator UX (fewer steps, clearer output, less hand authoring), automation (the loop drafts, runs and stops itself), reliability (correct stops, no lost or wrong state, safe repair) and effectiveness (real loops finish better). ANTI-OVERENGINEERING RULE: overengineering is a reason to reject. Adopt a teaching only when a small change to loop-contract.md, loop.cjs or the command delivers its value; a new file, layer, schema or dependency needs a concrete failure it prevents in our loops; prefer deleting or simplifying over adding. Authority planes, event-sourced ledgers, belief settlement, policy compilers and the P1-P8 schemas are rejected by default unless a small slice earns its place, and each rejection names the cheaper alternative. Every recommendation states a rough cost in lines or files, a four-axis rating and an adopt-now, adopt-later or reject verdict. SOURCES TO MINE, both required: (1) tracked studies in this worktree under specs/system-deep-loop/loop-architecture/002-graph-engineering/: context-index.md, handover.md, 001-agent-swarms, 002-graphene-main, 003-graph-arch, 004-graph-engineering-master, 005-noaa-paper-and-blog-theory, 006-cross-study-integration (each has research/findings-plain-language.md, research/research.md and from 002 research/verification-deepseek-v4-pro.md), 007-expansive-depth-mode and reference/01..05; (2) the gitignored context repositories that exist only in the primary checkout, read in place by absolute path with Bash (rg, sed -n, head), because file tools are confined to the worktree: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/ with agent-swarms, blog-posts, graph-arch, graph-engineering-master, graphene-main and research-paper. Never copy, edit or write anything in the context repositories; skip node_modules. Cite every claim as [SOURCE: path:line] and read the line before citing it. Across the run, cite all six studies and the context repositories. GATE 3 IS PRE-RESOLVED to specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research; write only the iteration artifacts inside its research/ folder and never edit any other file."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 45
- **By category**: READMEs=1, Documents=15, Commands=1, Agents=0, Skills=3, Specs=17, Scripts=5, Tests=2, Config=0, Meta=1
- **Missing on disk**: 0
- **Scope**: research convergence output for 007-graph-teachings-research
- **Generated**: 2026-12-10T22:14:19.325Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 1. READMEs

| Path | Action | Status | Note |
|------|--------|--------|------|
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/bench/README.md | Cited | OK | Citations=1; Iterations=1 |

---

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/routes/docs.debugging.tsx | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Eval Engineering: build the gate that lets your agents merge without you (full 6-step course).md | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/From Loops to Graphs: The Next Paradigm in AI Agent Engineering.md | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Graph Engineering explained: what it is, when to use it and when not to.md | Cited | OK | Citations=2; Iterations=2 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Harness, Loop, or Graph? Building Reliable Agent Systems at the Right Layer.md | Cited | OK | Citations=2; Iterations=2 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/How to Build a Self-Correcting AI Loop That Catches Its Own Mistakes Before You See Them.md | Cited | OK | Citations=2; Iterations=2 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/New/Graph Engineering: from 1 prompt to 100 agents running in one system (full 8-step course).md | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/ROADMAP.md | Cited | OK | Citations=2; Iterations=2 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/graph-engineering/SKILL.md | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/WORKFLOWS.md | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-check/src/lib.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-exec/src/lib.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/specs/04-execution.md | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/research-paper/NVIDIA-labs-OO-Agents.md | Cited | OK | Citations=1; Iterations=1 |

---

## 3. Commands

> `.skilled/commands/**` and any runtime-specific command surfaces.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/commands/deep/assets/deep-loop.yaml | Cited | OK | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md | Cited | OK | Citations=10; Iterations=10 |
| .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs | Cited | OK | Citations=11; Iterations=11 |
| .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/findings-plain-language.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/research.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/findings-plain-language.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md | Cited | OK | Citations=4; Iterations=4 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/findings-plain-language.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md | Cited | OK | Citations=3; Iterations=3 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/findings-plain-language.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/research.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/findings-plain-language.md | Cited | OK | Citations=3; Iterations=3 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/research.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/research/research.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-005.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-009.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/context-index.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/04-reference-implementations.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md | Cited | OK | Citations=4; Iterations=4 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/swarmGraph.ts | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/agent-swarms/src/lib/swarmRuntime.ts | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/gateway/spend.py | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/runtime/budget.py | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/session/runtime.py | Cited | OK | Citations=2; Iterations=2 |

---

## 8. Tests

> Test files, fixtures, and snapshots. Tests take precedence over `Scripts`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/tests/test_approval.py | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/tests/test_session.py | Cited | OK | Citations=1; Iterations=1 |

---

## 10. Meta

> Repository-wide governance artifacts such as `AGENTS.md`, `CLAUDE.md`, `LICENSE`, and root `README.md`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/CHANGELOG.md | Cited | OK | Citations=1; Iterations=1 |

---
