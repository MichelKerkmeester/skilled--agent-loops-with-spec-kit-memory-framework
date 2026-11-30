---
title: "Tasks: Phase 2: decision-worklist"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "decision worklist tasks"
importance_tier: "normal"
contextType: "planning"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: decision-worklist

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

Run every command from the repository root. `S` is `.skilled/skills/system-spec-kit`. `H` is `$S/runtime/cli/rules/check-decision-carried-by-helper.mjs`. `W` is `$S/runtime/cli/spec/decision-worklist.mjs`. `C` is `specs/system-skilled-advisor/routing-and-scoring/008-command-surfacing-build`, the record with the answer-log table. `P1` is `specs/system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/005-barter-overlay-and-cite-redirect`, the leaf packet with 8 unlinked rows. `VT` is `npx --prefix $S vitest run --config $S/vitest.config.ts`. `LOOP` is `rg -l 'ANCHOR:operator-decisions' -g decision-record.md specs | grep -v '/scratch/' | while IFS= read -r f; do node $H "$(dirname "$f")"; done`; it uses `while read` because `xargs -I{}` undercounted on long paths in phase 1.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Re-run the helper loop and note the four verdict counts as the baseline (`implementation-summary.md`). Verify: `ls $W` prints `No such file or directory`, and `$LOOP | awk -F'\t' '$1=="ROW"{print $3}' | sort | uniq -c` prints one count each for `no-referent`, `resolved`, `unlinked` and `unresolved`.
- [x] T002 [P] Read the helper's line protocol and its table reader (`$H`). Verify: `rg -c '^//   (SKIP|ROW|CHECKED)' $H` prints 3 and `rg -c 'carriedColumn = ' $H` prints 2.
- [x] T003 [P] Read the read-only script test precedent (`$S/runtime/cli/tests/suggest-subtracks.vitest.ts`). Verify: `rg -c 'spawnSync' $S/runtime/cli/tests/suggest-subtracks.vitest.ts` prints at least 1.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Add the answer-log fixture to the table-reading block and run it against the unfixed helper (`$S/runtime/cli/tests/decision-carried-by-rule.vitest.ts`). Verify: `$VT $S/runtime/cli/tests/decision-carried-by-rule.vitest.ts` prints `1 failed`.
- [x] T005 Clear the Carried by column index in `readDecisionRows` when a row holds an `ID` cell and no `Carried by` cell (`$H`). Verify: `node $H $C | awk -F'\t' '$1=="ROW"{print $2}' | sort | uniq -d | wc -l` prints 0, `node $H $C | tail -1` prints `CHECKED<TAB>73`, and the suite from T004 prints `Test Files  1 passed (1)`.
- [x] T006 Add the script's walk, anchor test, helper call and unsorted `ROW` lines with the packet in field 3 (`$W`). Verify: `node $W $P1 | rg -c '^ROW\tunlinked\t'` prints 8.
- [x] T007 Add the sort, the `COUNT`, `CHECKED` and `NOTE` lines and the usage exit (`$W`). Verify: `node $W $P1 | tail -5` prints `COUNT<TAB>unlinked<TAB>8`, two `COUNT` lines ending in 0, `CHECKED<TAB>8<TAB>1` and a `NOTE` line holding `--scan-orphans`; `node $W --bogus; echo $?` prints a `usage:` line and 2.
- [x] T008 Write the worklist suite: rows and order, scope, usage, read-only (`$S/runtime/cli/tests/decision-worklist.vitest.ts`). Verify: `$VT $S/runtime/cli/tests/decision-worklist.vitest.ts` prints `Test Files  1 passed (1)`.
- [x] T009 [P] Add the tree line and the key-files row for the script (`$S/runtime/cli/spec/README.md`). Verify: `rg -c 'decision-worklist' $S/runtime/cli/spec/README.md` prints 2.
- [x] T010 [P] Name the worklist and the answer-log header in the `DECISION_CARRIED_BY` section (`$S/references/validation/validation-rules.md`). Verify: `rg -c 'decision-worklist.mjs' $S/references/validation/validation-rules.md` prints 1.
- [x] T011 [P] Add the catalog entry and its index section, stating the bare-file-name and renamed-path limit (`$S/feature-catalog/tooling-and-scripts/decision-worklist.md`). Verify: `rg -c 'tooling-and-scripts/decision-worklist.md' $S/feature-catalog/feature-catalog.md` prints at least 1.
- [x] T012 [P] Add the playbook scenario under the next free id and its index row (`$S/manual-testing-playbook/tooling-and-scripts/decision-worklist.md`). Verify: `rg -c 'tooling-and-scripts/decision-worklist.md' $S/manual-testing-playbook/manual-testing-playbook.md` prints at least 1.
- [x] T013 [P] Add the release entry and move the skill version to 2.16.0.0 (`$S/changelog/v2.16.0.0.md`). Verify: `python3 .skilled/skills/sk-doc/sk-create-changelog/scripts/check_changelog_shape.py $S/changelog/v2.16.0.0.md` prints `PASS` and `sed -n 5p $S/SKILL.md` prints `version: 2.16.0.0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T014 Run the worklist over the tree and compare its row count with the helper loop's (`$W`). Verify: `node $W | rg -c '^ROW'` and `$LOOP | awk -F'\t' '$1=="ROW" && $3!="resolved"' | wc -l` print the same number, and `node $W | rg '^COUNT'` prints three lines that sum to it.
- [x] T015 Check the order and the read-only claim on the real tree (`$W`). Verify: `node $W | awk -F'\t' '$1=="ROW"{print $2}' | uniq` prints `unlinked`, `unresolved`, `no-referent` once each in that order, and `git status --short` prints nothing new after the run.
- [x] T016 Run the new suite with the two suites the helper change can reach (`$S/runtime/cli/tests/`). Verify: `$VT $S/runtime/cli/tests/decision-worklist.vitest.ts $S/runtime/cli/tests/decision-carried-by-rule.vitest.ts $S/runtime/cli/tests/validator-git-fsmonitor.vitest.ts` prints `Test Files  3 passed (3)`.
- [x] T017 Confirm the fix moved no verdict outside the answer-log rows (`implementation-summary.md`). Verify: `readDecisionRows` from the pre-fix helper and from `$H` differ on one tracked record, `$C`, by its 11 answer-log rows only, all `no-referent`. The first run of this task expected 13, 11 and 9 fewer and passed, but those numbers came from the faulty cutoff and hid 22 real decisions; the alignment run found it and T020 to T026 fix it.
- [x] T018 Record the tree run's time, the verdict counts and the suite results (`implementation-summary.md`). Verify: `rg -c 'COUNT' implementation-summary.md` run inside this packet folder prints at least 1.
- [x] T019 Validate this packet (`spec.md`). Verify: `bash $S/runtime/cli/spec/validate.sh specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/002-decision-worklist --strict --quiet` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Phase 4: Answer-Log Cutoff Fix

- [x] T020 Add a fixture with a decision row appended below an answer log and run it against the shipped helper (`$S/runtime/cli/tests/decision-carried-by-rule.vitest.ts`). Verify: `$VT $S/runtime/cli/tests/decision-carried-by-rule.vitest.ts` prints `1 failed`.
- [x] T021 Read a Q row below another table as a decision when it has the `Carried by` header's width and not that table's, and keep a same-width row unread (`$H`). Verify: `node $H $C | tail -1` prints `CHECKED<TAB>95`, and the suite from T020 prints `Tests  36 passed (36)`.
- [x] T022 Compare the pre-fix helper with `$H` over every tracked decision record (`implementation-summary.md`). Verify: one of 1018 records differs, `$C`, by its 11 answer-log rows only.
- [x] T023 [P] Describe the width rule, the fourth not-applicable case, the URL case, the scratch skip and exit 1 (`$S/references/validation/validation-rules.md`, both catalog entries, `$S/feature-catalog/feature-catalog.md`, `$S/runtime/cli/spec/README.md`, the header of `$W`). Verify: `rg -c 'same number of cells' $S/references/validation/validation-rules.md` prints 1.
- [x] T024 [P] Add `decision worklist` to the skill's intent signals and recompile the skill graph (`$S/graph-metadata.json`). Verify: `node .skilled/commands/doctor/scripts/skill-graph-freshness.cjs --strict` exits 0, and the advisor routes `Run the decision worklist over specs and tell me which decisions nothing carries.` to `system-spec-kit`.
- [x] T025 [P] Add the release entry and move the skill version to 2.16.1.0 (`$S/changelog/v2.16.1.0.md`). Verify: `sed -n 5p $S/SKILL.md` prints `version: 2.16.1.0`.
- [x] T026 Move the three answers the decision-capture hook filed in an archived packet into this packet's record (`decision-record.md`). Verify: `rg -c '^\| Q00[1-4] ' decision-record.md` prints 4.


---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] The two counts from task T014 match on the real `specs/` tree
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Parent**: See `../spec.md` and its research synthesis `../research/research.md`, recommendation 1
- **Predecessor**: See `../001-carried-by-rule/spec.md` for the helper's verdicts and its limits
<!-- /ANCHOR:cross-refs -->

---
