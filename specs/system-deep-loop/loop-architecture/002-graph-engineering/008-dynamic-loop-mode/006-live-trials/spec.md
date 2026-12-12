---
title: "Feature Specification: Phase 6: live-trials"
description: "Express the three bots loops in the contract and run two real /deep:loop loops to a recorded stop."
trigger_phrases:
  - "dynamic loop live-trials"
  - "phase 6 live-trials"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 6: live-trials

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/673-dynamic-loop-mode` |
| **Parent Spec** | ../spec.md |
| **Phase** | 6 of 6 |
| **Predecessor** | 005-docs-playbook |
| **Successor** | None |
| **Handoff Criteria** | Every completion criterion in this phase's `goal.md` is met |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the dynamic loop mode build. The research in `../001-research/research/research.md` sets its direction.

**Scope Boundary**: Express the three bots loops in the contract and run two real /deep:loop loops to a recorded stop.

**Dependencies**:
- Phases 002 to 005

**Deliverables**:
- Write the bots 004 rotation, the bots 005 build graph and the bots 005-011 open-work loop as contracts and check them
- Walk each through `next` to its first ready set
- Run two real `/deep:loop` loops to a recorded stop
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A contract that has only seen synthetic fixtures may not fit real loops, which is the failure the research warned about.

### Purpose
The contract is proven on the three bots loop shapes and on two real runs.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
N/A: no loop has run on the contract before this phase.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Write the bots 004 rotation, the bots 005 build graph and the bots 005-011 open-work loop as contracts and check them
- Walk each through `next` to its first ready set
- Run two real `/deep:loop` loops to a recorded stop

### Out of Scope
- Changing the bots packets - the contracts are written here as fixtures

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `scratch/trials/` | Create | The three expressed contracts and two run logs |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | All three bots contracts pass `loop.cjs check` | Each exits 0 |
| REQ-002 | Two real runs end with a status stop other than `continue` | Each run's `loop-state.jsonl` and final status are kept |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Any shape that needs a special case is recorded as a contract defect | The summary lists it, or says none |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Three `loop.cjs check` runs exit 0.
- **SC-002**: Two real loops record a final stop.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phases 002 to 005 | Nothing to trial | Wait for them |
| Risk | A real run edits the wrong files | Med | Run with one writer per worktree and read every diff |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None blocking.
<!-- /ANCHOR:questions -->

---
