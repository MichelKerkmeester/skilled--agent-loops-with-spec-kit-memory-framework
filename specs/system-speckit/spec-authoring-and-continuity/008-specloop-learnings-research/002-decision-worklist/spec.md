---
title: "Feature Specification: Phase 2: decision-worklist"
description: "Phase 1 warns about an unlinked or unresolved operator decision one packet at a time, and no command lists those rows across packets. This phase adds a read-only worklist CLI over the phase 1 helper and stops the helper from reading answer-log rows as decisions."
trigger_phrases:
  - "decision worklist"
  - "phase 2 decision worklist"
  - "operator decision worklist"
  - "list unlinked operator decisions"
importance_tier: "normal"
contextType: "planning"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: decision-worklist

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-11-30 |
| **Branch** | `worktrees/612-decision-worklist-plan` |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 2 |
| **Predecessor** | 001-carried-by-rule |
| **Successor** | None |
| **Handoff Criteria** | Last phase, so nothing is handed on. The phase closes when the worklist's row count over `specs/` equals the count of non-resolved `ROW` lines the phase 1 helper prints over the same records |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the parent packet's follow-up to its research recommendation 1. Phase 1 shipped the `DECISION_CARRIED_BY` rule and its helper, which prints one verdict line per operator decision of one packet. This phase turns those verdicts into the queue the research asked for: one command that lists every recorded decision nothing carries yet.

**Scope Boundary**: one new read-only CLI script that walks a folder for decision records, calls the phase 1 helper on each and prints the rows that did not resolve, plus one fix in that helper's table reader, the tests for both and the docs that name the script. specloop's browser queue, local server and proposal state machine are not ported; the research rejected them.

**Dependencies**:
- The helper's line protocol from phase 1: `SKIP<TAB>reason`, `ROW<TAB>id<TAB>verdict<TAB>referent`, `CHECKED<TAB>count`, exit 0, and exit 2 on a usage error (`runtime/cli/rules/check-decision-carried-by-helper.mjs`)

**Deliverables**:
- `runtime/cli/spec/decision-worklist.mjs`, its vitest suite, the helper fix with its fixture, and the README, rule reference, feature catalog, playbook and changelog entries
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The `DECISION_CARRIED_BY` rule warns inside one packet's validation run, so an operator who wants every decision that no task or doc carries has to loop the helper over 968 decision records by hand. That loop takes about 31 seconds, prints rows with no packet name on them and lists 464 open rows in no useful order. It is also wrong for one record: the helper reads 33 answer-log rows as decisions, and 22 of them land in the open list.

### Purpose
One read-only command prints every operator decision whose Carried by cell did not resolve, with its packet, most certain gaps first, for the whole `specs/` tree or one folder.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ ls $S/runtime/cli/spec/decision-worklist.mjs
ls: .skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs: No such file or directory
$ git ls-files 'specs/**/decision-record.md' | grep -vc '/scratch/'
968
$ find specs -path '*/scratch/*' -name decision-record.md | wc -l
      48
$ rg -l 'ANCHOR:operator-decisions' -g decision-record.md specs | grep -vc '/scratch/'
255
$ time (git ls-files 'specs/**/decision-record.md' | grep -v '/scratch/' | while IFS= read -r f; do node $H "$(dirname "$f")"; done | awk -F'\t' '$1=="ROW"{print $3}' | sort | uniq -c)
 170 no-referent
1108 resolved
  31 unlinked
 263 unresolved
21.81s user 7.85s system 95% cpu 30.939 total
$ time (rg -l 'ANCHOR:operator-decisions' -g decision-record.md specs | grep -v '/scratch/' | while IFS= read -r f; do node $H "$(dirname "$f")"; done | awk -F'\t' '$1=="ROW" && $3!="resolved"' | wc -l)
     464
6.57s user 4.88s system 126% cpu 9.058 total
$ the first loop with each line prefixed by its packet | awk (ROW lines whose verdict is not resolved) | cut -f1 | sort -u | wc -l
     116
$ node $H $C | sed -n '74p'
ROW	Q059	no-referent	Gain target (Recommended); Absolute followed rate; Waiver
$ node $H $C | awk -F'\t' '$1=="ROW"{print $2}' | sort | uniq -d | wc -l
      11
$ node $H $C | sed -n '74,106p' | cut -f3 | sort | uniq -c
  13 no-referent
  11 resolved
   9 unresolved
