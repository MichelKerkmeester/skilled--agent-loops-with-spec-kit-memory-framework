---
id: LM-004
category: loop_mode
stage: runtime
title: "LM-004: Rotation Stop Status"
description: "Verify status reports done and no_progress for completed rotations with different finding results."
expected_intent: loop
expected_workflow_mode: loop
expected_leaf_resources: []
version: "1.0.0.0"
---

# LM-004: Rotation Stop Status

## 1. OVERVIEW

This scenario verifies that a completed rotation stops as done with no open findings and as no_progress when findings remain and none were fixed.

---

## 2. SCENARIO CONTRACT

**Realistic user request**: A maintainer wants status to distinguish a clean rotation from one that leaves findings without a fix.

**Exact prompt**:
```
In a rotation loop, complete one rotation with no open findings, then complete another with remaining findings and no fixes. Report both stop values.
```

**Expected behavior**:
- A completed rotation with no P0 or P1 findings reports `"stop":"done"`.
- A completed rotation with an open finding and no fixes reports `"stop":"no_progress"`.
- Both status commands exit 0.

---

## 3. TEST EXECUTION

### Preconditions

1. Run the command sequence from the repository root.
2. Git and Node.js are available.
3. Each fixture uses one repeat area and two repeated items.

### Exact Command Sequence

```bash
set -eu
REPO_ROOT="$(git rev-parse --show-toplevel)"
TEMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TEMP_ROOT"' EXIT
git init -q "$TEMP_ROOT"
DONE="$TEMP_ROOT/done"
NO_PROGRESS="$TEMP_ROOT/no-progress"
mkdir -p "$DONE" "$NO_PROGRESS"
cat > "$DONE/goal.md" <<'EOF'
# Goal

## Decisions

| Decision | Choice |
|---|---|
| Loop: rotation. Cap: at most 1 rotation. No-progress exit: stop after one full rotation with no fix and report open findings as follow-ups. | bounded workflow |
EOF
cat > "$DONE/loop.md" <<'EOF'
| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | findings are recorded | node inspect.cjs |
| repair | inspect | local agent | yes | each selected fix has a diff | test -s fix.diff |
repeat: inspect, repair over source files
EOF
cat > "$NO_PROGRESS/goal.md" <<'EOF'
# Goal

## Decisions

| Decision | Choice |
|---|---|
| Loop: rotation. Cap: at most 1 rotation. No-progress exit: stop after one full rotation with no fix and report open findings as follow-ups. | bounded workflow |
EOF
cat > "$NO_PROGRESS/loop.md" <<'EOF'
| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | findings are recorded | node inspect.cjs |
| repair | inspect | local agent | yes | each selected fix has a diff | test -s fix.diff |
repeat: inspect, repair over source files
EOF
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$DONE" --item inspect --status verified --area "source files" --verify-cmd "node inspect.cjs" --exit 0 --p0 0 --p1 0 --fixed 0
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$DONE" --item repair --status verified --area "source files" --verify-cmd "test -s fix.diff" --exit 0 --p0 0 --p1 0 --fixed 0
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" status --packet "$DONE"
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$NO_PROGRESS" --item inspect --status verified --area "source files" --verify-cmd "node inspect.cjs" --exit 0 --p0 0 --p1 0 --fixed 0
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$NO_PROGRESS" --item repair --status verified --area "source files" --verify-cmd "test -s fix.diff" --exit 0 --p0 0 --p1 1 --fixed 0
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" status --packet "$NO_PROGRESS"
```

### Expected Signals

| Step | Signal |
|---|---|
| 1 | The first status result has `"stop":"done"`. |
| 2 | The second status result has `"stop":"no_progress"`. |
| 3 | Both status commands exit 0. |

### Evidence

- The four verified-record JSON results and both status JSON results.

### Pass/Fail Criteria

- **PASS** iff the first status is done and the second is no_progress.
- **FAIL** iff either completed rotation reports a different stop value or a status command exits nonzero.

### Failure Triage

1. Confirm both repeated items have verified records for the declared area.
2. Confirm the done fixture records zero P0 and P1 findings.
3. Confirm the no-progress fixture records at least one open finding and zero fixed items.
4. Inspect the runner's stop-condition order if either stop value differs.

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
