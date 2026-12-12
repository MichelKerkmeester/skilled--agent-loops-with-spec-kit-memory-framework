---
title: "DLM-003 -- Next returns at most one mutating item"
description: "This scenario validates the runner's ready-work selection for two mutating items and for two read-only items."
version: 1.0.0.0
---

# DLM-003 -- Next returns at most one mutating item

This document captures the realistic operator contract, current behavior, execution flow, source anchors and metadata for `DLM-003`.

---

## 1. OVERVIEW

This scenario validates `loop.cjs next` for `DLM-003`. It focuses on the single-writer rule and the read-only batch rule.

### Why This Matters

Two writers in one worktree can overwrite each other. The runner returns only the first ready writer so the orchestrator can finish and record it before another writer starts, while read-only items may still be dispatched together.

Scenario style: single prompt. The verdict is a direct reading of the `ready` array.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `DLM-003` and confirm the expected signals without contradictory evidence.

- Objective: Confirm that `next` returns one ready mutating item in table order and returns every ready read-only item together.
- Real user request: Check how many items the runner offers when two writers are ready and when two readers are ready.
- Prompt: `Ask the runner for the next work in a packet with two ready writers and in one with two ready readers, and report how many items come back each time.`
- Expected execution process: Build one list packet with two ready writers and one list packet with two ready readers, then run `next` on each.
- Expected signals: The two-writer packet returns a one-item `ready` array whose id is the first declared writer. The two-reader packet returns a two-item `ready` array with both ids.
- Desired user-visible outcome: The operator can state the single-writer rule and the read-only batch rule from the printed arrays.
- Pass/fail: PASS if the two-writer packet returns only `write-first` and the two-reader packet returns both `read-first` and `read-second`. FAIL if both writers appear, the wrong writer appears, or a ready reader is omitted.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Ask the runner for the next work in a packet with two ready writers and in one with two ready readers, and report how many items come back each time.`

### Commands

```bash
DLM=/tmp/dlm-003
rm -rf "$DLM"
mkdir -p "$DLM/writers" "$DLM/readers"

cat > "$DLM/writers/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report the open items. |
EOF

cat > "$DLM/writers/loop.md" <<'EOF'
---
title: "Loop: two ready writers"
description: "Two mutating items with no dependency."
trigger_phrases:
  - "two ready writers"
importance_tier: "normal"
contextType: "general"
---

| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| write-first | | local agent | yes | the first change has a diff | git diff --check |
| write-second | | local agent | yes | the second change has a diff | git diff --check |
EOF

cat > "$DLM/readers/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report the open items. |
EOF

cat > "$DLM/readers/loop.md" <<'EOF'
---
title: "Loop: two ready readers"
description: "Two read-only items with no dependency."
trigger_phrases:
  - "two ready readers"
importance_tier: "normal"
contextType: "general"
---

| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| read-first | | local agent | no | the first summary is present | test -s first-summary.md |
| read-second | | local agent | no | the second summary is present | test -s second-summary.md |
EOF

echo "--- writers"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs next --packet "$DLM/writers"
echo "writers exit=$?"
echo "--- readers"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs next --packet "$DLM/readers"
echo "readers exit=$?"
```

### Expected

- The writers call prints one JSON line with `"stop":"continue"`, `"round":1` and a `ready` array of length 1 whose only id is `write-first`.
- The readers call prints one JSON line with `"stop":"continue"` and a `ready` array of length 2 whose ids are `read-first` and `read-second` in table order.
- Both calls exit 0.

### Evidence

Capture the full command transcript, the two JSON lines and the two `exit=` lines. The fixture packets under `/tmp/dlm-003` are the inputs.

### Pass / Fail

- **Pass**: The writers packet returns only `write-first`, the readers packet returns both read-only ids and both calls exit 0.
- **Fail**: Both writers are returned, the returned writer is not the first declared one, a ready reader is missing, or an exit status differs.

### Failure Triage

1. If both writers appear, confirm both rows carry `mutates` set to `yes` and check the runner version at `scripts/loop.cjs`.
2. If the wrong writer appears, confirm `write-first` is the first data row in the table.
3. If a reader is missing, run `check` on the packet and confirm the table and goal row are valid before retrying `next`.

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
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Runner that implements `next` and ready-item selection |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Ready-item and single-writer rules |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated single-writer and read-only batch coverage |

---

## 5. SOURCE METADATA

- Group: Dispatch and Recording
- Playbook ID: DLM-003
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `dispatch-and-recording/next-single-writer.md`
- Scenario style: single prompt
