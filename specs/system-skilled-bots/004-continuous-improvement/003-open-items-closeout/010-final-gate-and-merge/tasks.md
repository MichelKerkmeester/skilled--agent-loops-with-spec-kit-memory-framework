---
title: "Tasks: Phase 10: final-gate-and-merge"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "final gate and merge tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 10: final-gate-and-merge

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

`S` is the lane state folder `.skilled/skills/.state/vibe-runs/010-runs/`. `E` is this child's `evidence/`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Build the scenario list from the validator's walk (`S/scenarios.tsv`). Verify: `wc -l < S/scenarios.tsv` prints 159, the validator prints `scenarios=159`.
- [x] T002 Build the run plan (`S/plan.tsv`). Verify: one line per run, 295 lines.
- [x] T003 Write the helper, the block picker and the driver (`S/run-scenario.sh`, `S/blocks.cjs`, `S/driver.sh`). Verify: `bash -n` exits 0 on both scripts.
- [ ] T004 Run the proof batch of six runs (`S/proof.tsv`). Verify: six rows in `S/results.tsv`, each with a verdict.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T005 Run the rest of the plan in batches through the driver (`S/results.tsv`). Verify: one result row per plan line.
- [ ] T006 Read each report against its log and settle every disagreement from the log (`E/runs/`). Verify: each row's decisive lines quote the log.
- [ ] T007 Correct each scenario whose Expected text is wrong about designed behaviour and rerun both variants (`manual-testing-playbook/`). Verify: the validator prints `violations=0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T008 Write the run record (`E/scenario-runs.md`). Verify: `rg -c '^\| BOT-[0-9]{3} \|' E/scenario-runs.md` prints 159.
- [ ] T009 Check the key is redacted (`E`). Verify: `rg -c 'LLMGATEWAY_API_KEY=[^<]' E` prints nothing.
- [ ] T010 [B] Whole gate, push and merge (coordinator). Verify: the parent goal's criteria 1 to 6.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed: `E/scenario-runs.md` holds 159 rows and no `| FAIL |` row
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Parent goal**: See `../goal.md` (D8 and completion criterion 4)
<!-- /ANCHOR:cross-refs -->

---
