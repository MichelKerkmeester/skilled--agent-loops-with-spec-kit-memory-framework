---
title: "BOT-144 -- An answered run reopens the harness session its question was asked in"
description: "This scenario validates run control and recovery for `BOT-144`. It focuses on a cli-claude-code or cli-pi run starting with a session id and its resume reopening that same session once the question is answered."
version: 1.0.2.0
---

# BOT-144 -- An answered run reopens the harness session its question was asked in

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-144`.

---

## 1. OVERVIEW

A run of a `cli-pi` or `cli-claude-code` bot now starts its harness with a session id derived from the run id, and records it as `harnessSession`. When the run parks on a question and the answer queues its resume, the resume reopens that session, with `--resume <id>` for Claude Code and the same `--session-id <id>` for pi, so the model continues the conversation it was in instead of starting over. A Claude session reopens only when its session file is still on disk; otherwise the resume starts fresh. The stub variant uses the shipped Claude Code stand-in, which records its arguments, and plants the session file the real CLI would have written. The external variant is a real pi call, which confirms pi accepts the flag.

### Why This Matters

A resumed run that starts a fresh session forgets everything it read before the question, so it repeats the work or answers without context.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-144` and confirm the expected signals without contradictory evidence.

- Objective: Prove the resume of an answered run reopens the session its question was asked in.
- Real user request: `When I answer my bot's question it should continue where it stopped, not start over.`
- Prompt: `When I answer my bot's question it should continue where it stopped, not start over.`
- Expected execution process: build one bot that asks a question, run it, answer, drain the resume, then read the records and, for the stub, the recorded arguments.
- Expected signals: exit 5 and a question, then a resume record with `"resumed":true` and the same session id, and with the stub `--resume <id>` in the second call.
- Desired user-visible outcome: the operator sees the answered run continue in its own session.
- Pass/fail: PASS if the resume record names the first run's session id with `resumed` true. FAIL if it starts a new session while the old one is held.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `When I answer my bot's question it should continue where it stopped, not start over.`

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
if [ "$VARIANT" = external ]; then
  mkbot pb-ask 'trigger: {kind: manual}
isolation: shared' '' 'If the prompt carries no answer yet, reply with exactly one line: [NEEDS-DECISION] Which colour should the report use? If the prompt carries an answer, reply with that colour in one word. Do not run tools or edit files.'
else
  mkdir -p "$W/checkout/bots/pb-ask"
  printf -- '---\nid: pb-ask\ntrigger: {kind: manual}\nruntime: {kind: cli-claude-code}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\n---\nPick the colour.\nSTUB:decide=Which colour should the report use?\n' > "$W/checkout/bots/pb-ask/BOT.md"
fi
commit
pbots enable pb-ask >/dev/null 2>&1
pbots run pb-ask; echo "exit=$?"
ITEM="$(pbots inbox --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);const it=(j.items||j.rows||j)[0];console.log(it.id||it.itemId)})')"; echo "item: $ITEM"
records
if [ "$VARIANT" = stub ]; then
  SID="$("$NODE" -e 'const fs=require("fs");const d=process.argv[1];const f=fs.readdirSync(d)[0];const a=JSON.parse(fs.readFileSync(d+"/"+f,"utf8")).argv;console.log(a[a.indexOf("--session-id")+1])' "$W/acct/stub-receipts")"; echo "session: $SID"
  mkdir -p "$W/acct/.claude/projects/pb" && : > "$W/acct/.claude/projects/pb/$SID.jsonl"
fi
pbots answer "$ITEM" blue; echo "exit=$?"
pbots drain; echo "exit=$?"
records
if [ "$VARIANT" = stub ]; then for f in "$W"/acct/stub-receipts/*.json; do "$NODE" -e 'const a=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8")).argv;console.log("argv: "+a.filter((x,i)=>x.startsWith("--session")||x==="--resume"||a[i-1]==="--session-id"||a[i-1]==="--resume").join(" "))' "$f"; done; fi
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The first run prints the question and `exit=5`.
- The inbox read prints `item: <item id>`, and `records` shows one row with `session={"kind":...,"id":"<session id>","resumed":false}`.
- The answer prints `exit=0` and the drain prints `<request id> ran` with `exit=0`.
- The second `records` call shows a second row whose `session=` names the same id with `"resumed":true`.
- Stub: one `argv:` line holds `--session-id <id>` and the other holds `--resume <id>` with the same id.
- External: the resume row is `converged` and its answer is the colour.

### Evidence

Both run lines with exits, the item id, both `records` calls, the answer and drain lines and, for the stub, the two `argv:` lines.

### Pass / Fail

- **Pass**: the resume record carries the first run's session id with `resumed` true, and the stub's second call carries `--resume <id>`.
- **Fail**: the resume carries a new session id while the old session is held, or the external run fails on the session flag.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. No `session=` value: the kind has no session flags. Read `SESSION_FLAGS` and `harnessSessionArgs` in `runtime/lib/dispatch.ts`.
2. `resumed` false on the stub: the session file was not found. Check the path `$W/acct/.claude/projects/pb/<id>.jsonl` and read `harnessSessionHeld`.
3. External run fails with an unknown flag: pi did not accept `--session-id`. Record the pi version and the error.
4. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/answered-run-reopens-its-session.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Session flags per executor kind and the held check |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Chooses the session before dispatch and records `harnessSession` |
| `.skilled/skills/system-skilled-bots/runtime/tests/session-resume.vitest.ts` | Automated coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-144
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/answered-run-reopens-its-session.md`
