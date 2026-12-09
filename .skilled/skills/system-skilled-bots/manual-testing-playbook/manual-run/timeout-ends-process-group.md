---
title: "BOT-092 -- A run past its timeout ends every process its executor started"
description: "This scenario validates the manual runner for `BOT-092`. It focuses on a run that outlives `timeoutSeconds` ending the executor and every process it started, not only the direct child."
version: 1.0.3.0
---

# BOT-092 -- A run past its timeout ends every process its executor started

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-092`.

---

## 1. OVERVIEW

The bot declares `timeoutSeconds: 5`. Its executor starts a `sleep 60` of its own and then sleeps for 30 seconds. The runner must stop the executor and the process it started at the bound, exit 1 and record the run as `timeout` in the `environment` class.

The runner dispatches the executor asynchronously, in its own process group. At the bound it sends SIGTERM to the whole group and SIGKILL to the group 5 seconds later, even when the executor itself already exited. The runner process keeps working while the child runs, so its lease heartbeat lands every 15 seconds and the lease lives 10 minutes past the last heartbeat.

### Why This Matters

An executor CLI starts tool processes of its own. Before this change the dispatch was a blocking spawn whose timeout signalled the executor alone, so a process the executor had started kept running after the run was recorded as timed out. That stray could hold a port, a lock or a worktree long after the operator saw the failure. The bound has to end the whole group, and the lease has to survive the wait without being sized to the whole run.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-092` and confirm the expected signals without contradictory evidence.

- Objective: Prove a timed-out run ends the executor and every process it started, and records the stop as a timeout in the environment class.
- Real user request: `My bot hangs. Show me its timeout also stops whatever the bot started, not only the bot.`
- Prompt: `My bot hangs. Show me its timeout also stops whatever the bot started, not only the bot.`
- Expected execution process: build the world with a bot that starts a long sleep of its own, enable it, time one run, check whether that sleep survived, read the record, then remove the world.
- Expected signals: stderr `bots: pb-hang run <run id> failed: timeout (class environment)` with `exit=1` and `seconds=` well under 30. The process the executor started is gone, and `records` prints a line with reason `timeout` and class `environment`.
- Desired user-visible outcome: the operator sees the hang end at the bound and the process the executor started is gone with it.
- Pass/fail: PASS if exit 1, the timeout line, a wall time well under 30 seconds, `grandchild gone` and the matching record. FAIL if `grandchild alive`, the run lasts the full child sleep, completes or names another reason. The live variant passes on `no sleep 300 left` and skips when the model never started the command.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `My bot hangs. Show me its timeout also stops whatever the bot started, not only the bot.`

> **Recursion guard.** The command line of `bots run` and `bots drain` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Keep those words out of bot ids, temp paths and arguments, and start the commands from a plain terminal, not from inside an AI runtime session.

> **Executor stand-in.** `pbots` puts the shipped test executor first on PATH, so `runtime: {kind: cli-codex}` resolves to a stub that reads the `STUB:` lines in the bot body and never calls a model. The test executor reads the directive `STUB:grandchild=<seconds>`. It starts a `sleep <seconds>` of its own and writes that process's pid to `$HOME/stub-grandchild.pid`, so `STUB:grandchild=60` starts a `sleep 60` and leaves its pid in that file. `STUB:sleep=30` makes the stub sleep for 30 seconds.

> **Process group.** The runner dispatches the executor asynchronously, in its own process group. At the bound it sends SIGTERM to the whole group and SIGKILL to the group 5 seconds later, even when the executor itself already exited. The runner process keeps working while the child runs, so its lease heartbeat lands every 15 seconds and the lease lives 10 minutes past the last heartbeat. Before this change the dispatch was a blocking spawn whose timeout signalled the executor alone, so a process the executor had started kept running after the run was recorded as timed out.

> **A live model.** The second block runs `pb-hang` with `runtime: {kind: cli-pi, model: glm-5.3-flash}`, `sandbox: read-only` and a bound of 8 seconds, and each run is one real model call to the route `llmgateway/glm-5.3-flash`. The posture matrix admits `cli-pi` for read-only alone, and its read-only surface is a tool allowlist with no shell, so the model cannot start a command of its own. The body asks for an answer far longer than 8 seconds of output instead, so the live executor is still working at the bound. A watcher finds the runner's child that leads its own process group, which only the detached executor does, and records that group, which is the executor and anything it started, and the check after the run counts the processes left in that group. The call needs network access, and `HOME` is left as it is because the child authenticates from the operator's own Pi config directory.

> **Preconditions.** Run these in the shell that will run the live block, and record each. `command -v pi` prints a path. `pi auth check --provider llmgateway` prints `ready`. `pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'` prints `1`, so that provider's catalog carries the model this bot names.

### Commands

Run from the repository root in a POSIX shell. The first block uses the stub executor. The second block runs the same behaviour through a live `cli-pi` executor.

