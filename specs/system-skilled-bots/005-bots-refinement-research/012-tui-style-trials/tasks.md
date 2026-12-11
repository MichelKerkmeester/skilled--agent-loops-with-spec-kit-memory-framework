---
title: "Tasks: TUI style trials from six Refero DESIGN.md color systems"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "tui style trials tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: TUI style trials from six Refero DESIGN.md color systems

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

`S` is `scratch/shots/`. `H` is `scratch/harness/`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Copy the capture harness and add the truecolor and page switches (`H/capture.sh`, `H/render_wide.py`). Verify: `bash -n H/capture.sh` and a Python parse of the renderer print `SYNTAX_OK`.
- [x] T002 Write the five-shot template (`H/shots-template.tsv`). Verify: every row opens with `ground CANVAS ; wait Message archive`.
- [x] T003 Capture today's look as a baseline (`S/00-today/`). Verify: `run.tsv` lists five `settled` rows.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 [P] Map, build and capture Oxide (`S/01-oxide/`). Verify: five `settled` rows and `mapping.md` exist.
- [x] T005 [P] Map, build and capture Warp code (`S/02-warp/`). Verify: five `settled` rows and `mapping.md` exist.
- [x] T006 [P] Map, build and capture Linear (`S/03-linear/`). Verify: five `settled` rows and `mapping.md` exist.
- [x] T007 [P] Map, build and capture Cursor (`S/04-cursor/`). Verify: five `settled` rows and `mapping.md` exist.
- [x] T008 [P] Map, build and capture Fingerprint (`S/05-fingerprint/`). Verify: five `settled` rows and `mapping.md` exist.
- [x] T009 [P] Map, build and capture Claude (`S/06-claude/`). Verify: five `settled` rows and `mapping.md` exist.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Confirm each copy changed only `sheet.rs` colors. Verify: `diff -rq` lists `sheet.rs` alone per copy.
- [x] T011 Confirm the shipped crate is untouched. Verify: `git status --porcelain` lists only the untracked packet folder.
- [x] T012 Review every frame and record a verdict per style (`implementation-summary.md`). Verify: the Verification table holds six style verdicts.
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
