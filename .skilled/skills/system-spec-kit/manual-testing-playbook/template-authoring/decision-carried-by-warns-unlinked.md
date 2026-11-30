---
title: "496 -- Decision carried by warns when unlinked"
description: "This scenario validates that a decision record with an unlinked row and a row naming a missing doc reports DECISION_CARRIED_BY as a warning naming both rows, and still passes strict validation."
version: 1.0.0.0
id: template-authoring-decision-carried-by-warns-unlinked
---

# 496 -- Decision carried by warns when unlinked

## 1. OVERVIEW

This scenario validates the `DECISION_CARRIED_BY` rule. A Level 3 packet gets three operator decisions: one whose Carried by cell is the unlinked marker, one that names a task the packet has, and one that names a doc that does not exist. The rule must warn on the first and third rows, pass the second, and leave the strict run passing.

### Why This Matters

A decision that no task or doc carries is easy to lose once the session that recorded it ends. A rule that stays silent lets it pass every gate. A rule that fails would turn every old record red, because many rows were written before anything linked them. This scenario proves the warning names each loose row and the strict run still passes.

---

## 2. SCENARIO CONTRACT

Operators scaffold a Level 3 packet with its decision record, add three operator decisions, read the rule entry from a strict JSON run, and confirm which rows warn.

- Objective: Prove that `DECISION_CARRIED_BY` reports `warn` with one detail for the unlinked row and one for the row naming a missing doc, passes the row naming an existing task, and that the strict run still reports `passed: true`.
- Playbook ID: 496.
- Real user request: `Record three operator decisions in a fresh packet, one unlinked, one carried by a task and one carried by a doc that does not exist, and tell me which ones strict validation flags and whether it still passes.`
- Prompt: `Record three operator decisions in a fresh packet, one unlinked, one carried by a task and one carried by a doc that does not exist, and tell me which ones strict validation flags and whether it still passes.`
- Preconditions: A checkout with Node, bash, awk and jq on PATH, and a built `.skilled/skills/system-spec-kit` so `validate.sh` runs. The scenario needs no network.
- Expected execution process: Scaffold one Level 3 packet with its lazy addons, add three rows to the `operator-decisions` table, run strict validation with JSON output, then read the `DECISION_CARRIED_BY` entry, its details and the `passed` field.
- Expected signals: The scaffold prints the packet path and the scaffold's `T001` task line. The table holds three Q rows. The rule entry prints `warn`. The details name `Q001 unlinked` and `Q003 unresolved` with `missing-notes.md`, and no detail names `Q002`. The `passed` field prints `true`.
- Desired user-visible outcome: The operator sees two warnings that name the unlinked decision and the decision pointing at a missing doc, and a strict run that still passes.
- Pass/fail: PASS if the entry is `warn`, the details name Q001 and Q003 but not Q002, and `passed` is `true`. FAIL if the entry is `error` or `pass`, Q002 is named, or `passed` is `false`.

---

## 3. TEST EXECUTION

### Prompt

```
Record three operator decisions in a fresh packet, one unlinked, one carried by a task and one carried by a doc that does not exist, and tell me which ones strict validation flags and whether it still passes.
```

### Commands

Run the commands from the checkout root in one shell session, so the variables set in step 1 stay defined.

1. Scaffold a Level 3 packet with its decision record and confirm the task it can cite.

```bash
OUT="$(mktemp -d)"
bash .skilled/skills/system-spec-kit/runtime/cli/spec/create.sh --skip-branch --level 3 --with-lazy-addons --track zz-pb-carried --short-name carried --number 1 "Carried by warn" > "$OUT/create.txt" 2>&1
P=specs/zz-pb-carried/001-carried
test -f "$P/decision-record.md" && echo "packet=$P"
grep -m1 '^- \[ \] T001' "$P/tasks.md"
```

2. Add three operator decisions under the table's separator line.

```bash
awk '{print} /^\|----\|---------\|-----\|------------\|------------\|$/ && !done {print "| Q001 | Keep the log | Not stated. | None | Not linked to a requirement yet. |"; print "| Q002 | Ship the flag | Not stated. | None | T001 |"; print "| Q003 | Drop the cache | Not stated. | None | missing-notes.md |"; done=1}' "$P/decision-record.md" > "$OUT/dr.md" && mv "$OUT/dr.md" "$P/decision-record.md"
grep -c '^| Q00' "$P/decision-record.md"
```

3. Run strict validation with JSON output and read the rule entry. Stderr goes to its own file, because a Draft packet's auto-repair prints there.

```bash
bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh "$P" --strict --json > "$OUT/gate.json" 2> "$OUT/gate.err"
jq -r '.entries[] | select(.rule == "DECISION_CARRIED_BY") | .status' "$OUT/gate.json"
jq -r '.entries[] | select(.rule == "DECISION_CARRIED_BY") | .details[]' "$OUT/gate.json"
jq -r '.passed' "$OUT/gate.json"
```

4. Remove the throwaway track.

```bash
rm -rf specs/zz-pb-carried
test ! -d specs/zz-pb-carried && echo "cleanup=ok"
```

### Expected

Step 1 prints `packet=specs/zz-pb-carried/001-carried`, then the scaffold's `- [ ] T001` task line. Step 2 prints `3`. Step 3 prints `warn`, then a `Q001 unlinked:` line, then a `Q003 unresolved: missing-notes.md` line, then `true`. Step 4 prints `cleanup=ok`.

### Evidence

- The packet path and the `T001` task line from step 1, and the row count from step 2.
- The `warn` line, both detail lines and the `true` line from step 3, and the `$OUT/gate.json` file.
- The `cleanup=ok` line from step 4.

### Pass / Fail

- **Pass**: The entry is `warn`, the details name Q001 and Q003 and not Q002, `passed` is `true`, and the track is gone at the end.
- **Fail**: The entry is `error` or `pass`, a detail names Q002, `passed` is `false`, or the track remains.

### Failure Triage

A `pass` entry means the rule read no rows, so check that step 2 printed `3` and that the separator line in `$P/decision-record.md` matches the awk pattern. A detail naming Q002 means the scaffold's `tasks.md` no longer starts a line with `- [ ] T001`, so read step 1's output. An `error` entry means the rule severity was raised above warn, so read the rule entry in `runtime/cli/lib/validator-registry.json`. A `false` `passed` value means another rule failed, so read the other error entries in `$OUT/gate.json` before judging this rule. Run `runtime/cli/tests/decision-carried-by-rule.vitest.ts` to check the rule apart from the scaffold.

---

## 4. SOURCE FILES

- Root playbook: [manual-testing-playbook.md](../manual-testing-playbook.md)
- Feature catalog: [decision-carried-by-rule.md](../../feature-catalog/tooling-and-scripts/decision-carried-by-rule.md)
- Implementation: [check-decision-carried-by.sh](../../runtime/cli/rules/check-decision-carried-by.sh)

Provenance: manual only - bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <spec-folder> --strict --json

---

## 5. SOURCE METADATA

- Group: Template Authoring
- Playbook ID: 496
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `template-authoring/decision-carried-by-warns-unlinked.md`
