---
title: "Tasks: Phase 5: authoring-alignment"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "authoring alignment tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 5: authoring-alignment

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

- [x] T001 Capture the corpus baseline (`.skilled/repo-rules/`). Verify: `check-repo-rules.cjs` prints `phrases=70` and `RESULT: PASSED (7/7 checks)`.
- [x] T002 Show that a root corpus search misses (`repo-rules/`). Verify: `grep -rn '^  - "next steps for the operator"' repo-rules/` exits 1 with no output.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Correct corpus counts and examples to the three reply rules (`references/creation-standards.md`). Verify: `rg -n '255 phrases' references/creation-standards.md` prints nothing.
- [x] T004 [P] Send an action rule to its skill's `ROUTER.md` load set (`references/decision-tests.md`, `references/agents-md-integration.md`, `SKILL.md`). Verify: `rg -n ROUTER.md references/decision-tests.md` prints lines 56 and 155.
- [x] T005 [P] State the card location and a reply-rule Quick Start sample (`SKILL.md`, `README.md`). Verify: `rg -n 'repo-rules/cards/' SKILL.md` prints line 15.
- [x] T006 [P] Point every playbook corpus search at `.skilled/repo-rules/` and replace refused prompts (`manual-testing-playbook/`, ten files). Verify: the SC-002 grep prints nothing.
- [x] T007 [P] Reword the `/create:repo-rule` discriminator (`sk-doc/command-metadata.json`). Verify: command bridges report `changed: []`.
- [x] T008 Trim the seven moved references to 8 trigger phrases and bump their versions. Verify: each frontmatter lists 8 phrases.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T009 Run the corpus check. Verify: `check-repo-rules.cjs` prints `RESULT: PASSED (7/7 checks)`.
- [x] T010 Validate each edited mode doc. Verify: `validate_document.py` prints VALID for each.
- [x] T011 Rebuild the trigger index. Verify: `generate-trigger-index.mjs --check` exits 0.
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

- [x] CHK-010 [P0] Code passes lint/format checks: `validate_document.py` VALID on every edited mode doc
- [x] CHK-011 [P0] No console errors or warnings: `check-repo-rules.cjs` 7/7
- [x] CHK-012 [P1] Error handling implemented: N/A, no code paths changed
- [x] CHK-013 [P1] Code follows project patterns: moved references follow the skill reference template
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Manual testing complete: each changed prompt walked through the four decision tests
- [x] CHK-022 [P1] Edge cases tested: a corpus search with no hit exits 1
- [x] CHK-023 [P1] Error scenarios validated: RRA-001 step 2 expects the one prose hit `communication.md` really gives
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class: `class-of-bug`, the mode described the corpus before the slimdown.
- [x] CHK-FIX-002 [P0] Same-class inventory: every file under `sk-create-repo-rule/` searched for root `repo-rules/` paths and old counts.
- [x] CHK-FIX-003 [P0] Consumer inventory: command metadata, playbook, README, trigger index.
- [x] CHK-FIX-004 [P0] N/A: no security, path or parser change.
- [x] CHK-FIX-005 [P1] Matrix: ten playbook files by two axes (corpus path, prompt agreement with the summary file).
- [x] CHK-FIX-006 [P1] N/A: nothing reads process-wide state.
- [x] CHK-FIX-007 [P1] Evidence pinned to the working-tree diff on HEAD `7167a3f662f`, committed as the phase commits.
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
