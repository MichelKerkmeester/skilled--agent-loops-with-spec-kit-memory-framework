---
title: "Tasks: Phase 6: root-folder-removal"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "root folder removal tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 6: root-folder-removal

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 List the root folder and its consumers (`repo-rules/`). Verify: `ls -la repo-rules/` prints three symlinks and `git grep` finds the manifest extra and the CI filter.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Delete the three root symlinks (`repo-rules/`). Verify: `ls repo-rules` fails.
- [x] T003 [P] Drop the `repo-rules` extra (`symlink-manifest.json`, `doctor-symlink-check.yaml`, `doctor-symlink-link.yaml`, `symlink.md`). Verify: `grep -n repo-rules` over the manifest prints nothing.
- [x] T004 [P] Drop the root path filter (`.github/workflows/repo-rules-corpus.yml`). Verify: `check-gate-inputs` prints `61 passed, 0 failed`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T005 Run both symlink suites. Verify: `symlink-engine.test.cjs` 25 pass, `doctor-symlink-contract.test.cjs` 34 pass, 0 fail.
- [x] T006 Run the corpus check. Verify: `check-repo-rules.cjs` prints `RESULT: PASSED (7/7 checks)`.
- [x] T007 Try the removed extra. Verify: `symlink-engine.cjs check --include repo-rules` exits 2 with `unknown extra: repo-rules`.
- [x] T008 Retire the `repo-rules` entry (`symlink-manifest.json`, `symlink-engine.cjs`, `symlink.md`). Verify: on a temp project with a dangling `repo-rules` link, plan lists `remove-broken repo-rules`, apply removes it and check exits 0.
- [x] T009 Cover the retired entry (`tests/symlink-engine.test.cjs`). Verify: 28 pass, 0 fail, and dropping the retired entries from `isManifestTarget` fails the older-run test.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
- [x] CHK-003 [P1] Dependencies identified and available
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Code passes lint/format checks: the manifest parses as JSON
- [x] CHK-011 [P0] No console errors or warnings: symlink suites 0 fail
- [x] CHK-012 [P1] Error handling implemented: a non-array `retired` is refused as an unsupported manifest shape
- [x] CHK-013 [P1] Code follows project patterns: the other extras keep their shape
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Manual testing complete: the removed extra exits 2 on a temp folder
- [x] CHK-022 [P1] Edge cases tested: an unknown extra is refused
- [x] CHK-023 [P1] Error scenarios validated: `ERROR: unknown extra: repo-rules` names its fix
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class: `instance-only`, one duplicate folder and its one extra.
- [x] CHK-FIX-002 [P0] Same-class inventory: `git grep repo-rules` over `.skilled`, `.github` and the root docs.
- [x] CHK-FIX-003 [P0] Consumer inventory: symlink manifest, symlink YAMLs and doc, corpus workflow.
- [x] CHK-FIX-004 [P0] Path safety: only a link whose text points into the Skilled checkout counts as retired, so a project's own folder or outside link stays.
- [x] CHK-FIX-005 [P1] Matrix: four extras by check and link.
- [x] CHK-FIX-006 [P1] N/A: nothing reads process-wide state.
- [x] CHK-FIX-007 [P1] Evidence pinned to the working-tree diff on HEAD `f75f6dc90ea`, committed as one phase commit.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets
- [x] CHK-031 [P0] Input validation implemented: N/A, documents only
- [x] CHK-032 [P1] Auth/authz working correctly: N/A
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized
- [x] CHK-041 [P1] Code comments adequate: N/A
- [x] CHK-042 [P2] README updated (if applicable): `symlink.md` is the command doc
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only
- [x] CHK-051 [P1] scratch/ cleaned before completion
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-09
<!-- /ANCHOR:summary -->
