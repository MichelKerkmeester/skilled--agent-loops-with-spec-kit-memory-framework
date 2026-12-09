---
title: "Tasks: Phase 1: action-rules-to-skills"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "action rules to skills tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: action-rules-to-skills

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

- [x] T001 Capture the baseline checks (`scratch/baseline.txt`). Verify: the file shows `check-repo-rules` PASSED and `agents-md-check` STATUS=OK.
- [x] T002 Capture the pointer inventory per moved rule (`scratch/pointers-before.txt`). Verify: the file lists every non-spec file per rule.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 `git mv` the seven rules to their skill folders. Verify: `git status --short` shows seven renames.
- [x] T004 Convert each moved file to the reference shape (`scratch/convert-rule.py`). Verify: `validate_document.py --type reference` prints VALID for all seven.
- [x] T005 Retarget `AGENTS.md` pointers and regenerate the manifest. Verify: `agents-md-manifest.cjs --check` prints PASS.
- [x] T006 [P] Retarget the orchestrate agent in all six runtime copies. Verify: grep for `repo-rules/delegation` prints nothing.
- [x] T007 [P] Retarget the sk-code workflow references, the speckit assets and the three reply rules. Verify: grep for the old paths prints nothing.
- [x] T008 Remove the moved rows from `REPO RULES.md` and `.skilled/repo-rules/README.md`, and delete the root `repo-rules/` links. Verify: `check-repo-rules.cjs` prints RESULT: PASSED.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T009 Rerun the baseline checks (`scratch/after.txt`). Verify: same results as T001 apart from the rule count.
- [x] T010 Check content preservation (`git diff -M`). Verify: every moved file shows header, overview and numbering changes only.
- [x] T011 Run the doctor and sk-doc script suites touched by the router. Verify: each suite exits 0.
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

- [x] CHK-010 [P0] Moved references pass `validate_document.py`
- [x] CHK-011 [P0] No check in the baseline regresses
- [x] CHK-012 [P1] Every moved clause survives
- [x] CHK-013 [P1] Destination folders follow their skill's reference pattern
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Old-path grep prints nothing
- [x] CHK-022 [P1] Doctor and sk-doc suites exit 0
- [x] CHK-023 [P1] AGENTS.md prefix within budget
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class recorded: `cross-consumer`, every pointer to a moved file.
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed by grep per rule.
- [x] CHK-FIX-003 [P0] Consumer inventory completed for AGENTS.md, agents, skills, commands and tests.
- [x] CHK-FIX-004 [P0] N/A: no security, path, parser or redaction code changes.
- [x] CHK-FIX-005 [P1] Matrix: seven rules by their pointer files, in `scratch/pointers-before.txt`.
- [x] CHK-FIX-006 [P1] N/A: no test reads process-wide state.
- [x] CHK-FIX-007 [P1] Evidence pinned to the worktree diff, uncommitted pending the operator's commit instruction.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets
- [x] CHK-031 [P0] N/A: no input handling changes
- [x] CHK-032 [P1] N/A: no auth surface
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized
- [x] CHK-041 [P1] Moved references keep their durable rationale
- [x] CHK-042 [P2] Repo-rules README updated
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
| P0 Items | 9 | 9/9 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-09
<!-- /ANCHOR:summary -->

---
