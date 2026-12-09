---
title: "Tasks: Phase 2: reply-card-delivery"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "reply card delivery tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: reply-card-delivery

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

- [x] T001 Generate the cards (`build-rule-cards.cjs`). Verify: it prints `cards=3 written=3`.
- [x] T002 Baseline the session-start suite. Verify: `Tests  21 passed (21)`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add `buildReplyRulesSection` and the post-budget append (`session-prime.ts`). Verify: `eslint` exits 0.
- [x] T004 Add the present, absent and truncated cases (`hook-session-start.vitest.ts`). Verify: `Tests  24 passed (24)`.
- [x] T005 Rewrite Gate 6 and regenerate the manifest (`AGENTS.md`). Verify: `agents-md-manifest.cjs --check` prints PASS within 16,384 bytes.
- [x] T006 [P] Document the section (`.skilled/hooks/injection-contract.md`). Verify: `rg -n 'Reply Rules' .skilled/hooks/injection-contract.md` prints one line.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T007 Build `dist` and run the hook from the repository root. Verify: the output lists `## Reply Rules` and three card headings.
- [x] T008 Run the Pi, Vibe and compact-cycle suites. Verify: each passes.
- [x] T009 Run `build-rule-cards.cjs --check` and the corpus checker. Verify: both print PASSED.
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

- [x] CHK-010 [P0] The hook passes `eslint` and the build
- [x] CHK-011 [P0] No check in the baseline regresses
- [x] CHK-012 [P1] An unreadable card never drops the brief
- [x] CHK-013 [P1] The section follows the existing OutputSection pattern
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] The built hook prints the cards end to end
- [x] CHK-022 [P1] Other runtime session-start suites pass
- [x] CHK-023 [P1] AGENTS.md prefix within budget
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class recorded: `cross-consumer`, every runtime that runs session-prime.
- [x] CHK-FIX-002 [P0] Session-start adapters inventoried per runtime.
- [x] CHK-FIX-003 [P0] Consumer inventory: Claude, Codex, Cursor, Devin, Pi, DSH, Vibe; OpenCode not a consumer.
- [x] CHK-FIX-004 [P0] N/A: no security, path, parser or redaction code changes.
- [x] CHK-FIX-005 [P1] Matrix: four sources by cards present or absent.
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
- [x] CHK-041 [P1] Code comments carry the durable why
- [x] CHK-042 [P2] Injection contract updated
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
