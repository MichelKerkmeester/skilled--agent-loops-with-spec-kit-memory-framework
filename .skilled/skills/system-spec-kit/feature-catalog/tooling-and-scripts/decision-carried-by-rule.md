---
title: "Decision carried by rule"
description: "Warns when an operator decision's Carried by cell is unlinked, names nothing it can check, or names a task, requirement or doc that does not exist, and never fails a strict run."
trigger_phrases:
  - "decision carried by rule"
  - "DECISION_CARRIED_BY"
  - "operator decision carried by"
  - "unlinked operator decision"
version: 1.1.0.0
---

# Decision carried by rule

## 1. OVERVIEW

Every row of the `operator-decisions` table in `decision-record.md` has a Carried by cell that should name the task or doc that carries the decision. The `DECISION_CARRIED_BY` rule reads each cell and warns when it names nothing that exists.

The rule exists so a recorded decision that no task or doc picked up shows in the validator output instead of passing silently. It is a warning, so an old record full of unlinked rows still leaves strict validation reporting `passed: true`.

---

## 2. HOW IT WORKS

### Applicability

The rule reads `decision-record.md` in the validated folder. A folder with no decision record, no `operator-decisions` anchor, no Q rows or no `Carried by` column passes as not applicable. Lines inside a fenced block are skipped, the Carried by column is found by its header, and an escaped pipe (`\|`) stays inside its cell.

A later header inside the anchor that has an `ID` cell and no `Carried by` cell starts another table, such as an answer log, and neither its Q rows nor any Q row below it are read as decisions. The decision-record writer adds each new decision right after the last row of the `Carried by` table, so decisions stay above any answer log.

### What Resolves

| Referent in the cell | Resolves when |
|----------------------|---------------|
| A task id such as `T004` | `tasks.md` has a task line for it, checked, unchecked or blocked |
| `REQ-###` or `SC-###` | `spec.md` has a table row or bold list item for it |
| `AC-###` | `acceptance-criteria.md` has a table row or bold list item for it |
| `ADR-###` | `decision-record.md` or `plan.md` has a heading, an `adr-` anchor, a table row or a bold list item for it |
| `PR #N` or `#N` | A local merge commit reads `Merge pull request #N` |
| A word of 7 to 40 lowercase hex characters with a digit in it | The repository has that commit. Otherwise the word is prose |
| Ids joined by a hyphen or slash, such as `T001-T003` or `T001/T002` | Each id resolves on its own. A range checks its two ends |
| A word ending in a doc or code extension, other than a URL | The file exists under the packet folder, a direct phase child or the repository root, after a trailing `:line`, `::anchor` or `#anchor` is cut, or exactly one tracked file has it as its name or as the end of its path |
| A word holding a `/` with no extension | Its first segment exists under one of those folders, and then the whole path does. Prose such as `read/write` or `origin/main` is not a path |
| A bare `NNN-slug` word | A child or sibling folder has that name |

In a phase parent, an id the parent's own docs lack also resolves in a direct phase child, because cross-phase decisions land in the parent's record. Every scaffolded child starts at `T001`, so a parent row citing a low task id passes whenever any child has that task. A row passes only when it names at least one referent and every referent resolves. The check proves the referent exists, not that it carries the decision.

### Verdicts And Severity

Each row gets one verdict: `resolved`, `unlinked` for the `Not linked to a requirement yet.` marker the session-stop hook writes, `no-referent` for a cell that names no id, path, pull request or commit, or `unresolved`, which names the first referent that failed. Any row other than `resolved` makes the rule a `warn` entry with one detail line per row, up to 10. A record with more open rows gets one more line naming how many are not shown and the decision worklist command that lists them. The rule never reports a failure, and a helper that cannot run warns as well.

The helper prints the same verdicts as tab-separated `ROW` lines with a final `CHECKED` count, and exports `checkPacket` for a tool that imports it, as the decision worklist does. Its git reads, of merge commits, commit objects and tracked files, run once per repository with the file-system monitor turned off, and a git that fails or is missing leaves those referents unresolved.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|------|-------|------|
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by.sh` | Script | Runs the helper and maps its verdicts to the rule entry |
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by-helper.mjs` | Script | Reads the table and resolves each Carried by referent |
| `.skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json` | Registry | Declares the rule at warn severity |

### Validation And Tests

| File | Type | Role |
|------|------|------|
| `.skilled/skills/system-spec-kit/runtime/cli/tests/decision-carried-by-rule.vitest.ts` | Vitest | Drives each verdict, the column and pipe handling, the phase-child lookup, the git-backed referents, the detail cap and the helper's line output |
| `.skilled/skills/system-spec-kit/manual-testing-playbook/template-authoring/decision-carried-by-warns-unlinked.md` | Manual playbook | Scenario 496, the warning on a record with unlinked and missing referents |

---

## 4. SOURCE METADATA

- Group: Tooling and Scripts
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `tooling-and-scripts/decision-carried-by-rule.md`

Related references:
- [spec-validation-rule-engine.md](spec-validation-rule-engine.md) - the engine that runs the rule
- [measured-behavior-block.md](measured-behavior-block.md) - the sibling warn-only authoring rule
