---
title: "Tasks: Phase 9: review-remediation"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "review remediation tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 9: review-remediation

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

`L` is `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`. `G` is `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs`. `H` is `.skilled/skills/system-deep-loop`. Finding ids prefixed `DR:`, `SA:` and `DA:` come from the deep review, skilled-alignment and doc-alignment reports, as listed in `scratch/findings-inventory.tsv`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the baseline (`scratch/findings-inventory.tsv`). Verify: loop tests 51/51, goal lint 47/47, Gate 3 69/69, ratchet 8/9, hub admission 13 pass and 4 drift (LM-002, LM-003, LM-004, SC-004).
- [x] T002 Reproduce the four P1s before fixing them (scratch probes under `scratch/`). Verify: the rotation probe shows `done` with an item unrun, and the hub-only prompt routes to `loop`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

### W1 Runner
- [x] T010 Offer a non-repeat item whose dependency is a repeat item once that item is verified in every area of the round, and keep `done` until it is recorded (`L`). Closes DR:R1-P1-001, SA:A-1. Verify: a new rotation test passes.
- [x] T011 Create `loop-patterns.cjs` with the cap and exit patterns, including hyphenated number words, and require it from `L` and `G` (`H/deep-loop/scripts/loop-patterns.cjs`). Closes DR:R2-P1-001, DR:R6-P2-006, SA:A-7, DA:L2-1. Verify: a wording matrix test gives the same verdict and cap in both suites, `twenty-one rounds` gives 21.
- [x] T012 Correct the lint doc comment and the sk-create-goal docs to the shared grammar (`G`, `authoring-standards.md`, sk-create-goal `SKILL.md`, `README.md`, `scripts/README.md`). Closes SA:A-8, SA:B-4, SA:B-5. Verify: `rg -n 'zero-P0/P1' ` finds no stale loop_cap wording.
- [x] T013 Reject duplicate repeat ids and areas in `check` (`L`). Closes DR:R1-P2-001, SA:A-6. Verify: a `repeat: inspect over x, x` test fails `check`.
- [x] T014 Refuse a verified record whose `--verify-cmd` is neither the declared nor the repaired verify (`L`). Closes DR:R3-P2-001. Verify: a test refuses `--verify-cmd true`.
- [x] T015 Pin the approved `goal.md` and `loop.md` by digest in each state row, refuse a changed contract, and add `rebind` to re-approve a moved or edited loop (`L`). Closes DR:R3-P2-002, DR:R7-P2-001. Verify: tests refuse an edited contract, and `rebind` then lets `next` run.
- [x] T016 Refuse a symlinked or dangling-symlink state file, and bind the non-git path through realpath (`L`). Closes DR:R3-P2-003, DR:R3-P2-004. Verify: tests for both cases.
- [x] T017 Print the internal error message, route `check` through `parseRunnerArgs`, and remove the dead progress branch (`L`). Closes DR:R6-P2-001, DR:R6-P2-002, DR:R6-P2-003. Verify: an invalid-JSON state test prints the parse error.
- [x] T018 Print open items and finding counts from `status` (`L`). Closes DR:R8-P2-001, DR:R6-P2-005 (runner half). Verify: a capped rotation test shows the open P1 count.
- [x] T019 Add error-path and non-git binding tests (`H/deep-loop/scripts/tests/loop.test.cjs`). Closes DR:R6-P2-004. Verify: `node --test` reports fail 0 and at least 51 tests.

### W2 Workflow
- [x] T020 Quote `{spec_folder}`, add the `--note` slot to the failed-row template, read open items and counts from `status`, carry out the no-progress exit, and name `rebind` as the binding repair (`.skilled/commands/deep/assets/deep-loop.yaml`, `.skilled/commands/deep/loop.md`). Closes DR:R3-P2-005, DR:R2-P2-001, DR:R6-P2-005, DR:R8-P2-001, DR:R7-P2-001. Verify: `rg` shows the quoted path in all four runner commands.
- [x] T021 Align the run cycle and shape rule (`H/deep-loop/SKILL.md`). Closes DR:R1-P2-003, DR:R6-P2-007, SA:B-3. Verify: text matches `deep-loop.yaml` and `loop-contract.md`.

