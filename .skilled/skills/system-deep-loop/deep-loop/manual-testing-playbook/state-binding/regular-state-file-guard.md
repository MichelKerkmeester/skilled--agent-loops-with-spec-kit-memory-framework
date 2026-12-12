---
title: "DLM-008 -- State log must be a regular file"
description: "This scenario validates the regular-file guard for a symlinked loop-state.jsonl and a directory at the same path."
version: 1.0.0.0
---

# DLM-008 -- State log must be a regular file

This document captures the realistic operator contract, current behavior, execution flow, source anchors and metadata for `DLM-008`.

---

## 1. OVERVIEW

This scenario validates the state-file type guard for `DLM-008`. It focuses on a symlink and a directory placed at `loop-state.jsonl`.

### Why This Matters

A symlink can redirect the append outside the packet, and a dangling link could be created as its target on the first write. A directory at the same path would block or crash the read. The runner accepts only a regular file.

Scenario style: single prompt. The verdict is the refusal message and the untouched symlink target.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `DLM-008` and confirm the expected signals without contradictory evidence.

- Objective: Confirm that a symlinked state log and a directory at the state path are both refused and that the symlink target is not changed.
- Real user request: Try pointing the state log at another file and at a directory, then report how the runner protects the packet.
- Prompt: `Point the state log at a symlink and then at a directory, and report how the runner refuses each one.`
- Expected execution process: Build two list packets, replace one state path with a symlink to a target outside the packet and the other with a directory, then run `status` on each.
- Expected signals: The symlink packet exits 1 with `loop-state.jsonl must be a regular file, not a symlink` and the target bytes are unchanged. The directory packet exits 1 with `loop-state.jsonl must be a regular file`.
- Desired user-visible outcome: The operator can state that only a regular file is accepted and that a symlink target is never touched.
- Pass/fail: PASS if both packets are refused with the matching error and the symlink target hash is unchanged. FAIL if either packet is accepted, the error differs, or the target changes.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Point the state log at a symlink and then at a directory, and report how the runner refuses each one.`

### Commands

```bash
DLM=/tmp/dlm-008
rm -rf "$DLM"
mkdir -p "$DLM/symlink" "$DLM/directory"

cat > "$DLM/symlink/goal.md" <<'EOF'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report the open items. |
EOF

cat > "$DLM/symlink/loop.md" <<'EOF'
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

cp "$DLM/symlink/goal.md" "$DLM/directory/goal.md"
cp "$DLM/symlink/loop.md" "$DLM/directory/loop.md"

printf '{"item":"inspect","status":"failed"}\n' > "$DLM/state-target.jsonl"
BEFORE=$(shasum -a 256 "$DLM/state-target.jsonl" | awk '{print $1}')
ln -s "$DLM/state-target.jsonl" "$DLM/symlink/loop-state.jsonl"
mkdir "$DLM/directory/loop-state.jsonl"

echo "--- symlink"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet "$DLM/symlink"
echo "symlink exit=$?"
AFTER=$(shasum -a 256 "$DLM/state-target.jsonl" | awk '{print $1}')
test "$BEFORE" = "$AFTER" && echo "target=unchanged"
test -L "$DLM/symlink/loop-state.jsonl" && echo "state=still-symlink"

echo "--- directory"
node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet "$DLM/directory"
echo "directory exit=$?"
test -d "$DLM/directory/loop-state.jsonl" && echo "state=still-directory"
```

### Expected

- The symlink status prints `"ok":false` with the error `loop-state.jsonl must be a regular file, not a symlink`, exits 1 and prints `symlink exit=1`.
- The target hash before and after matches, so the script prints `target=unchanged`, and the state path is still a symlink, so it prints `state=still-symlink`.
- The directory status prints `"ok":false` with the error `loop-state.jsonl must be a regular file`, exits 1 and prints `directory exit=1`, then `state=still-directory`.

### Evidence

Capture the full command transcript, both JSON lines, the two exit statuses, the target hash comparison and the two state-shape lines. The fixtures under `/tmp/dlm-008` hold the symlink and the directory.

### Pass / Fail

- **Pass**: Both status calls exit 1 with the matching error, the target stays byte-identical and neither state path changes shape.
- **Fail**: Either call exits 0, the error differs, the target changes, or the state path shape changes.

### Failure Triage

1. If the symlink is accepted, confirm `assertRegularStateFile` calls `lstatSync` before the state read.
2. If the error is `bound to a different packet or worktree`, the guard has already passed and the state file is a regular file, so inspect the fixture setup.
3. If the target changed, confirm no `record` command ran against the symlink packet.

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
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Runner that implements the regular-file guard |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | State-file and binding rules |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Automated symlink and directory refusal coverage |

---

## 5. SOURCE METADATA

- Group: State Binding
- Playbook ID: DLM-008
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `state-binding/regular-state-file-guard.md`
- Scenario style: single prompt
