---
title: "Goal Loop decision"
description: "Declares the loop shape, cap and no-progress exit in the owning goal.md."
trigger_phrases:
  - "Goal Loop decision"
  - "Loop decision row"
  - "loop cap grammar"
  - "no-progress exit"
version: 1.0.0.0
---

# Goal Loop decision

## 1. OVERVIEW

Declares the loop shape, cap and no-progress exit in the owning goal.md.

The decision is one row in the `Decisions` table of the goal that owns the work. It names the shape, bounds the repeat and states what the loop does when it stops making progress. The runner refuses a missing or unreadable decision before it reads state.

---

## 2. HOW IT WORKS

### Row Discovery

The runner finds the `Decisions` heading and reads the pipe tables below it. A row qualifies when it contains `Loop:` followed by `list`, `rotation` or `graph`. Backtick and double-quote contents are masked before the row is read, so a quoted mention does not declare a shape. The packet must contain exactly one qualifying row.

### Shape And Cap

The shape is the first `Loop:` word. The cap is a repeat count, not an iteration budget. The grammar reads a number in digits or supported number words, followed by `rounds`, `rotations`, `cycles`, `passes`, `generations`, `re-runs` or `re-reviews`, optionally with `review` before the unit. Bound phrases such as `at most` or `up to` may precede the number. The form `round 3 is the last` also declares a cap.

A `Cap:` or `Round cap:` key takes priority. The first key's count is the cap whatever else the row says, and a first key with no readable count refuses the row even when a later key has one. Without a key, the first count in `rounds`, `rotations`, `cycles` or `generations` is the cap. A count in `passes`, `re-runs` or `re-reviews` is the cap only when the row names no round-type unit outside the `Loop:` shape word. A count used to size one round after `per`, `each`, `every`, `a`, `the`, `last`, `first` or a slash is not a repeat count. A round-type unit with a count the grammar cannot read, such as `1'000 rounds` or `two (2) rounds`, refuses the row instead of letting a later count stand in.

### No-Progress Exit

The row must name a no-progress exit. The accepted wording includes `no-progress`, `stall`, `follow-up`, a phrase where the loop stops or halts and asks, escalates or reports, a phrase where remaining findings are reported or recorded, and `the review stops`. The exit describes what the operator receives when the loop cannot continue.

### Example

`Loop: rotation. Cap: at most 3 rotations. No-progress exit: stop after one full rotation with no fix and report open findings as follow-ups.` declares a rotation loop with a cap of three and a no-progress exit that reports the open findings.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Contract | Documents the goal row, cap forms and no-progress exit. |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Script | Finds the Decisions row and validates the shape, cap and exit. |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop-patterns.cjs` | Script | Implements the cap grammar and the no-progress exit pattern. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop-patterns.test.cjs` | Automated test | Covers cap units, number forms, bound phrases and unreadable counts. |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated test | Covers missing rows, missing caps, missing exits and valid goal rows. |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/check-contract-shape.md` | Manual playbook | Exercises a valid goal row against the runner. |

---

## 4. SOURCE METADATA

- Group: Loop contract
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `loop-contract/goal-loop-decision.md`

Related references:
- [loop-table.md](loop-table.md) - The work table the decision must agree with.
- [loop-shapes.md](loop-shapes.md) - The shape rules the decision selects.
