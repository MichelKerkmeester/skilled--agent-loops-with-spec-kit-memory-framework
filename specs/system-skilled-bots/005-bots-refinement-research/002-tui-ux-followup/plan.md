---
title: "Implementation Plan: Phase 2: Terminal app and UX follow-up research"
description: "Run /deep:research for five iterations on cli-claude-code with claude-opus-5-5 at medium effort, with the parent synthesis as prior state, then synthesize ranked terminal app and UX findings."
trigger_phrases:
  - "tui ux followup plan"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: Terminal app and UX follow-up research

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust terminal screen and its golden frames, read only |
| **Framework** | The `/deep:research` workflow, single executor `cli-claude-code` |
| **Storage** | Files under `research/`: state log, iterations, deltas and the registry |
| **Testing** | None run. The research reads code, and the orchestrator re-opens cited lines |

### Overview
This child changes no bots code. It runs five research iterations with a max-iterations stop policy, one focus area per iteration, and synthesizes ranked findings on the terminal app. The proof is a synthesis whose top findings cite lines the orchestrator re-opened.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] Five iterations recorded and synthesized
- [x] `validate.sh specs/system-skilled-bots/005-bots-refinement-research/002-tui-ux-followup --strict` prints `RESULT: PASSED`
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Single-executor research loop.

### Key Components
- **Workflow**: `deep-research.yaml` runs init, the loop, synthesis and save.
- **Executor**: `claude -p` on `claude-opus-5-5`, effort medium, `bypassPermissions`, so each iteration can record its own state.

### Data Flow
The topic names the focus items and the parent synthesis. Each iteration writes `research/iterations/iteration-NNN.md` and its state rows, the reducer refreshes the registry, and synthesis writes `research/research.md`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup binds the run. Implementation runs five iterations. Verification re-opens the cited code for each top-ranked finding, then validates the packet. Follow the ordered tasks in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

N/A: research only. No test runs, because no code changes.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

The `claude` binary and the Anthropic account behind it.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

N/A: the run writes only under this child. To discard it, delete `002-tui-ux-followup/` and the parent's phase map row.
<!-- /ANCHOR:rollback -->

---
