---
title: "Tasks: Phase 7: agents-md-link-target"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "agents md link target tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 7: agents-md-link-target

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`C` is `.skilled/commands/doctor/scripts/agents-md-check.cjs`. `T` is `.skilled/commands/doctor/scripts/tests/agents-md-check.test.cjs`, run from its folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Record the suite baseline (`T`). Verify: `node --test agents-md-check.test.cjs` prints `tests 44`, `pass 44`, `fail 0`.
- [x] T002 Record the scratch verdicts (`C`). Verify: the `good`, `foreign` and `dangling` repositories each print state `PASS` for `CLAUDE.md`, as `spec.md` Measured Behavior shows.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T003 Add a case for a `CLAUDE.md` link into another repository and a case for a dangling link (`T`). Verify: on the unchanged checker both fail with `'PASS' !== 'FINDING'`, and the other 44 pass.
- [x] T004 Compare resolved paths in the symbolic-link branch of `copyVerdict` (`C`). Verify: `node --test agents-md-check.test.cjs` prints `tests 46`, `pass 46`, `fail 0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T005 Rerun the scratch repositories (`C`). Verify: `good` prints `PASS` kind `symlink`, `foreign` prints `FINDING` kind `symlink elsewhere`, and `dangling` prints `FINDING` kind `broken symlink`.
- [x] T006 Run the whole doctor suite (`.skilled/commands/doctor/scripts/tests/`). Verify: `node --test *.test.cjs` reports the baseline pass and fail counts plus the 2 new passes.
- [x] T007 Validate the packet (`spec.md`). Verify: `validate.sh <packet> --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] `implementation-summary.md` names the two changed files and the 46 of 46 result
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---

