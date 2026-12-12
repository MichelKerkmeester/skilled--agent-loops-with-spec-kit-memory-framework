---
id: LM-003
category: loop_mode
stage: runtime
title: "LM-003: Verified Record Guard"
description: "Verify record refuses verified status without --verify-cmd and --exit 0 while preserving loop-state.jsonl."
expected_intent: loop
expected_workflow_mode: loop
expected_leaf_resources: []
version: "1.0.0.0"
---

# LM-003: Verified Record Guard

## 1. OVERVIEW

This scenario verifies that a verified record needs both verification fields and that a refusal leaves the state log unchanged.

---

## 2. SCENARIO CONTRACT

**Realistic user request**: An operator wants to make sure a loop cannot record verified work without proof from a successful command.

**Exact prompt**:
```
In a bounded loop, try to record a loop item as verified without a verification command and zero exit status, then confirm the state file is unchanged.
```

**Expected behavior**:
- A failed seed record creates a state file for comparison.
- Each verified record attempt missing either required verification field exits 1.
- The runner reports `verified status requires --verify-cmd and --exit 0`.
- The state file remains byte-identical after every refusal.

---

## 3. TEST EXECUTION

### Preconditions

1. Run the command sequence from the repository root.
2. Git and Node.js are available.
3. The fixture item is a non-repeat item so no area is required.

### Exact Command Sequence

```bash
set -eu
REPO_ROOT="$(git rev-parse --show-toplevel)"
TEMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TEMP_ROOT"' EXIT
git init -q "$TEMP_ROOT"
cat > "$TEMP_ROOT/goal.md" <<'EOF'
# Goal

## Decisions

| Decision | Choice |
|---|---|
| Loop: list. Cap: at most 1 round. No-progress exit: stop after one pass without progress and report open work. | bounded workflow |
EOF
cat > "$TEMP_ROOT/loop.md" <<'EOF'
| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | findings are recorded | node inspect.cjs |
EOF
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status failed
cp "$TEMP_ROOT/loop-state.jsonl" "$TEMP_ROOT/state-before.jsonl"
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status verified
missing_both_status=$?
set -e
printf 'missing_both_exit=%s\n' "$missing_both_status"
test "$missing_both_status" -eq 1
cmp "$TEMP_ROOT/state-before.jsonl" "$TEMP_ROOT/loop-state.jsonl"
printf 'state_unchanged_after_missing_both=yes\n'
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status verified --exit 0
missing_command_status=$?
set -e
printf 'missing_command_exit=%s\n' "$missing_command_status"
test "$missing_command_status" -eq 1
cmp "$TEMP_ROOT/state-before.jsonl" "$TEMP_ROOT/loop-state.jsonl"
printf 'state_unchanged_after_missing_command=yes\n'
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status verified --verify-cmd true
missing_exit_status=$?
set -e
printf 'missing_exit_status=%s\n' "$missing_exit_status"
test "$missing_exit_status" -eq 1
cmp "$TEMP_ROOT/state-before.jsonl" "$TEMP_ROOT/loop-state.jsonl"
printf 'state_unchanged_after_missing_exit=yes\n'
```

### Expected Signals

| Step | Signal |
|---|---|
| 1 | The failed seed record exits 0 and creates `loop-state.jsonl`. |
| 2 | Each verified attempt exits 1 with the verification requirement error. |
| 3 | Each `cmp` succeeds and the matching state-unchanged line prints. |

### Evidence

- The four runner JSON results, three exit statuses and three successful state-file comparisons.

### Pass/Fail Criteria

- **PASS** iff every verified attempt is refused with exit 1 and the state file remains byte-identical after each attempt.
- **FAIL** iff a verified record is appended, a refusal has another exit status or a `cmp` fails.

### Failure Triage

1. If a verified attempt succeeds, inspect the runner's verification option checks.
2. If a state comparison fails, compare the state file before and after the refused record.
3. If the seed record fails, confirm that the goal row and loop table are valid.

---

## 4. SOURCE FILES

- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs`
- [manual-testing-playbook.md](../manual-testing-playbook.md) - package-level operator guidance.
- [loop-mode.md](../../feature-catalog/loop-mode/loop-mode.md) - catalog entry for the contract and runner.

---

## 5. SOURCE METADATA

- **Critical path**: Yes
- **Destructive**: No
- **Sandbox**: A temporary directory created by `mktemp -d`.
- **Concurrent-safe**: Yes
- **Last validated**: See captured run evidence.
