---
title: "Feature Specification: Phase 6: root-folder-removal"
description: "The repository kept a root repo-rules/ folder of three symlinks into .skilled/repo-rules/, and the doctor linked it into every consumer project as an extra. The real corpus lives in .skilled/repo-rules/, so the root copy only doubled the path an author or a search had to know."
trigger_phrases:
  - "root repo-rules folder removal"
  - "phase 6 root folder removal"
  - "repo-rules symlink extra"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 6: root-folder-removal

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 6 of 6 |
| **Predecessor** | 005-authoring-alignment |
| **Successor** | None |
| **Handoff Criteria** | The symlink suites, the gate-input check and `check-repo-rules.cjs` pass |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the repo rule system slimdown. The operator asked to drop the root `repo-rules/` folder and keep only `.skilled/repo-rules/`.

**Scope Boundary**: the root symlink folder, the doctor symlink manifest's `repo-rules` extra and its docs, and the corpus workflow's path filters. Docs that name `repo-rules/` as the fallback for a repository with no `.skilled/` folder stay.

**Dependencies**:
- Phase 2 made `.skilled/repo-rules/cards/` the only place cards are injected from.

**Deliverables**:
- No root `repo-rules/` folder, and no doctor extra that links one.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The root `repo-rules/` folder held three symlinks into `.skilled/repo-rules/`. `grep -r` skips them, so a search there finds nothing, and `/doctor:symlink --include repo-rules` linked the same folder into consumer projects that already reach the rules through `.skilled`.

### Purpose
The reply rules live at one path, `.skilled/repo-rules/`, in this repository and in every linked project.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ ls -la repo-rules/
communication-handoff.md -> ../.skilled/repo-rules/communication-handoff.md
communication.md -> ../.skilled/repo-rules/communication.md
uncertainty-and-honesty.md -> ../.skilled/repo-rules/uncertainty-and-honesty.md

$ grep -n repo-rules .skilled/commands/doctor/assets/symlink-manifest.json
15:    "repo-rules": [{ "name": "repo-rules", "kind": "dir" }],
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Delete the three root symlinks.
- Remove the `repo-rules` extra from `symlink-manifest.json`, the two symlink workflow YAMLs and `symlink.md`.
- Remove `repo-rules/**` from the corpus workflow's path filters.

### Out of Scope
- The authoring docs that name `repo-rules/` as the fallback when no `.skilled/` folder exists. That fallback still describes such a repository.
- Removing the root folder from an already linked consumer project. Its owner unlinks it with `/doctor:symlink`.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `repo-rules/` | Delete | Three symlinks |
| `.skilled/commands/doctor/assets/symlink-manifest.json` | Modify | Drop the extra |
| `.skilled/commands/doctor/assets/doctor-symlink-check.yaml`, `doctor-symlink-link.yaml`, `.skilled/commands/doctor/symlink.md` | Modify | Drop the extra from the include lists |
| `.github/workflows/repo-rules-corpus.yml` | Modify | Drop the root path filter |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The root `repo-rules/` folder is gone and `check-repo-rules.cjs` still ends `RESULT: PASSED (7/7 checks)`. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-002 | No doctor symlink surface offers a `repo-rules` extra, and both symlink test suites pass. |
| REQ-003 | The corpus workflow filters name no root path, and `check-gate-inputs` passes. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `ls repo-rules` fails with no such file or directory.
- **SC-002**: `grep -n repo-rules .skilled/commands/doctor/assets/symlink-manifest.json` prints nothing.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | A consumer project linked with `--include repo-rules` keeps a dangling link | Low | `/doctor:symlink check` reports it, and the rules still reach the project through `.skilled` |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

N/A: a folder removal and config edits, no service runs.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: `--include` with no extras links only the core and runtimes, as before.
- Maximum input: `--include github,utcp,env`, the full remaining set.
- Failure path: `--include repo-rules` now names an unknown extra, which the symlink engine reports.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 4/25 | Five files and one folder |
| Risk | 4/25 | Doctor linking for opt-in extras |
| Research | 3/20 | One reference search |
| **Total** | **11/70** | **Level 2, matching its siblings** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The operator asked for the root folder to go and the `.skilled/` one to stay.
<!-- /ANCHOR:questions -->
