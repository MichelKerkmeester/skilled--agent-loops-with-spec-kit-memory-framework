---
title: "Record command"
description: "Appends one verified, failed or repaired outcome to the loop state log."
trigger_phrases:
  - "Record command"
  - "loop.cjs record"
  - "record loop result"
  - "verified record"
version: 1.0.0.0
---

# Record command (loop.cjs record)

## 1. OVERVIEW

Appends one verified, failed or repaired outcome to the loop state log.

`record` is the only command that appends work rows to `loop-state.jsonl`. It validates the item, the area and the evidence fields, supplies the timestamp and round, then prints the row it wrote. A refusal leaves the state file unchanged.

---

## 2. HOW IT WORKS

### Required And Optional Flags

The command takes `--packet` and `--item` with one of `--status verified`, `--status failed` or `--status repaired`. It accepts `--area` for a repeat item, `--verify-cmd` and `--exit` for the verification result, `--p0`, `--p1` and `--fixed` for finding counts, `--old-cmd`, `--reason` and `--new-cmd` for a repair, and `--note` for an operator note. Integer flags must be integers and the finding counts cannot be negative.

### Status Rules

A verified row requires `--verify-cmd` and `--exit 0`. The command must equal the item's declared verify or the new command of an earlier repaired row for that item and area. A repaired row requires the old command, the reason and the new command, and it is not completion. A failed row records the actual failure and lets the next status report `blocked`.

A repeat item requires an area from the declared list. A non-repeat item does not accept an area. A verified rotation record for a repeat item also requires `--p0`, `--p1` and `--fixed`. Older rows with missing counts still read as zero and can make status report `done` while findings remain open.

### Row Shape

Each row carries `ts`, `packet_path`, `worktree`, `round`, `item`, `area`, `status`, `verify`, `findings`, `repair`, `note` and `contract`. The `findings` object appears when a count flag was passed and is `null` otherwise. A verified rotation repeat record always carries the object. The `contract` object holds the SHA-256 digest of `goal.md` and `loop.md`, which later commands use to detect a changed contract.

### Refusals

A refusal exits 1 and prints an `ok: false` errors array. The state file must end with a newline before the append, so the command adds one when a hand-edited file lacks it. It refuses a symlinked or non-regular state file, invalid JSON, a row bound to another packet or worktree, and a contract that changed since approval. The workflow stops as `BLOCKED` on a refusal and does not call `next` again, because the refused row left the item unfinished.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Script | Implements record validation, the state row shape and append behavior. |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Contract | Documents the record flags, status rules and state fields. |
| `.skilled/commands/deep/assets/deep-loop.yaml` | Workflow | Defines how the orchestrator builds the record command from the verify result. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated test | Covers verified and repaired rules, finding counts, item and area refusals and newline repair. |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/verified-record-guard.md` | Manual playbook | Checks the verified guard and the unchanged state after a refusal. |

---

## 4. SOURCE METADATA

- Group: Runner commands
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `runner-commands/record-command.md`

Related references:
- [next-command.md](next-command.md) - The command that returns the item to record.
- [verified-record-guard.md](../safety-guards/verified-record-guard.md) - The guard behind the verified status.
