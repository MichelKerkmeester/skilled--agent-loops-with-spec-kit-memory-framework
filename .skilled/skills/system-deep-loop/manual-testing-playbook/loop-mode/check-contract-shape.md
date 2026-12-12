---
id: LM-001
category: loop_mode
stage: runtime
title: "LM-001: Check Contract Shape"
description: "Verify loop.cjs accepts a valid rotation contract and refuses a list contract with a repeat line."
expected_intent: loop
expected_workflow_mode: loop
expected_leaf_resources: []
version: "1.0.0.0"
---

# LM-001: Check Contract Shape

## 1. OVERVIEW

This scenario verifies that the loop runner accepts a valid rotation contract and refuses a list contract with a repeat line.

---

## 2. SCENARIO CONTRACT

**Realistic user request**: A maintainer wants to confirm that rotation contracts pass and a list contract with a repeat line is refused.

**Exact prompt**:
```
Check that a rotation loop is accepted and a list loop with a repeat line is refused.
```

**Expected behavior**:
- The valid rotation contract prints `"ok":true` and exits 0.
- The list contract prints `"ok":false`, reports `list shape does not allow a repeat line` and exits 1.

---

## 3. TEST EXECUTION

### Preconditions

1. Run the command sequence from the repository root.
2. Git and Node.js are available.
3. The loop runner is present at `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs`.

### Exact Command Sequence

```bash
set -eu
REPO_ROOT="$(git rev-parse --show-toplevel)"
TEMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TEMP_ROOT"' EXIT
git init -q "$TEMP_ROOT"
VALID="$TEMP_ROOT/rotation"
INVALID="$TEMP_ROOT/list-with-repeat"
mkdir -p "$VALID" "$INVALID"
cat > "$VALID/goal.md" <<'EOF'
# Goal

## Decisions

| Decision | Choice |
|---|---|
| Loop: rotation. Cap: at most 3 rotations. No-progress exit: stop after one full rotation with no fix and report open findings as follow-ups. | bounded workflow |
EOF
cat > "$VALID/loop.md" <<'EOF'
| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | findings are recorded | node inspect.cjs |
| repair | inspect | local agent | yes | each selected fix has a diff | test -s fix.diff |
repeat: inspect, repair over source files
EOF
cat > "$INVALID/goal.md" <<'EOF'
# Goal

## Decisions

| Decision | Choice |
|---|---|
| Loop: list. Cap: at most 3 passes. No-progress exit: stop after one pass without progress and report open work. | bounded workflow |
EOF
cat > "$INVALID/loop.md" <<'EOF'
| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | findings are recorded | node inspect.cjs |
| repair | | local agent | yes | each selected fix has a diff | test -s fix.diff |
repeat: inspect, repair over source files
EOF
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" check --packet "$VALID"
valid_status=$?
printf 'valid_exit=%s\n' "$valid_status"
test "$valid_status" -eq 0
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" check --packet "$INVALID"
invalid_status=$?
set -e
printf 'invalid_exit=%s\n' "$invalid_status"
test "$invalid_status" -eq 1
```

### Expected Signals

| Step | Signal |
|---|---|
| 1 | The valid rotation result has `"ok":true` and `"shape":"rotation"`. |
| 2 | The valid check exits 0. |
| 3 | The list result names `list shape does not allow a repeat line`. |
| 4 | The invalid check exits 1. |

### Evidence

- The two JSON results and the printed exit statuses from the exact command sequence.

### Pass/Fail Criteria

- **PASS** iff the rotation check exits 0 and the list check exits 1 with the expected repeat-line error.
- **FAIL** iff either exit status or result differs from the expected signal.

### Failure Triage

1. If rotation is refused, compare its `Loop:` row and `repeat:` line with the loop contract.
2. If the list contract passes, inspect the runner's shape validation for list repeat lines.
3. If an exit status differs, read the JSON error and check that the fixture files were written as shown.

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
