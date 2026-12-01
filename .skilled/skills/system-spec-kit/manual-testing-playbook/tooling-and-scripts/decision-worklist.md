---
title: "497 -- Decision worklist lists open decisions"
description: "This scenario validates that the decision worklist lists the unlinked, missing and empty operator decisions of a throwaway packet in that order, leaves out the resolved one, and counts each verdict."
version: 1.0.1.0
id: tooling-and-scripts-decision-worklist
---

# 497 -- Decision worklist lists open decisions

## 1. OVERVIEW

This scenario validates `decision-worklist.mjs`. A Level 3 packet gets four operator decisions: one unlinked, one carried by a task the packet has, one naming a doc that does not exist and one naming nothing checkable. The worklist must list the three open ones in verdict order, leave out the resolved one and count each verdict.

### Why This Matters

The `DECISION_CARRIED_BY` rule warns one packet at a time, so open decisions spread over many packets are easy to miss. The worklist is the one place that lists them together. This scenario proves it lists the right rows, in the order that puts the clearest gaps first, and changes nothing.

---

## 2. SCENARIO CONTRACT

Operators scaffold a Level 3 packet with its decision record, add four operator decisions, run the worklist on the throwaway track and read its lines.

- Objective: Prove that the worklist prints `ROW` lines for Q001 `unlinked`, Q003 `unresolved` and Q004 `no-referent` in that order, prints no line for Q002, prints a count of 1 for each verdict and ends with the `NOTE` line.
- Playbook ID: 497.
- Real user request: `Show me every operator decision in this track that is not tied to a task or doc yet, clearest gaps first.`
- Prompt: `Show me every operator decision in this track that is not tied to a task or doc yet, clearest gaps first.`
- Preconditions: A checkout with Node, bash and awk on PATH, and a built `.skilled/skills/system-spec-kit` so `create.sh` runs. The scenario needs no network.
- Expected execution process: Scaffold one Level 3 packet with its lazy addons, add four rows to the `operator-decisions` table, run the worklist on the throwaway track, then read its `ROW`, `COUNT`, `CHECKED` and `NOTE` lines.
- Expected signals: The scaffold prints the packet path and the scaffold's `T001` task line. The table holds four Q rows. The worklist prints three `ROW` lines in the order Q001, Q003, Q004, three `COUNT` lines of 1, `CHECKED` with 4 and 1, and a last line that starts `NOTE`.
- Desired user-visible outcome: The operator sees the three open decisions with their packet, unlinked first, and a total for each verdict.
- Pass/fail: PASS if the three `ROW` lines appear in that order, Q002 is absent, each count is 1 and the last line starts `NOTE`. FAIL if Q002 appears, a row is missing, the order differs or the script exits non-zero.

---

## 3. TEST EXECUTION

### Prompt

```
Show me every operator decision in this track that is not tied to a task or doc yet, clearest gaps first.
```

### Commands

Run the commands from the checkout root in one shell session, so the variables set in step 1 stay defined.

1. Scaffold a Level 3 packet with its decision record and confirm the task it can cite.

```bash
OUT="$(mktemp -d)"
bash .skilled/skills/system-spec-kit/runtime/cli/spec/create.sh --skip-branch --level 3 --with-lazy-addons --track zz-pb-worklist --short-name worklist --number 1 "Decision worklist" > "$OUT/create.txt" 2>&1
P=specs/zz-pb-worklist/001-worklist
test -f "$P/decision-record.md" && echo "packet=$P"
grep -m1 '^- \[ \] T001' "$P/tasks.md"
```

2. Add four operator decisions under the table's separator line.

```bash
awk '{print} /^\|----\|---------\|-----\|------------\|------------\|$/ && !done {print "| Q001 | Keep the log | Not stated. | None | Not linked to a requirement yet. |"; print "| Q002 | Ship the flag | Not stated. | None | T001 |"; print "| Q003 | Drop the cache | Not stated. | None | missing-notes.md |"; print "| Q004 | Rename the job | Not stated. | None | pull request 99 |"; done=1}' "$P/decision-record.md" > "$OUT/dr.md" && mv "$OUT/dr.md" "$P/decision-record.md"
grep -c '^| Q00' "$P/decision-record.md"
```

3. Run the worklist on the throwaway track and print the verdict, packet and id of each line.

```bash
node .skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs specs/zz-pb-worklist > "$OUT/worklist.txt"; echo "exit=$?"
cut -f1-4 "$OUT/worklist.txt"
```

4. Remove the throwaway track.

```bash
rm -rf specs/zz-pb-worklist
test ! -d specs/zz-pb-worklist && echo "cleanup=ok"
```

### Expected

Step 1 prints `packet=specs/zz-pb-worklist/001-worklist`, then the scaffold's `- [ ] T001` task line. Step 2 prints `4`. Step 3 prints `exit=0`, then `ROW unlinked specs/zz-pb-worklist/001-worklist Q001`, `ROW unresolved specs/zz-pb-worklist/001-worklist Q003` and `ROW no-referent specs/zz-pb-worklist/001-worklist Q004` in that order, then `COUNT unlinked 1`, `COUNT unresolved 1`, `COUNT no-referent 1`, `CHECKED 4 1` and a line that starts `NOTE`. The fields are tab-separated. Step 4 prints `cleanup=ok`.

### Evidence

- The packet path and the `T001` task line from step 1, and the row count from step 2.
- The `exit=0` line and every line from step 3, and the `$OUT/worklist.txt` file.
- The `cleanup=ok` line from step 4.

### Pass / Fail

- **Pass**: The three `ROW` lines appear in the order Q001, Q003, Q004, no line names Q002, each count is 1, the last line starts `NOTE`, and the track is gone at the end.
- **Fail**: A line names Q002, a `ROW` line is missing or out of order, a count differs, the script exits non-zero, or the track remains.

### Failure Triage

No `ROW` lines means the worklist read no rows, so check that step 2 printed `4` and that the separator line in `$P/decision-record.md` matches the awk pattern. A line naming Q002 means the scaffold's `tasks.md` no longer starts a line with `- [ ] T001`, so read step 1's output. Rows in the wrong order mean the sort changed, so run `runtime/cli/tests/decision-worklist.vitest.ts`. To tell the worklist apart from the rule, run `node .skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by-helper.mjs "$P"` and compare its verdicts.

---

## 4. SOURCE FILES

- Root playbook: [manual-testing-playbook.md](../manual-testing-playbook.md)
- Feature catalog: [decision-worklist.md](../../feature-catalog/tooling-and-scripts/decision-worklist.md)
- Implementation: [decision-worklist.mjs](../../runtime/cli/spec/decision-worklist.mjs)

Provenance: manual only - node .skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs [<folder>]

---

## 5. SOURCE METADATA

- Group: Tooling and Scripts
- Playbook ID: 497
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `tooling-and-scripts/decision-worklist.md`
