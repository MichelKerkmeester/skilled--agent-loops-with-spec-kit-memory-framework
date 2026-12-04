---
title: "Tasks: Continuous improvement loop for system-skilled-bots"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "continuous improvement tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Continuous improvement loop for system-skilled-bots

<!-- SPECKIT_LEVEL: 2 -->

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

`RT` is `.skilled/skills/system-skilled-bots/runtime`. `LOCK` is the overnight `suite-lock.sh`. `PKT` is this packet folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Scaffold this packet at the recommended level (`PKT`). Verify: `recommend-level.sh --loc 1500 --files 30 --api` prints `Recommended Level: 2`, and `ls PKT` lists `spec.md`.
- [x] T002 Record the baseline gates before cycle 01 (`spec.md` Measured Behavior). Verify: `LOCK RT npm test` prints `Tests  1614 passed (1614)` with exit 0, and the playbook validator prints `scenarios=58 violations=0`.
- [x] T003 Smoke-test each executor route on one small brief (`cycles.md` route notes). Verify: each worker prints `outcome=finished` and `SMOKE OK 139`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Run the cycle 01 review fan-out on runtime logic and the CLI (`PKT/review/cycle-01/`). Verify: each lineage folder under `review/cycle-01/lineages/` holds `iterations/iteration-003.md`.
- [x] T005 Refuse an operator enqueue on the `answer` and `git-commit` sources (`.skilled/bin/bots.cjs`). Verify: `npx vitest run tests/workflow.vitest.ts -t "refuses bots enqueue"` passes, and fails on the parent commit's CLI.
- [x] T006 Name a malformed drained request by its id (`RT/lib/request-drain.ts`). Verify: `npx vitest run tests/queued-run.vitest.ts` passes, and the new test fails on the old line.
- [x] T007 Name the extra argument an enqueue refuses (`.skilled/bin/bots.cjs`). Verify: the `second positional` test in `tests/workflow.vitest.ts` passes, and fails on the old line.
- [x] T008 Refuse a setup record undo that lacks its field (`RT/lib/setup-steps.ts`). Verify: `npx vitest run tests/setup-steps.vitest.ts tests/first-run-setup.vitest.ts` prints `Tests  100 passed (100)`.
- [x] T009 Keep `bots secret list` from creating the state folders (`.skilled/bin/bots.cjs`). Verify: `npx vitest run tests/secrets.vitest.ts` passes, and the new test fails on the old line.
- [x] T013 Abort the secret prompt on Ctrl+C or Ctrl+D after typing (`.skilled/bin/bots.cjs`). Verify: `npx vitest run tests/secrets.vitest.ts` prints `Tests  52 passed (52)`, and the two partial-input cases fail under the old rule.
- [x] T014 Run the cycle 02 review fan-out on the docs against the code (`PKT/review/cycle-02/`). Verify: each lineage folder under `review/cycle-02/lineages/` holds `review-report.md`, and `fanout-merge.cjs` prints `active_p1":1`.
- [x] T015 Move the architecture map's anchors to the current code (`.skilled/skills/system-skilled-bots/ARCHITECTURE.md`). Verify: `sed -n 3287p .skilled/bin/bots.cjs` prints `async function main`, the line the map cites for `main`.
- [x] T016 Fix the confirmed doc P2s, one file per commit (`USER-GUIDE.md`, `INSTALL-GUIDE.md`, the run and status references, three request catalog entries). Verify: `git log --oneline d178b3546f0..HEAD -- .skilled` lists nine cycle 02 commits.
- [x] T019 Run the cycle 03 review fan-out on the slash commands and their assets (`PKT/review/cycle-03/`), plus a SWE-2 max pass (`PKT/review/cycle-03-swe/`). Verify: `ls PKT/review/cycle-03/lineages/*/iterations` lists two iterations per lineage.
- [x] T020 Fix the confirmed command findings, one fix per commit (`.skilled/commands/bots/**`, `.skilled/commands/doctor/bots.md` and its assets, the bots command metadata). Verify: `node .skilled/commands/doctor/scripts/command-catalog-mirror-check.cjs --check` prints no `/bots:` divergence.
- [x] T023 Run the cycle 04 review fan-out on the CLI UX (`PKT/review/cycle-04/`), plus a SWE-2 max pass (`PKT/review/cycle-04-swe/`). Verify: `ls PKT/review/cycle-04/lineages/*/iterations` lists two iterations per lineage.
- [x] T024 Fix the confirmed CLI UX findings and the two items cycle 02 held, one fix per commit (`.skilled/bin/bots.cjs`, `RT/lib`, the guides). Verify: `git log --oneline d69bb25f9fc..HEAD -- .skilled` lists fourteen cycle 04 commits.
- [x] T027 Run the cycle 05 review fan-out on the tests (`PKT/review/cycle-05/`), plus a SWE-2 max pass (`PKT/review/cycle-05-swe/`). Verify: `ls PKT/review/cycle-05/lineages/*/iterations` lists the iterations each lineage wrote.
- [x] T028 Prove each test gap by mutation, then add the test and the safe cycle 04 P2 fixes, one per commit (`RT/tests`, `.skilled/bin/bots.cjs`, `RT/lib/secrets.ts`, `RT/lib/channel-setup.ts`, the guides). Verify: each commit body names the surviving mutation or the failing-first test.
- [x] T031 Run the cycle 06 review fan-out on the runtime under failure (`PKT/review/cycle-06/`), plus a SWE-2 max pass (`PKT/review/cycle-06-swe/`). Verify: `ls PKT/review/cycle-06/lineages/*/iterations` lists one iteration per lineage.
- [x] T032 Fix the confirmed failure-path findings, one fix per commit with a failing-first test (`RT/lib/request-drain.ts`, `RT/lib/request-queue.ts`, `RT/tests`). Verify: `git log --oneline 9a8df0771c9..HEAD -- .skilled` lists three cycle 06 commits.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Run the full gates on the cycle 01 head (`RT`). Verify: `LOCK RT npm test` and `LOCK RT npm run typecheck` exit 0, and the playbook validator prints `violations=0`.
- [x] T011 Write the cycle 01 row (`PKT/cycles.md`). Verify: `rg -n '^\| 01 ' PKT/cycles.md` prints one line.
- [x] T012 Validate this packet strictly (`PKT`). Verify: `validate.sh PKT --strict --quiet` prints `RESULT: PASSED`.
- [x] T017 Run the full gates on the cycle 02 head (`RT`). Verify: `LOCK RT npm test` prints `Tests  1628 passed (1628)` with exit 0, typecheck exits 0, and the playbook validator prints `scenarios=58 violations=0`.
- [x] T018 Write the cycle 02 row (`PKT/cycles.md`). Verify: `rg -n '^\| 02 ' PKT/cycles.md` prints two lines, the cycle row and the crate hand-off row.
- [x] T021 Run the full gates on the cycle 03 head (`RT`). Verify: `LOCK RT npm test` prints `Tests  1628 passed (1628)` with exit 0, typecheck exits 0, the playbook validator prints `scenarios=58 violations=0` and `compiled-route-sync.cjs --check` exits 0.
- [x] T022 Write the cycle 03 row (`PKT/cycles.md`). Verify: `rg -n '^\| 03 ' PKT/cycles.md` prints four lines: the cycle row, the crate hand-off row and two route notes.
- [x] T025 Run the full gates on the cycle 04 head (`RT`). Verify: `LOCK RT npm test` prints `Tests  1637 passed (1637)` with exit 0, typecheck exits 0, the playbook validator prints `scenarios=58 violations=0`, and `compiled-route-sync.cjs --check` and `derive-command-bridges.cjs --check` exit 0.
- [x] T026 Write the cycle 04 row (`PKT/cycles.md`). Verify: `rg -n '^\| 04 ' PKT/cycles.md` prints four lines: the cycle row, the crate hand-off row and two route notes.
- [x] T029 Run the full gates on the cycle 05 head (`RT`). Verify: `LOCK RT npm test` and typecheck exit 0, the playbook validator prints `scenarios=58 violations=0`, and `compiled-route-sync.cjs --check` and `derive-command-bridges.cjs --check` exit 0.
- [x] T030 Write the cycle 05 row and the operator summary for the night (`PKT/cycles.md`, `PKT/implementation-summary.md`). Verify: `rg -n '^\| 05 ' PKT/cycles.md` prints the cycle row and the crate hand-off row.
- [x] T033 Run the full gates on the cycle 06 head (`RT`). Verify: `LOCK RT npm test` and typecheck exit 0, the playbook validator prints `scenarios=58 violations=0`, and `compiled-route-sync.cjs --check` and `derive-command-bridges.cjs --check` exit 0.
- [x] T034 Write the cycle 06 row and add cycle 06 to the night summary (`PKT/cycles.md`, `PKT/implementation-summary.md`). Verify: `rg -n '^\| 06 ' PKT/cycles.md` prints the cycle row and the crate hand-off row.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Each cycle's gates recorded in `cycles.md`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Decisions**: See `decision-record.md`
- **Cycle log**: See `cycles.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A finding held in a cycle is named in that cycle's `cycles.md` row with its reason.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
- [x] CHK-003 [P1] Dependencies identified and available: each route passed its smoke test
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `LOCK RT npm run typecheck` exits 0 on the cycle head
- [x] CHK-011 [P0] `node --check .skilled/bin/bots.cjs` exits 0
- [x] CHK-012 [P1] Each fix refuses with a named reason rather than throwing
- [x] CHK-013 [P1] Code comments carry no spec, task or finding id: `git diff 587f2cb0707.. -- .skilled | rg -n 'REQ-|T0[0-9]|P[0-2]-0'` prints nothing
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] `LOCK RT npm test` exits 0 with at least the baseline 1614 tests (1628 on the cycle 01 head)
- [x] CHK-021 [P0] Each behavior fix has a test seen failing on the parent code
- [x] CHK-022 [P1] Edge cases tested: no id and an extra id for enqueue; each undo kind
- [x] CHK-023 [P1] Error scenarios validated: each refusal's exit code and first line
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class: the enqueue source and undo field are `class-of-bug`, the drain suffix and the extra argument are `instance-only`, the secret list write and the prompt abort key are `instance-only`.
- [x] CHK-FIX-002 [P0] Same-class producer inventory: `rg -n "requestId: name" RT/lib` prints no other line after the drain fix; `rg -n "source === '" .skilled/bin/bots.cjs` lists the three producer-owned sources.
- [x] CHK-FIX-003 [P0] Consumer inventory: `rg -n "undo\.(id|channel|name|tool)" RT/lib` lists `first-run-setup.ts` and `channel-setup.ts`, and both read the record through `readSetupRecord`, so the reader fix covers both `--remove` paths.
- [x] CHK-FIX-004 [P0] Parser and validator fixes carry adversarial rows: a missing field and an empty field for the undo reader.
- [x] CHK-FIX-005 [P1] Matrix axes: undo kind (4) by field state (missing, empty) for the reader.
- [x] CHK-FIX-006 [P1] Hostile env variant: N/A, no fix reads process-wide state.
- [x] CHK-FIX-007 [P1] Evidence is pinned to each fix commit in `cycles.md`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets in any fix or brief
- [x] CHK-031 [P0] Input validation: the enqueue sources and the setup record undo are refused at the boundary
- [x] CHK-032 [P1] Auth/authz: N/A, no fix touches the approval ladder or the operator roster
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized
- [x] CHK-041 [P1] Code comments state the reason for each refusal
- [x] CHK-042 [P2] USER-GUIDE names the two new enqueue refusals
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ or outside the repository only
- [x] CHK-051 [P1] scratch/ holds only its `.gitkeep`
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 13 | 13/13 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-04
<!-- /ANCHOR:summary -->

---
