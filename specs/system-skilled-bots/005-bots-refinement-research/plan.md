---
title: "Implementation Plan: Bots refinement research"
description: "Plan the research with a Fable 5.2 medium planner, run /deep:research as a three-lineage expansive fan-out of 30 iterations, then merge, verify the top findings against the code and rank them through the no-overengineering bar."
trigger_phrases:
  - "bots refinement research plan"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Bots refinement research

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript runtime under `tsx`, a CommonJS CLI and a Rust terminal screen, read only |
| **Framework** | The `/deep:research` workflow and its fan-out runner `fanout-run.cjs` |
| **Storage** | Files under `research/`: lineage state logs, iterations, deltas and the merged registry |
| **Testing** | None run. The research reads code and records, and the orchestrator re-opens cited code |

### Overview
This packet changes no bots code. It runs one 30-iteration deep research fan-out over the `system-skilled-bots` skill and turns the merged findings into a ranked list of recommendations. The proof is a synthesis whose top tier the orchestrator has checked against the cited files.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research --strict` prints `RESULT: PASSED`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Fan-out research loop.

### Key Components
- **Planner**: a Fable 5.2 medium agent wrote `scratch/research-plan.md`, which every lineage reads first.
- **Fan-out runner**: `fanout-run.cjs` deals the six seeded frontier nodes round-robin to the three lineages and runs each lineage's loop.

### Data Flow
The topic and six frontier seeds go to the runner. Each lineage writes its iterations under `research/lineages/<label>/`, `fanout-merge.cjs` merges the registries, and the synthesis writes `research/research.md`.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup scopes the research into `scratch/research-plan.md` and dry-runs the fan-out matrix. Implementation runs the three lineages for 30 iterations and merges them. Verification re-opens the cited code for each top-tier recommendation and validates the packet. Follow the ordered tasks in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

N/A: research only. No test runs, because no code changes.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

The `codex`, `opencode` and `vibe` binaries, and the OpenAI, OpenCode Go and Mistral provider accounts behind them.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

N/A: the packet writes only under its own folder. To discard a run, move `research/` aside or rerun with `--restart`, which archives it.
<!-- /ANCHOR:rollback -->

---
