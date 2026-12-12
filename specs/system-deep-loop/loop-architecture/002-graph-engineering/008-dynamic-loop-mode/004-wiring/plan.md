---
title: "Implementation Plan: Phase 4: wiring"
description: "Setup reads the add-a-mode table and an existing command's assets. Implementation registers the mode, adds the packet docs and the command, and syncs the mirrors. Verification runs the hub check, both routing replays and the mirror checks."
trigger_phrases:
  - "dynamic loop wiring plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: wiring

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
Register the loop mode in system-deep-loop as a metadata mode with a custom backend, add the /deep:loop command, and sync it to every runtime.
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
- [ ] `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop` exits 0.
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Small packet-local CLI over packet files.

### Key Components
- **`.skilled/skills/system-deep-loop/mode-registry.json`**: Loop mode entry
- **`.skilled/skills/system-deep-loop/hub-router.json`**: Signals and tie-break
- **`.skilled/skills/system-deep-loop/ROUTER.md`**: Intent and resource map

### Data Flow
The orchestrator reads the contract through `loop.cjs`, dispatches the named executors itself and records verified results back through `loop.cjs`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads the add-a-mode table and an existing command's assets. Implementation registers the mode, adds the packet docs and the command, and syncs the mirrors. Verification runs the hub check, both routing replays and the mirror checks. Follow the ordered tasks in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop` exits 0. `compiled-route.cjs` routes a dynamic loop request to the loop mode.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

Phase 003's runner.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a check above fails and cannot be repaired. Revert this phase's files with `git checkout -- <file>` in the worktree, since nothing is committed.
<!-- /ANCHOR:rollback -->

---
