---
title: "BOT-147 -- A run that writes nothing for its stall bound is ended as stalled, and a live run shows its progress"
description: "This scenario validates run control and recovery for `BOT-147`. It focuses on `stall_minutes` ending a run whose child wrote nothing, the `progress` field on live activity rows, and the key being refused for a kind that writes nothing until it ends."
version: 1.0.4.0
---

# BOT-147 -- A run that writes nothing for its stall bound is ended as stalled, and a live run shows its progress

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-147`.

---

## 1. OVERVIEW

A bot may declare `stall_minutes: <n>`. While its run works, the runner watches the size of the run's stdout log once a second and counts every chunk the child writes to stderr as work too. When neither has moved for that many minutes, the runner ends the child's process group and records exit `stalled`, class `environment`, with `no output for <n> s` as detail. Every working row in `bots activity --json` carries `progress`: the bytes written, when the log last grew and the type word of the last JSON event, never the output text, and the text form prints it as `last event <word> <n>s ago, <bytes> bytes` or `no output yet`. A stall stays out of the failure streak. `native`, `cli-pi`, `cli-cursor`, `cli-devin` and `cli-mistral-vibe` write nothing until they end, so a working run of theirs would read as stalled, and the key is refused `stall_minutes-unsupported` for them. The external variant, a `cli-pi` bot, checks that refusal.

### Why This Matters

A run whose model call hangs used to hold its bot for the whole budget, often an hour, with nothing on screen to say it was stuck.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-147` and confirm the expected signals without contradictory evidence.

- Objective: Prove a silent run is ended as `stalled` after its bound and that a working row shows its progress.
- Real user request: `Tell me when my bot is stuck, and stop it when it has been silent too long.`
- Prompt: `Tell me when my bot is stuck, and stop it when it has been silent too long.`
- Expected execution process: build one bot with `stall_minutes: 1`, start it in the background, read activity while it works, wait for it to end, then read the record; the external variant runs the same block against a `cli-pi` bot.
- Expected signals: stub: a working row with `progress` and `no output yet`, then a run ended as `stalled` about 60 seconds in; external: a run refused `stall_minutes-unsupported`.
- Desired user-visible outcome: the operator sees a stuck run named stuck and ended.
- Pass/fail: PASS if the stub run ends as `stalled` between 60 and 90 seconds with the working row carrying progress, and the external `cli-pi` bot is refused `stall_minutes-unsupported`. FAIL if the stub run runs to its sleep's end, records another reason, or the external bot runs.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Tell me when my bot is stuck, and stop it when it has been silent too long.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH and the `STUB:` lines in a bot body steer it without a model, and once with `VARIANT=external`, where `mkbot` gives the bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. The two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone.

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
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.dispatch.dispatchedAt,r.exit.reason,String(r.exit.class),String(r.exit.detail??null),"noUpdate="+(r.noUpdate===true),"session="+JSON.stringify(r.harnessSession??null)].join(" | "))}' "$W"/state/*/records; }
mkbot pb-silent 'trigger: {kind: manual}
isolation: shared
stall_minutes: 1' $'Think quietly.\nSTUB:sleep=150' 'Write every whole number from 1 to 100 in English words, one per line, and nothing else. Do not run tools or edit files.'
commit
pbots enable pb-silent >/dev/null 2>&1
START=$(date +%s)
pbots run pb-silent > "$W/run.log" 2>&1 &
RUN=$!
sleep 8
pbots activity --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);for(const g of j.groups)for(const r of g.rows)if(r.botId==="pb-silent")console.log(g.id+" progress: "+JSON.stringify(r.progress))})'
pbots activity | grep pb-silent
wait "$RUN"; echo "run exit=$?"; echo "seconds: $(( $(date +%s) - START ))"
cat "$W/run.log"
records
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- Stub: the JSON read prints `working progress: {"outputBytes":0,"lastOutputAt":null,"lastEvent":null}` and the text line for pb-silent names `no output yet`.
- Stub: the run exits 1 between 60 and 90 seconds after the start, and `$W/run.log` holds `failed: stalled (class environment)`.
- Stub: `records` prints `pb-silent | <time> | stalled | environment | no output for <n> s | ...` with `<n>` at least 60.
- External: the `cli-pi` bot is refused before any child starts: `$W/run.log` holds `bots: pb-silent refused before dispatch (definition-malformed): stall_minutes-unsupported`, the run exits 4 within seconds, the JSON read prints no working row (a `failed progress: null` row is the refusal), and `records` prints one `definition-malformed | author` row and no `stalled` row.

### Evidence

The JSON and text activity lines, the run exit and seconds, `$W/run.log` and the `records` row.

### Pass / Fail

- **Pass**: the stub run ends as `stalled` after its bound with the working row showing progress, and the external `cli-pi` bot is refused `stall_minutes-unsupported`.
- **Fail**: the stub run sleeps to its end, records another reason, or the external `cli-pi` bot runs at all.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. The stub run lasts the full 150 seconds: the bound was not read. Read `stall_minutes` in `runtime/lib/definition.ts` and the control timer in `runBot`.
2. No `progress` key: read `readRunProgress` in `runtime/lib/run-control.ts` and the live rows in `runtime/lib/status.ts`.
3. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/stall-watchdog-and-progress.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Reads `stall_minutes` and refuses it for `STALL_UNJUDGED_KINDS` |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Watches the log size and stderr activity and ends a silent run |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` | `STALLED` in `STREAK_EXEMPT_REASONS` |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | `readRunProgress` reads size, time and last event word |
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` | `progress` on rows and `progressLine` |
| `.skilled/skills/system-skilled-bots/runtime/tests/run-control.vitest.ts` | Automated coverage |
| `.skilled/skills/system-skilled-bots/runtime/tests/run-logic-review.vitest.ts` | A stall outside the streak, a quiet run that writes to stderr kept alive, and the refusal |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-147
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/stall-watchdog-and-progress.md`
