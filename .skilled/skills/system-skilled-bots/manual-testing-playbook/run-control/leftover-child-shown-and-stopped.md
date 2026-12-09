---
title: "BOT-155 -- A dead run's child that still works shows in bots activity and bots stop ends it"
description: "This scenario validates run control and recovery for `BOT-155`. It focuses on a run that dies while its executor child keeps working: the child holds the bot, `bots activity` shows it as a leftover child, and `bots stop` ends its process group."
version: 1.0.2.0
---

# BOT-155 -- A dead run's child that still works shows in bots activity and bots stop ends it

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-155`.

---

## 1. OVERVIEW

A run's executor child works in a process group of its own, so it can outlive the run that started it. The run writes the child's pid, start token, group and deadline into its lease side file as soon as the child spawns. While that group works, a new run of the bot is refused `lease-held`, because running beside it could do the work twice. `bots activity` lists the child in the Working group with reason `leftover-child` and a detail that names its pid, the deadline its run would have ended it at, and `bots stop <bot>`. `bots stop <bot>` ends that group the way a timeout does, SIGTERM and then SIGKILL after 5 seconds, and prints `bots: <bot> leftover child pid <pid> of run <run id> ended`. A group that outlives SIGKILL is reported as `did not end` and exits 1, never as ended.

### Why This Matters

Before this the dead run's child held the bot for up to its whole budget while `bots activity` showed nothing working and `bots stop` said there was nothing to stop. The only hint was the refusal detail of the next run.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-155` and confirm the expected signals without contradictory evidence.

- Objective: Prove a dead run's working child shows in `bots activity`, holds the bot, and is ended by `bots stop`.
- Real user request: `My bot's runner crashed but something still holds the bot. Show me what and stop it.`
- Prompt: `My bot's runner crashed but something still holds the bot. Show me what and stop it.`
- Expected execution process: build one bot with a long run, start it in the background, wait until its side file names the child, kill the run process with SIGKILL, read `bots activity`, try another run, stop the bot, then stop again.
- Expected signals: a `working` row with `reason leftover-child` and `detail child pid <pid> ...`, a second run refused `lease-held`, `bots: pb-held leftover child pid <pid> of run <run id> ended` with exit 0, the child group gone, and a second stop with exit 4.
- Desired user-visible outcome: the operator sees what holds the bot and frees it with one command.
- Pass/fail: PASS if the activity read shows the leftover child, the stop ends its group and says so, and the second stop exits 4. FAIL if the activity read shows nothing working, the stop exits 4 while the child works, or the group survives a stop that printed `ended`.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `My bot's runner crashed but something still holds the bot. Show me what and stop it.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH and the `STUB:` lines in a bot body steer it without a model, and once with `VARIANT=external`, where `mkbot` gives the bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and the run is one long model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. The two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone.

### Commands

Run from the repository root in bash, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
# mkbot <id> <extra frontmatter, one key per line> <stub body> <external body>
mkbot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    SB='sandbox: read-only'; case "$2" in *sandbox:*) SB='';; esac
    { printf -- '---\nid: %s\nruntime: {kind: cli-pi, model: glm-5.3-flash}\n%s\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n%s\n---\n%s\n' "$1" "$SB" "$2" "$4"; } > "$W/checkout/bots/$1/BOT.md"
  else
    { printf -- '---\nid: %s\nruntime: {kind: cli-codex}\ndelivery: local-only\n%s\n---\n%s\n' "$1" "$2" "$3"; } > "$W/checkout/bots/$1/BOT.md"
  fi
}
commit() { git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "${1:-bot world}"; }
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
sidefield() { "$NODE" -e 'const s=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));const v=process.argv[2].split(".").reduce((o,k)=>o==null?o:o[k],s);console.log(v??"")' "$1" "$2"; }
mkbot pb-held 'trigger: {kind: manual}
isolation: shared' $'Work through the backlog.\nSTUB:sleep=90' 'Write every whole number from 1 to 3000 in English words, one per line, and nothing else. Do not run tools or edit files.'
commit
pbots enable pb-held >/dev/null 2>&1
pbots run pb-held > "$W/run.log" 2>&1 &
SIDE=""
for _ in $(seq 1 60); do SIDE="$(ls "$W"/state/*/leases/*.lock.run.json 2>/dev/null | head -1)"; [ -n "$SIDE" ] && [ -n "$(sidefield "$SIDE" child.pid)" ] && break; sleep 0.5; done
OWNER="$(sidefield "$SIDE" ownerPid)"; CHILD="$(sidefield "$SIDE" child.pid)"; RUNID="$(sidefield "$SIDE" seed.runId)"
echo "owner pid: $OWNER child pid: $CHILD run: $RUNID"
sleep 2
# The run process dies the way a crash or an OOM kill ends it, with no chance to end its child.
kill -9 "$OWNER"; wait 2>/dev/null; sleep 1
kill -0 -- "-$CHILD" 2>/dev/null && echo "child group alive: yes" || echo "child group alive: no"
pbots activity | grep -A1 '^working'
pbots activity --explain pb-held; echo "explain: exit=$?"
pbots run pb-held; echo "run again: exit=$?"
pbots stop pb-held; echo "stop: exit=$?"
kill -0 -- "-$CHILD" 2>/dev/null && echo "child group alive after stop: yes" || echo "child group alive after stop: no"
pbots stop pb-held; echo "second stop: exit=$?"
# Last. End anything left and remove the throwaway world.
kill -9 -- "-$CHILD" 2>/dev/null
rm -rf "$W" && unset -f pbots mkbot commit sidefield
```