### W3 Routing
- [x] T030 Drop the bare `deep-loop` alias from loop routing and fix the bare-phrase rule (`H/hub-router.json`, `H/ROUTER.md`, `H/mode-registry.json`). Closes DR:R9-P1-001, SA:A-3, DA:L3-2. Verify: the hub-only prompt defers.
- [x] T031 Give LM-002 to LM-004 loop vocabulary and LM-001, LM-002 and LM-004 a real verify instead of `git diff --check`, and fix LM-004's verify command (`H/manual-testing-playbook/loop-mode/*.md`). Closes SA:A-5, SA:B-16, DR:R5-P2-001, SA:BAT-09. Verify: admission shows LM-002 to LM-004 pass.
- [x] T032 Add a hub-name canary case, refresh the manifest and copy it to its authored path (`canary-cases.v1.json`, compiled manifest). Closes SA:D-9, SA:BAT-04, SA:BAT-05. Verify: the route guard and `compiled-route-sync.cjs --check` exit 0, admission reports 0 drift with SC-004 passing.
- [x] T033 Add `/deep:loop` to the Gate 3 classifier and its test, and rebuild `shared/dist` (`gate-3-classifier.ts`). Closes SA:K-2. Verify: the Gate 3 vitest passes with 70 or more, and `rg '/deep:loop' shared/dist/gate-3-classifier.js` prints a line.
- [x] T034 Name `/deep:loop` in the Gate 4 tiebreaker and the cursor routing rule (`AGENTS.md`, `.cursor/rules/skill-routing.md`). Closes SA:D-12, DA:L1-1. Verify: `rg -n 'deep:loop'` prints a line in each.
- [x] T035 Regenerate the advisor command bridges, then rerun the ratchet and remove `rr-iter3-132` only if it reports the entry resolved (`derive-command-bridges.cjs`, ledger fixture). Closes SA:D-3, SA:A-4, SA:BAT-08. Verify: `--check` exits 0 and the ratchet passes 9/9.

### W4 Generated surfaces and checkers
- [x] T040 Regenerate the dsh and Vibe prompt and skill mirrors (`.dsh/`, `.vibe/`). Closes DR:R5-P1-001, SA:D-4, SA:D-5, SA:K-1. Verify: the four `--check` runs exit 0.
- [x] T041 Recompile the deep-review and deep-research contracts (`.skilled/commands/deep/assets/compiled/`). Closes SA:A-2, SA:BAT-07, DA:BAT-01. Verify: `check-contract-drift.cjs` exits 0.
- [x] T042 Derive the family count from the registry, add the missing report-index row, and add a test (`H/runtime/scripts/check-documentation-drift.cjs`). Closes SA:K-3. Verify: the drift checker exits 0.
- [x] T043 Fix the command catalog: deep count 3, the `/deep:loop` row, the tree, and the three argumentHint divergences (`.skilled/commands/README.txt`, hub `command-metadata.json` files). Closes SA:D-6, SA:D-7, SA:D-8, SA:BAT-06. Verify: `command-catalog-mirror-check.cjs --strict` exits 0.

