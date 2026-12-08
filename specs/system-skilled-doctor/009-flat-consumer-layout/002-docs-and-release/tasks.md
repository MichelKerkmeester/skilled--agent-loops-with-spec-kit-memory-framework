---
title: "Tasks: Phase 2: docs-and-release"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "docs and release tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: docs-and-release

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

`D` is `.skilled/skills/system-skilled-doctor`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Confirm phase 001 is on local `main` (`.skilled/commands/doctor/scripts/overlay-engine.cjs`). Verify: `git log --oneline -5` shows the phase 001 commit.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T002 [P] Describe what a stage copies in the re-pin step (`.skilled/commands/doctor/overlay.md`). Verify: `grep -n "repin-runs" .skilled/commands/doctor/overlay.md` prints a line in the re-pin step.
- [ ] T003 [P] Add the flat-layout section (`$D/references/overlays.md`). Verify: `grep -n '"overlayDir": "overlays"' $D/references/overlays.md` prints one line.
- [ ] T004 Bump the version and write the changelog entry (`$D/SKILL.md`, `$D/changelog/`). Verify: `grep -n "^version" $D/SKILL.md` matches the new `changelog/v<next>.md` file name.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T005 Run the doctor overlay suite from the release commit (`.skilled/commands/doctor/scripts/tests/`). Verify: 0 failures.
- [ ] T006 Push `main` after the operator's yes and record the id (`implementation-summary.md`). Verify: `git branch -r --contains <id>` lists `origin/main`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] The pushed id is recorded for ai-speckit's re-pin
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
