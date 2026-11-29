---
title: "Tasks: Phase 6: spec-track-rename"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "spec track rename tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 6: spec-track-rename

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

`P` is this phase folder, `specs/system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/006-spec-track-rename` after the move. `R` is `node $P/scratch/rewrite-track-locators.mjs --root specs/system-skilled-advisor --from system-skill-advisor --to system-skilled-advisor`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Capture the old-path baseline at `e74f59b5ce3` (`scratch/rg/`). Verify: `wc -l < scratch/rg/before-files-all.txt` prints 4207.
- [x] T002 Run the parent's recursive strict validate in the provisioned worktree before any change (`../`). Verify: every folder prints `RESULT: PASSED`.
- [x] T003 Run the README parity test and the two vitest files before any change (`baseline-readme-verdicts.json`). Verify: `PARITY PASS`, and vitest reports 1 and 4 passing tests.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T004 Move the track with one `git mv` (`specs/system-skill-advisor/`). Verify: `test ! -e specs/system-skill-advisor` exits 0.
- [ ] T005 Run the rewrite with `--apply` (`scratch/rewrite-track-locators.mjs`). Verify: a second run of `R` reports every count as 0.
- [ ] T006 Re-derive the metadata of every packet in the track (`repair-derived.cjs --roots specs/system-skilled-advisor --apply`). Verify: the report run afterwards exits 0.
- [ ] T007 Refresh the track and sub-track roots (`refresh-track-roots.mjs --track system-skilled-advisor --apply`). Verify: the dry run afterwards exits 0.
- [ ] T008 Follow the eight moved README paths in the parity baseline (`baseline-readme-verdicts.json`). Verify: `test_readme_verdict_parity.py` prints `PARITY PASS`.
- [ ] T009 Regenerate the trigger index set (`generate-trigger-index.mjs`). Verify: `generate-trigger-index.mjs --check` exits 0.
- [ ] T010 Add the derived redirect row for the moved track (`cite-drift-redirects.json`). Verify: `node -e` over the file finds one rule from `specs/system-skill-advisor/`.
- [ ] T011 Regenerate the description cache (`specs/descriptions.json`). Verify: no row's `specFolder` starts with `system-skill-advisor/`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T012 Run the recursive strict validate on the parent (`../`). Verify: every folder prints `RESULT: PASSED`.
- [ ] T013 Run the two vitest files that carry old-track strings (`anchor-repair-sample.vitest.ts`, `synthesis-closeout-refinements.vitest.ts`). Verify: 1 and 4 tests pass.
- [ ] T014 Run the live and historical rows of `plan.md` section 5 (`scratch/rg/`). Verify: live rows print 0 and historical rows print their baseline counts.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] `scratch/rg/after-*.txt` exists beside the baseline
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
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

A blocked task stays `[B]` with its blocker named on the line.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
- [x] CHK-003 [P1] Dependencies identified and available: the parent validate passed in this worktree before any change
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] `node --check scratch/rewrite-track-locators.mjs` exits 0
- [ ] CHK-011 [P0] The rewrite reports no non-canonical JSON file, so every rewritten file keeps its bytes outside the changed values
- [ ] CHK-012 [P1] A second `--apply` run reports zero edits
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] All acceptance criteria met
- [ ] CHK-021 [P0] Recursive strict validate passed on the parent
- [ ] CHK-022 [P1] README parity test passed after the move
- [ ] CHK-023 [P1] Both vitest files passed after the move
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] N/A: the change moves documents and touches no credential or auth path
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] Spec, plan and tasks name the same moved and edited counts
- [ ] CHK-041 [P1] The parent phase map lists this phase with its real scope
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] The rewrite script and the baseline live in this phase's `scratch/` only
- [ ] CHK-051 [P1] No temporary output is left outside `scratch/`
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 7 | 3/7 |
| P1 Items | 8 | 1/8 |
| P2 Items | 0 | 0/0 |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---
