---
title: "Tasks: Phase 1: research"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "dynamic loop mode research tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: research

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

`R` is this phase folder's `research/` directory.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Copy the bots loop packets into the reference folder (`scratch/bots-loops/`). Verify: `ls scratch/bots-loops` lists `004`, `005`, `005-011` and `README.md`.
- [x] T002 Check the opencode-go DeepSeek route (`opencode models --standalone`). Verify: the output lists `opencode-go/deepseek-v4.1-flash`.
- [x] T003 Preview the fan-out (`/deep:research:auto --dry-run`). Verify: the preview shows two lineages with the DeepSeek Flash model at max effort.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Run ten iterations through `/deep:research:auto` (`R`). Verify: `ls R/lineages/*/iterations/iteration-*.md | wc -l` prints 10.
- [x] T005 Synthesize the lineages (`R/research.md`). Verify: `rg -c '^## ' R/research.md` prints a non-zero count.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T006 Spot-check every ranked recommendation's cited evidence (`R/research.md`). Verify: each cited `path:line` opens and says what the claim says.
- [x] T007 Write the contract, the bots loop example and the phase proposal (`implementation-summary.md`). Verify: `rg -n 'loop spec' implementation-summary.md` prints at least one line.
- [x] T008 Validate the phase (`spec.md`). Verify: `validate.sh <this folder> --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `research/research.md` exists with a ranked, verified recommendation list
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
