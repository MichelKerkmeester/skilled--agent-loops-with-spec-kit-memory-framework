---
title: "Tasks: Phase 2: hub-and-track-rename"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "hub and track rename tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: hub-and-track-rename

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
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Count old-name paths and text files (repository root). Verify: 10885 paths and 9024 files. Evidence: 11,077 tracked paths at run time, after the packet was staged so it moves with the track
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Move path components with git mv (tracked tree). Verify: no tracked path names the old hub outside this packet. Evidence: 110 `git mv` calls, and `git ls-files | grep -c cli-external-orchestration` prints 0
- [x] T003 Retarget symlinks into the hub (runtime skill links). Verify: every tracked symlink resolves. Evidence: 35 links retargeted. The four links that do not resolve are research scratch that points outside the repository, and they are broken on main too
- [x] T004 Rewrite the name and its variants in text files (tracked text files). Verify: `git grep -l cli-external-orchestration` lists only this packet. Evidence: 8,669 files rewritten by the script, then 14 more for the `CLI-EXTERNAL-ORCHESTRATION` and `CLI external-orchestration` spellings it lacked. The case-insensitive grep outside this packet prints 0
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T005 Check rename detection (git index). Verify: `git diff --cached -M --name-status` shows R rows. Evidence: 10,877 R rows
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Both counts print only this packet's paths
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
