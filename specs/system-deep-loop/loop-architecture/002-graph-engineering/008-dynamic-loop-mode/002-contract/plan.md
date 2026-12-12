---
title: "Implementation Plan: Phase 2: contract"
description: "Setup reads the lint's loop scan and its tests. Implementation widens the lint, then adds the deep-loop packet's contract reference, `loop.cjs check` and its tests. Verification runs both test suites and the workspace lint baseline."
trigger_phrases:
  - "dynamic loop contract plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: contract

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS scripts and Markdown |
| **Framework** | system-deep-loop hub and spec-kit |
| **Storage** | Packet files (`goal.md`, `loop.md`, `loop-state.jsonl`) |
| **Testing** | `node --test` and the hub and spec-kit validators |

### Overview
Define the dynamic loop contract (a goal.md Loop row, a loop.md item table and loop-state.jsonl) and ship its checker plus the widened goal lint.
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
- [ ] `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/` exits 0.
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Small packet-local CLI over packet files.

### Key Components
- **`.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs`**: Loop: declaration rule and rotations unit
- **`.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs`**: Tests for the new rule
- **`.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md`**: Loop row paragraph in §4

### Data Flow
The orchestrator reads the contract through `loop.cjs`, dispatches the named executors itself and records verified results back through `loop.cjs`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads the lint's loop scan and its tests. Implementation widens the lint, then adds the deep-loop packet's contract reference, `loop.cjs check` and its tests. Verification runs both test suites and the workspace lint baseline. Follow the ordered tasks in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/` exits 0. `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` exits 0.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

cli-codex worker (GPT Luna max, fast tier).
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a check above fails and cannot be repaired. Revert this phase's files with `git checkout -- <file>` in the worktree, since nothing is committed.
<!-- /ANCHOR:rollback -->

---
