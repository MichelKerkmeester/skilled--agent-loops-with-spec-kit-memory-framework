---
title: "Tasks: Phase 3: worklist-signal-quality"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "worklist signal quality tasks"
importance_tier: "normal"
contextType: "planning"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: worklist-signal-quality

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

`R` is `.skilled/skills/system-spec-kit/runtime`. `W` is `$R/cli/spec/decision-worklist.mjs` and `H` is `$R/cli/rules/check-decision-carried-by-helper.mjs`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the worklist baseline (`scratch/measured-baseline.txt`). Verify: the file holds the COUNT and CHECKED lines for the worktree and the primary checkout. Evidence: the file holds both COUNT and CHECKED blocks.
- [x] T002 Record each tracked record's checked count with the unchanged helper (session scratchpad `checked-before.tsv`). Verify: the counts sum to 1570. Evidence: 240 records, sum 1570.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Insert a new decision after the last row of the Carried by table and replace by id only inside it (`$R/lib/continuity/decision-record-writer.ts`). Verify: the new writer test fails before and passes after. Evidence: two writer tests failed before, 24 of 24 passed after.
- [x] T004 Move Q074 to Q095 into the decision table and the answer logs after the anchor (`specs/system-skilled-advisor/routing-and-scoring/008-command-surfacing-build/decision-record.md`). Verify: `node $H <that packet>` prints `CHECKED	95`. Evidence: the helper printed `CHECKED<TAB>95`, strict validation `RESULT: PASSED`.
- [x] T005 Drop the width guess and add the `PR #N`, commit, tracked-file and ADR-in-plan forms, with an exported per-packet check (`$H`). Verify: the new rule tests fail before and pass after. Evidence: eight rule tests failed before, all rule tests passed after.
- [x] T006 Import the check and list records through git (`$W`). Verify: the ignored-copy test fails before and passes after. Evidence: the old worklist listed the ignored copy, the new one does not.
- [x] T007 Cap the rule's details at 10 lines (`$R/cli/rules/check-decision-carried-by.sh`). Verify: the cap test fails before and passes after. Evidence: the cap test failed before and passed after.
- [x] T008 State the accepted Carried by forms and ship v2.17.0.0 (save-workflow, template, rule reference, catalogs, README, changelog, SKILL.md). Verify: `rg -c 'PR #|git ls-files'` prints at least 1 for each of the eight docs. Evidence: each printed 1 or 2, and `SKILL.md` reads `version: 2.17.0.0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T009 Compare per-packet checked counts after the change. Verify: no record checks fewer decisions than before. Evidence: no record checks fewer decisions, 1570 total.
- [x] T010 Run the worklist in the worktree and the primary checkout at the branch tip. Verify: both print the same counts, below the baseline 454 open rows. Evidence: 454 open rows fell to 265. The primary checkout lists the same 240 records, and its differences are the unrestructured advisor rows and five rows naming git-ignored local files.
- [x] T011 Run the full CLI suite, the alignment battery and `validate.sh --strict` on 003, 002, the parent and the advisor 008 packet. Verify: no new test failure, 0 battery failures and `RESULT: PASSED` four times. Evidence: see the Verification table in `implementation-summary.md`.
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
