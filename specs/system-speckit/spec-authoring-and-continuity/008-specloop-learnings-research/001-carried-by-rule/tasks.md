---
title: "Tasks: Phase 1: carried-by-rule"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "carried by rule tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: carried-by-rule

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

Run every command from the repository root. `S` is `.skilled/skills/system-spec-kit`. `P` is `specs/system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/005-barter-overlay-and-cite-redirect`, the packet whose 8 unlinked rows spec.md measures. `VT` is `npx --prefix $S vitest run --config $S/vitest.config.ts`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Re-run the baseline strict validation on the measured packet (`$P/decision-record.md`). Verify: `bash $S/runtime/cli/spec/validate.sh $P --strict | tail -1` prints `RESULT: PASSED` and `grep -c '| Not linked to a requirement yet. |' $P/decision-record.md` prints 8.
- [x] T002 [P] Read the writer's row format and cell escaping (`$S/runtime/lib/continuity/decision-record-writer.ts`). Verify: `rg -n 'function escapeCell|function formatDecisionRow' $S/runtime/lib/continuity/decision-record-writer.ts` prints 2 lines.
- [x] T003 [P] Read the rule-plus-helper precedent (`$S/runtime/cli/rules/check-source-tags.sh`). Verify: `rg -n 'check-source-tags-helper.mjs' $S/runtime/cli/rules/check-source-tags.sh` prints 1 line.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Add the helper's table reader: fence skip, `operator-decisions` anchor, `Carried by` column by header, escape-aware cell split (`$S/runtime/cli/rules/check-decision-carried-by-helper.mjs`). Verify: `node $S/runtime/cli/rules/check-decision-carried-by-helper.mjs $P | rg -c '^ROW'` prints 8.
- [x] T005 Add referent classification and resolution for `T###`, `REQ-###`, `SC-###`, `AC-###`, `ADR-###`, doc paths and the unlinked marker, with phase-parent child lookup and a `.git`-walk repository root (`$S/runtime/cli/rules/check-decision-carried-by-helper.mjs`). Verify: `node $S/runtime/cli/rules/check-decision-carried-by-helper.mjs $P | rg -c 'unlinked'` prints 8 and the last line is `CHECKED<TAB>8`.
- [x] T006 Add the `run_check` wrapper that maps `SKIP`, `ROW` and `CHECKED` lines to `warn` or `pass` and warns when the helper fails (`$S/runtime/cli/rules/check-decision-carried-by.sh`). Verify: `bash -c 'source $S/runtime/cli/rules/check-decision-carried-by.sh; run_check '"$P"' 1; echo "$RULE_STATUS ${#RULE_DETAILS[@]}"'` prints `warn 8`.
- [x] T007 Register `DECISION_CARRIED_BY` at severity `warn`, category `authored_template` (`$S/runtime/cli/lib/validator-registry.json`). Verify: `node -e 'const r=require("./'"$S"'/runtime/cli/lib/validator-registry.json");const x=r.find(e=>e.rule_id==="DECISION_CARRIED_BY");console.log(r.length,x.severity)'` prints `43 warn`.
- [x] T008 Write the fixture suite for REQ-001 to REQ-010 (`$S/runtime/cli/tests/decision-carried-by-rule.vitest.ts`). Verify: `$VT $S/runtime/cli/tests/decision-carried-by-rule.vitest.ts` prints `Test Files  1 passed (1)`.
- [x] T009 [P] Add the summary row and the rule section (`$S/references/validation/validation-rules.md`). Verify: `rg -c 'DECISION_CARRIED_BY' $S/references/validation/validation-rules.md` prints at least 2.
- [x] T010 [P] Change both "42-rule registry" claims to 43 (`$S/README.md`). Verify: `rg -c '43-rule registry' $S/README.md` prints 2 and `rg -c '42-rule registry' $S/README.md` prints nothing.
- [x] T011 [P] Add one line for the rule beside the measured-behavior warning (`$S/SKILL.md`). Verify: `rg -n 'DECISION_CARRIED_BY' $S/SKILL.md` prints 1 line.
- [x] T012 [P] Add the helper to the rule-helper list (`$S/runtime/cli/rules/README.md`). Verify: `rg -n 'check-decision-carried-by-helper.mjs' $S/runtime/cli/rules/README.md` prints at least 1 line.
- [x] T013 [P] Add one sentence naming the rule after the `operator-decisions` column line (`$S/references/validation/decision-format.md`). Verify: `rg -n 'DECISION_CARRIED_BY' $S/references/validation/decision-format.md` prints 1 line.
- [x] T014 [P] Add the catalog entry and its index row (`$S/feature-catalog/tooling-and-scripts/decision-carried-by-rule.md`). Verify: `rg -c 'decision-carried-by-rule' $S/feature-catalog/feature-catalog.md` prints at least 1.
- [x] T015 [P] Add the playbook scenario and its index row (`$S/manual-testing-playbook/template-authoring/decision-carried-by-warns-unlinked.md`). Verify: `rg -c 'decision-carried-by-warns-unlinked' $S/manual-testing-playbook/manual-testing-playbook.md` prints at least 1.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T016 Run the new suite with the four registry-coupled suites (`$S/runtime/cli/tests/`). Verify: `$VT $S/runtime/cli/tests/decision-carried-by-rule.vitest.ts $S/runtime/cli/tests/validator-registry-doc-count.vitest.ts $S/runtime/cli/tests/validate-runs-every-registry-rule.vitest.ts $S/runtime/cli/tests/validate-help-lists-every-rule.vitest.ts $S/runtime/cli/tests/validator-git-fsmonitor.vitest.ts` prints `Test Files  5 passed (5)`.
- [x] T017 Run the registry file-and-`run_check` check (`$S/runtime/cli/tests/test-validation-system.cjs`). Verify: `node $S/runtime/cli/tests/test-validation-system.cjs` exits 0.
- [x] T018 Run strict validation on the measured packet (`$P/decision-record.md`). Verify: `bash $S/runtime/cli/spec/validate.sh $P --strict` shows `! DECISION_CARRIED_BY` with 8 detail lines naming Q001 to Q008, and its last line is `RESULT: PASSED`.
- [x] T019 Count the rule's verdicts across tracked decision records, for the prevalence number research left open (`implementation-summary.md`). Verify: `git ls-files 'specs/**/decision-record.md' | xargs -n1 dirname | xargs -I{} node $S/runtime/cli/rules/check-decision-carried-by-helper.mjs {} | cut -f3 | sort | uniq -c` prints one count per verdict, and the counts are recorded in `implementation-summary.md` Verification. [DEVIATION: on macOS `xargs -I{}` stopped with "command line cannot be assembled, too long" on one long path and undercounted, so the recorded counts come from the same helper run in a `while read` loop that reached all 1016 files.]
- [x] T020 Validate this packet (`spec.md`). Verify: `bash $S/runtime/cli/spec/validate.sh specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/001-carried-by-rule --strict --quiet` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:phase-4 -->
## Phase 4: Review Follow-Up

