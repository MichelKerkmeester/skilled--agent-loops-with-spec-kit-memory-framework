---
title: "Tasks: Phase 3: classifier-history-scrub"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "classifier history scrub tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: classifier-history-scrub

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

- [x] T001 Inventory history hits (specs and changelogs). Verify: the hit list is written to scratch. Evidence: 920 markdown files split into 46 batch lists under `scratch/batches/`
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Delete classifier packets and scratch files (specs/). Verify: no folder or file name matches the pattern. Evidence: 5 packets, 72 scratch files and 14 hook README snapshots deleted, and the name check over `git ls-files -co` prints 0
- [x] T003 Cut mention lines from logs and machine files (specs/**/scratch). Verify: no machine file matches. Evidence: 1,138 plus 95 files pruned by line and 727 JSON files by entry
- [x] T004 Scrub prose with the worker swarm (spec docs and changelogs). Verify: no doc matches. Evidence: 46 of 46 batches report `exit=0` and `LEFT: none`
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T005 Rerun the phase grep (repository root). Verify: prints 0. Evidence: the word-boundary sweep leaves only the four generated stores and the advisor graph that phase 004 rebuilds, plus a prompt-injection-screening false positive in `skill_advisor.py`
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] The phase grep prints 0 outside the stores phase 004 regenerates
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
