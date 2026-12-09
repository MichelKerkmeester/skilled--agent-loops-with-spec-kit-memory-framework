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

- [x] T001 Confirm phase 001 is on local `main` (`.skilled/commands/doctor/scripts/overlay-engine.cjs`). Verify: `git log --oneline -5` shows the phase 001 commit. Evidence: `git log --oneline -- overlay-engine.cjs` shows `03677f31a1b` feat(commands) stage allow-list, on `origin/main`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 [P] Describe what a stage copies in the re-pin step (`.skilled/commands/doctor/overlay.md`). Verify: `grep -n "repin-runs" .skilled/commands/doctor/overlay.md` prints a line in the re-pin step. Evidence: the first pass named the entries only in `references/overlays.md`, and this grep printed nothing, so `f1593881ab2` made step 13 name them. The grep now prints line 110.
- [x] T003 [P] Add the flat-layout section (`$D/references/overlays.md`). Verify: `grep -n '"overlayDir": "overlays"' $D/references/overlays.md` prints one line. Evidence: the grep prints line 483 of `references/overlays.md`.
- [x] T004 Bump the version and write the changelog entry (`$D/SKILL.md`, `$D/changelog/`). Verify: `grep -n "^version" $D/SKILL.md` matches the new `changelog/v<next>.md` file name. Evidence: `SKILL.md` line 5 reads `version: 1.3.1.0`, and `changelog/v1.3.1.0.md` exists.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T005 Run the doctor overlay suite from the release commit (`.skilled/commands/doctor/scripts/tests/`). Verify: 0 failures. Evidence: 585 tests, 585 pass, 0 fail, exit 0, run from `f1593881ab2` on 2026-12-08.
- [x] T006 Push `main` after the operator's yes and record the id (`implementation-summary.md`). Verify: `git branch -r --contains <id>` lists `origin/main`. Evidence: pushed `af0821c3f0d` and then `f1593881ab2` under the operator's standing rule for Skilled pushes. `git branch -r --contains f1593881ab2` lists `origin/main`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] The pushed id is recorded for ai-speckit's re-pin
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
