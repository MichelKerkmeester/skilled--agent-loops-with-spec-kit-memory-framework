---
title: "Feature Specification: Phase 5: docs-playbook"
description: "Document the loop mode in the hub README, the feature catalog, the manual testing playbook and the changelog."
trigger_phrases:
  - "dynamic loop docs-playbook"
  - "phase 5 docs-playbook"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 5: docs-playbook

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/673-dynamic-loop-mode` |
| **Parent Spec** | ../spec.md |
| **Phase** | 5 of 6 |
| **Predecessor** | 004-wiring |
| **Successor** | 006-live-trials |
| **Handoff Criteria** | Every completion criterion in this phase's `goal.md` is met |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 5** of the dynamic loop mode build. The research in `../001-research/research/research.md` sets its direction.

**Scope Boundary**: Document the loop mode in the hub README, the feature catalog, the manual testing playbook and the changelog.

**Dependencies**:
- Phase 004's wiring

**Deliverables**:
- Add a loop entry to the hub feature catalog
- Add playbook scenarios for check, next, record refusals and status
- Update the hub README and add a changelog entry
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A wired mode with no catalog entry or playbook scenario cannot be tested by hand or found by a reader.

### Purpose
Readers find the loop mode in the hub docs, and testers have scenarios for it.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ rg -l "deep:loop" .skilled/skills/system-deep-loop/feature-catalog .skilled/skills/system-deep-loop/manual-testing-playbook
(no output before this phase)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add a loop entry to the hub feature catalog
- Add playbook scenarios for check, next, record refusals and status
- Update the hub README and add a changelog entry

### Out of Scope
- Live runs - phase 006

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/feature-catalog/` | Modify | Loop entry |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/` | Modify | Loop scenarios |
| `.skilled/skills/system-deep-loop/README.md` | Modify | Loop mode section |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The playbook has a scenario per subcommand with command, expected output and verdict | `rg -c 'loop.cjs' manual-testing-playbook` prints at least 4 |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | The catalog lists the mode | `rg -n 'deep:loop' feature-catalog` prints a line |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every loop playbook scenario was run once and its verdict recorded.
- **SC-002**: The sk-doc validators pass on the changed docs.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 004's wiring | The command name could still change | Wait for 004 |
| Risk | Docs drift from the runner | Med | Run each scenario against the real script before recording its verdict |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None blocking.
<!-- /ANCHOR:questions -->

---
