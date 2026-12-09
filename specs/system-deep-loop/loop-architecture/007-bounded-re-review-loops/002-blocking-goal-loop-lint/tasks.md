---
title: "Tasks: Blocking goal lint for uncapped review loops"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "blocking goal loop lint tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Blocking goal lint for uncapped review loops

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

- [x] T001 Baseline the sk-create-goal suites (`scripts/tests/`). Verify: check-goal 20, lint-goal-criteria 12, template-parity 4 pass.
- [x] T002 Measure the linter on the audited goal (`.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs`). Verify: no row names D5 and exit is 0.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Write the failing loop-cap tests (`scripts/tests/lint-goal-criteria.test.cjs`). Verify: 7 new tests fail before the change.
- [x] T004 Add `readLoopCapFindings` and the `loop_cap` report rows (`.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs`). Verify: `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs` prints `pass 20`.
- [x] T005 Exit 1 on a `loop_cap` row (`.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs`). Verify: the CLI test sees status 1 for the uncapped goal and 0 for the plain one.
- [x] T006 Add `step_loop_cap` to both create-goal workflows (`.skilled/commands/create/assets/`). Verify: both files parse with `yaml.safe_load`.
- [x] T007 State the rule in the authoring standards and update the skill docs and the AC template. Verify: `hvr_scan.py` on the added lines reports 0 hard blockers.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T008 Run the census over every goal. Verify: `--all` flags only `019-memory-decommission-branch-landing/goal.md:58`.
- [x] T009 Run the audited D5 without its cap. Verify: `loop_cap specs/audited/goal.md:48: missing round cap | no-progress exit`, exit 1.
- [x] T010 Run related suites. Verify: check-goal 20, template-parity 4, typo-flags 16, playbook package PASS, template cli tests 35 pass.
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

- [x] CHK-010 [P0] Code follows the CommonJS template and JSDoc rules
- [x] CHK-011 [P0] No console output added outside the report
- [x] CHK-012 [P1] A broken frontmatter returns an error, not a throw
- [x] CHK-013 [P1] No ephemeral ids in code comments
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Real-corpus census run
- [x] CHK-022 [P1] Edge cases tested: quoted, log, iteration count, named loop
- [x] CHK-023 [P1] Exit codes 0, 1 and 2 validated
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class: class-of-bug (an uncapped loop anywhere in a goal)
- [x] CHK-FIX-002 [P0] Same-class producers: the linter is the only goal-text rule reader besides check-goal.cjs
- [x] CHK-FIX-003 [P0] Consumer inventory: docs, playbook and workflows updated
- [x] CHK-FIX-004 [P1] Adversarial wording cases tested
- [x] CHK-FIX-005 [P1] Matrix axes listed in plan.md
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets
- [x] CHK-031 [P0] The linter stays read-only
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
