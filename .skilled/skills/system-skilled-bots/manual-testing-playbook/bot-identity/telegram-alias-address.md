---
title: "BOT-165 -- A Telegram chat addresses a bot by its alias"
description: "This scenario proves that a Telegram line addressed `@<alias>` through the transport's own inbound path is stored and queued under the bot id, and that the drain answers it."
version: 1.0.2.0
---

# BOT-165 -- A Telegram chat addresses a bot by its alias

This document is the execution contract for `BOT-165`. It names the verb, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator links a Telegram chat through the local stand-in, which plays the platform in process, and sends a line addressed to the bot's alias. The drain runs it, and the transcript names the bot id on both messages.

### Why This Matters

A chat network transport checks the address itself before it stores a line, so an alias that works in the CLI but not in a chat would leave the operator's phone unable to reach the bot by its nickname.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the stand-in send queues one request for the alias, the drain runs it and both stored messages carry the bot id.
- Real user request: `Let me message my bot by its nickname from Telegram.`
- Prompt: `Let me message my bot by its nickname from Telegram.`
- Expected execution process: build one bot with an alias, link the stand-in chat, send the addressed line, drain, read the transcript, then remove the world.
- Expected signals: `requests=1` and the receipt line on the send, `ran` with `exit=0` on the drain, and `stored: human=pb-chat bot=pb-chat`.
- Desired user-visible outcome: the operator reaches the bot from a chat by the name they gave it.
- Pass/fail: PASS if the addressed line is queued, answered and stored under the id. FAIL if the stand-in hears the unknown-bot reply, no request is queued, or a message names the alias.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Let me message my bot by its nickname from Telegram.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH so `runtime: {kind: cli-codex}` answers `stub done` without a model, and once with `VARIANT=external`, where `mkbot` gives each bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. Its two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply beyond what Expected names.

### Test Conversation

The conversation is one line in `$W/conversation.txt`, `@ada Say hello in one word.`, sent through the Telegram stand-in. The check is one queued request, one answer and both stored messages under `pb-chat`.

### Commands

Run from the repository root in bash, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
STUB_DIR="$RT/tests/fixtures/stub-executor"
CHECKER="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
# mkbot <id> <extra frontmatter, each line ending in a line feed> <stub body> <external body>
mkbot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n%s---\n%s\n' "$1" "$2" "$4" > "$W/checkout/bots/$1/BOT.md"
  else
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n%s---\n%s\n' "$1" "$2" "$3" > "$W/checkout/bots/$1/BOT.md"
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
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.exit.reason,String(r.exit.class)].join(" | "))}' "$W"/state/*/records; }
mkbot pb-chat $'alias: ada\n' 'Answer the newest chat message in one short sentence.' 'You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files.'
commit
standin() { (cd "$RT" && STANDIN_CHECKOUT="$W/checkout" STANDIN_SKILLED_TREE="$W/skilled" "$NODE" --import tsx tests/fixtures/chat-standin.ts "$@"); }
pbots enable pb-chat >/dev/null 2>&1; echo "enable: exit=$?"
printf '@ada Say hello in one word.\n' > "$W/conversation.txt"
standin setup telegram; echo "setup: exit=$?"
CONV="$(standin send telegram "$(sed -n 1p "$W/conversation.txt")" | tee "$W/send.txt" | sed -n 's/^conversation=//p')"; cat "$W/send.txt"
pbots drain; echo "drain: exit=$?"
pbots chat pb-chat --transcript --json --conversation "$CONV" | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const m=JSON.parse(s).messages;console.log("stored: human="+(m.find(x=>x.role==="human")||{}).botId+" bot="+(m.find(x=>x.role==="bot")||{}).botId+" count="+m.length)})'
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- `enable: exit=0` and `setup: exit=0` after `linked=telegram:81234567`.
- The send prints `conversation=telegram-81234567-<10 hex>`, `requests=1` and `chat-hears=Received, run started.`.
- The drain prints `<request id> ran` and `drain: exit=0`.
- `stored: human=pb-chat bot=pb-chat count=2`.

### Evidence

The setup and send lines, the drain line with its exit and the stored line.

### Pass / Fail

- **Pass**: the alias reaches the bot through the Telegram transport, the drain answers it and both messages name `pb-chat`.
- **Fail**: the send prints `requests=0`, the chat hears the unknown-bot reply, or a message names `ada`.
- **Skip**: only when `node` or `git` is missing, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the run, naming the blocker.

### Failure Triage

1. `requests=0` with the unknown-bot reply: the Telegram transport must resolve the token with `resolveBotAddress`, not `botDefined`.
2. A request whose `workflowId` is `ada`: the transport must queue the resolved id.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/telegram-alias-address.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts` | The address resolved to the bot id before the store and the enqueue; Slack, Signal and WhatsApp follow the same lines |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/chat-standin.ts` | The in-process platform stand-in |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts` | The alias test on all four transports |

The design this scenario proves is [SOURCE: specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions/decision-record.md:150].

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-165
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/telegram-alias-address.md`