```bash
# 1. Build a throwaway world: a checkout, a home, a state root and a run tree, all under one temp folder.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-hang" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-hang\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 5}\n---\nWork through the backlog.\nSTUB:grandchild=60\nSTUB:sleep=30\n' > "$W/checkout/bots/pb-hang/BOT.md"
# 2. Commit the world (the run binds its result to HEAD) and define two helpers.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d)){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.exit.reason,String(r.exit.class),JSON.stringify(r.delivery),String(r.evidence.worktreePath),JSON.stringify(r.evidence.worktree??null)].join(" | "))}' "$W"/state/*/records; }
# 3. Enable the bot, time one run, then check the process the executor started and read the record.
pbots enable pb-hang; echo "exit=$?"
START=$(date +%s); pbots run pb-hang; echo "exit=$? seconds=$(( $(date +%s) - START ))"
GC=$(cat "$W/acct/stub-grandchild.pid"); sleep 6; kill -0 "$GC" 2>/dev/null && echo "grandchild alive" || echo "grandchild gone"
records
# Last. Remove the throwaway world, ending any grandchild a failing run left behind.
kill "$GC" 2>/dev/null || true
rm -rf "$W" && unset -f pbots records
```

```bash
# 1. Build a throwaway world with the live bot. HOME is left as it is, because pi reads its login there.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-hang" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-hang\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 8}\n---\nWrite every whole number from 1 to 5000 in English words, one per line, and nothing else. Do not run tools or edit files.\n' > "$W/checkout/bots/pb-hang/BOT.md"
# 2. Commit the world (the run binds its result to HEAD) and define the helper.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
# 3. Run the preconditions and enable the bot.
command -v pi; echo "exit=$?"
pi auth check --provider llmgateway; echo "exit=$?"
pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "exit=$?"
pbots enable pb-hang; echo "exit=$?"
# 4. Start a watcher that records the process group of the runner's child, then time one run.
( for _ in $(seq 1 80); do N=$(pgrep -f -- "--repo $W/checkout" | head -1); for C in ${N:+$(pgrep -P "$N")}; do [ "$(ps -o pgid= -p "$C" | tr -d ' ')" = "$C" ] && echo "$C" > "$W/pgid"; done; if [ -s "$W/pgid" ]; then sleep 1; ps -A -o pid=,pgid=,command= | awk -v g="$(cat "$W/pgid")" '$2==g' > "$W/group.txt"; break; fi; sleep 0.25; done ) &
START=$(date +%s); pbots run pb-hang; echo "exit=$? seconds=$(( $(date +%s) - START ))"
# 5. Show the group the executor ran in, then count what is left of it once the group SIGKILL has landed.
G=$(cat "$W/pgid"); echo "group $G"; cat "$W/group.txt"
sleep 6; echo "left in group: $(ps -A -o pgid= | awk -v g="$G" '$1==g' | wc -l | tr -d ' ')"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots
```

### Expected

- Enable exits 0 after the expected `no installed schedule found` warning, because the bot has no schedule.
- `bots: pb-hang run <run id> failed: timeout (class environment)` and `exit=1` from the stub run.
- `seconds=` well under 30, because the bound is 5 seconds and the run returns once the executor exits.
- `grandchild gone`, because the group signal ends the `sleep 60` the executor started.
- `records` prints one line: `<run id> | pb-hang | timeout | environment | ...`.
- Live variant: the same timeout line and `exit=1`, with `seconds=` near 8 and well under 20.
- Live variant: `group <pgid>` followed by at least one process line naming `pi`, then `left in group: 0`, because the group signals ended the executor and every process it started.

### Evidence

The run line, the `exit=` and `seconds=` values, the `grandchild gone` or `grandchild alive` line and the `records` line. For the live variant, the three precondition outputs, the timeout line with its `seconds=`, the `group` line with the process lines under it and the `left in group:` line.

### Pass / Fail

- **Pass**: exit 1, the timeout line, a wall time well under 30 seconds, `grandchild gone` and the matching record.
- **Pass (live)**: exit 1 at the bound, the timeout line, a group listing that names `pi` and `left in group: 0`.
- **Fail**: `grandchild alive`, a `left in group:` count above 0, the run lasting the full child sleep, a completed run or another reason or class.
- **Skip**: node or git is unavailable. The same holds when the repository path contains an executor word. It also holds when the live variant's preconditions fail, when the watcher printed no group, or when the live run completed before the bound. Name the blocker.

### Failure Triage

1. `grandchild alive` means the group signal did not reach the process the executor started. Read `runAuditedExecutorCommandAsync` in `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` and `dispatchHeadless` in `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts`.
2. A run that waits the full child sleep means the bound never fired. Check that `dispatchHeadless` passes `boundSeconds` to the audited runner and that the runner awaits the asynchronous dispatch.
3. Exit 3: the recursion guard fired. Check the shell ancestry, the temp path and any executor session variables exported in the shell.
4. Live variant, an empty `group` line: the watcher never saw the runner's child. Check that the command line of `bots run` holds `--repo $W/checkout`, then rerun.
5. Live variant, exit 0 or a completed run: the model finished before the bound. Raise the count in the body and record SKIP for that run.
6. Live variant, `No API key found for the selected model` or a refusal naming the model: re-run the three preconditions and check the login.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `manual-run/timeout-ends-process-group.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Dispatches through the asynchronous audited runner |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Owns the process group and sends SIGTERM then SIGKILL |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Keeps the lease heartbeat landing during a run |
| `.skilled/skills/system-skilled-bots/runtime/tests/dispatch-group.vitest.ts` | Automated coverage for the group signal, the free event loop and the heartbeat lease |

---

## 5. SOURCE METADATA

- Group: Manual Run
- Playbook ID: BOT-092
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `manual-run/timeout-ends-process-group.md`
