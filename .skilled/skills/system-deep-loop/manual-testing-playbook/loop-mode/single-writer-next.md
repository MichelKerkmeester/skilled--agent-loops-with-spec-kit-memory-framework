---
id: LM-002
category: loop_mode
stage: runtime
title: "LM-002: Single-Writer Next"
description: "Verify next returns only the first mutating item when two writers are ready."
expected_intent: loop
expected_workflow_mode: loop
expected_leaf_resources: []
version: "1.0.0.0"
---

# LM-002: Single-Writer Next

## 1. OVERVIEW

This scenario verifies that the loop runner returns one ready mutating item when two writers have no dependencies.

---

## 2. SCENARIO CONTRACT

**Realistic user request**: An operator wants ready work selected in table order while only one writer can change the worktree.

**Exact prompt**:
```
In loop mode, show the next ready item when two independent loop items both mutate the worktree.
```

**Expected behavior**:
- The `next` command exits 0.
- Its `ready` array contains only `write-first`, the first mutating item in table order.

---

## 3. TEST EXECUTION

### Preconditions

1. Run the command sequence from the repository root.
2. Git and Node.js are available.
3. Both loop items are mutating and have no dependency edges.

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
| write-first | | local agent | yes | first diff is present | test -s fix.diff |
| write-second | | local agent | yes | second diff is present | test -s fix.diff |
EOF
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" next --packet "$TEMP_ROOT"
```

### Expected Signals

| Step | Signal |
|---|---|
| 1 | The command exits 0 and reports `"stop":"continue"`. |
| 2 | The `ready` array has one entry with `"id":"write-first"` and `"mutates":true`. |
| 3 | `write-second` is absent from `ready`. |

### Evidence

- The JSON result printed by `next`.

### Pass/Fail Criteria

- **PASS** iff the JSON result contains only `write-first` in `ready`.
- **FAIL** iff the command returns both writers, the second writer or no ready item.

### Failure Triage

1. Confirm both table rows have `mutates` set to `yes`.
2. Confirm table order places `write-first` before `write-second`.
3. Inspect the runner's ready-item filtering if both writers are returned.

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
