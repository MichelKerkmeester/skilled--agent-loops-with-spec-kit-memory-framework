---
title: "Tasks: Bounded re-review mode"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "bounded re-review tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Bounded re-review mode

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

- [x] T001 Read the restart, scope-discovery, config and synthesis steps (`.skilled/commands/deep/assets/deep-review.yaml`). Verify: `rg -n 'step_apply_lifecycle_request|step_convergence_report' .skilled/commands/deep/assets/deep-review.yaml` prints both.
- [x] T002 Read the replay gate and the lineage value copy (`.skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs`, `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs`). Verify: `rg -n fixCompletenessReplayGate .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs` prints the gate.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Write the script tests (`.skilled/skills/system-deep-loop/runtime/tests/unit/rereview.vitest.ts`). Verify: the notRun, empty-scope and refusal cases fail before the script change.
- [x] T004 Build `rereview.cjs` and the generation stop reasons (`.skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs`, `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs`). Verify: 13 script tests pass.
- [x] T005 Write the replay gate and lineage value tests, then widen the gate and copy the block (`.skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs`, `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs`). Verify: the three new cases fail first, then pass.
- [x] T006 Write the wiring test, then wire the workflow (`.skilled/skills/system-deep-loop/runtime/tests/unit/rereview-workflow-wiring.vitest.ts`, `.skilled/commands/deep/assets/deep-review.yaml`). Verify: 5 wiring tests fail first, then pass.
- [x] T007 Add the flag rows, bindings and protocol section, and regenerate the compiled contract. Verify: `check-contract-drift.cjs` prints `OK commands=2`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T008 Run a two-generation chain through the CLI in a temp repository. Verify: fixAndRerun, a two-file scope, stalled, then a refused plan at exit 3.
- [x] T009 Run the full runtime suite and typecheck. Verify: PASS: 235 files, 4,132 passed, 11 skipped (baseline 234 and 4,120); the only failures were 4 test-first cases of the next phase, in a file not part of this commit; typecheck PASS: exit 0.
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
