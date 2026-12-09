---
title: "Tasks: Review scope rules: describing-doc sweep and round records"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "describing doc sweep tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Review scope rules: describing-doc sweep and round records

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

- [x] T001 Read the spec-folder resolve rule and the fan-out root scope step (`.skilled/commands/deep/assets/deep-review.yaml`). Verify: `rg -n step_fanout_scope_discovery .skilled/commands/deep/assets/deep-review.yaml` prints the step.
- [x] T002 Read research section 8 and iteration 3. Verify: the research names the YAML and SKILL.md as the change sites and no resolver module.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Write the contract checks (`.skilled/skills/system-deep-loop/runtime/tests/unit/review-scope-rules.vitest.ts`). Verify: 4 fail before the edits.
- [x] T004 Add the sweep step (`.skilled/commands/deep/assets/deep-review.yaml`). Verify: the sweep checks pass.
- [x] T005 Add the ROUND RECORDS section and the boundary sentence (`.skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl`, `.skilled/skills/system-deep-loop/deep-review/SKILL.md`). Verify: 4 pass.
- [x] T006 Update the playbook scenario and regenerate the compiled contract. Verify: `check-contract-drift.cjs` prints `OK commands=2`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T007 Run the full runtime suite and typecheck. Verify: PASS: 237 files, 4,140 passed, 11 skipped (baseline 235 and 4,132); the 2 review golden cases that read the prompt pack failed until its baseline gained the new section, then 14 of 14 passed; typecheck PASS: exit 0.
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

- [x] CHK-010 [P0] Instructions follow the workflow's existing step style
- [x] CHK-011 [P0] No stray output
- [x] CHK-012 [P1] Generic terms and the result cap bound the sweep
- [x] CHK-013 [P1] No ephemeral ids in comments or prompt text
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
