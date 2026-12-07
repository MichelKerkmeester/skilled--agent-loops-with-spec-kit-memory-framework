---
title: "Tasks: Phase 10: final-gate-and-merge"
description: "Ten tasks that build the run from the validator's walk, drive all 160 scenarios on the stub and on a real external executor, write the record, then hand the gate and merge to the coordinator."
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

- [x] T001 Build the scenario list from the validator's walk (`S/scenarios.tsv`). Verify: `wc -l < S/scenarios.tsv` prints 160, the validator prints `scenarios=160`.
- [x] T002 Build the run plan (`S/plan.tsv`). Verify: one line per run, 297 lines.
- [x] T003 Write the helper, the block picker and the driver (`S/run-scenario.sh`, `S/blocks.cjs`, `S/driver.sh`). Verify: `bash -n` exits 0 on both scripts.
- [x] T004 Run the proof batch of six runs (`S/proof.tsv`). Verify: six rows in `S/results.tsv`, each with a verdict.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T005 Run the rest of the plan in batches through the driver (`S/results.tsv`). Verify: one result row per plan line.
- [x] T006 Read each report against its log and settle every disagreement from the log (`E/runs/`). Verify: each row's decisive lines quote the log.
- [x] T007 Correct each scenario whose Expected text is wrong about designed behaviour and rerun both variants (`manual-testing-playbook/`). Verify: the validator prints `violations=0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T008 Write the run record (`E/scenario-runs.md`). Verify: `rg -c '^\| BOT-[0-9]{3} \|' E/scenario-runs.md` prints 160.
- [x] T009 Check the key is redacted (`E`). Verify: `rg -c 'LLMGATEWAY_API_KEY=[^<]' E` prints nothing.
- [x] T010 Whole gate, push and merge (coordinator). Verify: the parent goal's criteria 1 to 6. The gate matched the baseline on `a2e0ce9a44e`, pull request 122 merged into `main` as `1fe2078f7e8` with all 50 checks green, and worktrees 638 to 657 are removed (Q183).
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: `E/scenario-runs.md` holds 160 rows and no `| FAIL |` row
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Parent goal**: See `../goal.md` (D8 and completion criterion 4)
<!-- /ANCHOR:cross-refs -->

---
