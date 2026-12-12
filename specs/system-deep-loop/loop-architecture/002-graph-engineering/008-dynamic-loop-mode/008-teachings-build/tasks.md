---
title: "Tasks: Phase 8: teachings-build"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "teachings build tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 8: teachings-build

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

`C` is `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`. `R` is `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`. `T` is its `tests/loop.test.cjs`. `Y` is `.skilled/commands/deep/assets/deep-loop.yaml`. "Gates pass" means the runner suite, the goal-lint suite, `parent-skill-check.cjs` and the four loop-mode playbook scripts all exit 0.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Capture the baseline gates (all files above). Verify: runner suite prints pass 51 fail 0, and the LM-004 playbook script fails on the count guard.
- [x] T002 Fix the stale LM-004 scenario (`rotation-stop-status.md`). Verify: gates pass.
- [x] T003 Fill spec, plan and tasks from the 007 build sheet (this folder). Verify: no template placeholder remains in spec.md, plan.md or tasks.md.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T004 Verify rule (`C`, `Y`). Verify: `grep -c 'must exit nonzero when the evidence bar is unmet' C` prints 1 and `grep -c 'git diff --check' C` prints 0.
- [x] T005 Counts rule (`Y`). Verify: `grep -c 'Use 0 for each count that is absent' Y` prints 0 and `grep -c 'never as 0' Y` prints 1.
- [x] T006 One shape rule (`R`, `C`, `T`). Verify: `grep -c 'does not allow after edges' R` prints 0 and gates pass.
- [x] T007 Delete `--diff-read` (`R`, `Y`, `C`, `T`). Verify: `grep -n -e diff-read -e diff_read -e diffRead R Y C T` prints nothing and the run-2 trial `status` prints `"stop":"capped"`.
- [x] T008 Child-loop sentence (`C`). Verify: `grep -c 'make that cycle a child loop' C` prints 1.
- [x] T009 Hub patch bump to 2.3.0.1 with a changelog line per item (hub version files, `changelog/v2.3.0.1.md`). Verify: `parent-skill-check.cjs` exits 0.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T010 Rerun every gate from the final state. Verify: gates pass.
- [x] T011 Fill `implementation-summary.md` and the goal log. Verify: every adopt-now item is listed as built or blocked.
- [x] T012 Validate this folder. Verify: `validate.sh --strict` prints RESULT: PASSED.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---



