---
title: "BOT-047 -- Status prints the branch and the worktree the last run recorded"
description: "This scenario proves that `bots status` prints `branch <name>` for a run that recorded a branch and `worktree <path>` for a run that recorded a tree, that `bots status --json` carries `lastRun.branch` and `lastRun.worktreePath` as a string or null, and that a row whose last run recorded neither prints neither."
version: 1.0.5.0
---

# BOT-047 -- Status prints the branch and the worktree the last run recorded

This document is the execution contract for `BOT-047`. It names the verbs, the records and the requirement it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator runs a shared bot and a worktree bot, then reads the status row for each. The shared row carries `branch <name>` and the worktree row carries `worktree <path>`. The JSON form carries both fields on every row, as a string or null. A third bot is disabled, so its run is refused before dispatch and records neither, and its row carries neither. The status index still opens at its schema version.

### Why This Matters

A status row that names no branch leaves the operator unable to tell which tree a report came from, and a row that names a tree the run did not use sends them to the wrong directory. The two fields have to be present on every row rather than only on the rows that have them, because a reader that has to test for a missing key is a reader that will get it wrong once.

---

## 2. SCENARIO CONTRACT

- Objective: Prove both status parts, both JSON fields and the empty case.
- Real user request: `Show me which branch and which tree each of my bots last ran on, including the one that never ran.`
- Prompt: `Show me which branch and which tree each of my bots last ran on, including the one that never ran.`
- Expected execution process: build the world with three bots, disable the third, run all three, read the plain status, read the JSON status, then read the status index.
- Expected signals: the shared row carries `branch <name>`, the worktree row carries `worktree <path>`, every JSON row carries both keys as a string or null, the row whose run was refused carries neither part and the index reports schema version `2`.
- Desired user-visible outcome: the operator sees where each bot last worked and sees the bot whose run never reached dispatch say nothing rather than guess.
- Pass/fail: PASS if both parts print on the right rows, both JSON keys are present on every row and the refused row prints neither. FAIL if a part is missing, a JSON key is absent or the refused row prints a part.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me which branch and which tree each of my bots last ran on, including the one that never ran.`

> **Recursion guard.** The command line of `bots run` and `bots drain` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Keep those words out of bot ids, temp paths and arguments, and start the commands from a plain terminal, not from inside an AI runtime session.

> **Executor stand-in.** `pbots` puts the shipped test executor first on PATH, so `runtime: {kind: cli-codex}` resolves to a stub that never calls a model.

### Commands

Run from the repository root in a POSIX shell. One block, six turns.

```bash
# 1. Build a throwaway world with a shared bot, a worktree bot and a bot whose run is refused.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-shared" "$W/checkout/bots/pb-tree" "$W/checkout/bots/pb-idle" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/trees"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-shared\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nReport where you work.\n' > "$W/checkout/bots/pb-shared/BOT.md"
printf -- '---\nid: pb-tree\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: worktree\ndelivery: local-only\n---\nReport where you work.\n' > "$W/checkout/bots/pb-tree/BOT.md"
printf -- '---\nid: pb-idle\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nRefused before dispatch.\n' > "$W/checkout/bots/pb-idle/BOT.md"
# 2. Commit the world, set the worktree base and define one helper.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "three bots"
git -C "$W/checkout" config speckit.worktreeBase "$W/trees"
pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
pbots disable pb-idle >/dev/null 2>&1
# 3. Turn 1: run the shared bot, the worktree bot and the disabled bot.
pbots run pb-shared; echo "exit=$?"
pbots run pb-tree; echo "exit=$?"
pbots run pb-idle; echo "exit=$?"
# 4. Turn 2: read the plain status rows.
pbots status; echo "exit=$?"
# 5. Turn 3: read the two parts each row carries.
pbots status | grep -E 'branch |worktree '
# 6. Turn 4: read the JSON status and its two keys.
pbots status --json; echo "exit=$?"
pbots status --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const o=JSON.parse(s);for(const r of o.rows)console.log([r.botId,JSON.stringify((r.lastRun && r.lastRun.branch) ?? null),JSON.stringify((r.lastRun && r.lastRun.worktreePath) ?? null)].join(" | "))})'
# 7. Turn 5: the row whose run was refused carries neither part.
pbots status | grep 'pb-idle'
# 8. Turn 6: the status index still opens at its schema version.
"$NODE" -e 'const {DatabaseSync}=require("node:sqlite");const db=new DatabaseSync(process.argv[1],{readOnly:true});for(const r of db.prepare("SELECT key, value FROM meta WHERE key = ?").all("schemaVersion"))console.log(r.key+"="+r.value)' "$W/state/index/status.sqlite"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots
```

### Turn 1 -- two runs complete and one is refused

- Expected: two `completed` lines with `exit=0` and one `bots: pb-idle refused before dispatch (disabled)` line with `exit=4`.

### Turn 2 -- the plain rows carry their parts

- Expected: `exit=0`, a row for `pb-shared` carrying `branch <name>` and a row for `pb-tree` carrying `branch <name>` and then `worktree <path>`, because a worktree run records the tree's branch too.

### Turn 3 -- exactly two rows print their parts

- Expected: two lines and no third: the `pb-shared` line with `branch ` alone, and the `pb-tree` line with `branch ` and then `worktree `.

### Turn 4 -- the JSON carries both keys on every row

- Expected: three lines, one per bot, each printing a `branch` value and a `worktreePath` value.
- Expected: `pb-shared` prints a branch string and a null tree, `pb-tree` prints a branch string and a tree string, and `pb-idle` prints null for both.

### Turn 5 -- the refused row prints neither part

- Expected: the `pb-idle` row carries no `branch ` and no `worktree `.

### Turn 6 -- the index still opens

- Expected: one line reading `schemaVersion=2`.

### Expected

- Two `completed` runs and one run refused before dispatch.
- `branch <name>` on the shared row, and `branch <name>` then `worktree <path>` on the tree row.
- Both JSON keys present on all three rows, null where absent.
- No part on the refused row.
- `schemaVersion=2` on the index.

### Evidence

All three run lines with their exits, the plain status output, the two part lines, the JSON output, the three key lines, the refused row and the index line.

### Pass / Fail

- **Pass**: both parts print on the right rows, both JSON keys are present on every row and the refused row prints neither.
- **Fail**: a part is missing, a JSON key is absent, the refused row prints a part or the index reports another version.
- **Skip**: only when `node` or `git` is unavailable, or when the `status` verb is missing its `--json` flag, naming the missing flag and phase 004 as the blocker.

### Failure Triage

1. No `branch ` part: the row renderer was not extended. Read the status row builder.
2. `worktree ` prints on the shared row: the tree path is read from the wrong record field. Read `evidence.worktreePath`.
3. A JSON row has no `branch` key: the reader drops an absent key rather than coalescing to null. Read `lastRunOf` and its coalesce rule.
4. The refused row prints a part: the row reads the checkout rather than the last run. Read the row builder and confirm it reads the record.
5. The index reports another version: `SCHEMA_VERSION` moved. Read the constant and restore `'2'`.
6. An index built before this phase fails to open: the reader requires the new keys. Read the coalesce rule and make an absent key read null.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `working-place/status-branch-and-worktree.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | Owns the status verb and its `--json` flag |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Renders the row and its two parts |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Carries both fields in `RunSummary` |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor` | The stand-in executor, so no model is called |

The two printed parts are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/004-computer-exposure/spec.md:146]. The two JSON fields are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/004-computer-exposure/spec.md:147]. The index fields and the coalesce rule are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/004-computer-exposure/spec.md:148].

---

## 5. SOURCE METADATA

- Group: Working Place
- Playbook ID: BOT-047
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `working-place/status-branch-and-worktree.md`
