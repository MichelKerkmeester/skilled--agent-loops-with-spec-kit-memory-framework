---
title: "Loop Mode (/deep:loop)"
description: "The /deep:loop command routes bounded, verified workflow loops to a packet-owned contract and runner."
trigger_phrases:
  - "Loop Mode (/deep:loop)"
  - "bounded verified loop"
  - "/deep:loop"
  - "loop contract and runner"
version: 1.0.0.0
---

# Loop Mode (/deep:loop)

## 1. OVERVIEW

The /deep:loop command routes bounded, verified workflow loops to a packet-owned contract and runner.

The mode keeps its goal decision, ordered work table and append-only state log beside the packet that owns the work. Its runner checks the contract and reports progress without dispatching assistants or running verification commands.

---

## 2. HOW IT WORKS

The loop contract defines a `Loop:` decision in `goal.md` and a six-column table in `loop.md`. A loop can be a list, a rotation across declared areas or a graph with dependency edges. Each decision also states a cap and a no-progress exit.

The `loop.cjs` runner provides `check`, `next`, `record`, `status` and `rebind`. It validates the contract before every command, returns ready work, requires a verification command and zero exit for verified records, appends accepted records to `loop-state.jsonl` and reports the stop value. The assistant dispatches ready items and runs their verification commands. `status` also lists `open_items` and `findings`, and `rebind` records a new contract digest after an intended edit to `goal.md` or `loop.md`.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/commands/deep/loop.md` | Command | Routes `/deep:loop` to the bounded loop workflow. |
| `.skilled/commands/deep/assets/deep-loop.yaml` | Workflow | Owns the dispatch, verification and stop steps the command runs. |
| `.skilled/skills/system-deep-loop/deep-loop/SKILL.md` | Packet | Defines how the assistant builds and runs the loop. |
| `.skilled/skills/system-deep-loop/deep-loop/ROUTER.md` | Packet | Resolves which packet references load for a loop request. |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Contract | Defines the goal row, item table, state records, runner commands and stop conditions. |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Script | Checks contracts and implements ready-item, record and status behavior. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated test | Covers loop shapes, runner commands, verification guards and stop values. |
| [check-contract-shape.md](../../manual-testing-playbook/loop-mode/check-contract-shape.md) | Manual playbook | Checks valid rotation and invalid list contracts. |
| [single-writer-next.md](../../manual-testing-playbook/loop-mode/single-writer-next.md) | Manual playbook | Checks that next returns one ready mutating item. |
| [verified-record-guard.md](../../manual-testing-playbook/loop-mode/verified-record-guard.md) | Manual playbook | Checks verified-record requirements and unchanged state after refusal. |
| [rotation-stop-status.md](../../manual-testing-playbook/loop-mode/rotation-stop-status.md) | Manual playbook | Checks done and no-progress rotation status. |

---

## 4. SOURCE METADATA

- Group: Loop mode
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `loop-mode/loop-mode.md`

Related references:
- [Loop Contract](../../deep-loop/references/loop-contract.md) - packet files, runner commands and stop conditions.
- [Manual Testing Playbook](../../manual-testing-playbook/manual-testing-playbook.md) - operator scenarios for the loop runner.
