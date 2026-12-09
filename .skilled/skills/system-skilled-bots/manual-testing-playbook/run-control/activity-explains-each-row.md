---
title: "BOT-149 -- bots activity --explain prints why each of a bot's rows is where it is"
description: "This scenario validates run control and recovery for `BOT-149`. It focuses on the `reason` and `detail` fields on every activity row and the `--explain <bot>` form that prints them as sentences."
version: 1.0.2.0
---

# BOT-149 -- bots activity --explain prints why each of a bot's rows is where it is

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-149`.

---

## 1. OVERVIEW

Every activity row now carries `reason` and `detail`. A failed row names its refusal cause or exit reason, with the exit detail or the class as detail. A stopped row names its reason and detail. A done row names `no-update` when the run had nothing new. A queued row names what it waits on, such as `provider-unavailable`, with `waits until <time>`. `bots activity --explain <bot>` prints one line per row of that bot, `<bot> <state> <time> run <run id>: <reason> (<detail>)`, and `bots: no activity for <bot>` when it has none.

### Why This Matters

A row that says only "failed" sends the operator digging through records to learn why.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-149` and confirm the expected signals without contradictory evidence.

- Objective: Prove every activity row carries `reason`, `detail` and `progress`, and `--explain` prints the reason as a sentence.
- Real user request: `Why did my bot fail? Just tell me.`
- Prompt: `Why did my bot fail? Just tell me.`
- Expected execution process: build one bot that fails, run it, then read the JSON rows and the explain lines, and explain a bot with no rows.
- Expected signals: JSON rows with the three keys, an explain line naming the failure and its class, and the no-activity line for the idle bot.
- Desired user-visible outcome: the operator reads why a bot is where it is in one line.
- Pass/fail: PASS if the JSON row has the keys and the explain line names the reason. FAIL if either is missing.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Why did my bot fail? Just tell me.`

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
mkbot pb-fails 'trigger: {kind: manual}
isolation: shared' $'Summarize the notes.\nSTUB:exit=1' 'Reply with the single word ready. Do not run tools or edit files.'
mkbot pb-idle 'trigger: {kind: manual}
isolation: shared' 'Say hello.' 'Reply with the single word hello. Do not run tools or edit files.'
commit
pbots enable pb-fails >/dev/null 2>&1
pbots run pb-fails; echo "exit=$?"
pbots activity --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);for(const g of j.groups)for(const r of g.rows)console.log(g.id+" keys: "+["reason","detail","progress"].map(k=>k+"="+(k in r)).join(" ")+" reason="+r.reason)})'
pbots activity --explain pb-fails; echo "exit=$?"
pbots activity --explain pb-idle; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- Stub: the run prints `failed: crash (class environment)` and `exit=1`.
- Stub: the JSON read prints `failed keys: reason=true detail=true progress=true reason=crash`.
- Stub: the explain prints `pb-fails failed <time> run <run id>: crash (class environment)` and `exit=0`.
- The idle explain prints `bots: no activity for pb-idle` and `exit=0`.
- External: the run completes, the JSON read prints `done keys: reason=true detail=true progress=true reason=null`, and the explain line ends `: no reason recorded`.

### Evidence

The run line, the JSON key lines, both explain outputs with exits.

### Pass / Fail

- **Pass**: every row carries the three keys and the explain line names the stub failure and its class.
- **Fail**: a key is missing, the explain line names no reason for the failed row, or the idle bot prints a row.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. A key missing: read `ActivityRow` and `runWhy` in `runtime/lib/activity.ts`.
2. No explain lines: read `formatExplain` in `runtime/lib/activity.ts` and the `--explain` branch of `activityVerb` in `.skilled/bin/bots.cjs`.
3. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/activity-explains-each-row.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` | `reason`, `detail`, `progress`, `runWhy` and `formatExplain` |
| `.skilled/bin/bots.cjs` | `activity --explain` |
| `.skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts` | Automated coverage |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-logic.vitest.ts` | CLI coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-149
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/activity-explains-each-row.md`
