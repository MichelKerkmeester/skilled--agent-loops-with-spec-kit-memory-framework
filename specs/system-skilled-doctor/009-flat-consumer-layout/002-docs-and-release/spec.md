---
title: "Feature Specification: Phase 2: docs-and-release"
description: "The doctor overlay docs say a staged re-pin copies the tree, and nothing tells a consumer it can vendor Skilled at its repository root. This phase documents the stage allow-list and the flat layout, releases system-skilled-doctor and pushes the commit Barter will pin."
trigger_phrases:
  - "docs and release"
  - "phase 2 docs and release"
  - "flat consumer layout release note"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: docs-and-release

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 3 |
| **Predecessor** | 001-stage-allow-list |
| **Successor** | 003-leave-out-expander |
| **Handoff Criteria** | The release commit is on `origin/main`, and its id is recorded for ai-speckit's re-pin |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the Flat consumer layout: re-pin stage allow-list and declarative leave-out specification.

**Scope Boundary**: Docs, the skill version, its changelog and the push. No engine code.

**Dependencies**:
- Phase 001 merged on local `main` with the doctor overlay suite passing.

**Deliverables**:
- Updated `overlay.md` and `references/overlays.md`, a system-skilled-doctor release, and a pushed commit id.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
`.skilled/commands/doctor/overlay.md` describes `repin --stage` as staging the tree, which after phase 001 is no longer what it copies. A consumer reading the docs also has no statement that the tree root may be its repository root, or which setting-file and `pin.checkout` values that layout takes. Barter cannot pin the change until it is on `origin/main`.

### Purpose
The docs describe what a stage copies and how a flat consumer sets `overlayDir` and `pin.checkout`, and the commit that carries phases 001 and 002 is pushed and recorded.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -n "\-\-stage" .skilled/commands/doctor/overlay.md   (Skilled main 0fe32961207)
110:13. `repin` first runs `overlay-engine.cjs repin --stage <dir>` with the same `--upstream`, `--to` and `--root` into a fresh temporary folder, and that report is the plan. The live tree is not touched.

$ grep -n "^version" .skilled/skills/system-skilled-doctor/SKILL.md
5:version: 1.3.0.0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- State in `overlay.md` and `references/overlays.md` which entries a stage copies, and that `repin-runs/` is left out.
- Add a short flat-layout section: the setting file at the repository root names `"overlayDir": "overlays"`, and `pin.checkout` resolves from the tree root.
- Bump system-skilled-doctor's version and add its changelog entry.
- Push `main` to `origin` once the gates pass, and record the pushed id in this phase's summary.

### Out of Scope
- Any engine or test change. Phase 001 owns them.
- Barter's own docs. ai-speckit's migration phases own them.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/doctor/overlay.md` | Modify | What a stage copies, and the flat layout |
| `.skilled/skills/system-skilled-doctor/references/overlays.md` | Modify | The same, at reference depth |
| `.skilled/skills/system-skilled-doctor/SKILL.md` | Modify | Version bump |
| `.skilled/skills/system-skilled-doctor/changelog/v<next>.md` | Create | Release note |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The pushed commit carries phase 001 | `git branch -r --contains <id>` lists `origin/main`, and `git show <id>:.skilled/commands/doctor/scripts/overlay-engine.cjs` holds the allow-list |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | The docs match the code | Each sentence about what a stage copies names an entry the phase 001 allow-list holds |
| REQ-003 | The release is recorded | The changelog entry exists and `SKILL.md`'s version matches its file name |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `git branch -r --contains <id>` lists `origin/main`, and the id is written in `implementation-summary.md`.
- **SC-002**: The doctor overlay suite still reports 0 failures from the pushed commit.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Push access and the operator's go-ahead for the push | High: Barter cannot pin without it | Ask before the push, as the push rule requires |
| Risk | Other unrelated work on local `main` ships in the same push | Med | Check `git log origin/main..main` before pushing and name every commit in the ask |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None. The version number is the next one in `changelog/` when the phase starts.
<!-- /ANCHOR:questions -->

---
