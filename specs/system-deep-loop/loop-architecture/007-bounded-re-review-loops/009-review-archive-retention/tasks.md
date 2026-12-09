---
title: "Tasks: Strip bulk from older review archives"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "review archive retention tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Strip bulk from older review archives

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

- [x] T001 Read the two archive paths in the workflow (`.skilled/commands/deep/assets/deep-review.yaml`) and measure the audited archive. Verify: `du -sh` prints 8.8G over 26 archives.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Write the script and wiring cases (`.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts`). Verify: the cases exist before the script and the workflow calls; none was observed failing first.
- [x] T003 Add `review-archive-retention.cjs`. Verify: the three script cases pass.
- [x] T004 Add both `archive_retention` calls and regenerate the compiled contract. Verify: the wiring case passes and `check-contract-drift.cjs` exits 0.
- [x] T005 Describe the retention in `.skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md` and add the README rows.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T006 Run the full runtime suite and typecheck. Verify: PASS: 240 files, 4,151 passed, 11 skipped with phases 007 to 009 applied (baseline 237 and 4,140); typecheck PASS: exit 0.
- [x] T007 Remove a bulk folder that holds read-only folders. Verify: the read-only case failed with `ENOTEMPTY` before the fix and passes after it; the full suite passes 240 files, 4,162 tests, 11 skipped; typecheck exit 0; the chat UX review archive went from 9.4 GB to 989 MB.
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
- **Research**: See `../001-research-five-fixes/research/research.md`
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

- [x] CHK-010 [P0] Code follows the sk-code JavaScript standards
- [x] CHK-011 [P0] No stray console output
- [x] CHK-012 [P1] Error paths return a value or a typed result
- [x] CHK-013 [P1] No ephemeral ids in code comments
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Measured against real data where the research had it
- [x] CHK-022 [P1] Edge cases tested
- [x] CHK-023 [P1] The full runtime suite and typecheck rerun
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class recorded in spec.md
- [x] CHK-FIX-002 [P0] Same-class producers checked
- [x] CHK-FIX-003 [P0] Consumer inventory completed
- [x] CHK-FIX-004 [P1] Adversarial cases tested
- [x] CHK-FIX-005 [P1] Matrix axes listed in plan.md
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets
- [x] CHK-031 [P0] Inputs validated at the boundary
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan and tasks synchronized
- [x] CHK-041 [P1] Code comments carry the why
- [x] CHK-042 [P2] READMEs updated
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files only in the session scratchpad
- [x] CHK-051 [P1] No temp file left in the repository
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 9 | 9/9 |
| P1 Items | 11 | 11/11 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-09
<!-- /ANCHOR:summary -->

---
