---
title: "Check command"
description: "Validates goal.md and loop.md before any work starts."
trigger_phrases:
  - "Check command"
  - "loop.cjs check"
  - "validate loop contract"
  - "loop check JSON"
version: 1.0.0.0
---

# Check command (loop.cjs check)

## 1. OVERVIEW

Validates goal.md and loop.md before any work starts.

`check` is the read-only gate at the start of a loop. It reads the goal decision and the work table, applies the shape rules and prints one JSON line. A valid packet is the only state in which the workflow starts a round.

---

## 2. HOW IT WORKS

### Valid Output

A valid packet prints `ok: true` with `shape`, `cap`, `items` and `repeat`. Each item carries `id`, `after`, `executor`, `mutates` as a boolean, `evidenceBar` and `verify`. A rotation includes a repeat object with the repeated item ids and the ordered areas. A packet without a repeat line prints `repeat: null`.

### Invalid Output

A contract failure prints `ok: false` with an `errors` array. The array can name a missing Loop row, more than one Loop row, an unreadable shape, a missing cap, a missing no-progress exit, a wrong header, a wrong separator, a duplicated id, an unknown dependency, a dependency cycle, an empty cell, a repeat line that breaks its form and a shape that disagrees with the repeat line.

### Exit Codes

The command exits 0 for a valid contract, 1 when a contract rule fails and 2 for a usage error. Usage errors include an unknown subcommand, a missing `--packet` value, a packet path that is not a directory, a packet without `goal.md` or `loop.md`, and an unknown flag. The command reads only `goal.md` and `loop.md`, so a state problem cannot block the initial check.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Script | Implements contract parsing, error collection and the check exit codes. |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Contract | Documents the check output and the exit code contract. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated test | Covers valid output, every contract refusal and every usage exit code. |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/check-contract-shape.md` | Manual playbook | Checks a valid rotation and an invalid list contract end to end. |

---

## 4. SOURCE METADATA

- Group: Runner commands
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `runner-commands/check-command.md`

Related references:
- [next-command.md](next-command.md) - The first command after a passing check.
- [goal-loop-decision.md](../loop-contract/goal-loop-decision.md) - The goal row the check validates.
