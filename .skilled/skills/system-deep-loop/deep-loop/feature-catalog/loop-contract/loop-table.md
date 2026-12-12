---
title: "Loop table"
description: "Defines ordered work in loop.md with six columns, dependencies and one verify command per row."
trigger_phrases:
  - "Loop table"
  - "loop.md format"
  - "loop item table"
  - "verify command column"
version: 1.0.0.0
---

# Loop table

## 1. OVERVIEW

Defines ordered work in loop.md with six columns, dependencies and one verify command per row.

`loop.md` is the work plan beside `goal.md`. It opens with a frontmatter block and then carries one table that names each item, its dependencies, who runs it, whether it mutates files, the evidence bar it answers and the command that checks that bar.

---

## 2. HOW IT WORKS

### Frontmatter And Table Boundary

The file starts with a frontmatter block before the table. Every packet markdown file needs frontmatter for strict spec validation. The runner treats any line containing `|` as table text and any line that starts with `repeat` as a repeat line, so frontmatter values must not contain `|` and no frontmatter line may start with `repeat`.

The file contains exactly one markdown table. The header must read `id`, `after`, `executor`, `mutates`, `evidence bar` and `verify` in that order, followed by a six-column separator row. Every data row must contain six cells.

### Item Rules

Each `id` is unique kebab-case and matches `^[a-z0-9][a-z0-9-]*$`. The `after` cell is empty or a comma-separated list of item ids in the same table. Each dependency must exist and the edges must not form a cycle. The `mutates` cell is exactly `yes` or `no`. The `executor`, `evidence bar` and `verify` cells must contain text.

The `verify` cell is one shell command that the AI runs exactly as written. It must exit nonzero when the evidence bar is unmet. A test suite that passes whether or not the row's work was done is not a verify for that row. Write the evidence bar as the yes or no question the row answers. An item done by hand gets a verify that checks what the operator left behind. Write a pipe inside a cell as `\|`.

### Repeat Line

An optional single line can name repeated items and their areas in the form `repeat: <id>, <id> over <area>, <area>`. Every named id must exist, each id and area must appear once, and the area list must contain at least one non-empty area. The shape rules that decide whether a repeat line is allowed are covered in the loop shapes entry.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Contract | Documents the frontmatter, columns, item rules and verify requirement. |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Script | Parses the table, validates columns, ids, dependencies, cycles and repeat lines. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated test | Covers frontmatter, duplicate ids, unknown edges, cycles, empty cells and wrong columns. |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/check-contract-shape.md` | Manual playbook | Exercises a valid table with dependencies and a repeat line. |

---

## 4. SOURCE METADATA

- Group: Loop contract
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `loop-contract/loop-table.md`

Related references:
- [goal-loop-decision.md](goal-loop-decision.md) - The goal row the table must agree with.
- [loop-shapes.md](loop-shapes.md) - The repeat line and shape rules.
