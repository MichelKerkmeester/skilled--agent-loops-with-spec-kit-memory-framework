---
title: "Decision worklist"
description: "Lists every operator decision across a specs tree whose Carried by cell is unlinked, names something missing or names nothing checkable, unlinked first, and writes nothing."
trigger_phrases:
  - "decision worklist"
  - "decision-worklist.mjs"
  - "unlinked operator decisions across packets"
  - "list open operator decisions"
version: 1.0.1.0
---

# Decision worklist

## 1. OVERVIEW

The `DECISION_CARRIED_BY` rule warns one packet at a time. The decision worklist runs the same check across a whole folder and prints one list of every operator decision that is not tied to a task or doc yet, with the packet each one lives in.

It exists so the open decisions can be fixed in one pass instead of found by validating packets one by one. It only reads, so running it never changes a record.

---

## 2. HOW IT WORKS

### Scope

`node .skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs [<folder>]` walks one folder, `specs` by default. It skips any `scratch/` folder and runs the rule's helper on each `decision-record.md` that holds the `operator-decisions` anchor. A record without the anchor has no decision table, so it is not read.

### Output

Every line is tab-separated:

| Line | Fields | Meaning |
|------|--------|---------|
| `ROW` | verdict, packet, id, referent | One open decision. The verdict is `unlinked`, `unresolved` or `no-referent` |
| `COUNT` | verdict, count | One line per verdict, zero included |
| `CHECKED` | rows, records | Every decision row the helper read, resolved ones included, and how many records held at least one decision row |
| `NOTE` | text | Names `match-decision-table.js --scan-orphans`, which lists answers not recorded yet |

Rows come unlinked first, because the unlinked marker is the clearest sign that nothing carries a decision. Unresolved rows come next and no-referent rows last, then each group is ordered by packet path and row number. The script exits 0 with or without rows and 2 on a rejected argument. When the helper itself cannot run, the script stops with exit 1 and the helper error, so a broken install is never read as an empty list.

### Limits

- An unresolved row is often a naming slip, not missing work. A Carried by cell that names a bare file name such as `research.md` resolves only under the packet, a phase child or the repository root. A path written before a track was renamed no longer resolves either.
- In a phase parent, any child's task id satisfies a parent row, so some loosely linked parent rows read as resolved and never reach the list.
- A `ROW` line carries the referent, not the decision itself: the whole Carried by cell for `unlinked` and `no-referent`, and only the first referent that failed for `unresolved`. Open the record to read what was decided.
- A decision row appended below another table inside the anchor, such as an answer log, is read only when its width differs from that table's header, so a same-width row is left out of the list.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|------|-------|------|
| `.skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs` | Script | Walks the folder, runs the helper and prints the sorted list |
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by-helper.mjs` | Script | Produces every verdict the worklist prints |

### Validation And Tests

| File | Type | Role |
|------|------|------|
| `.skilled/skills/system-spec-kit/runtime/cli/tests/decision-worklist.vitest.ts` | Vitest | Drives the rows and their order, the scope, the usage errors and the read-only claim |
| `.skilled/skills/system-spec-kit/manual-testing-playbook/tooling-and-scripts/decision-worklist.md` | Manual playbook | Scenario 497, the list over a throwaway packet |

---

## 4. SOURCE METADATA

- Group: Tooling and Scripts
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `tooling-and-scripts/decision-worklist.md`

Related references:
- [decision-carried-by-rule.md](decision-carried-by-rule.md) - the per-packet rule whose verdicts the worklist lists