### W5 Docs
- [x] T050 Add OVERVIEW and numbered H2s, the full record synopsis and the true findings-field rule (`H/deep-loop/references/loop-contract.md`). Closes SA:B-1, SA:BAT-01, DR:R4-P2-002, SA:B-7, DR:R1-P2-002, SA:B-8. Verify: `validate_document.py` exits 0.
- [x] T051 Fix the runtime-consumer lines (`H/SKILL.md`). Closes SA:B-6, DA:L3-3. Verify: lines 65, 124 and 150 say only research and review use `runtime/`.
- [x] T052 Remove the three dead allow-ref markers and realign the diagram (`H/README.md`). Closes SA:C-1, SA:BAT-02, SA:B-9. Verify: `check_readme_references.py` passes it.
- [x] T053 Fix the feature catalog backend and source tables (`H/feature-catalog/feature-catalog.md`, `loop-mode/loop-mode.md`). Closes SA:B-10, DA:L2-2, SA:B-11, DR:R5-P2-002. Verify: both name `deep-loop.yaml` and the custom backend.
- [x] T054 Fix the playbook index: version, categories, scenario counts, the write-containment folder, the runner probe and the routing coverage note, and RB-004's backendKind set (`H/manual-testing-playbook/manual-testing-playbook.md`, `runtime-and-backend/external-adapter.md`). Closes DR:R4-P2-003, SA:B-12, DA:L3-4, SA:B-13, DA:L3-8, SA:B-14, DA:L3-7, SA:B-15, DA:L3-5, DA:L3-6, DA:L3-1. Verify: counts match the files on disk.
- [x] T055 Fix the root README: mode and command counts, the deep group, the skill entry, the section at 258 and the link at 772 (`README.md`). Closes DA:L4-1, DA:L4-2, SA:C-2, SA:C-3, SA:C-4, SA:C-5, SA:C-6, DA:C-1, DA:L4-3, DA:L4-4, DA:L4-5. Verify: counts match the registries and `.skilled/commands/`.
- [x] T056 Name `/deep:loop` in the other command lists and hub descriptions (`.skilled/agents/orchestrate.md` and its mirrors, `system-spec-kit/references/workflows/quick-reference.md`, `.skilled/commands/speckit/README.txt`, `system-spec-kit/README.md`, `.skilled/skills/.state/loop-guard/README.md`). Closes SA:K-5, DA:L4-6, DA:L2-3. Verify: `check-agent-mirror-sync.cjs --all` exits 0.
- [x] T057 Fix the changelogs: the deep-loop v1.0.0.0 shape, a sk-create-goal v1.4.8.0 entry and the hub changelog link (`H/deep-loop/changelog/`, `sk-create-goal/changelog/`, `.skilled/changelog/system-deep-loop`). Closes SA:C-10, SA:C-8, SA:C-9. Verify: `check_changelog_shape.py` passes.
- [x] T058 Reconcile the parent phase map and the child statuses with what shipped (`../spec.md`, child `spec.md` and `graph-metadata.json`). Closes DR:R4-P2-001, SA:K-4. Verify: `validate.sh --strict --recursive` on the parent passes.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T060 Rerun every test suite. Verify: loop and goal lint `node --test`, the Gate 3, drift checker and ratchet vitests all report 0 failures at or above baseline.
- [x] T061 Rerun the review probes for the four P1s and the hub-only prompt. Verify: each prints the fixed output.
- [x] T062 Rerun the failing battery rows of run `20261211T050326Z` with `recheck.cjs` and `run-battery.cjs --rows-from`. Verify: every row this change caused passes, and SA:BAT-03 is the only open row (operator reindex).
- [x] T064 Refuse a cap word past the supported range instead of reading its last word as the cap (`H/deep-loop/scripts/loop-patterns.cjs` and its test). Closes the step 7 review P1. Verify: `findLoopCap('Cap: sixty-one rounds')` is null, `loop.cjs check` refuses the row with the cap message, and loop tests report 70/70 at that step.
- [x] T065 Refuse a past-range cap word joined by a space or dash too, and drop the inert lookbehind from the last-round pattern (`H/deep-loop/scripts/loop-patterns.cjs` and its test). Closes the second step 7 review P1. Verify: `findLoopCap` returns null for `sixty one rounds` and `seventy five rounds`, 21 for `twenty one rounds`, and both suites report fail 0.
- [x] T066 Replace the listed lookbehind with one rule: a number never follows another number word across any space or dash run, optionally with `and`. Compound numbers accept any space or dash run (`H/deep-loop/scripts/loop-patterns.cjs` and a 24-row table test). Closes the third step 7 review P1. Verify: the table test passes, loop tests report 71/71 and goal lint 48/48.
- [x] T067 Read the cap from the first count phrase the text writes, and refuse it when that phrase is not a number the grammar reads (`H/deep-loop/scripts/loop-patterns.cjs` and a 16-row test). Grouped digits such as `1,000` read as 1000, and decimals, past-range words and unknown joiners return null. Closes the fourth step 7 review P1s. Verify: loop tests report 72/72, goal lint 48/48, and the review probe reports 207,656 in-range forms correct and 33,792 out-of-range forms null.
- [x] T068 Stop the digit token from backtracking on long digit-and-space runs, skip a count followed by `per <unit>` or a trailing `each`, and refuse `1'000` (`H/deep-loop/scripts/loop-patterns.cjs` and its test). Closes the fifth step 7 review P1s. Verify: a 5,000-character digit run returns in under one second, loop tests report 74/74 and goal lint 48/48.
- [x] T069 Prefer a count in rounds, rotations, cycles or generations over a count in passes, re-runs or re-reviews, and refuse curly apostrophes, backticks and middle dots between digit groups (`H/deep-loop/scripts/loop-patterns.cjs` and its test). Closes the sixth step 7 review P1. Verify: `Four review passes every round, at most 2 rounds` reads 2 and loop tests report 75/75.
- [x] T070 Read the cap from a `Cap:` or `Round cap:` key first, and refuse an unreadable round count instead of falling back to a pass count (`H/deep-loop/scripts/loop-patterns.cjs` and its test). Closes the seventh step 7 review P1s. Verify: `Loop: rotation, Cap: 3 passes, stop after one rotation with no fix` reads 3.
- [x] T071 Describe the key and the unit priority in `H/deep-loop/references/loop-contract.md` and `sk-create-goal/references/authoring-standards.md`. Closes the seventh review's doc P1. Verify: `grep -c "supplies the cap"` on the loop contract prints 0.
- [x] T072 Start the unread-round check at a phrase boundary so `(Q191). Round twenty-eight is the last` still reads 28 (`H/deep-loop/scripts/loop-patterns.cjs` and its test). Fixes a regression the orchestrator's recheck caught. Verify: the workspace goal lint reports loop_cap_violations 1.
- [x] T073 Read the keyed cap only at the first key, and refuse any row that names a round-type unit without a readable round count (`H/deep-loop/scripts/loop-patterns.cjs` and its test). Closes the eighth step 7 review P1s. Verify: `Round cap: 1’000 rounds. Pass cap: 3 passes` and `two (2) rounds` rows are null, and loop tests report 77/77.
- [x] T074 State the first-key rule and the unit-based refusal in both docs. Closes the eighth review's doc P2. Verify: `grep -c "first key"` prints 1 in each doc.
- [x] T075 Refuse a row whose first counted round-type unit comes before the chosen round phrase, skipping units that size one round (`H/deep-loop/scripts/loop-patterns.cjs` and its test). Closes the ninth step 7 review P1. Verify: `II rounds; stop at 9 rounds` is null and loop tests report 78/78.
- [x] T076 State the earlier-unreadable refusal and the sizing exception in both docs. Verify: `grep -c "before a readable one"` prints 1 in each doc. The tenth step 7 review returned APPROVED with three P2 follow-ups.
- [x] T063 Fill `acceptance-criteria.md` and `implementation-summary.md`, and run `validate.sh --strict` on this folder. Verify: `RESULT: PASSED`. Done: both files are filled, and `validate.sh --strict` printed RESULT: PASSED (Errors: 0).
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`. T001 to T076 are ticked, each with its check
- [x] No `[B]` blocked tasks remaining. `grep -c '\[B\]'` on the task lines finds none
- [x] Every finding id in `scratch/findings-inventory.tsv` is named by a task or by the spec's Out of Scope list. Of 106 ids, 101 are named by tasks, and C-11, D-10, D-11, PRB-01 and PRB-02 are in spec.md Out of Scope
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Findings**: `../review/review-report.md`, `scratch/findings-inventory.tsv`
<!-- /ANCHOR:cross-refs -->

---





## Verification Checklist
<!-- FILL: Fill each checklist section below. GOOD: Each CHK line names the command that answers it. WEAK: The checklist is done. -->

<!-- ANCHOR:protocol -->
## Verification Protocol
<!-- FILL: Keep the three rows and add the rule this packet uses for a blocked task. GOOD: P0 blocks close. P1 needs a recorded reason. WEAK: Follow the priorities. -->

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |
<!-- /ANCHOR:protocol -->

<!-- ANCHOR:pre-impl -->
## Pre-Implementation
<!-- FILL: Write one check per setup fact, each with a command. GOOD: CHK-001 [P0] The start commit is in `goal.md` section 4. WEAK: Setup is ready. -->

- [x] CHK-001 [P0] Requirements documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
- [x] CHK-003 [P1] Dependencies identified and available
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] Code passes lint/format checks. `node --check` passes loop.cjs, loop-patterns.cjs, lint-goal-criteria.cjs and check-documentation-drift.cjs. `git diff --check` exits 0, `deep-loop.yaml` parses, and no changed code comment carries a task, finding or spec id
- [x] CHK-011 [P0] No console errors or warnings. The loop test directory (78/78), goal lint test directory (48/48), Gate 3 (70/70), drift (12/12) and ratchet (9/9) runs report 0 failures
- [x] CHK-012 [P1] Error handling implemented. The runner refuses symlinked state, edited contracts, duplicate ids, invalid JSON state and an unreadable cap with an error message, and a null cap is a refusal in both `loop.cjs check` and the goal lint
- [x] CHK-013 [P1] Code follows project patterns. Each script keeps the repository's module header and `'use strict'`, and the tenth step 7 review scored the cap grammar against the sk-code checklists with no P0 or P1
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] All acceptance criteria met. All eight rows of `acceptance-criteria.md` are Met with observed evidence
- [x] CHK-021 [P0] Manual testing complete. `scratch/p1-probes.sh` prints the fixed output for all four P1s. The battery rerun passes 8 of 9 rows, and the open row is the operator reindex
- [x] CHK-022 [P1] Edge cases tested. Runner tests cover duplicate repeat ids and areas, dangling and symlinked state files, a symlinked packet path, non-integer flags and invalid JSON state
- [x] CHK-023 [P1] Error scenarios validated. Refusal tests check that state is unchanged after each refused record, and the workflow test checks that runner error exits stop the loop
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS
<!-- FILL: Write this section when the packet fixes a reported finding. Delete it otherwise. GOOD: CHK-FIX-001 [P0] Every finding names one class. WEAK: All findings handled. -->

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class: `instance-only`, `class-of-bug`, `cross-consumer`, `algorithmic`, `matrix/evidence`, or `test-isolation`. Each finding takes the class of its workstream: W1 runner findings are `algorithmic` (rotation stop) or `class-of-bug` (guards). The W1 cap grammar is `matrix/evidence`. W2 and W3 are `cross-consumer`, W4 generated surfaces are `cross-consumer`, and W5 docs are `instance-only`
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed, or instance-only status proven by grep. plan.md lists the producers (CAP_PATTERN, LOOP_EXIT_PATTERN, the three loop vocabulary copies). The grep for the old two-command phrase over every agent mirror prints nothing
- [x] CHK-FIX-003 [P0] Consumer inventory completed for changed helpers, policies, schema fields, response fields, docs, and tests. plan.md's consumer table covers bridges, the ratchet ledger, the Gate 3 dist, the manifests and the contracts. Each consumer's check exits 0
- [x] CHK-FIX-004 [P0] Security/path/parser/redaction fixes include adversarial table tests for delimiter, joined-input, outside-root, no-op, and fallback cases. Runner tests cover a substituted verify command, symlinked and dangling state files, another worktree's rows, a symlinked packet directory, shell-quoted free text and invalid bindings, each leaving state unchanged
- [x] CHK-FIX-005 [P1] Matrix axes and row count are listed before completion is claimed. plan.md lists the cap grammar axes, and both suites share `loop-patterns.cjs` with its own test file
- [x] CHK-FIX-006 [P1] Hostile env/global-state variant executed when tests or code read process-wide state. Not applicable: `grep process.env` finds no reads in loop.cjs, loop-patterns.cjs or lint-goal-criteria.cjs
- [x] CHK-FIX-007 [P1] Evidence is pinned to a fix SHA or explicit diff range, not a moving branch-relative range. No commit is allowed (D5), so evidence is pinned to HEAD `5249bb6b5f8` plus the pre-build snapshot `worktree-snapshot-pre-009-build.tgz`. The 009 range is the 146 paths that differ from that snapshot
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No hardcoded secrets. A key, secret, token and password literal grep over the new and changed code finds none
- [x] CHK-031 [P0] Input validation implemented. `check` goes through `parseRunnerArgs`, integer flags refuse non-integers, and every subcommand checks the contract before touching state
- [x] CHK-032 [P1] Auth/authz working correctly. Not applicable: the runner is a local CLI with no auth surface. Its write boundary is the packet and worktree binding, which the binding tests cover
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec/plan/tasks synchronized. Every task T001 to T076 is ticked with its check rerun, and the parent phase map matches the child statuses
- [x] CHK-041 [P1] Code comments adequate. Every pattern and function in `loop-patterns.cjs` carries a comment that states why it exists, and no comment carries a task id or a spec path
- [x] CHK-042 [P2] README updated (if applicable). The hub, root, spec-kit and loop-guard READMEs are updated, and `check_readme_references.py` passes the hub and root READMEs
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Temp files in scratch/ only. Orchestrator files are under `scratch/orchestrator/`, and worker logs and probe copies are in the session scratchpad outside the repository
- [x] CHK-051 [P1] scratch/ cleaned before completion. Only the files the packet docs cite remain: `findings-inventory.tsv`, `p1-probes.sh`, `orchestrator/dispatch.sh`, `orchestrator/build-log.md`, `orchestrator/carry/probe.cjs` and `orchestrator/carry/impl-body.md`
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary
<!-- FILL: Count the boxes by priority and write the three totals. GOOD: P0 12, P1 13, P2 1. WEAK: Most items done. -->

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 13 | 2/13 |
| P1 Items | 15 | 1/15 |
| P2 Items | 1 | 0/1 |

**Verification Date**: pending
<!-- /ANCHOR:summary -->

---



