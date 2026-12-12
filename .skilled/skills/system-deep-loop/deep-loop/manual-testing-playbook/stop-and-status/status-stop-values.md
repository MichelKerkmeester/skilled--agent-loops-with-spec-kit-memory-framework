---
title: "DLM-006 -- Status reports each stop value"
description: "This scenario validates the runner's status output for the done, blocked, no_progress and capped stop values."
version: 1.0.0.0
---

# DLM-006 -- Status reports each stop value

This document captures the realistic operator contract, current behavior, execution flow, source anchors and metadata for `DLM-006`.

---

## 1. OVERVIEW

This scenario validates `loop.cjs status` for `DLM-006`. It focuses on the four terminal stop values and the state each one describes.

### Why This Matters

The orchestrator reports the stop value the runner prints, never a derived one. An operator who cannot reproduce each stop from a small packet cannot tell an honest close from a loop that stopped early.

Scenario style: single prompt. The verdict is a direct reading of four status JSON lines.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `DLM-006` and confirm the expected signals without contradictory evidence.

- Objective: Confirm that `status` reports `done`, `blocked`, `no_progress` and `capped` from the state each condition describes.
- Real user request: Walk the runner through the four ways a loop stops and report each printed stop and reason.
- Prompt: `Walk four small packets through the runner until status reports done, blocked, no_progress and capped, and report each stop with its reason.`
- Expected execution process: Build one list packet for `blocked`, one for `done` and two rotation packets for `no_progress` and `capped`, record real rows through `record`, then run `status` on each.
- Expected signals: The four calls print `"stop":"blocked"`, `"stop":"done"`, `"stop":"no_progress"` and `"stop":"capped"` with the matching reasons. The blocked packet returns no ready work from `next`, and the capped packet reports its completed-round findings.
- Desired user-visible outcome: The operator can name each stop value, the state that produced it and the reason the runner printed.
- Pass/fail: PASS if all four status calls print the named stop and reason and the blocked `next` returns an empty `ready` array. FAIL if a stop or reason differs, a status call exits nonzero, or the blocked packet still offers work.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Walk four small packets through the runner until status reports done, blocked, no_progress and capped, and report each stop with its reason.`

### Commands

```bash
DLM=/tmp/dlm-006
rm -rf "$DLM"
mkdir -p "$DLM/blocked" "$DLM/done" "$DLM/no-progress" "$DLM/capped"

cat > "$DLM/blocked/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report the open items. |
EOF

cat > "$DLM/blocked/loop.md" <<'EOF'
---
title: "Loop: inspect one input"
description: "One read-only item."
trigger_phrases:
  - "inspect one input"
importance_tier: "normal"
contextType: "general"
---

| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | the input passes the check | node inspect.cjs |
EOF

cp "$DLM/blocked/goal.md" "$DLM/done/goal.md"
cp "$DLM/blocked/loop.md" "$DLM/done/loop.md"

cat > "$DLM/no-progress/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop after one full rotation with no fix and report the open findings. |
EOF

cat > "$DLM/no-progress/loop.md" <<'EOF'
---
title: "Loop: review each area"
description: "Rotation over two areas."
trigger_phrases:
  - "review each area"
importance_tier: "normal"
contextType: "general"
---

| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | each area has a recorded finding | node inspect.cjs |

repeat: inspect over source files, test files
EOF

cat > "$DLM/capped/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: rotation. Cap: 1 rotation. No-progress exit: stop after one full rotation with no fix and report the open findings. |
EOF

cp "$DLM/no-progress/loop.md" "$DLM/capped/loop.md"

echo "--- blocked"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet "$DLM/blocked" --item inspect --status failed
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet "$DLM/blocked"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs next --packet "$DLM/blocked"

echo "--- done"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet "$DLM/done" --item inspect --status verified --verify-cmd 'node inspect.cjs' --exit 0
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet "$DLM/done"

echo "--- no_progress"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet "$DLM/no-progress" --item inspect --status verified --area "source files" --verify-cmd 'node inspect.cjs' --exit 0 --p0 1 --p1 0 --fixed 0
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet "$DLM/no-progress" --item inspect --status verified --area "test files" --verify-cmd 'node inspect.cjs' --exit 0 --p0 0 --p1 1 --fixed 0
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet "$DLM/no-progress"

echo "--- capped"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet "$DLM/capped" --item inspect --status verified --area "source files" --verify-cmd 'node inspect.cjs' --exit 0 --p0 1 --p1 0 --fixed 1
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet "$DLM/capped" --item inspect --status verified --area "test files" --verify-cmd 'node inspect.cjs' --exit 0 --p0 0 --p1 1 --fixed 0
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet "$DLM/capped"
```

### Expected

- The blocked status prints `"stop":"blocked"` with the reason `latest row for inspect is failed`, and the following `next` prints `"ready":[]` with `"stop":"blocked"`.
- The done status prints `"stop":"done"` with the reason `every item is verified`.
- The no-progress status prints `"stop":"no_progress"` with the reason `the last completed round left findings and fixed none` and `findings` at `{"p0":1,"p1":1,"fixed":0}`.
- The capped status prints `"stop":"capped"` with the reason `the completed round count reached the cap`, `"round":2` and `findings` at `{"p0":1,"p1":1,"fixed":1}`.
- Every status and record call exits 0.

### Evidence

Capture the full command transcript, the four status JSON lines, the blocked `next` line and each command's exit status. The state rows under `/tmp/dlm-006` are the inputs status reads.

### Pass / Fail

- **Pass**: All four status calls print the named stop and reason, the blocked `next` returns no ready work and every command exits 0.
- **Fail**: A stop or reason differs, a status call exits nonzero, or the blocked packet still offers ready work.

### Failure Triage

1. If a stop value differs, run `status` again and read the latest state row for the item and area that decides the stop.
2. If `no_progress` is not reported, confirm the completed rotation has at least one P0 or P1 finding and `fixed` is 0.
3. If `capped` is not reported, confirm the cap is 1 rotation and both repeat areas have a completed round.
4. If `blocked` still offers work, inspect the latest row for the failed item and confirm its status is `failed`.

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
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Runner that implements `record`, `next` and `status` |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Stop order and finding-count rules |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated stop-value coverage |

---

## 5. SOURCE METADATA

- Group: Stop and Status
- Playbook ID: DLM-006
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `stop-and-status/status-stop-values.md`
- Scenario style: single prompt
