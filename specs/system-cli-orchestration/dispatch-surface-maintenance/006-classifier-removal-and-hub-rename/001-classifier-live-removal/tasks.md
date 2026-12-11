---
title: "Tasks: Phase 1: classifier-live-removal"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "classifier live removal tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: classifier-live-removal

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

- [x] T001 Measure live classifier mentions (repository root). Verify: `git grep -l -i -E <pattern>` outside specs and changelogs prints 113 files after the tree deletions
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Delete the skill, hook, adapter, link and compiled-routing trees (.skilled/skills/cli-classifier/). Verify: `ls .skilled/skills/cli-classifier` fails
- [x] T003 Remove the injection-screen hook entry and regenerate runtime settings (hook-registry.json). Verify: `sync-hook-registrations.cjs` wrote 2 of 4 registration files
- [x] T004 Remove the classifier hub from compiled routing and its authored copy (hub-registry.json). Verify: `compiled-route-hub-registry.test.cjs` fails only the 4 tests that fail on main
- [x] T005 Remove the Jev arm from the dispatch guards (.skilled/hooks/cli-dispatch/lib/). Verify: the dispatch suites pass
- [x] T006 Remove the Jev arm and advisory from the citation drift scan (cite-drift-scan.mjs). Verify: `test-cite-drift-scan.mjs` passes
- [x] T007 Remove the Jev arm from the fan-out scorer (score-fanout-pairs.cjs). Verify: its vitest files pass
- [x] T008 Remove classifier mentions from live docs (live docs). Verify: the live grep prints no doc
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T009 Rerun the live grep (repository root). Verify: only generated index files remain
- [x] T010 Rerun every touched suite (touched suites). Verify: pass, or fail identically on main
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] The live grep and the touched suites pass
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