$ for each anchored record: awk (Q rows inside the operator-decisions anchor that follow an `| ID |` header with no Carried by cell) | count
1 files, 33 rows
$ loop output | awk (unresolved referents holding no slash that are not task or requirement ids) | wc -l
     118
$ the same 118 referents | grep -cxFf <(git ls-files | awk -F/ '{print $NF}' | sort -u)
109
$ loop output | awk (unresolved referents holding a slash) | grep -c 'system-skill-advisor'
14
$ node $S/runtime/cli/dist/continuity/match-decision-table.js --scan-orphans | awk '{n+=$1} END{print NR" sessions, "n" pending answers"}'
26 sessions, 144 pending answers
$ git check-ignore -v $S/runtime/cli/dist/continuity/match-decision-table.js
.gitignore:60:dist/	.skilled/skills/system-spec-kit/runtime/cli/dist/continuity/match-decision-table.js
```

Measured at commit `df98f589fbf` from the repository root. `$S` is `.skilled/skills/system-spec-kit`, `$H` is `$S/runtime/cli/rules/check-decision-carried-by-helper.mjs` and `$C` is `specs/system-skilled-advisor/routing-and-scoring/008-command-surfacing-build`. Line 74 of the helper's output for `$C` is the first row read from that record's answer log, a table headed `| ID | Date | Topic | Question | Options | Answer |` inside the `operator-decisions` anchor; the helper keeps the Carried by column index of the table above it and reads the Options cell. Five lines name a filter instead of spelling it out; each filter is the test written in its parentheses, run over the loop output shown above.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add `runtime/cli/spec/decision-worklist.mjs`: `node decision-worklist.mjs [<folder>]` finds every `decision-record.md` under the folder (`specs` when none is given), skips `scratch/`, runs the phase 1 helper on each record that holds the `operator-decisions` anchor and prints one line per row that did not resolve.
- Print the rows in one flat list ordered unlinked, then unresolved, then no-referent, and inside a verdict by packet path and row id, followed by a count per verdict, the rows and records read, and one line naming the command that lists answers not recorded yet.
- Stop the helper from reading a Q row as a decision when the row sits under a table header with no Carried by cell, so answer-log rows inside the anchor leave the rule and the worklist.
- Add a vitest suite for the worklist and one fixture for the helper fix.
- Document the script in the spec scripts README, the `DECISION_CARRIED_BY` rule reference, the feature catalog and the playbook, and add a changelog entry with a version bump.

### Decisions

Each choice below names the cheaper move and what fails there.

- **Home and shape: a new script beside the other read-only spec tools, taking one optional folder.** Extending the helper in place with a tree mode was the cheaper move and it fails: `validate.sh` loads that file on every strict run through `check-decision-carried-by.sh`, and its argument contract is one packet folder or exit 2, as its header states. A walk, a sort and a second output shape would sit in the validator's path and break that contract. A mode on `match-decision-table` fails as well: it is a TypeScript command that runs only from the git-ignored `dist/` build and reads the session queue, not decision records.
- **Verdicts come from the helper's CLI output, not from new exports.** Importing the helper would be faster, and it is not needed: with the anchor test in front, the tree run costs 255 helper calls and 9.058 seconds measured, against 30.939 seconds for all 968 records. The exports phase 1 trimmed stay trimmed.
- **Scope is the positional folder, with no flag.** A packet, a track and the whole tree are the same walk from a different start, so a `--packet` or `--track` option would add a branch that no caller needs.
- **Output is tab-separated text only.** No `--json`: no tool reads the worklist today, and `cut`, `awk` and `rg` already filter tab-separated lines, as this spec's own measurements do with the helper's output. No `--verdict` filter for the same reason.
- **One flat list, each line carrying its packet, not groups under packet headings.** Grouping by packet first would spread the 31 unlinked rows across 116 packets, which defeats the order below. Sorting by packet inside a verdict still puts a packet's rows together.
- **Order: unlinked, then unresolved, then no-referent.** The order runs from the most certain gap to the least. An unlinked row is the session-stop hook's own statement that nothing carries the decision. An unresolved row names a carrier the helper could not find, and the measurement shows many of those are naming problems: 109 of 118 bare file names exist elsewhere in the repository, and 14 slash paths still use a track name from before a rename. A no-referent cell is prose such as `pull request 99` or a commit id, which usually names work that is done. Putting unresolved first, on the reading that it points at something missing, would open the list with those 109 rows.
- **The answered-but-unrecorded list is named, not folded in.** The worklist ends with one fixed line that names `match-decision-table --scan-orphans`. Folding its output in fails on three counts: that queue is keyed by session and has no packet, so it cannot be sorted or scoped with the rows; it is local runtime state while the rows come from tracked docs, so the same commit would print different worklists on two machines; and the command exists only in `dist/`, which is git-ignored, so the worklist would need a build check and a fallback path. Printing nothing about it also fails: a worklist with no rows would read as "no decision gap" while 144 answers wait in 26 session queues.
- **The helper fix belongs here, not in the worklist.** Dropping duplicate ids in the worklist would be cheaper to ship and it fails: the rule would keep counting the 33 answer-log rows in its warning for that packet, and the 22 of them that hold ids found nowhere else in the table could not be told from real rows.

### Out of Scope
- specloop's browser review queue, local server and proposal state machine - the research rejected each one, and a read-only list needs none of them.
- Writing to a decision record, or linking a row to a task - the worklist reports, and the operator edits the Carried by cell.
- Printing each row's Decided text - the helper's `ROW` line does not carry it, and adding a field would change the protocol the rule wrapper reads. The line names the packet, so the record is one open away.
- Resolving a bare file name by searching the tree, or following a renamed track - those are changes to what the rule accepts, and the 109 and 14 rows measured above are the evidence a later packet would start from.
- The phase-parent limit, where any child's `T001` satisfies a parent row - documented in phase 1; such rows resolve, so they never reach the worklist.
- An exit status that fails when rows exist - the rule is warn-only so legacy records never redden a run, and the worklist follows it.
- Skipping `z_archive/` - no archived record holds an `operator-decisions` row today, so there is nothing to skip.

### Files to Change

Paths below are under `.skilled/skills/system-spec-kit/`.

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `runtime/cli/spec/decision-worklist.mjs` | Create | Walks the folder, calls the helper per anchored record, prints sorted `ROW` lines, `COUNT` and `CHECKED` lines and the `NOTE` line |
| `runtime/cli/tests/decision-worklist.vitest.ts` | Create | Runs the script as a child process against throwaway trees |
| `runtime/cli/rules/check-decision-carried-by-helper.mjs` | Modify | A table header with no Carried by cell ends the decision table, so Q rows under it are not read |
| `runtime/cli/tests/decision-carried-by-rule.vitest.ts` | Modify | One fixture: an answer-log table inside the anchor |
| `runtime/cli/spec/README.md` | Modify | The tree line and the key-files row for the script |
| `references/validation/validation-rules.md` | Modify | One sentence in the `DECISION_CARRIED_BY` section naming the worklist, and one on the answer-log header |
| `feature-catalog/tooling-and-scripts/decision-worklist.md` and `feature-catalog/feature-catalog.md` | Create, Modify | Catalog entry and index section, following `repo-era-report.md` |
| `manual-testing-playbook/tooling-and-scripts/decision-worklist.md` and `manual-testing-playbook/manual-testing-playbook.md` | Create, Modify | One scenario under the next free id after 496, and its index row |
| `changelog/v2.16.0.0.md` and `SKILL.md` | Create, Modify | The release entry, and the version moves from 2.15.0.0 to 2.16.0.0 |

The new script is the one new module. What fails today without it is in the first line of the Measured Behavior block: no command lists the rows, and the hand loop takes 31 seconds and prints no packet names. The test file follows from it. Every other row edits a file that exists, or adds the catalog, playbook and changelog entry each spec script already has.
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | `node decision-worklist.mjs <folder>` prints one line `ROW<TAB>verdict<TAB>packet<TAB>id<TAB>referent` for every operator decision under the folder whose helper verdict is `unlinked`, `unresolved` or `no-referent`. A resolved row prints nothing. | A fixture tree with two packets holding one resolved, one unlinked, one unresolved and one no-referent row prints exactly 3 `ROW` lines, each with its packet folder in field 3. |
| REQ-002 | `ROW` lines are ordered unlinked, unresolved, no-referent, and inside a verdict by packet path, then by row id. | In the same fixture the verdict fields read `unlinked`, `unresolved`, `no-referent` from top to bottom, and two unlinked rows of one packet print as `Q001` then `Q002`. |
| REQ-003 | With no argument the script reads `specs` under the working directory. A record under any `scratch/` folder is not read, and a record with no `operator-decisions` anchor costs no helper call. | A fixture with an unlinked row in `specs/a/001-x/scratch/copy/decision-record.md` prints 0 `ROW` lines for it, and running with no argument from the fixture root prints the same lines as running with `specs`. |
| REQ-004 | The script writes no file. It exits 0 whether or not rows are listed, and exits 2 with a usage line on stderr for more than one argument, an argument that starts with `-`, or a folder that does not exist. | The fixture tree's file list and contents are identical before and after a run; `--bogus`, two folders and a missing folder each exit 2 and print `usage:` on stderr. |
| REQ-005 | Every verdict comes from the helper's CLI output, so the worklist and the validator rule cannot disagree. | From the repository root, `node decision-worklist.mjs \| rg -c '^ROW'` equals the count of non-resolved `ROW` lines from the per-record helper loop in the Measured Behavior block, run at the same commit. |
| REQ-006 | The helper does not read a Q row as a decision when the row follows a table header that has no Carried by cell. | A fixture whose anchor holds one decision row and an answer-log table with the same id prints one `ROW` line and `CHECKED<TAB>1`; on `$C` the duplicate-id count is 0 and the last line is `CHECKED<TAB>73`. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-007 | After the rows the script prints `COUNT<TAB>verdict<TAB>n` for each of the three verdicts in list order, then `CHECKED<TAB>rows<TAB>records` with the rows and records the helper read, then one `NOTE` line naming `match-decision-table.js --scan-orphans` as the list of answers not recorded yet. | The fixture run ends with three `COUNT` lines whose numbers sum to the `ROW` count, one `CHECKED` line and a last line that starts `NOTE` and contains `--scan-orphans`. A tree with no open rows prints three `COUNT<TAB>...<TAB>0` lines and still exits 0. |
| REQ-008 | The script is documented where the other spec scripts are, and the release is recorded. | `rg -c 'decision-worklist' runtime/cli/spec/README.md` prints 2, the rule reference, catalog index and playbook index each name it, and `SKILL.md` line 5 reads `version: 2.16.0.0`. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: From the repository root, `node $S/runtime/cli/spec/decision-worklist.mjs` exits 0 and its `ROW` count equals the helper loop's non-resolved count at the same commit. At `df98f589fbf` that is 464 minus the 22 answer-log rows, so 442: 31 unlinked, 254 unresolved and 157 no-referent.
- **SC-002**: `node $S/runtime/cli/spec/decision-worklist.mjs $P1` prints 8 `ROW` lines, all `unlinked`, for the packet phase 1 measured.
- **SC-003**: The new suite, `decision-carried-by-rule.vitest.ts` and `validator-git-fsmonitor.vitest.ts` pass together, and `git status --short` prints nothing after a whole-tree run.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The helper's line protocol and its exit 0 | A changed field order would put the wrong text in a column | The suite runs the real helper, not a stub, and REQ-005 compares the two counts on the real tree |
| Risk | One helper process per anchored record: 9.058 seconds for the tree today, growing with the corpus | Low: a hand-run report, not a gate | Recorded here as the baseline. If it passes 30 seconds, export one function from the helper and call it in process, which is the move this spec declined |
| Risk | Unresolved rows that are naming problems: 109 bare file names that exist elsewhere and 14 pre-rename paths | Med: 123 of 254 unresolved rows are not missing work | They sort after the 31 unlinked rows, the referent column shows the name that failed, and the catalog entry states the limit |
| Risk | The helper fix changes what the validator rule counts | Low: one record in the corpus has such a table | Fixtures cover an answer log at the end of the anchor and a decision appended below one. The warning for `$C` drops by its 11 answer-log rows only, which a pre-fix against post-fix comparison over every tracked record confirms |
| Risk | A helper that exits non-zero would drop a record's rows from the list | Low: the helper exits 0 on every read path | The script does not catch the failure; it stops with the helper's error and a non-zero exit instead of printing a short list |
| Risk | The `NOTE` line names a command that needs the `dist/` build | Low: the line is a pointer, not a call | The same command already runs on every `/speckit:save`, so a checkout that saves has it |
| Risk | Phase decomposition below the thresholds: `recommend-level.sh --loc 320 --files 11` printed Level 1 and phase score 0 of 50 | Low: one more folder level | The operator chose the child placement at setup; it is recorded in the parent spec |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None block this phase. Whether a row should print its Decided text is settled as no for now, under Out of Scope; an operator who opens every record anyway is what would change it.
<!-- /ANCHOR:questions -->

---
