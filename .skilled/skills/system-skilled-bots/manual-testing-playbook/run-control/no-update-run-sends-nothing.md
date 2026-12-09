---
title: "BOT-142 -- A run that answers with the no-update marker is recorded as no update and delivers nothing"
description: "This scenario validates run control and recovery for `BOT-142`. It focuses on an answer starting with `[NO-UPDATE]` marking the run `noUpdate` and leaving its declared delivery unsent."
version: 1.0.2.0
---

# BOT-142 -- A run that answers with the no-update marker is recorded as no update and delivers nothing

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-142`.

---

## 1. OVERVIEW

A bot that finds nothing new answers with a line that starts `[NO-UPDATE]`. The run still completes, and its record carries `"noUpdate": true`. Delivery to the bot's declared targets is skipped, so a routine that checks every hour does not post "nothing new" every hour. A chat that asked still gets its reply. `bots runs show` prints `no update`, and `bots activity --explain` names `no-update` for the done row.

### Why This Matters

A check-in bot that posts every time it ran, with or without news, teaches its readers to ignore it.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-142` and confirm the expected signals without contradictory evidence.

- Objective: Prove a `[NO-UPDATE]` answer completes the run, records `noUpdate` and shows in the run detail and the explain line.
- Real user request: `If my bot has nothing new, it should say nothing.`
- Prompt: `If my bot has nothing new, it should say nothing.`
- Expected execution process: build one bot whose answer starts with the marker, run it, then read the record, the run detail and the explain line.
- Expected signals: `completed` with exit 0, a record with `noUpdate=true`, `runs show` with `no update`, and an explain line ending `no-update`.
- Desired user-visible outcome: the operator sees a quiet run recorded as quiet.
- Pass/fail: PASS if the run completes with `noUpdate=true` and both reads say so. FAIL if the run fails or the record lacks the flag.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `If my bot has nothing new, it should say nothing.`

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
mkbot pb-quiet 'trigger: {kind: manual}
isolation: shared' $'Check the notes for news.\nSTUB:say=[NO-UPDATE] Nothing new in the notes.' 'You are checking for news and there is none. Reply with exactly this one line and nothing else: [NO-UPDATE] Nothing new in the notes. Do not run tools or edit files.'
commit
pbots enable pb-quiet >/dev/null 2>&1
pbots run pb-quiet; echo "exit=$?"
records
RUN="$(records | cut -d' ' -f1)"
pbots runs show "$RUN"; echo "exit=$?"
pbots activity --explain pb-quiet; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The run prints `bots: pb-quiet run <run id> completed` and `exit=0`.
- `records` prints `pb-quiet | <time> | converged | null | null | noUpdate=true | session=null`.
- `runs show` prints a line `duration <n>m cost <cost> no update` and an `answer:` block holding `[NO-UPDATE] Nothing new in the notes.`
- The explain line reads `pb-quiet done <time> run <run id>: no-update`.

### Evidence

The run line, the `records` row, the `runs show` lines and the explain line.

### Pass / Fail

- **Pass**: the run completes with `noUpdate=true`, and `runs show` and the explain line both say no update.
- **Fail**: the run fails, the record lacks `noUpdate=true`, or the explain line names no reason.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker. An external model that adds words before the marker is a SKIP for model compliance, naming the answer it gave.

### Failure Triage

1. `noUpdate=false`: the marker was not read. Read `parseNoUpdateMarker` in `runtime/lib/dispatch.ts`.
2. The explain line has no reason: read `runWhy` in `runtime/lib/activity.ts`.
3. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/no-update-run-sends-nothing.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | `parseNoUpdateMarker` reads the marker |
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | Skips declared targets for a no-update run |
| `.skilled/skills/system-skilled-bots/runtime/tests/no-update.vitest.ts` | Automated coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-142
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/no-update-run-sends-nothing.md`
