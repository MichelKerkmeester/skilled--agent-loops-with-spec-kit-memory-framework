---
title: "Implementation Plan: Phase 1: research"
description: "Run ten DeepSeek Flash max iterations through /deep:research on the dynamic loop mode questions, spread over cli-opencode and cli-mistral-vibe, then verify the evidence and write the contract and phase proposal."
trigger_phrases:
  - "dynamic loop mode research plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: research

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown research artifacts, JSONL loop state |
| **Framework** | `/deep:research` workflow (`.skilled/commands/deep/assets/deep-research.yaml`) |
| **Storage** | `research/` inside this phase folder |
| **Testing** | `validate.sh --strict` and orchestrator spot-checks of cited evidence |

### Overview
The phase runs `/deep:research:auto` with a two-lineage fan-out of five iterations each: DeepSeek V4.1 Flash at max effort through cli-opencode's `opencode-go` route and through cli-mistral-vibe's `deepseek-flash` alias. The orchestrator then checks the cited evidence and writes the loop-spec contract and the later-phase proposal.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `validate.sh <this folder> --strict` prints `RESULT: PASSED`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Fan-out research loop.

### Key Components
- **`/deep:research` workflow**: owns setup, dispatch, reducer sync, convergence and synthesis
- **`scratch/bots-loops/`**: read-only copies of the two hand-rolled bots loops the contract must express

### Data Flow
Each lineage writes iteration files and JSONL records under `research/`. The workflow merges them into `research/research.md`, and the orchestrator verifies the evidence before writing the summary.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup checks both DeepSeek routes and previews the fan-out with `--dry-run`. Implementation runs the ten iterations and the synthesis. Verification spot-checks the cited evidence and runs `validate.sh --strict`. Follow the ordered tasks in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The orchestrator opens every `path:line` a ranked recommendation cites and confirms that the line says what the recommendation claims. A recommendation whose evidence fails is moved to observations.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

The `opencode` CLI with an `opencode-go` login, and the `vibe` CLI with the repository's `.vibe/config.toml` roster.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a broken run. Move `research/` aside, or rerun with `--restart`, which archives the prior `research/` itself.
<!-- /ANCHOR:rollback -->

---
