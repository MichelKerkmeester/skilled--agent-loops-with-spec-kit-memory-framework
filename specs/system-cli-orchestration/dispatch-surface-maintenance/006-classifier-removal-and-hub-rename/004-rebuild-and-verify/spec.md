---
title: "Feature Specification: Phase 4: rebuild-and-verify"
description: "Rebuild every generated artifact the removal and rename invalidated, the skill advisor graph and database included, and run the test gates."
trigger_phrases:
  - "rebuild and verify"
  - "phase 4 rebuild and verify"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: rebuild-and-verify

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
| **Phase** | 4 of 4 |
| **Predecessor** | 003-classifier-history-scrub |
| **Successor** | None |
| **Handoff Criteria** | All gates pass and the branch is ready to merge |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the classifier removal and hub rename program.

**Scope Boundary**: Generated indexes, the advisor graph and database, compiled routing artifacts, runtime mirrors, and test runs.

**Dependencies**:
- Phases 001 to 003 finished.

**Deliverables**:
- Advisor skill graph and database rebuilt without cli-classifier and with system-cli-orchestration
- Compiled routing artifacts rebuilt for the renamed hub
- Trigger index and retrieval fixtures regenerated
- Test gates run with results recorded
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Generated artifacts still carry the old names: the advisor graph lists cli-classifier, the trigger index and retrieval fixtures name the old paths, and compiled routing hashes cover renamed files.

### Purpose
Every generated artifact matches the new tree and the test gates pass.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -c cli-classifier .skilled/skills/system-skilled-advisor/runtime/scripts/skill-graph.json
1
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Rebuild the advisor skill graph and database
- Rebuild compiled routing artifacts and sync the serving copy
- Regenerate the trigger index, retrieval fixtures and runtime mirrors
- Run the advisor, compiled routing, hooks, spec-kit and doctor suites

### Out of Scope
- Merging to main - the operator decides once the roster edits on main are committed

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| skill-graph.json and advisor database | Regenerate | New skill set |
| compiled-routing artifacts | Regenerate | Renamed hub |
| trigger-index.json | Regenerate | New paths |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | No generated artifact names the old hub or the classifier | The final repository grep prints only this program's own docs |
| REQ-002 | Test gates hold their main baseline | Each suite's pass and fail counts match or beat main |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | The advisor routes CLI requests to system-cli-orchestration | An advisor query for a codex dispatch returns system-cli-orchestration |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Advisor recommends the renamed hub
- **SC-002**: Suites hold baseline
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Main checkout toolchain | Generators may need a built dist | Run builds in the worktree first; rerun on main after merge |
| Risk | A hashed fixture breaks a test | Med | Regenerate with its own builder, never by hand |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->

---
