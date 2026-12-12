---
title: "DLM-001 -- Contract shape acceptance and refusal"
description: "This scenario validates the loop contract checker for list, rotation and graph shapes and its refusal of a repeat line on a list shape."
version: 1.0.0.0
---

# DLM-001 -- Contract shape acceptance and refusal

This document captures the realistic operator contract, current behavior, execution flow, source anchors and metadata for `DLM-001`.

---

## 1. OVERVIEW

This scenario validates `loop.cjs check` for `DLM-001`. It focuses on one valid packet per shape and one invalid list packet.

### Why This Matters

The runner refuses work before dispatch when the goal row or loop table breaks the contract. A checker that accepted a list packet carrying a rotation repeat line would let the wrong shape run.

Scenario style: single prompt. The verdict is a direct reading of the printed JSON and the exit status.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `DLM-001` and confirm the expected signals without contradictory evidence.

- Objective: Confirm that `check` accepts one list, one rotation and one graph packet and refuses a list packet with a repeat line.
- Real user request: Prove the loop runner accepts each supported shape and rejects a rotation-only repeat line on a list.
- Prompt: `Check one list, one rotation and one graph packet with the loop runner, then show that a list packet carrying a repeat line is refused.`
- Expected execution process: Build four packets under one temporary folder, run `check` on each and read the printed JSON line and the exit status.
- Expected signals: The three valid packets print `"ok":true` and exit 0 with shapes `list`, `rotation` and `graph`. The invalid packet prints `"ok":false`, exits 1 and names the repeat-line refusal.
- Desired user-visible outcome: The operator can state which shapes pass and why the fourth packet is refused.
- Pass/fail: PASS if all three valid packets pass and the invalid packet is refused with the repeat-line error. FAIL if any valid packet is refused, the invalid packet passes, or a reported shape or exit status disagrees.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Check one list, one rotation and one graph packet with the loop runner, then show that a list packet carrying a repeat line is refused.`

### Commands

```bash
DLM=/tmp/dlm-001
rm -rf "$DLM"
mkdir -p "$DLM/list" "$DLM/rotation" "$DLM/graph" "$DLM/bad-list"

cat > "$DLM/list/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report the open items. |
EOF

cat > "$DLM/list/loop.md" <<'EOF'
---
title: "Loop: inspect and review"
description: "Two ordered read-only items."
trigger_phrases:
  - "inspect and review"
importance_tier: "normal"
contextType: "general"
---

| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect-input | | local agent | no | input summary is present | test -s summary.md |
| review-output | inspect-input | local agent | no | each claim has a source | node check-output.cjs |
EOF

cat > "$DLM/rotation/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: rotation. Cap: 2 rotations. No-progress exit: stop after one full rotation with no fix and report the open findings. |
EOF

cat > "$DLM/rotation/loop.md" <<'EOF'
---
title: "Loop: inspect and repair each area"
description: "Rotation over two areas."
trigger_phrases:
  - "inspect and repair"
importance_tier: "normal"
contextType: "general"
---

| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | each area has a recorded finding | node inspect.cjs |
| repair | inspect | local agent | yes | the area has no P0 or P1 finding | node inspect.cjs --fail-on p0,p1 |

repeat: inspect, repair over source files, test files
EOF

cat > "$DLM/graph/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: graph. Cap: 12 generations. No-progress exit: stop and report the open items. |
EOF

cat > "$DLM/graph/loop.md" <<'EOF'
---
title: "Loop: define, implement and review"
description: "Three dependent items."
trigger_phrases:
  - "define implement review"
importance_tier: "normal"
contextType: "general"
---

| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| define-contract | | local agent | no | contract fields are listed | node check-contract.cjs |
| implement-check | define-contract | local agent | yes | the checker emits a result | node --test |
| review-result | define-contract, implement-check | local agent | no | the result matches the contract | node review-result.cjs |
EOF

cp "$DLM/list/goal.md" "$DLM/bad-list/goal.md"
cat > "$DLM/bad-list/loop.md" <<'EOF'
---
title: "Loop: list with a stray repeat line"
description: "Invalid list packet."
trigger_phrases:
  - "invalid list packet"
importance_tier: "normal"
contextType: "general"
---

| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | a finding is recorded | node inspect.cjs |

repeat: inspect over source files
EOF

echo "--- list"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet "$DLM/list"
echo "list exit=$?"
echo "--- rotation"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet "$DLM/rotation"
echo "rotation exit=$?"
echo "--- graph"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet "$DLM/graph"
echo "graph exit=$?"
echo "--- bad list"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet "$DLM/bad-list"
echo "bad-list exit=$?"
```

### Expected

- The list packet prints one JSON line with `"ok":true`, `"shape":"list"` and `"cap":3`, then `list exit=0`.
- The rotation packet prints `"ok":true`, `"shape":"rotation"` and a `repeat` object naming `inspect`, `repair` and the two areas, then `rotation exit=0`.
- The graph packet prints `"ok":true`, `"shape":"graph"` and `"cap":12`, then `graph exit=0`.
- The bad list packet prints `"ok":false` with an error containing `list shape does not allow a repeat line`, then `bad-list exit=1`.

### Evidence

Capture the full command transcript, the four printed JSON lines and the four `exit=` lines. The fixture files under `/tmp/dlm-001` are the contract inputs and can be cited by path.

### Pass / Fail

- **Pass**: All three valid packets print `"ok":true` with the named shape and exit 0. The invalid packet prints `"ok":false`, exits 1 and names the repeat-line refusal.
- **Fail**: A valid packet is refused, the invalid packet prints `"ok":true`, a shape or cap differs, or an exit status disagrees with the expected value.

### Failure Triage

1. If a valid packet is refused, read its `errors` array and compare the goal row and table against `references/loop-contract.md`.
2. If the bad list packet passes, inspect `loop.md` for a line that starts with `repeat` and confirm the goal row declares `Loop: list`.
3. If a shape or cap differs, inspect the goal row for the `Loop:` shape word and for the first readable cap phrase.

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
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Runner that implements `check` |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Goal row, table and shape rules |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated shape acceptance and refusal coverage |

---

## 5. SOURCE METADATA

- Group: Contract Validation
- Playbook ID: DLM-001
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `contract-validation/check-contract-shapes.md`
- Scenario style: single prompt
