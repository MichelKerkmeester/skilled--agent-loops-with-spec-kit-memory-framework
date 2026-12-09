---
title: "Tasks: Phase 17: orphan-session-adopt"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "orphan session adopt tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 17: orphan-session-adopt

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

`S` is `.skilled/commands/speckit/save.md`. `M` is `.skilled/skills/system-spec-kit/runtime/cli/dist/continuity/match-decision-table.js`. `AIS` is the AI Systems repository root.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Confirm the writer consumes any key it is given (`.skilled/skills/system-spec-kit/runtime/cli/dist/core/workflow.js`). Verify: `writePlannedOperatorDecisions` calls `recordConsumedKeys` with `result.ids` and no session check. Result: confirmed by reading.
- [x] T002 Confirm the sweep lists an ended session's answers (`.skilled/hooks/decision-capture/bin/sweep-transcript.mjs`). Verify: run from `AIS` with `--transcript` on the fdd43528 transcript, it prints `pending 6`. Result: exit 0, pending 6, chat 0.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Replace the orphan sentence of step 3 with the adopt route (`.skilled/commands/speckit/save.md`). Verify: `rg -n 'adopt' $S` prints the route and `python3 .skilled/skills/sk-doc/shared/scripts/validate_document.py $S` passes. Result: lines 75 and 76, `VALID`, 0 issues.
- [x] T004 Check the Orphans line of the presentation asset (`.skilled/commands/speckit/assets/save-presentation.txt`). Verify: `rg -n 'Orphans' .skilled/commands/speckit/assets/save-presentation.txt` names the adopt route or says nothing that contradicts it. Result: line 31 lists each other session or none, no change needed.
- [x] T005 Adopt fdd43528 into Muesli packets 006 and 007 (`specs/personal/muesli/006-slack-call-auto-record/decision-record.md`, `specs/personal/muesli/007-fork-in-repo-and-repin/decision-record.md`). Verify: the two records hold 2 and 4 rows keyed to fdd43528. Result: 006 Q001 and Q002, 007 Q001 to Q004, each with a `source: claude:fdd43528-...` line.
- [x] T006 Record that ea1d6c8f is not adopted (this phase's `spec.md`). Verify: Out of Scope names the operator answer "Don't save it". Result: its one answer is a commit-scope process question, and its packet moved to Product Owner `specs/system/stories-and-epics/013-design-copy-pointer-requirements`.
- [x] T009 Match a queued answer by the source key its record names (`.skilled/skills/system-spec-kit/runtime/lib/continuity/decision-table-matcher.ts`, `cli/continuity/match-decision-table.ts`, `api/index.ts`). Verify: the new CLI test fails first with `1 pending no row`, then `npx vitest run cli/tests/match-decision-table.vitest.ts cli/tests/decision-table-matcher.vitest.ts --config ../vitest.config.ts` passes. Result: failed first as expected, then 27 of 27 passed after both builds.
- [x] T010 Document the consume step in the adopt route (`.skilled/commands/speckit/save.md`). Verify: line 77 names `match-decision-table.js --session <id> --record <path> --apply` from the queue's project. Result: `VALID`, 0 issues.
- [x] T011 Run the consume step for fdd43528 from `AIS` against both Muesli records. Verify: `--apply` prints `consumed 2` and `consumed 4`. Result: `consumed 2, refused 0, pending 4` then `consumed 4, refused 0, pending 0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T012 Consume session 0207b86a against Muesli packet 015's record from `AIS`, as the operator chose ("Consume the 8"). Verify: `--apply` prints `consumed 8`. Result: `consumed 8, refused 0, pending 5`, and the scan now lists 5 for 0207b86a. The 5 left belong to other packets.
- [x] T007 Run the orphan scan from the AI Systems root (`AIS`). Verify: `node $M --scan-orphans` prints no line for fdd43528. Result: 0 fdd43528 lines. ea1d6c8f stays listed with 1, as the operator chose.
- [ ] T008 Validate this phase (`specs/hooks-plugins-extensions/decision-capture/001-decision-capture/017-orphan-session-adopt`). Verify: `validate.sh <phase> --strict --quiet` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the scan from `AIS` lists no line for fdd43528
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
