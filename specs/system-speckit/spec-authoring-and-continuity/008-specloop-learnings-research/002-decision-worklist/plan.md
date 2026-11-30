---
title: "Implementation Plan: Phase 2: decision-worklist"
description: "Adds a read-only Node script that walks a folder for decision records, runs the phase 1 helper on each anchored record and prints the rows that did not resolve, unlinked first. Fixes the helper's reading of answer-log tables. Proven by a fixture suite and a row count that must equal the helper's over the real tree."
trigger_phrases:
  - "decision worklist plan"
importance_tier: "normal"
contextType: "planning"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: decision-worklist

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node ESM (`.mjs`, no build step), standard library only |
| **Framework** | None; a standalone script beside the other read-only spec tools in `runtime/cli/spec/` |
| **Storage** | None; the script reads `decision-record.md` files and writes nothing |
| **Testing** | Vitest, `cli` project of `.skilled/skills/system-spec-kit/vitest.config.ts` |

Sources for this context, under `.skilled/skills/system-spec-kit/`: the helper's protocol and exit codes are in its header (`runtime/cli/rules/check-decision-carried-by-helper.mjs:10-18`) and its `main` (`:367-399`). The table reader that keeps a stale column index is `readDecisionRows` (`:98-144`): it sets `carriedColumn` only when a row holds a `Carried by` cell and never clears it. `runtime/cli/spec/suggest-subtracks.mjs` and `repo-era.mjs` are the read-only script precedents, and `runtime/cli/tests/suggest-subtracks.vitest.ts:1-22` is the test precedent: a throwaway tree and the real script run as a child process. `runtime/cli/spec/README.md:95-99` forbids a source module importing `dist/`, which is one reason the script names the `--scan-orphans` command instead of loading it. No unknown needs research; `../research/research.md` is read as input only.

### Overview
Add `runtime/cli/spec/decision-worklist.mjs`. It walks one folder for `decision-record.md` files, skips `scratch/`, runs the phase 1 helper as a child process on each record that holds the `operator-decisions` anchor, keeps the `ROW` lines whose verdict is not `resolved`, and prints them sorted with their packet. Fix `readDecisionRows` in the helper so a table header with no Carried by cell ends the decision table. Prove both with fixture tests, then with the real tree, where the worklist's row count must equal the helper loop's.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] From the repository root, `npx --prefix $S vitest run --config $S/vitest.config.ts $S/runtime/cli/tests/decision-worklist.vitest.ts $S/runtime/cli/tests/decision-carried-by-rule.vitest.ts $S/runtime/cli/tests/validator-git-fsmonitor.vitest.ts` prints `Test Files  3 passed (3)`, with `S` set to `.skilled/skills/system-spec-kit`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Read-only report script, one process per record.

### Key Components
- **`runtime/cli/spec/decision-worklist.mjs`** (new): takes zero or one argument. It walks the folder with `fs.readdirSync`, not `git ls-files`, so a packet that is not committed yet is listed too; today both find the same 968 records. It does not descend into a directory named `scratch`. For each `decision-record.md` whose text holds the opening marker of the `operator-decisions` anchor it runs `node check-decision-carried-by-helper.mjs <packet-folder>` with `execFileSync` and reads the `ROW` and `CHECKED` lines. The anchor test only saves calls: a record without the anchor would print `SKIP`, and a record that holds the anchor inside a fence still reaches the helper, which skips it. The helper path is resolved from the script's own location, so the working directory does not matter. Without this file no command lists the rows: the measured hand loop takes 31 seconds and prints no packet names.
- **`runtime/cli/rules/check-decision-carried-by-helper.mjs`** (modified, `readDecisionRows` only): a table row inside the anchor that holds an `ID` cell and no `Carried by` cell is a header of another table. It clears the Carried by column index, so the Q rows under it count as rows without that column and are not read. The line protocol, the exports and the argument contract do not change.

Worklist output, one record per line, tab-separated, in this order:

| Record | Fields | Meaning |
|--------|--------|---------|
| `ROW` | verdict, packet, id, referent | One decision whose verdict is `unlinked`, `unresolved` or `no-referent`. Packet is the record's folder as walked from the argument. Referent is the helper's field unchanged |
| `COUNT` | verdict, count | One line each for `unlinked`, `unresolved` and `no-referent`, zero included |
| `CHECKED` | rows, records | The sum of the helper's `CHECKED` counts, resolved rows included, and how many records printed one |
| `NOTE` | text | A fixed sentence: answers given but not recorded yet are not in this list, and `node .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/match-decision-table.js --scan-orphans` lists them |

Sort key for `ROW` lines: verdict rank (`unlinked` 0, `unresolved` 1, `no-referent` 2), then the packet path by plain string order, then the row id by its number.

