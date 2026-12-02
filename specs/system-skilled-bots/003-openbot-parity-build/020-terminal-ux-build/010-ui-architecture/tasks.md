---
title: "Tasks: Phase 10: ui-architecture"
description: "The tasks of the ui-architecture child: scaffold, deep research, synthesis and the later design."
trigger_phrases:
  - "ui architecture tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 10: ui-architecture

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

Every command runs from the repository root, with `C` as this folder and `V=.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Scaffold this folder at Level 2 with the questions, the operator's words and the boundaries (`$C/spec.md`). Verify: `rg -c '^\| RQ[1-6] \|' $C/spec.md` prints `6`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Run the deep-research fan-out, two lineages of five iterations (`$C/research/`). Verify: the iteration count of each lineage is read from its `deep-research-state.jsonl`.
- [x] T003 Merge and synthesise (`$C/research/research.md`). Verify: `test -s $C/research/research.md` exits 0.
- [x] T004 Check the component inventory table against the crate and open every kept citation (`$C/research/research.md`). Verify: the counts kept and dropped are in `$C/implementation-summary.md`.
- [ ] T005 Stage 2: write the design with the approval line (`$C/design/ui-architecture.md`). Verify: `tail -n 1 $C/design/ui-architecture.md` prints `| **Approved** | Pending |`.
- [ ] T006 Stage 2: rewrite the build parts of these docs from the design. Verify: `bash $V $C --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T007 Run strict validation on this folder. Verify: `bash $V $C --strict` prints `RESULT: PASSED`.
- [x] T008 Run the goal check. Verify: `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $C` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] `design/ui-architecture.md` exists and its last line is the approval line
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

- [x] CHK-001 [P0] Requirements and boundaries documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] No file outside this folder changed: `git diff --stat b4ee6a8b259 -- .skilled` prints nothing
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Every kept citation opened
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No credential in any research artifact
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] spec.md, plan.md, tasks.md and goal.md name the same stages
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files only in the session scratch folder
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 6 | 5/6 |
| P1 Items | 2 | 2/2 |

**Verification Date**: 2026-12-02, stage 1 only
<!-- /ANCHOR:summary -->

---
