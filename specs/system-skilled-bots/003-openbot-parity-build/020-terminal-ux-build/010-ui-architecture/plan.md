---
title: "Implementation Plan: Phase 10: ui-architecture"
description: "Plans the research, the design and the later build of the terminal app's style layer, component library and module layout."
trigger_phrases:
  - "ui architecture plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 10: ui-architecture

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust crate `bots-tui`. Stages 1 and 2 write Markdown only |
| **Framework** | ratatui 0.30 and crossterm 0.29, unchanged |
| **Storage** | None in stages 1 and 2 |
| **Testing** | `validate.sh --strict`, `check-goal.cjs`, and a check of every kept citation |

### Overview
Stage 1 runs the deep-research loop on the six questions of `spec.md` section 3 and synthesises it into `research/research.md`. Stage 2 decides the architecture in `design/ui-architecture.md` and rewrites this plan's build part. The build is dispatched later by the coordinator.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] The research questions and boundaries are written: `rg -c '^\| RQ[1-6] \|' spec.md` prints `6`
- [x] `specs/system-skilled-bots/context` is linked in the worktree

### Definition of Done
- [ ] REQ-001 to REQ-005 pass, each with its output read
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Research, then design

### Key Components
- **`research/`**: the deep-research packet, two lineages and the synthesis
- **`design/ui-architecture.md`**: the target tree, module graph, style model, component list, move map and approval line, written in stage 2

### Data Flow
The fan-out reads the crate, the context repos and the web. The merge and the synthesis write `research/research.md`. Stage 2 reads the synthesis and the crate and writes the design.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state. Setup scaffolds this folder, Implementation runs the research and writes the design, and Verification runs the gates.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Document | This folder | `validate.sh --strict` prints `RESULT: PASSED` and `check-goal.cjs` prints `RESULT: PASSED` |
| Evidence | Each citation kept in `research/research.md` | Open the cited file and line, or fetch the URL |
| Product | None in stages 1 and 2 | Stage 2 states the frame, pty and gallery tests of the build |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Vibe `deepseek-flash` | External | Green | On a 402 or 429 its lineage moves to cli-pi |
| cli-pi `llmgateway/deepseek-v4.1-flash-1017` | External | Green | Its lineage fails, the finished iterations are kept |
| 019.003 closed or released (PD-15) | Internal | Yellow | Only the build waits |
| The operator's word on the order | External | Red | Only the build waits |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the operator declines the phase, or the design changes a drawn byte or a key.
- **Procedure**: `git revert` of this folder's commits. Nothing else is written.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Stage 1 research ──► Stage 2 design ──► approval ──► build
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Stage 1 research | The scaffold | Stage 2 |
| Stage 2 design | `research/research.md` | The review and the approval |
| Approval | The Fable 5.2 medium design review and the operator's word | The build |
| Build | Approval and 019.003 closed or released | 020.009's build (AD-2) |
<!-- /ANCHOR:phase-deps -->

---
