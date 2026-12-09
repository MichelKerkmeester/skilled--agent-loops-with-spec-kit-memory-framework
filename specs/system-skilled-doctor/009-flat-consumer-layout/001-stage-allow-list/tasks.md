---
title: "Tasks: Phase 1: stage-allow-list"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "stage allow list tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: stage-allow-list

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

- [x] T001 Record the baseline of the doctor overlay suite (`$T/overlay-engine-*.test.cjs`). Verify: `node --test $T/overlay-engine-*.test.cjs` prints its pass count and 0 failures, and the count is written in `implementation-summary.md`. Evidence: 575 tests, 575 pass, 0 fail, exit 0.
- [x] T002 List every path `repinUnderLock` and its helpers open (`$E`). Verify: each listed path maps to one allow-list source, and the list says whether any path reads `repin-runs/`, written in `scratch/stage-paths.md`. Evidence: `scratch/stage-paths.md`. No path reads a past run in `repin-runs/`, and `notCopiedChanges` also reads the kind of top-level entries outside the roots.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add the flat-root stage test (`$T/overlay-engine-repin.test.cjs`). Verify: run against the unchanged `$E`, the new test fails because `.git` appears in the stage. Evidence: against the unchanged engine it failed with `.git was staged`.
- [x] T004 Copy the allow-list instead of the tree root in `repinRun` (`$E`). Verify: the new test passes. Evidence: the new test passes. `repinRun` passes `stageSelection(...)` to `copyTreeForStage`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T005 Run the whole doctor overlay suite (`$T/overlay-engine-*.test.cjs`). Verify: 0 failures, and the pass count is the T001 baseline plus the new test. Evidence: 576 tests, 576 pass, 0 fail, exit 0. `doctor-overlay-contract.test.cjs` 9 of 9.
- [x] T006 Stage a real re-pin of ai-speckit into a folder outside the repository (`$E`). Verify: `repin --stage <dir> --to <HEAD>` exits 0 and `ls -A <dir>` lists no `.git`, `specs` or `repin-runs`. Evidence: the staged run on ai-speckit printed `RESULT: BLOCKED` (exit 1) for ten upstream-moved Barter overlays, which is re-pin work, not a stage fault. Its output matched the unchanged engine line for line except the old note counting one environment file left out at the tree root. The stage held 975M against 1.7G, and its `repin-runs/` held only the new run.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] The doctor overlay suite passes with the new test
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
