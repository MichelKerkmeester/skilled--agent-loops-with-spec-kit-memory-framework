---
title: "Tasks: Phase 2: Terminal app and UX follow-up research"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "tui ux followup tasks"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: Terminal app and UX follow-up research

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

`C` is `specs/system-skilled-bots/005-bots-refinement-research/002-tui-ux-followup`. `R` is `$C/research`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Bind the run and write its config (`$R/deep-research-config.json`). Verify: `jq -r .maxIterations $R/deep-research-config.json` prints 5. Evidence: config written with maxIterations 5, stopPolicy max-iterations, executor cli-claude-code claude-opus-5-5 medium.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Run five iterations (`$R/iterations/`). Verify: `ls $R/iterations/iteration-*.md | wc -l` prints 5. Evidence: 5 files, each dispatch exit 0 and `verify-iteration.cjs` OK.
- [x] T003 Synthesize the ranked findings (`$R/research.md`). Verify: `rg -n '^## ' $R/research.md` lists the synthesis sections. Evidence: sections 1 to 18, Eliminated Alternatives, Divergence Map and Convergence Report; closeout exit 0.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T004 Re-open the cited code for every top-ranked finding (`$R/research.md`). Verify: each such finding names the file the orchestrator opened. Evidence: section 18 table, eight rows; R25's fix corrected.
- [x] T005 Validate the packet (`$C/spec.md`). Verify: `validate.sh $C --strict` prints `RESULT: PASSED`. Evidence: `RESULT: PASSED`, Errors 0, Warnings 0.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `research/research.md` ranks the terminal app findings and the strict validation passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Parent synthesis**: See `../research/research.md`
<!-- /ANCHOR:cross-refs -->

---
