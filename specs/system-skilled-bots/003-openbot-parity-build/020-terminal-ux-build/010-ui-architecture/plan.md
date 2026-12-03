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
| **Language/Stack** | Rust crate `bots-tui`. Stages 1 and 2 write Markdown only, stage 3 writes Rust, one shell script and PNG |
| **Framework** | ratatui 0.30 and crossterm 0.29, unchanged |
| **Storage** | `src/style/sheet.rs`, compiled in. Nothing at run time |
| **Testing** | `validate.sh --strict` and `check-goal.cjs`. Stage 3: the golden, the architecture check, the gallery, the frame writer, every test of each cut's base and 020.008's shots |

### Overview
Stage 1 runs the deep-research loop on the six questions of `spec.md` section 3 and synthesises it into `research/research.md`. Stage 2 decides the architecture in `design/ui-architecture.md` and rewrites this plan's build part. The build is stage 3 in two cuts (design section 12): cut 1, 32 steps after 019.003 and before 020.009's build, and cut 2, 31 steps after 020.007. The coordinator dispatches each after the approval.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] The research questions and boundaries are written: `rg -c '^\| RQ[1-6] \|' spec.md` prints `6`
- [x] `specs/system-skilled-bots/context` is linked in the worktree

### Definition of Done
- [ ] REQ-001 to REQ-017 pass, each with its output read
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Research, then design, then a build that moves first and restyles second

### Key Components
- **`research/`**: the deep-research packet, two lineages and the synthesis
- **`design/ui-architecture.md`**: the target tree, module graph, style model, component list, move map and approval line, written in stage 2
- **`src/style/`**: the sheet that decides the look, its types and resolver, and the sizes the keys read
- **`src/components/`, `src/screens/`**: 29 parts as plain functions, one file each, and the panes they make
- **`src/state/`, `src/layout/`, `src/update/`**: data, measurement and reducer, in one direction
- **`tests/golden.rs`, `tests/architecture.rs`, `tests/gallery.rs`**: the proofs
- **`design/write-frames.sh`**: rewrites the frame rows the frame tests compare

### Data Flow
The fan-out reads the crate, the context repos and the web. The merge and the synthesis write `research/research.md`. Stage 2 reads the synthesis and the crate and writes the design. In the built app a message goes to `update`, which changes `state` and asks `layout` for sizes. `screens` reads `state` and `layout` and draws `components`, which read the look from `style`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state. Setup scaffolds this folder, Implementation runs the research and writes the design, and Verification runs the gates. Cut 1's groups A to G are T010 to T016 and cut 2's groups H to M are T017 and T018, each one worker per step in the crate, one at a time, with the guard `CG` of design section 12 after every step and the whole suite through `suite-lock.sh` after every group. A DeepSeek worker does each step from a brief that names the step, the files, the items and the verify command. The orchestrator reads each diff.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Document | This folder | `validate.sh --strict` prints `RESULT: PASSED` and `check-goal.cjs` prints `RESULT: PASSED` |
| Evidence | Each citation kept in `research/research.md` | Open the cited file and line, or fetch the URL |
| Golden | Every cell of every state, and the key table | `cargo test --test golden`, taken before the first move and unchanged after it |
| Structure | Imports and look literals | `cargo test --test architecture`, with a scanner test that a bad source fails |
| Style | Glyph width, ASCII stand-ins, Mono, the values of today, a bad hex failing the build, and every key reaching a cell | `sheet_` unit tests in `src/style/` and `every_key_reaches_a_cell` in the gallery |
| Frame writer | Rows the frame tests compare | `design/write-frames.sh` writes nothing on the unchanged crate, and a changed glyph in a scratch copy is written |
| Gallery | Every state of every component | `cargo test --test gallery` |
| Base tests | Frames, labels, answers, client, pty | the whole suite, assertions unchanged |
| End to end | 87 shots of each cut's base and end binary | a copy of 020.008's harness in `scratch/capture/`, ages masked |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Vibe `deepseek-flash` | External | Green | On a 402 or 429 its lineage moves to cli-pi |
| cli-pi `llmgateway/deepseek-v4.1-flash-1017` | External | Green | Its lineage fails, the finished iterations are kept |
| 019.003 closed or released (PD-15) | Internal | Yellow | Only cut 1 waits |
| 020.007 closed and merged | Internal | Yellow | Only cut 2 waits |
| The operator's word on the order | External | Red | Only the build waits |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the operator declines the phase, or a step changes a drawn cell or a key.
- **Procedure**: in stages 1 and 2, `git revert` of this folder's commits. In stage 3, `git revert` of the step's commit, newest first. Every step is one commit and nothing persistent is written.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Stage 1 research ──► Stage 2 design ──► approval ──► cut 1 ──► 020.009 ──► 020.002 to 020.007 ──► cut 2
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Stage 1 research | The scaffold | Stage 2 |
| Stage 2 design | `research/research.md` | The review and the approval |
| Approval | The Fable 5.2 medium design review and the operator's word | The build |
| Cut 1 | Approval and 019.003 closed or released | 020.009's build (AD-2) |
| Cut 2 | Cut 1 and 020.007 closed and merged | This child's closure (AD-4) |
<!-- /ANCHOR:phase-deps -->

---
