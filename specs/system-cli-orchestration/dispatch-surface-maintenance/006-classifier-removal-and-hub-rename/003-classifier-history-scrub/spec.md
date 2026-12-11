---
title: "Feature Specification: Phase 3: classifier-history-scrub"
description: "Remove every classifier mention from spec history, archived packets and changelogs: whole packets about it are deleted and other mentions are cut by a DeepSeek worker swarm."
trigger_phrases:
  - "classifier history scrub"
  - "phase 3 classifier history scrub"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: classifier-history-scrub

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
| **Phase** | 3 of 4 |
| **Predecessor** | 002-hub-and-track-rename |
| **Successor** | 004-rebuild-and-verify |
| **Handoff Criteria** | No tracked file names the classifier |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the classifier removal and hub rename program.

**Scope Boundary**: specs/ and every changelog folder, after the rename. Vendored third-party code under context/ folders is excluded where jev is an unrelated word.

**Dependencies**:
- Phase 002 finished, so workers edit files at their final paths.

**Deliverables**:
- Packets whose subject is the classifier deleted
- Scratch files named after it deleted
- Mentions removed from every other spec doc and changelog
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator chose to remove history too. About three thousand spec and changelog files mention the classifier, from whole packets to single lines.

### Purpose
No tracked file names the classifier.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ git grep -l -i -E '<classifier pattern>' -- specs '**/changelog/**' ':!**/context/**' | wc -l
3082   (before phase 001 deleted specs/cli-classifier)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Delete packets and scratch files whose subject is the classifier
- Delete mention lines from logs and machine files mechanically
- Remove prose mentions from docs with a DeepSeek worker swarm

### Out of Scope
- Vendored third-party source under context/ folders - jev there is unrelated code

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| specs/** | Modify/Delete | Mentions removed |
| **/changelog/** | Modify | Mentions removed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | No tracked file names the classifier | The phase grep prints 0 files outside vendored context folders |
| REQ-002 | Edited packets still validate | validate.sh on edited packets shows no new errors against main |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Parent phase maps lose deleted children | No phase map row points at a deleted folder |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The phase grep prints 0
- **SC-002**: No new validation error
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | DeepSeek worker swarm | Throughput sets the duration | Run OpenScale and opencode-go routes in parallel |
| Risk | A worker deletes live content beside a mention | Med | Diff sampling per batch and the validate comparison |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->

---
