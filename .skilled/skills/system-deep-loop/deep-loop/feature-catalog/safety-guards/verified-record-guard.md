---
title: "Verified record guard"
description: "Requires the declared verification command and exit 0 before an item counts as verified."
trigger_phrases:
  - "Verified record guard"
  - "verified status requirement"
  - "verification command"
  - "exit 0 guard"
version: 1.0.0.0
---

# Verified record guard

## 1. OVERVIEW

Requires the declared verification command and exit 0 before an item counts as verified.

The guard ties closure to a command that actually ran. A row marked `verified` must carry the command the contract declared and the real exit status of that command. A claim, an unrun command or an incomplete check cannot satisfy it.

---

## 2. HOW IT WORKS

### Verified Status

The command requires `--verify-cmd` and `--exit 0` for a verified row. The supplied command must equal the item's declared verify or the new command of an earlier repaired row for that item and area. This second path exists so a repair can change the command and later verification can succeed against the new command.

A rotation repeat item adds a findings requirement. Its verified record must carry `--p0`, `--p1` and `--fixed`, because the rotation close reads those counts to decide between a clean round, a no-progress close and a capped close. Older rows with missing counts still read as zero and can make `status` report `done` while findings remain open, so the guard refuses new rows with missing counts.

### Repaired And Failed Status

A repaired row requires the old command, the reason and the new command. It records that the verification approach changed. It is not completion, and the workflow calls `next` again and records verified only after the current command exits 0.

A failed row records the actual result when verification stays nonzero and no repair can be completed, or when a required output line is missing. The workflow records the exact exit code and adds a note that names the missing line. It never substitutes zero for a line the item failed to print.

### Workflow Evidence

The dispatch step runs the item's verify command, captures its real integer exit code and reads the resulting diff before the item closes. The workflow's status rules bind `verified` to exit 0, `failed` to a remaining nonzero result and `repaired` to a changed command. A record refusal stops the run as `BLOCKED` and leaves the item unfinished.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Script | Implements the verified, repaired and failed record rules. |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Contract | Documents the verification requirement and the finding counts. |
| `.skilled/commands/deep/assets/deep-loop.yaml` | Workflow | Defines how the verify result becomes a status and a record command. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated test | Covers the verified guard, the repaired command path and the rotation findings requirement. |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/verified-record-guard.md` | Manual playbook | Checks refusal behavior and the unchanged state file. |

---

## 4. SOURCE METADATA

- Group: Safety guards
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `safety-guards/verified-record-guard.md`

Related references:
- [record-command.md](../runner-commands/record-command.md) - The command that applies the guard.
- [single-writer-rule.md](single-writer-rule.md) - The dispatch rule the guard closes.
