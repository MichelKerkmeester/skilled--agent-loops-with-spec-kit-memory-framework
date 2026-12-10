---
title: "BOT-153 -- A chat message to a busy bot says it waits instead of ending with no reply"
description: "This scenario validates run control and recovery for `BOT-153`. It focuses on `bots chat` saving a message for a bot that is in another run, telling its sender that the message waits, and exiting 6, then the message running once the bot is free."
version: 1.0.3.0
---

# BOT-153 -- A chat message to a busy bot says it waits instead of ending with no reply

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-153`.

---

## 1. OVERVIEW

A chat line sent while the bot works on another run is saved and queued, and its drain finds the bot's lease held, so the request is deferred. `bots chat` used to end with no reply, which read as a failure. It now appends the human message, queues it, prints `bots: <bot> is busy with another run; your message waits and runs when it is free` and exits 6, the code of a message saved and waiting for a free bot. Exit 4 stays the code of a refusal that saved nothing. The message stays in the queue and already sits in the transcript as a `human` turn, and a later drain runs it and the reply lands beside it. A message deferred because the provider is down names that instead, which BOT-140 covers.

### Why This Matters

A person who sends a message and sees nothing back sends it again, or gives up on the bot.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-153` and confirm the expected signals without contradictory evidence.

- Objective: Prove a chat line to a busy bot prints the waiting notice and is answered by a later drain.
- Real user request: `I messaged my bot while it was busy. Tell me it will get to it.`
- Prompt: `I messaged my bot while it was busy. Tell me it will get to it.`
- Expected execution process: build one bot, start a long run in the background, send the test conversation's line, end the run, wait, drain, then read the transcript roles.
- Expected signals: the busy notice with exit 6, then `ran` from the later drain and the roles `human,bot`.
- Desired user-visible outcome: the sender is told the message waits, and later sees the reply.
- Pass/fail: PASS if the notice prints with exit 6 and the later drain answers the message. FAIL if the chat ends silently or the message is lost.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `I messaged my bot while it was busy. Tell me it will get to it.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH and the `STUB:` lines in a bot body steer it without a model, and once with `VARIANT=external`, where `mkbot` gives the bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. The two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone.

### Test Conversation

The conversation is one line, `Are you free yet?`, written to `$W/conversation.txt` and sent with `bots chat` while the bot works. The send appends that line before it drains, so one `human` turn is in the transcript while the reply waits, and the later drain adds only the bot's reply. The checks are the notice and exit 6 on that send, then a later drain that answers it and the transcript roles `human,bot`.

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
  pbots() {
    SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"
  }
else
  pbots() {
    HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"
  }
fi
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.dispatch.dispatchedAt,r.exit.reason,String(r.exit.class),String(r.exit.detail??null),"noUpdate="+(r.noUpdate===true),"session="+JSON.stringify(r.harnessSession??null)].join(" | "))}' "$W"/state/*/records; }
mkbot pb-chat 'trigger: {kind: manual}
isolation: shared' $'Answer the newest chat message in one short sentence.\nSTUB:sleep-unless-flag=90' 'Write every whole number from 1 to 600 in English words, one per line, and nothing else, unless the prompt holds a chat conversation; then answer its newest message in one short sentence. Do not run tools or edit files.'
commit
pbots enable pb-chat >/dev/null 2>&1
pbots run pb-chat > "$W/run.log" 2>&1 &
RUN=$!
for _ in $(seq 1 60); do ls "$W"/state/*/leases/*.lock.run.json >/dev/null 2>&1 && break; sleep 0.5; done
printf 'Are you free yet?\n' > "$W/conversation.txt"
while IFS= read -r line; do pbots chat pb-chat --message "$line"; echo "chat: exit=$?"; done < "$W/conversation.txt"
kill -0 "$RUN" 2>/dev/null && echo "first run still working"
touch "$W/acct/fast-flag"
if [ "$VARIANT" = external ]; then pbots stop pb-chat >/dev/null 2>&1; fi
wait "$RUN"
rm -f "$W/acct/fast-flag"
sleep 35
pbots drain; echo "exit=$?"
CONV="$(pbots chat pb-chat --list --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);const c=(j.conversations||j)[0];console.log(c.id||c.conversationId)})')"
pbots chat pb-chat --transcript --json --conversation "$CONV" | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const t=JSON.parse(s);console.log("roles: "+t.messages.map(m=>m.role).join(","))})'
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The chat prints `bots: pb-chat is busy with another run; your message waits and runs when it is free` and `chat: exit=6`.
- `first run still working` prints.
- The later drain prints `<request id> ran` and `exit=0`.
- The roles line reads `roles: human,bot`.

### Evidence

The chat notice and exit, the holder line, the drain line with exit and the roles line.

### Pass / Fail

- **Pass**: the notice prints with exit 6 while the bot is busy and the later drain answers the message.
- **Fail**: the chat ends with no notice, the message is quarantined, or no reply lands.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker. Without `first run still working` the bot was not busy, and the run is a SKIP for timing, never a FAIL.

### Failure Triage

1. No notice and `chat: exit=1`: the send failed rather than deferring the line. Read the `deferred` branch in `sendMessage` in `.skilled/bin/bots.cjs` and the send's own output.
2. `chat: exit=4` and no notice: the send was refused before the append, so nothing was saved and nothing waits. Read the refusal line stderr printed above it.
3. The later drain prints nothing: the not-before time had not come. Raise the `sleep 35`.
4. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/chat-to-busy-bot-waits.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | `sendMessage` and `deferredNotice` |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts` | `EXIT_CODES`, where `waiting` is 6 and `refused` is 4 |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Defers a request whose bot holds its lease |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-logic.vitest.ts` | CLI coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-153
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/chat-to-busy-bot-waits.md`
