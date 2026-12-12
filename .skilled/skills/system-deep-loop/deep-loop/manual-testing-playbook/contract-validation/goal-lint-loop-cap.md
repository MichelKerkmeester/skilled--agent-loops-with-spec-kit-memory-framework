---
title: "DLM-002 -- Goal lint refuses an uncapped Loop row"
description: "This scenario validates the goal criteria lint for a Loop row with no cap and the same row after a readable cap is added."
version: 1.0.0.0
---

# DLM-002 -- Goal lint refuses an uncapped Loop row

This document captures the realistic operator contract, current behavior, execution flow, source anchors and metadata for `DLM-002`.

---

## 1. OVERVIEW

This scenario validates the goal criteria lint for `DLM-002`. It focuses on the cap check the lint applies to a goal's `Loop:` row.

### Why This Matters

An uncapped loop hands the next session a plan with no end. The goal lint is the gate that stops such a row before the runner is asked to execute it.

Scenario style: single prompt. The verdict is the lint's exit status and its `loop_cap` line.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `DLM-002` and confirm the expected signals without contradictory evidence.

- Objective: Confirm that the goal lint reports a missing round cap for an uncapped `Loop:` row and accepts the row once a readable cap is added.
- Real user request: Check that the goal lint stops a Loop row without a cap and clears the same row when a cap is present.
- Prompt: `Lint one goal whose Loop row has no cap and one that has a cap, and report the cap finding the first one raises.`
- Expected execution process: Build two goal files with the same Decisions row, omit the cap from the first, add `Cap: 3 rounds` to the second and run the lint on each packet.
- Expected signals: The uncapped packet exits 1 and prints a `loop_cap` line with `missing round cap`. The capped packet exits 0 and prints no `loop_cap` line.
- Desired user-visible outcome: The operator can state that the cap is mandatory and quote the finding the lint prints.
- Pass/fail: PASS if the uncapped goal exits 1 with `missing round cap` and the capped goal exits 0 with no `loop_cap` line. FAIL if the uncapped goal passes, the capped goal fails, or the finding does not name the cap.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Lint one goal whose Loop row has no cap and one that has a cap, and report the cap finding the first one raises.`

### Commands

```bash
DLM=/tmp/dlm-002
rm -rf "$DLM"
mkdir -p "$DLM/uncapped" "$DLM/capped"

cat > "$DLM/uncapped/goal.md" <<'EOF'
---
title: "Uncapped probe"
description: "A goal whose Loop row has no cap."
trigger_phrases:
  - "uncapped probe"
importance_tier: "normal"
contextType: "general"
---

# Uncapped Probe

## Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. No-progress exit: stop and report the open items. |

## Completion Criteria

- [ ] The probe records its result.
EOF

cat > "$DLM/capped/goal.md" <<'EOF'
---
title: "Capped probe"
description: "A goal whose Loop row has a readable cap."
trigger_phrases:
  - "capped probe"
importance_tier: "normal"
contextType: "general"
---

# Capped Probe

## Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report the open items. |

## Completion Criteria

- [ ] The probe records its result.
EOF

echo "--- uncapped"
node .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs "$DLM/uncapped"
echo "uncapped exit=$?"
echo "--- capped"
node .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs "$DLM/capped"
echo "capped exit=$?"
```

### Expected

- The uncapped packet prints a report line of the form `loop_cap <path>:<line>: missing round cap` and then `uncapped exit=1`.
- The capped packet prints its summary lines with `loop_cap_violations=0`, prints no `loop_cap` line and then `capped exit=0`.

### Evidence

Capture the full command transcript, both lint reports and the two `exit=` lines. The goal files under `/tmp/dlm-002` are the lint inputs.

### Pass / Fail

- **Pass**: The uncapped goal exits 1 and names `missing round cap`. The capped goal exits 0 and prints no `loop_cap` line.
- **Fail**: The uncapped goal exits 0, the capped goal exits 1, or the finding does not name the missing cap.

### Failure Triage

1. If the uncapped goal is not flagged, confirm the row contains `Loop: list` inside a `## Decisions` section and that the section is inside the goal's durable slice.
2. If the capped goal is still flagged, confirm the cap reads `Cap: 3 rounds` on the same row and that no unreadable round count appears before it.
3. If the lint reports a read error, confirm `goal.md` exists under the packet path and that its frontmatter has a closing fence.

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
| `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` | Goal lint that reads the loop cap and exit |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop-patterns.cjs` | Shared cap and exit grammar used by the runner and the lint |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop-patterns.test.cjs` | Automated cap grammar coverage |

---

## 5. SOURCE METADATA

- Group: Contract Validation
- Playbook ID: DLM-002
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `contract-validation/goal-lint-loop-cap.md`
- Scenario style: single prompt
