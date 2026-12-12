---
title: "DLM-004 -- Record refuses an unverified row"
description: "This scenario validates the record guard that requires the declared verify command and exit 0 before a row may be marked verified."
version: 1.0.0.0
---

# DLM-004 -- Record refuses an unverified row

This document captures the realistic operator contract, current behavior, execution flow, source anchors and metadata for `DLM-004`.

---

## 1. OVERVIEW

This scenario validates `loop.cjs record` for `DLM-004`. It focuses on the three ways a verified row can be attempted and the single way it is accepted.

### Why This Matters

A verified row is the runner's only closure signal. If a claim, an unrun command or a different command could mark an item verified, the loop would report done without evidence.

Scenario style: single prompt. The verdict is the refusal message, the exit status and the state file contents.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `DLM-004` and confirm the expected signals without contradictory evidence.

- Objective: Confirm that `record` refuses a verified row with no verification evidence, refuses a command the item does not declare and accepts the declared command with exit 0.
- Real user request: Try the shortcuts an operator might take when closing an item and show which one the runner accepts.
- Prompt: `Try to record a verified result without a verification command, then with a command the item does not declare, and show that only the declared command with exit 0 is accepted.`
- Expected execution process: Build one list packet whose item declares `node check.cjs`, run the check, attempt two invalid verified records, then record the declared command with exit 0.
- Expected signals: The first two attempts exit 1 with `"ok":false` and leave no state row. The third attempt exits 0 and prints a `verified` row whose `verify` object is `{"cmd":"node check.cjs","exit":0}`.
- Desired user-visible outcome: The operator can state that verified closure needs the item's own command and a zero exit.
- Pass/fail: PASS if both invalid attempts are refused without a state row and the declared command is accepted with exit 0. FAIL if either invalid attempt writes a row or the declared command is refused.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Try to record a verified result without a verification command, then with a command the item does not declare, and show that only the declared command with exit 0 is accepted.`

### Commands

```bash
DLM=/tmp/dlm-004
rm -rf "$DLM"
mkdir -p "$DLM/packet"

cat > "$DLM/packet/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report the open items. |
EOF

cat > "$DLM/packet/loop.md" <<'EOF'
---
title: "Loop: inspect one input"
description: "One read-only item with a declared verify."
trigger_phrases:
  - "inspect one input"
importance_tier: "normal"
contextType: "general"
---

| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | the input passes the check | node check.cjs |
EOF

cat > "$DLM/check.cjs" <<'EOF'
process.exit(0);
EOF

node "$DLM/check.cjs"
echo "check exit=$?"

echo "--- no verification evidence"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet "$DLM/packet" --item inspect --status verified
echo "no-evidence exit=$?"
test ! -e "$DLM/packet/loop-state.jsonl" && echo "state=absent"

echo "--- undeclared command"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet "$DLM/packet" --item inspect --status verified --verify-cmd 'true' --exit 0
echo "undeclared exit=$?"
test ! -e "$DLM/packet/loop-state.jsonl" && echo "state=absent"

echo "--- declared command"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet "$DLM/packet" --item inspect --status verified --verify-cmd 'node check.cjs' --exit 0
echo "declared exit=$?"
wc -l < "$DLM/packet/loop-state.jsonl"
```

### Expected

- The check script exits 0, then `check exit=0`.
- The no-evidence attempt prints `"ok":false` with the error `verified status requires --verify-cmd and --exit 0`, exits 1 and prints `state=absent`.
- The undeclared-command attempt prints `"ok":false` with the error `verified record --verify-cmd must be the item's declared verify or its repaired verify`, exits 1 and prints `state=absent`.
- The declared-command attempt prints a row with `"status":"verified"`, `"verify":{"cmd":"node check.cjs","exit":0}`, exits 0 and the state log has one line.

### Evidence

Capture the full command transcript, each JSON line and `exit=` line, the two `state=absent` lines and the final line count. The packet under `/tmp/dlm-004` holds the state row.

### Pass / Fail

- **Pass**: Both invalid attempts exit 1 with the named errors and write no state row. The declared command exits 0 and writes exactly one verified row.
- **Fail**: An invalid attempt writes a row, an invalid attempt exits 0, the declared command is refused, or the accepted row omits the command or exit.

### Failure Triage

1. If an invalid attempt writes a row, inspect the `status` value and the `--verify-cmd`/`--exit` flags in the command.
2. If the declared command is refused, confirm the item's verify cell reads exactly `node check.cjs` and that the argument is single-quoted.
3. If the state log is missing after the accepted record, confirm the packet path resolves and that `loop-state.jsonl` is not a symlink or directory.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page, review protocol and orchestration guide |
| [loop-mode.md](../../../feature-catalog/loop-mode/loop-mode.md) | Hub feature-catalog entry for the loop mode |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Runner that implements the verified-record guard |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Record rules and state fields |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated verified-guard coverage |

---

## 5. SOURCE METADATA

- Group: Dispatch and Recording
- Playbook ID: DLM-004
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `dispatch-and-recording/record-verified-guard.md`
- Scenario style: single prompt
