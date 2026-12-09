---
title: "BOT-146 -- With drainLanes set, a quick bot runs beside a slow one instead of waiting for it"
description: "This scenario validates run control and recovery for `BOT-146`. It focuses on `drainLanes` in the bots config letting one drain pass run bots that cannot collide side by side, capped at the count."
version: 1.0.4.0
---

# BOT-146 -- With drainLanes set, a quick bot runs beside a slow one instead of waiting for it

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-146`.

---

## 1. OVERVIEW

One drain pass used to run each request in turn, so a slow run held every other bot's request, a chat reply included. With `"drainLanes": <1..8>` in bots/config.json, a pass groups the inbox by bot and runs up to that many bots at once. Only a bot that works in its own worktree or under a read-only sandbox gets a lane of its own; every bot that writes the shared checkout shares one serial lane. A bot worktree still links the shared paths such as `node_modules` and `dist`, so lanes do not keep two worktree bots from writing those at once. Without the key the pass stays serial. The block runs the same two requests twice, once with `drainLanes: 2` and once without, and compares when each run was dispatched.

### Why This Matters

A slow research bot should not make a quick chat reply wait ten minutes.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-146` and confirm the expected signals without contradictory evidence.

- Objective: Prove two bots that cannot collide start within seconds of each other with lanes set, and one after the other without.
- Real user request: `My quick bot should not wait for the slow one.`
- Prompt: `My quick bot should not wait for the slow one.`
- Expected execution process: build two read-only bots, one slow and one quick, queue one request each and drain with `drainLanes: 2`, then repeat without the key, and compare dispatch times.
- Expected signals: with lanes, the two dispatch times are under 5 seconds apart; without, the second starts after the first ends.
- Desired user-visible outcome: the operator sees the quick bot answer while the slow one still works.
- Pass/fail: PASS if the lanes pass starts both within 5 seconds and the serial pass does not. FAIL if the lanes pass waits for the slow run.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `My quick bot should not wait for the slow one.`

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
mkbot pb-slow 'trigger: {kind: manual}
isolation: shared
sandbox: read-only' $'Read the backlog.\nSTUB:sleep=15' 'Write every whole number from 1 to 300 in English words, one per line, and nothing else. Do not run tools or edit files.'
mkbot pb-quick 'trigger: {kind: manual}
isolation: shared
sandbox: read-only' 'Say hello.' 'Reply with the single word hello. Do not run tools or edit files.'
lanes() { printf '{"identity": "local/bots-playbook", "stateRoot": "%s"%s}\n' "$W/state" "$1" > "$W/checkout/bots/config.json"; commit "lanes $2"; pbots enable pb-slow >/dev/null 2>&1; pbots enable pb-quick >/dev/null 2>&1; }
gap() { records | tail -2 | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const t=s.trim().split("\n").map(l=>Date.parse(l.split(" | ")[2]));console.log("dispatch gap seconds: "+Math.abs(t[1]-t[0])/1000)})'; }
lanes ', "drainLanes": 2' on
pbots enqueue pb-slow --source webhook --event-id evt-slow-1 >/dev/null; pbots enqueue pb-quick --source webhook --event-id evt-quick-1 >/dev/null
pbots drain; echo "exit=$?"
gap
lanes '' off
pbots enqueue pb-slow --source webhook --event-id evt-slow-2 >/dev/null; pbots enqueue pb-quick --source webhook --event-id evt-quick-2 >/dev/null
pbots drain; echo "exit=$?"
gap
records
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The lanes drain prints two `<request id> ran` lines and `exit=0`, the quick request first.
- The first `dispatch gap seconds:` value is under 5.
- The serial drain prints two `ran` lines and `exit=0`.
- Stub: the second `dispatch gap seconds:` value is at least 15, the slow run's length. External: it is at least the slow run's measured duration.
- `records` prints four `converged` rows.

### Evidence

Both drains with their lines and exits, both gap lines and the `records` rows.

### Pass / Fail

- **Pass**: the lanes pass dispatches both runs within 5 seconds and the serial pass dispatches the second only after the first ends.
- **Fail**: the lanes pass waits for the slow run, or the serial pass overlaps them.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard failed a run, which a drain or a chat send reports as a failed run and never as exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker. External: when the slow model call finishes in under 5 seconds, the comparison proves nothing and the run is a SKIP for timing.

### Failure Triage

1. Both passes serial: the key was not read. Read `drainLanes` in `runtime/lib/repo-config.ts` and `runInLanes` in `runtime/lib/request-drain.ts`.
2. Both passes side by side: the serial default is broken. Read the `lanes` default in `drainQueue`.
3. A bot shares the shared lane: read `laneOf` for its isolation and sandbox.
4. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/drain-lanes-run-bots-side-by-side.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | `runInLanes` and `laneOf` |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Reads and bounds `drainLanes` |
| `.skilled/skills/system-skilled-bots/runtime/tests/drain-lanes.vitest.ts` | Automated coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-146
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/drain-lanes-run-bots-side-by-side.md`
