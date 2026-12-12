---
title: "Implementation Plan: Phase 6: live-trials"
description: "Setup copies the bots loops from the research scratch. Implementation writes the three contracts and runs two real loops. Verification checks each contract and keeps each run's state and stop."
trigger_phrases:
  - "dynamic loop live-trials plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 6: live-trials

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
Express the three bots loops in the contract and run two real /deep:loop loops to a recorded stop.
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
- [ ] Three `loop.cjs check` runs exit 0.
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Small packet-local CLI over packet files.

### Key Components
- **`scratch/trials/`**: The three expressed contracts and two run logs

### Data Flow
The orchestrator reads the contract through `loop.cjs`, dispatches the named executors itself and records verified results back through `loop.cjs`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup copies the bots loops from the research scratch. Implementation writes the three contracts and runs two real loops. Verification checks each contract and keeps each run's state and stop. Follow the ordered tasks in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Three `loop.cjs check` runs exit 0. Two real loops record a final stop.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

Phases 002 to 005.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a check above fails and cannot be repaired. Revert this phase's files with `git checkout -- <file>` in the worktree, since nothing is committed.
<!-- /ANCHOR:rollback -->

---
