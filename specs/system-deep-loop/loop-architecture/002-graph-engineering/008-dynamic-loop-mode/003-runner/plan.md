---
title: "Implementation Plan: Phase 3: runner"
description: "Setup reads `loop.cjs` from phase 002. Implementation adds `next`, `record` and `status` with their tests. Verification runs the test suite and walks a rotation fixture by hand."
trigger_phrases:
  - "dynamic loop runner plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: runner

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
Add the next, record and status subcommands to loop.cjs: ready items with one writer per worktree, orchestrator-verified closure, packet binding and stop decisions.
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
- [ ] `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` exits 0.
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Small packet-local CLI over packet files.

### Key Components
- **`.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`**: next, record and status
- **`.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs`**: Runner tests
- **`.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`**: Document the three subcommands

### Data Flow
The orchestrator reads the contract through `loop.cjs`, dispatches the named executors itself and records verified results back through `loop.cjs`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads `loop.cjs` from phase 002. Implementation adds `next`, `record` and `status` with their tests. Verification runs the test suite and walks a rotation fixture by hand. Follow the ordered tasks in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` exits 0. A rotation fixture walked through `next` and `record` reaches `capped` or `done`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

Phase 002's `check` subcommand.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a check above fails and cannot be repaired. Revert this phase's files with `git checkout -- <file>` in the worktree, since nothing is committed.
<!-- /ANCHOR:rollback -->

---
