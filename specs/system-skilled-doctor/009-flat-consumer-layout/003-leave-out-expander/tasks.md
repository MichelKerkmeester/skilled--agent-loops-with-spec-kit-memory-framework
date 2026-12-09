---
title: "Tasks: Phase 3: leave-out-expander"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "leave out expander tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: leave-out-expander

<!-- SPECKIT_LEVEL: 1 -->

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

`E` is `.skilled/commands/doctor/scripts/overlay-engine.cjs`. `T` is `.skilled/commands/doctor/scripts/tests`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the operator's decision that `leaveOut` belongs upstream (`spec.md`). Verify: `grep -n "Decision:" spec.md` prints the decision line. Recorded 2026-12-08.
- [ ] T002 Record the baseline suite count and Barter's check output (`implementation-summary.md`). Verify: `node --test $T/overlay-engine-*.test.cjs` prints 0 failures, and ai-speckit `node overlays/checks/leave-out.cjs` exits 0.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 Add the equality and refusal tests (`$T/overlay-engine-remove-items.test.cjs`). Verify: both fail against the unchanged `$E`.
- [ ] T004 Validate and expand `leaveOut` in `loadManifest` (`$E`). Verify: both new tests pass.
- [ ] T005 [P] Document the key and its limits (`.skilled/commands/doctor/overlay.md`). Verify: `grep -n "leaveOut" .skilled/commands/doctor/overlay.md` prints at least one line.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T006 Run the whole doctor overlay suite (`$T/`). Verify: 0 failures and the baseline count plus the new tests.
- [ ] T007 Stage a re-pin of ai-speckit onto the commit with `leaveOut` in place of the derivable rows (`$E`). Verify: `repin --stage <dir>` exits 0 and its report names the same removals as the hand-written manifest.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] The equality test passes and fails on a removed path
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