Exit codes: 0 after a report, with or without rows. 2 with a `usage:` line on stderr for more than one argument, an argument that starts with `-`, or a folder that is not a directory. A helper call that fails is not caught, so the script stops with that error and a non-zero status.

### Data Flow
The operator runs `node decision-worklist.mjs [<folder>]`. The script collects record paths under the folder, tests each for the anchor, and runs the helper on the record's folder. The helper reads `decision-record.md` and the packet's own docs and prints `ROW` and `CHECKED` lines. The script keeps the non-resolved rows in memory with their packet, sorts them, and writes the `ROW`, `COUNT`, `CHECKED` and `NOTE` lines to stdout. Nothing is written to disk.

### Restraint pass
- Building nothing fails: `ls` on the script path prints `No such file or directory`, and the only way to get the list is the hand loop in spec.md's Measured Behavior block.
- Extending the helper in place fails: `check-decision-carried-by.sh` runs that file on every validation, and its contract is one packet folder or exit 2. A tree walk and a second output shape would sit in the validator's path.
- A new export on the helper is not needed: the child-process route measures 9.058 seconds for the tree with the anchor test in front. Risk row 2 in spec.md names the point where that changes.
- No option is added. Scope is the positional folder; `--json`, `--verdict` and a `z_archive` skip each have no caller or no data behind them today.
- The helper fix is an edit inside one existing function. Working around it in the worklist would leave the validator rule counting the same 33 rows.
- What it touches: the helper's callers are `check-decision-carried-by.sh` (the `node "$helper" "$folder"` call in `run_check`) and the new script. The contract that must not break is the `SKIP`, `ROW`, `CHECKED` protocol with exit 0. The change must reach `decision-carried-by-rule.vitest.ts`; no export, fixture file or config changes.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup re-runs the helper loop over `specs/` to record the baseline counts and reads the helper's protocol and the script precedent. Implementation fixes `readDecisionRows` behind a failing fixture, adds `decision-worklist.mjs` and its suite, and writes the docs. Verification runs the three suites, compares the worklist's row count with the helper loop's on the real tree, and checks that the run changed no file.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`runtime/cli/tests/decision-worklist.vitest.ts` builds a throwaway tree under the system temp directory with a `.git` folder at its root, so the helper finds a repository root there, and runs the real script with `spawnSync`. Four cases, each failing for its own reason:

- Rows and order: two packets with a resolved, an unlinked, an unresolved and a no-referent row. Asserts 3 `ROW` lines in verdict order, the packet in field 3, the `COUNT` lines, the `CHECKED` line and a last line that starts `NOTE` (REQ-001, REQ-002, REQ-007).
- Scope: an unlinked row under `scratch/` and a record with no anchor print nothing, and no argument from the tree root equals the `specs` argument (REQ-003).
- Usage: `--bogus`, two folders and a missing folder each exit 2 with `usage:` on stderr (REQ-004).
- Read-only: the tree's file list and contents are the same before and after a run, and a tree with no open rows prints three zero `COUNT` lines and exits 0 (REQ-004, REQ-007).

`decision-carried-by-rule.vitest.ts` gains one case in its table-reading block: an anchor holding a decision table and an answer-log table with the same Q id reads as one row (REQ-006). It is written first and must fail against the unfixed helper.

REQ-005 has no fixture. It is the comparison in tasks T014 and T015: the worklist and the helper loop run over the real `specs/` tree at one commit and their counts must match.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`node`, already required by `validate.sh`. No new package.

| Depends on | Why | Contract that must not break |
|------------|-----|------------------------------|
| `check-decision-carried-by-helper.mjs` | Produces every verdict the worklist prints | `ROW<TAB>id<TAB>verdict<TAB>referent`, `CHECKED<TAB>count`, exit 0 |
| `check-decision-carried-by.sh` | The other caller of the helper | It reads the same lines; the fix changes which rows are printed for a record with an answer-log table, not their shape |
| `match-decision-table.js --scan-orphans` | Named in the `NOTE` line, never called | The flag name, which `.skilled/commands/speckit/save.md` also cites |

Docs this phase updates, under `.skilled/skills/system-spec-kit/`: `runtime/cli/spec/README.md` (tree line and key-files row), `references/validation/validation-rules.md` (the `DECISION_CARRIED_BY` section), a feature-catalog entry with its index section, a playbook scenario with its index row, and `changelog/v2.16.0.0.md` with the `SKILL.md` version.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: the worklist's row count differs from the helper loop's, or the helper fix changes the verdict of any row outside an answer-log table. Revert the one commit. The script has no caller, so removing it alone is also safe; the helper fix and its fixture revert together.
<!-- /ANCHOR:rollback -->

---
