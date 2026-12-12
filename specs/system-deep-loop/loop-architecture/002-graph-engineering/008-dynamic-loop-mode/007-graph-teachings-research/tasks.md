---
title: "Tasks: Phase 7: graph-teachings-research"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "graph teachings research tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 7: graph-teachings-research

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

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
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Analyze the loop mode and write the gap analysis and research plan (`spec.md`). Verify: `rg -n '^\| G[0-9] \|' spec.md` prints nine gap rows. Evidence: G1 to G9 rows in the Design Analysis table.
- [x] T002 Confirm the opencode-go DeepSeek route with a one-turn smoke test. Verify: `command opencode run -m 'opencode-go/deepseek-v4.1-flash#max'` returns the requested token and exits 0. Evidence: the smoke test returned `PONG-7`, exit 0.
- [x] T003 Initialize the research packet through the workflow (`research/deep-research-config.json`). Verify: the config names executor `cli-opencode` and model `opencode-go/deepseek-v4.1-flash`. Evidence: config `executor.kind` is `cli-opencode`, `executor.model` is `opencode-go/deepseek-v4.1-flash`, effort `max`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T004 Run wave 1, iterations 1 to 10 (`research/iterations/`). Verify: `ls research/iterations/iteration-0*.md | wc -l` prints 10. Evidence: iterations 1 to 10 each passed `verify-iteration.cjs` with exit 0.
- [x] T005 Keep the wave 1 synthesis and write the steering note (`research/synthesis-wave-1.md`, `research/steering-wave-2.md`). Verify: both files exist. Evidence: `research/synthesis-wave-1.md` and `research/steering-wave-2.md` exist.
- [x] T006 Run wave 2 with `--extend=10`, iterations 11 to 20 (`research/iterations/`). Verify: the state log holds 20 iteration records. Evidence: 20 `type: iteration` records, and 20 `iteration_start` rows plus 40 dispatch receipts name `opencode-go/deepseek-v4.1-flash`.
- [x] T007 Write the integrated synthesis and the final-pass brief (`research/synthesis-initial-final.md`, `research/final-pass-brief.md`). Verify: both files exist. Evidence: both exist. The wave 2 closeout refused with `count_only_state_findings_not_reconstructed`, recorded in both files.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T008 Spot-check at least five cited path:line claims (`research/synthesis-initial-final.md`). Verify: each checked line is read with `sed -n` and wrong ones are corrected. Evidence: 22 lines read, 3 corrected, listed in `research/synthesis-initial-final.md` section 15.
- [x] T009 Draft the ranked recommendations (`implementation-summary.md`). Verify: every entry names a source, a cost, a four-axis rating and a verdict. Evidence: 17 ranked rows and 8 rejected rows in `implementation-summary.md`, marked draft.
- [x] T011 Re-check the final-pass brief's unverified citations against the files (`research/research.md`). Verify: each cited line is read with `sed -n`. Evidence: more than 40 lines read. `swarmGraph.ts` returned to line 48, `005/research.md:46` moved to lines 105 and 106, `WORKFLOWS.md:7` moved to 23, the run-2 correction rows are lines 9 and 10, listed in `research/research.md` section 9. Iteration 16's stale-row claim was run on a scratch packet: `capped` at round 3 became `continue` at round 1.
- [x] T012 Write the final synthesis (`research/research.md`). Verify: `rg -c '00[1-6]-[a-z-]+/research/[a-z-]+\.md:[0-9]+' research/research.md` prints a nonzero count and each of the six study folders and six context repositories appears with a line. Evidence: all six studies (001 to 006) and all six context repositories (agent-swarms, graphene-main, graph-arch, graph-engineering-master, blog-posts, research-paper) are cited with a path and line.
- [x] T013 Write the final ranking (`implementation-summary.md`). Verify: every row has a cost, a four-axis rating, a value per cost and a verdict. Evidence: 28 ranked rows, 5 adopt-now with a build sheet that names files, change, proof and cost, 9 adopt-later, 14 reject.
- [x] T014 Decide the four open tensions in `research/final-pass-brief.md` section 4 (`research/research.md`). Verify: section 5 has one decision per tension. Evidence: equality rejected and derivation adopt-later, manual items verify their artifact, the retry bound stands but the retry waits, cap gating rejected because `lint-goal-criteria.cjs` blocks a capless `Loop: list.` row.
- [x] T010 Validate the folder after the final pass. Verify: `validate.sh <this folder> --strict` prints `RESULT: PASSED`. Evidence: the final run printed `Summary: Errors: 0  Warnings: 1` and `RESULT: PASSED` with exit 0. The warning is SOURCE_TAGS: 12 of 801 citations do not resolve, all blog or context paths with spaces in the gitignored repositories. `repair-derived.cjs --folder <this folder> --apply` re-derived `graph-metadata.json` first, because the doc edits had made its source fingerprint stale.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---



