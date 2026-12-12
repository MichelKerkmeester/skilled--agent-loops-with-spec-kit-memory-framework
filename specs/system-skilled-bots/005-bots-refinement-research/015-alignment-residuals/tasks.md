---
title: "Tasks: Alignment residuals for the bots work"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "bots alignment residuals tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Alignment residuals for the bots work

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

`B` is `.skilled/skills/system-skilled-bots/runtime` and `A` is `.skilled/skills/system-skilled-advisor/runtime`. Run every verify command from the worktree root unless it names a folder.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Reproduce the five findings and the probe miss on origin/main (`$B/lib/`, the advisor CLI). Verify: `advisor_recommend` with thresholds off prints confidence 0.25 for `bots grants list` and 0.8676 for `list the bots grants`.
- [x] T002 Capture the advisor baselines before the scorer edit (`$A`). Verify: vitest prints 3591 passed, the eval prints 161/196, 49/63 and 21/24, and the regression suite prints 86/86.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 [P] Remove the unreachable mismatch branch (`$B/lib/runner.ts`). Verify: the runner suite passes unchanged.
- [x] T004 [P] Store new words over a grant's answer (`$B/lib/answer.ts`). Verify: the extended re-answer test fails on main's file and passes on the fix.
- [x] T005 [P] Leave live copies out of the quarantine groups, and skip parsing under the bound (`$B/lib/request-queue.ts`). Verify: the new quarantine test fails on main's file, and the done-bound tests pass unchanged.
- [x] T006 [P] Bind done-file removal to the identity's folder (`$B/lib/status-index.ts`). Verify: the new boundary test fails on main's file and passes on the fix.
- [x] T007 Lift the skill's own signal for a closing list or show verb (`$A/lib/scorer/fusion.ts`). Verify: `advisor_recommend` returns `system-skilled-bots` for `bots grants list`.
- [x] T008 Add surface S17 to the local surface map (`.skilled/commands/assets/local-skilled-alignment/surface-map.yaml`). Verify: `run-battery.cjs --surfaces S17` prints `fired=S17 pass=3 fail=0`.
- [x] T009 Record the fixes in the advisor changelog and the open release notes (`.skilled/skills/system-skilled-advisor/changelog/v2.1.3.0.md`, `.skilled/changelog/skilled/v4.2.2.0.md`). Verify: `check_changelog_shape.py` prints PASS for both.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Run the bots gates (`$B`). Verify: `npm run typecheck` exits 0 and `npx vitest run --no-coverage` prints 1975 passed in 104 files.
- [x] T011 Rerun the advisor gates against the baseline (`$A`). Verify: vitest prints 3593 passed, every eval metric equals its baseline, the miss list is identical and the regression suite prints 88/88.
- [x] T012 Validate the packet. Verify: `validate.sh <this folder> --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] Each changed behaviour has a test that fails without its fix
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

This packet has no blocked tasks.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md. Verify: `grep -c '^| REQ-' spec.md` prints 4.
- [x] CHK-002 [P0] Technical approach defined in plan.md. Verify: `grep -n '^## 3' plan.md` prints one line.
- [x] CHK-003 [P1] Dependencies available. Verify: the skilled run folder holds `findings.json`, and `command -v cargo` prints a path.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Typecheck and quality gate pass. Verify: `npm run typecheck` exits 0 in both runtimes, and `quality-gate.cjs` prints `findings: 0`.
- [x] CHK-011 [P0] No test warnings or failures. Verify: bots vitest prints 1975 passed and advisor vitest prints 3593 passed.
- [x] CHK-012 [P1] Error handling fails closed. Verify: `pruneDoneFile` returns false on any stat or realpath error, and the boundary test shows a link left in place.
- [x] CHK-013 [P1] Comments keep the durable why. Verify: `check-comment-hygiene.sh` exits 0 on the nine changed TypeScript files.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met. Verify: every row of `acceptance-criteria.md` reads Met.
- [x] CHK-021 [P0] Manual testing complete. Verify: the bots prompts were scored through the advisor CLI after the rebuild.
- [x] CHK-022 [P1] Edge cases tested. Verify: the same-words re-answer keeps the grant id, and `bots list` still abstains.
- [x] CHK-023 [P1] Error scenarios validated. Verify: a scope without Rust plans 0 S17 rows.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each finding has a class: the scorer lift is `cross-consumer`, P2-4 is `security`, the rest are `instance-only`.
- [x] CHK-FIX-002 [P0] Same-class inventory done. Verify: every lift in `readOnlyRouteAllowed` was read; only the multi-word signal lift anchored the verb at the start.
- [x] CHK-FIX-003 [P0] Consumers checked: `quarantineByReason` feeds the status reader, `RetentionPlan.doneFiles` is built only by `planRetention`, and `readOnlyRouteAllowed` has one caller.
- [x] CHK-FIX-004 [P0] Path fix proven by a hostile case. Verify: the boundary test plans another identity's file and a link, and neither is removed.
- [x] CHK-FIX-005 [P1] Matrix axes listed in `plan.md`: verb position by signal size.
- [x] CHK-FIX-006 [P1] Hostile env variant: N/A, no changed code reads process-wide state.
- [x] CHK-FIX-007 [P1] Evidence pinned to the branch `worktrees/677-bots-alignment-residuals` off origin/main `d0a3081f0ad`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets. Verify: the diff adds code, tests and docs with no credential.
- [x] CHK-031 [P0] Path input validated. Verify: a planned done file must resolve inside its identity's done folder.
- [x] CHK-032 [P1] Auth: N/A, no access path changes.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan and tasks name the same four requirements. Verify: `grep -c '^| REQ-' spec.md` prints 4.
- [x] CHK-041 [P1] Code comments adequate. Verify: the new comments name no packet, phase or finding id.
- [x] CHK-042 [P2] Changelogs updated. Verify: both changelogs pass `validate_document.py` and `check_changelog_shape.py`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only. Verify: `find scratch -type f` prints only `.gitkeep`.
- [x] CHK-051 [P1] scratch/ cleaned. Verify: the same command prints only `.gitkeep`.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-12
<!-- /ANCHOR:summary -->

---



