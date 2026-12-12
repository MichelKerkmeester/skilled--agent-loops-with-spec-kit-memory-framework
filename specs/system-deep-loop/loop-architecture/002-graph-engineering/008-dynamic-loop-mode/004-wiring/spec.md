---
title: "Feature Specification: Phase 4: wiring"
description: "Register the loop mode in system-deep-loop as a metadata mode with a custom backend, add the /deep:loop command, and sync it to every runtime."
trigger_phrases:
  - "dynamic loop wiring"
  - "phase 4 wiring"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: wiring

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
| **Phase** | 4 of 6 |
| **Predecessor** | 003-runner |
| **Successor** | 005-docs-playbook |
| **Handoff Criteria** | Every completion criterion in this phase's `goal.md` is met |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the dynamic loop mode build. The research in `../001-research/research/research.md` sets its direction.

**Scope Boundary**: Register the loop mode in system-deep-loop as a metadata mode with a custom backend, add the /deep:loop command, and sync it to every runtime.

**Dependencies**:
- Phase 003's runner

**Deliverables**:
- Register `loop` in `mode-registry.json` as `metadata` routing, `backendKind` custom and a null `runtimeLoopType`
- Add router signals, the tie-break, `ROUTER.md` intent and resource keys, hub vocabulary, the `SKILL.md` table row and `description.json` keywords
- Add the `deep-loop` packet's `SKILL.md`, `ROUTER.md` and `README.md`
- Add `/deep:loop` with its assets and `command-metadata.json` row, regenerate the leaf manifest and sync the runtime mirrors
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The runner exists but no request or command can reach it. Without registration it is a script, not a mode.

### Purpose
`/deep:loop` and plain requests for a dynamic loop both reach the `deep-loop` packet.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node -e 'console.log(require("./.skilled/skills/system-deep-loop/mode-registry.json").modes.map(m=>m.workflowMode))'
[ 'research', 'review' ]
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Register `loop` in `mode-registry.json` as `metadata` routing, `backendKind` custom and a null `runtimeLoopType`
- Add router signals, the tie-break, `ROUTER.md` intent and resource keys, hub vocabulary, the `SKILL.md` table row and `description.json` keywords
- Add the `deep-loop` packet's `SKILL.md`, `ROUTER.md` and `README.md`
- Add `/deep:loop` with its assets and `command-metadata.json` row, regenerate the leaf manifest and sync the runtime mirrors

### Out of Scope
- Advisor projection maps - a metadata mode has no advisor map entry
- Changing /deep:research or /deep:review - they stay separate

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/mode-registry.json` | Modify | Loop mode entry |
| `.skilled/skills/system-deep-loop/hub-router.json` | Modify | Signals and tie-break |
| `.skilled/skills/system-deep-loop/ROUTER.md` | Modify | Intent and resource map |
| `.skilled/commands/deep/loop.md` | Create | The command |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | `parent-skill-check.cjs .skilled/skills/system-deep-loop` passes | The command exits 0 |
| REQ-002 | A real loop request routes to the loop mode | `compiled-route.cjs --hub system-deep-loop --prompt` names the loop mode |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Every runtime mirror carries `/deep:loop` | Each sync script's check mode exits 0 |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop` exits 0.
- **SC-002**: `compiled-route.cjs` routes a dynamic loop request to the loop mode.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 003's runner | Nothing to route to | Wait for 003 |
| Risk | A surface without a gate is missed | High | Walk the add-a-mode table in `parent-skills-nested-packets.md` §7 row by row and replay both routing stages |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None blocking.
<!-- /ANCHOR:questions -->

---
