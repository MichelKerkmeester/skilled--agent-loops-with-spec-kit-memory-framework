---
title: "Tasks: Phase 4: reference-routing-wiring"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "reference routing wiring tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: reference-routing-wiring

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

- [x] T001 Capture the gate baseline (`sk-code/ROUTER.md`). Verify: `verify-router-sync.cjs` prints `router-sync: 4/5 checks passed` with four orphans.
- [x] T002 Inventory which surfaces name each moved file (`.skilled/skills/`). Verify: `grep -rlF <file>.md` per owning skill.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Wire the four sk-code references into their intents and shared controls (`sk-code/ROUTER.md`). Verify: `verify-router-sync.cjs` prints `router-sync: 5/5 checks passed`.
- [x] T004 [P] List them in sk-code's docs (`SKILL.md`, `README.md`, `shared/README.md`). Verify: `rg -n scope-discipline .skilled/skills/sk-code/SKILL.md` prints one line.
- [x] T005 [P] Link the delegation reference from the CLI hub (`SKILL.md`, `README.md`). Verify: `parent-skill-check.cjs` passes.
- [x] T006 [P] Load blast-radius with FINISH (`sk-git/ROUTER.md`, `SKILL.md`, `README.md`). Verify: `rg -n blast-radius .skilled/skills/sk-git/ROUTER.md` prints the map line.
- [x] T007 [P] Load skill-hub-routing with PARENT_HUB (`sk-create-skill/ROUTER.md`, `sk-doc/ROUTER.md`, `max-load.md`). Verify: `parent-skill-check.cjs .skilled/skills/sk-doc` passes.
- [x] T008 Reword the framing line and headings in six references. Verify: `rg 'expands .AGENTS|WHAT THIS RULE IS NOT'` over them prints nothing.
- [x] T009 Write patch changelog entries through `/create:changelog` (`.skilled/changelog/`). Verify: shape and voice gates exit 0.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Run the router, leaf and hub suites. Verify: `node --test` prints `pass 152` and `fail 0`.
- [x] T011 Check leaf manifests and the sk-doc playbook. Verify: `generate-leaf-manifest.cjs --check` prints OK for four skills, and the playbook validator exits 0.
- [x] T012 Commit on main and push. Verify: `git rev-parse main origin/main` prints one sha twice.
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

- [x] CHK-010 [P0] Code passes lint/format checks: `validate_document.py` exits 0 on every edited reference
- [x] CHK-011 [P0] No console errors or warnings: hub checks report 0 warnings
- [x] CHK-012 [P1] Error handling implemented: N/A, no code paths changed
- [x] CHK-013 [P1] Code follows project patterns: the CLI hub keeps its packet-qualified map
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Manual testing complete: router-sync 5/5, hub checks OK
- [x] CHK-022 [P1] Edge cases tested: full-inventory scenario updated and validated
- [x] CHK-023 [P1] Error scenarios validated: orphan check caught the gap before the change
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class: `class-of-bug`, every moved reference lacked routing.
- [x] CHK-FIX-002 [P0] Same-class inventory: all seven moved files checked by grep in their owning skills.
- [x] CHK-FIX-003 [P0] Consumer inventory: routers, SKILL.md, README, leaf manifests and the max-load scenario.
- [x] CHK-FIX-004 [P0] N/A: no security, path or parser change.
- [x] CHK-FIX-005 [P1] Matrix: seven references by four surfaces (router, SKILL.md, README, manifest).
- [x] CHK-FIX-006 [P1] N/A: nothing reads process-wide state.
- [x] CHK-FIX-007 [P1] Evidence pinned to the working-tree diff on HEAD `12a6bd9d17f`, committed as one phase commit.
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
- [x] CHK-042 [P2] README updated (if applicable)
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
