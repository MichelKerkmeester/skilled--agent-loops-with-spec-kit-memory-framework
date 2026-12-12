---
title: "Tasks: Bots refinement research"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "bots refinement research tasks"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Bots refinement research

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

`P` is `specs/system-skilled-bots/005-bots-refinement-research`. `R` is `$P/research`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Write the research plan with a Fable 5.2 medium planner (`$P/scratch/research-plan.md`). Verify: `rg -c '^### Q[0-9]+' $P/scratch/research-plan.md` prints 20.
- [x] T002 Dry-run the three-lineage fan-out matrix (`$R/fanout-config.json`). Verify: `fanout-run.cjs --preview` prints `"status":"preview"` with three lineages.
- [x] T003 Seed the six depth-1 frontier nodes (`$R/frontier-seed.json`). Verify: `frontier-admit.cjs seed` prints six admitted ids, `F-1-001` to `F-1-006`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Run the fan-out to completion (`$R/lineages/`). Verify: `ls $R/lineages/*/iterations/iteration-*.md | wc -l` prints 30.
- [x] T005 Merge the lineage registries (`$R/findings-registry.json`). Verify: `fanout-merge.cjs --loop-type research` exits 0.
- [x] T006 Synthesize the ranked recommendations and observations (`$R/research.md`). Verify: `rg -n '^## ' $R/research.md` lists the synthesis sections.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T007 Re-open the cited code for every top-tier recommendation (`$R/research.md`). Verify: each top-tier item names the file the orchestrator opened.
- [x] T008 Validate the packet (`$P/spec.md`). Verify: `validate.sh $P --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `research/research.md` holds the ranked list and the strict validation passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Research plan**: See `scratch/research-plan.md`
<!-- /ANCHOR:cross-refs -->

---
