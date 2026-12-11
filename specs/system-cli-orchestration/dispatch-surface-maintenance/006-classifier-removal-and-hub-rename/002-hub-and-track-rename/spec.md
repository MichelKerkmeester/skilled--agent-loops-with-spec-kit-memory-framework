---
title: "Feature Specification: Phase 2: hub-and-track-rename"
description: "Rename the cli-external-orchestration skill hub, its runtime links, compiled-routing folders and spec track to system-cli-orchestration, with every textual mention."
trigger_phrases:
  - "hub and track rename"
  - "phase 2 hub and track rename"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: hub-and-track-rename

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/674-cli-hub-rename` |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 4 |
| **Predecessor** | 001-classifier-live-removal |
| **Successor** | 003-classifier-history-scrub |
| **Handoff Criteria** | No tracked path or text names cli-external-orchestration outside this packet's own docs |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the classifier removal and hub rename program.

**Scope Boundary**: Paths, symlinks and text naming the hub. This packet's own docs keep the old name because they describe the rename.

**Dependencies**:
- Phase 001 finished, so no worker is editing files the rename moves.

**Deliverables**:
- .skilled/skills/system-cli-orchestration/ with its history kept through git renames
- Runtime skill links retargeted
- specs/system-cli-orchestration/ track
- Every mention rewritten, spelling variants included
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator wants the external CLI hub named like the other system-* hubs. The old name appears in over ten thousand tracked paths and about nine thousand files, so a partial rename leaves broken links and stale routing.

### Purpose
The hub and its track are named system-cli-orchestration everywhere.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ git ls-files | grep -c cli-external-orchestration
10885
$ git grep -l cli-external-orchestration | wc -l
9024
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Move every tracked path component named after the hub with git mv
- Retarget every symlink that points into the hub
- Rewrite cli-external-orchestration and its spaced and capitalised variants in text files

### Out of Scope
- This packet's own docs - they record the old name on purpose
- Binary files and databases - phase 004 regenerates them

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| .skilled/skills/cli-external-orchestration/ | Rename | Becomes system-cli-orchestration |
| specs/cli-external-orchestration/ | Rename | Becomes specs/system-cli-orchestration |
| .skilled/changelog/cli-external-orchestration/ | Rename | Changelog mirror |
| runtime skill links | Modify | Point at the new folder |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | No tracked path names the old hub | `git ls-files | grep -c cli-external-orchestration` prints only this packet's own paths |
| REQ-002 | No text names the old hub | `git grep -l cli-external-orchestration` lists only this packet's docs |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Renames are recorded as renames | `git diff --cached -M --name-status` shows R rows for the moved files |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every runtime skill link resolves
- **SC-002**: The rename leaves no broken symlink
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 004 rebuilds | Hashes and generated indexes go stale | Phase 004 regenerates them |
| Risk | A replacement corrupts a binary or hashed file | Med | Rewrite text files only (git grep -I) and rebuild hashed artifacts in phase 004 |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->

---