The post-merge review returned REQUESTED_CHANGES with one P1 and nine P2 findings. The operator chose to fix them here, in worktree 609.

- [x] T021 Write fixtures for joined ids, slash prose, phase-child paths and child or sibling slugs, and run them against the unfixed helper (`$S/runtime/cli/tests/decision-carried-by-rule.vitest.ts`). Verify: `$VT $S/runtime/cli/tests/decision-carried-by-rule.vitest.ts` on the unfixed helper prints `Tests  8 failed | 24 passed (32)`.
- [x] T022 Split ids joined by a hyphen or slash before the id guards apply (`$S/runtime/cli/rules/check-decision-carried-by-helper.mjs`). Verify: the `T001-T003` and `T001/T002` fixtures pass and `T001-T009` warns naming `T009`.
- [x] T023 Read a slash word with no extension as a path only when its first segment exists, resolve paths in direct phase children and resolve a bare `NNN-slug` as a child or sibling folder (`$S/runtime/cli/rules/check-decision-carried-by-helper.mjs`). Verify: the `N/A`, `read/write`, child-plan, child-slug and sibling-slug fixtures give their expected status.
- [x] T024 Drop `main`'s injectable output functions and every export no test imports, keeping `readDecisionRows`, `splitCells` and `UNLINKED_MARKER` (`$S/runtime/cli/rules/check-decision-carried-by-helper.mjs`). Verify: `rg -c '^export' $S/runtime/cli/rules/check-decision-carried-by-helper.mjs` prints 3.
- [x] T025 Add the table-driven fixture test over SC ids, the bold-list form, the ADR anchor, an absolute path, a URL, a `.git` file, a child lacking the id and the no-column skip, plus a test that the session-stop hook writes `UNLINKED_MARKER` (`$S/runtime/cli/tests/decision-carried-by-rule.vitest.ts`). Verify: the file reports 32 tests passed.
- [x] T026 [P] Document joined ids, the slash rule, child paths, folder slugs and the phase-parent `T001` limit (`$S/references/validation/validation-rules.md`, `$S/feature-catalog/tooling-and-scripts/decision-carried-by-rule.md`). Verify: `rg -c 'T001-T003' $S/references/validation/validation-rules.md` prints 1.
- [x] T027 [P] Change the root README's three 42-rule counts to 43 (`README.md`). Verify: `rg -c '42-rule|42 rules' README.md` prints nothing and `rg -c '43-rule|43 rules' README.md` prints 3.
- [x] T028 [P] Name the rule in one sentence in two command docs (`.skilled/commands/speckit/implement.md`, `.skilled/commands/speckit/complete.md`). Verify: `rg -c DECISION_CARRIED_BY .skilled/commands/speckit/implement.md .skilled/commands/speckit/complete.md` prints 1 for each.
- [x] T029 [P] Add the release entry and bump the skill version (`$S/changelog/v2.15.0.0.md`, `$S/SKILL.md`). Verify: `python3 .skilled/skills/sk-doc/sk-create-changelog/scripts/check_changelog_shape.py $S/changelog/v2.15.0.0.md` prints `PASS` and `sed -n 5p $S/SKILL.md` prints `version: 2.15.0.0`.
- [x] T030 Re-run the five suites, `test-validation-system.cjs`, the strict run on `$P` and the corpus count (`implementation-summary.md`). Verify: the results are recorded in `implementation-summary.md` Verification.
<!-- /ANCHOR:phase-4 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] The strict run on `$P` from task T018 ends `RESULT: PASSED` and shows the `DECISION_CARRIED_BY` warning with 8 rows
- [x] Every review finding is fixed or recorded as a limit (tasks T021 to T030)
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Parent**: See `../spec.md` and its research synthesis `../research/research.md`, recommendation 1
<!-- /ANCHOR:cross-refs -->

---