### Expected

- `owner pid: <n> child pid: <m> run: <run id>` with three values, then `child group alive: yes`.
- The activity read prints a `working` line, then one row for `pb-held` holding `run <run id>`, `reason leftover-child` and `detail child pid <m> of a run that died holds the bot until <time>; bots stop pb-held ends it now`.
- The explain read prints `pb-held working <time> run <run id>: leftover-child (child pid <m> of a run that died ...)` and `explain: exit=0`.
- The second run prints `bots: pb-held refused before dispatch (lease-held): held by pid <m>, the child of a run that died` and `run again: exit=4`.
- The stop prints `bots: pb-held leftover child pid <m> of run <run id> ended` and `stop: exit=0`, then `child group alive after stop: no`.
- The second stop prints `bots: no-live-run: pb-held has no run in flight` and `second stop: exit=4`.

### Evidence

The pid line, both alive lines, the activity and explain output, the refused run, the stop line and both stop exits.

### Pass / Fail

- **Pass**: every Expected line holds: the leftover child shows in the activity read and the explain read, holds the bot, and the stop ends its group and says so.
- **Fail**: the activity read shows no working row while the child group is alive, the stop prints `no-live-run` while the child group is alive, the stop prints `ended` while the group is still alive, or the second run is not refused.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker. External: when the model finished before the kill, so `child group alive: no` prints first, the run is a SKIP for timing, never a FAIL.

### Failure Triage

1. `child pid` is empty: the side file never named the child. Read `onSpawn` in `runBot` in `runtime/lib/runner.ts`, which names the child before it reads its start token.
2. No working row: read `liveRunsFor` in `runtime/lib/status.ts` and `leftoverChildOf` in `runtime/lib/run-control.ts`.
3. The stop prints `no-live-run` while the group lives: read `stopLeftoverChildren` in `runtime/lib/run-control.ts` and `stopVerb` in `.skilled/bin/bots.cjs`.
4. The stop prints `did not end`: the group took no signal from this user. Read `ps -o pid,pgid,user,stat -g <m>` and end it as its owner.
5. External, `No API key found for the selected model` in `$W/run.log`: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/leftover-child-shown-and-stopped.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | `stopVerb` ends leftover children before it asks live runs to stop |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | `leftoverChildOf`, `leftoverChildren`, `stopLeftoverChildren` and `settleRunChild` |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | `liveRunsFor` lists a leftover child as working |
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` | The `leftover-child` reason and its detail line |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | `onSpawn` names the child in the side file; the `lease-held` refusal |
| `.skilled/skills/system-skilled-bots/runtime/tests/leftover-child.vitest.ts` | Automated coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-155
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/leftover-child-shown-and-stopped.md`
