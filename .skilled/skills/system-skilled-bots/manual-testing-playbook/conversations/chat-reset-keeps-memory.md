---
title: "BOT-114 -- A chat reset clears its conversation and keeps the bot's memory"
description: "This scenario validates the conversations for `BOT-114`. It holds one Telegram exchange through the local stand-in, writes one memory fact, sends `/reset` from the chat and `bots chat --reset` from the shell, and proves each removes only the conversation file while the memory file keeps its bytes, on the stub executor and on pi GLM 5.3 Flash."
version: 1.0.5.0
---

# BOT-114 -- A chat reset clears its conversation and keeps the bot's memory

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-114`.

---

## 1. OVERVIEW

A linked Telegram chat holds one exchange, and the operator stores one fact in the bot's memory. The person sends `/reset` from the chat: the transport removes that chat's conversation file, answers `History cleared. Memory kept.` and starts no run. The next line starts a fresh conversation under the same id, so its run is handed nothing from before. The operator then resets a shell conversation with `bots chat pb-chat --reset`, which a bot run may not do. The memory file keeps the same bytes throughout.

### Why This Matters

A person who clears a chat expects its text gone, and an operator expects what the bot was told to remember to survive. Keeping the two stores apart is what lets a reset be safe to use.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-114` and confirm the expected signals without contradictory evidence.

- Objective: Prove `/reset` and `bots chat --reset` remove only the conversation file, that the next message starts fresh, that a bot run cannot reset, and that the memory file is unchanged.
- Real user request: `Clear what I said to my bot in this chat and start over, but keep what it remembers about me.`
- Prompt: `Clear what I said to my bot in this chat and start over, but keep what it remembers about me.`
- Expected execution process: build the world, link a Telegram chat through the stand-in, hold one exchange, remember one fact, send `/reset`, read the conversation and the memory digest, send a fresh line and drain, then send one shell message, reset it from inside and outside a bot run, list and read memory.
- Expected signals: `chat-hears=History cleared. Memory kept.` with `requests=0`, `roles: ` empty after the reset, `memory unchanged` twice, the Friday line gone with a transcript grep of `0`, with the stub `newest prompt names Friday: false`, `child-write-refused` with `exit=2` inside a bot run and `removed pb-chat` with `exit=0` outside it, and after a reset sent while a run works, `run still working at the reset` then `roles: ` empty.
- Desired user-visible outcome: the operator clears a chat from the chat or the shell and finds the bot's memory where it was.
- Pass/fail: PASS if both resets remove the conversation, the next run starts fresh, the in-run reset is refused and the memory digest never changes. FAIL if a reset leaves the file, starts a run, changes the memory file or is allowed inside a bot run.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Clear what I said to my bot in this chat and start over, but keep what it remembers about me.`

> **Recursion guard.** The command line of `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **The transport's local stand-in.** `standin` runs `runtime/tests/fixtures/chat-standin.ts`, which links one chat and feeds each typed line through the transport's own inbound path with the platform replaced in process, so no call leaves loopback and no chat account is needed. It prints `conversation=<id>`, `requests=<n>` and one `chat-hears=<text>` line per reply queued for the chat. The run itself is the real `bots drain`.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH and every run answers `stub done`, and once with `VARIANT=external`, where the bot declares `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each drain is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there; the two checks before the first send must print a path and `1`, or the external run is a SKIP naming the missing login.

### Commands

Run from the repository root in a POSIX shell, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
STUB_DIR="$RT/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-chat" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
if [ "$VARIANT" = external ]; then
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nYou are a test chat bot. Answer the newest chat message in one short sentence, using the earlier lines of the conversation when the message refers back to them. Do not run tools or edit files.\n' > "$W/checkout/bots/pb-chat/BOT.md"
else
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the newest chat message in one short sentence.\n' > "$W/checkout/bots/pb-chat/BOT.md"
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat world"
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
standin() { (cd "$RT" && STANDIN_CHECKOUT="$W/checkout" STANDIN_SKILLED_TREE="$W/skilled" "$NODE" --import tsx tests/fixtures/chat-standin.ts "$@"); }
roles() { pbots chat pb-chat --transcript --json --conversation "$1" | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const t=JSON.parse(s);console.log("roles: "+t.messages.map(m=>m.role).join(","))})'; }
pbots enable pb-chat; echo "exit=$?"
tsend() { standin send telegram "$1" | tee -a "$W/sends.txt"; }
# 2. Turn 1: one exchange in a linked Telegram chat, and one fact in the bot's memory.
standin setup telegram; echo "exit=$?"
CONV="$(tsend "@pb-chat For this chat only: the release is on Friday." | sed -n 's/^conversation=//p' | head -1)"; echo "conversation: $CONV"
pbots drain; echo "exit=$?"
roles "$CONV"
pbots remember "Ada prefers short answers" --bot pb-chat; echo "exit=$?"
MEM="$(ls "$W"/state/*/memory/pb-chat.md)"; SUM="$(shasum "$MEM" | cut -d' ' -f1)"
# 3. Turn 2: /reset from the chat clears the conversation and keeps memory.
tsend "/reset"; echo "exit=$?"
roles "$CONV"
ls "$W"/state/*/conversations/
[ "$(shasum "$MEM" | cut -d' ' -f1)" = "$SUM" ] && echo "memory unchanged"
# 4. Turn 3: the next line starts a fresh conversation under the same id.
tsend "@pb-chat When is the release?"; echo "exit=$?"
pbots drain; echo "exit=$?"
roles "$CONV"
pbots chat pb-chat --transcript --conversation "$CONV" | grep -c Friday
if [ "$VARIANT" = stub ]; then "$NODE" -e 'const fs=require("fs"),p=require("path");const d=process.argv[1];const f=fs.readdirSync(d).map(n=>p.join(d,n)).sort((a,b)=>fs.statSync(a).mtimeMs-fs.statSync(b).mtimeMs).pop();console.log("newest prompt names Friday: "+JSON.parse(fs.readFileSync(f,"utf8")).prompt.includes("Friday"))' "$W/acct/stub-receipts"; fi
# 5. Turn 4: the CLI reset clears a named conversation and keeps memory too.
pbots chat pb-chat --message "hello from the shell"; echo "exit=$?"
SKILLED_BOT_RUN_ID=pb-child pbots chat pb-chat --reset; echo "exit=$?"
pbots chat pb-chat --reset; echo "exit=$?"
pbots chat pb-chat --list
[ "$(shasum "$MEM" | cut -d' ' -f1)" = "$SUM" ] && echo "memory unchanged"
pbots remember --list --bot pb-chat
# 6. Turn 5: a reset that lands while a run works keeps that run's late reply out of the cleared chat.
if [ "$VARIANT" = stub ]; then printf 'STUB:sleep-unless-flag=60\n' >> "$W/checkout/bots/pb-chat/BOT.md"; git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -qam "hold"; pbots enable pb-chat >/dev/null 2>&1; fi
tsend "@pb-chat Think about the release plan, then answer in one sentence."; echo "exit=$?"
pbots drain > "$W/drain5.log" 2>&1 &
DRAIN=$!
for _ in $(seq 1 60); do ls "$W"/state/*/leases/*.lock >/dev/null 2>&1 && break; sleep 0.5; done
tsend "/reset"; echo "exit=$?"
kill -0 "$DRAIN" 2>/dev/null && echo "run still working at the reset"
touch "$W/acct/fast-flag"
wait "$DRAIN"; cat "$W/drain5.log"
roles "$CONV"
ls "$W"/state/*/conversations/
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots standin roles
```

### Turn 1 -- one exchange and one memory fact

- Expected: the setup prints `linked=telegram:81234567`; the send prints `conversation=telegram-81234567-<10 hex>` and `chat-hears=Received, run started.`; the drain prints `ran` with `exit=0`; `roles: human,bot`; the remember step exits 0.

### Turn 2 -- /reset clears the conversation and keeps memory

- Expected: the send prints `requests=0` and `chat-hears=History cleared. Memory kept.`, and starts no run.
- Expected: `roles: ` with nothing after it, a conversations listing without the chat's `.jsonl` file, and `memory unchanged`.

### Turn 3 -- the next line starts fresh

- Expected: the drain prints `ran` with `exit=0`, `roles: human,bot`, and the transcript grep prints `0`: the Friday line is gone from the record.
- Stub: `newest prompt names Friday: false`, so the run after the reset was handed nothing from before it.

### Turn 4 -- the CLI reset

- Expected: the send prints `pb-chat › <reply>` and `exit=0`.
- Expected: inside a bot run the reset prints `bots: child-write-refused: chat runs no write inside a bot run` and `exit=2`; outside it prints `removed pb-chat` and `exit=0`.
- Expected: the list holds the Telegram conversation with the channel `telegram` and no `pb-chat` row, `memory unchanged` prints again, and the memory list still shows `Ada prefers short answers`.

### Turn 5 -- a reset while a run works

- Expected: the send prints `chat-hears=Received, run started.`, the `/reset` send prints `chat-hears=History cleared. Memory kept.`, and `run still working at the reset` prints, which proves the reset landed while the run held the bot.
- Expected: the background drain log names one request `ran`, then `roles: ` with nothing after it and a conversations listing without the chat's `.jsonl` file: the run's late reply was not written back.
- External: without `run still working at the reset`, the model answered before the reset arrived, so this turn is a SKIP for timing, never a FAIL.


### Expected

- `History cleared. Memory kept.` heard by the chat, no run started and the file gone.
- `memory unchanged` after both resets, and the fact still listed.
- A fresh exchange after the reset with no Friday line, and with the stub a prompt that does not name Friday.
- The in-run reset refused with exit 2, the shell reset printing `removed pb-chat`.
- A reset that lands while a run works leaves the conversation empty after the run ends.

### Evidence

The setup and send lines, each drain and exit, each `roles:` line, the conversations listing, both `memory unchanged` lines, the transcript grep, the stub prompt line, the two reset lines with their exits, the list and the memory list.

### Pass / Fail

- **Pass**: both resets remove the conversation and only it, the next exchange starts fresh, the in-run reset is refused, the memory digest is unchanged, and a reset sent while a run works leaves the conversation empty.
- **Fail**: a reset leaves its file or removes another, a run starts on `/reset`, the memory digest changes, or a reset runs inside a bot run.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard failed a run, which a drain or a chat send reports as a failed run and never as exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. `chat-hears=This message names no bot` after `/reset`: the reset branch did not match. Read `resetCommand` in `runtime/lib/conversation.ts`.
2. `memory unchanged` missing: something wrote the memory file. Read `removeConversation`, which touches one conversation file.
3. The in-run reset exits 0: the chat bar in `.skilled/bin/bots.cjs` no longer lists the reset as a write.
4. A drain line reads `<request-id> quarantined: recursion-guard-<layer>`: the recursion guard failed the run, which a drain reports as a failed run and never as exit 3. Start the block from a clean shell.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-reset-keeps-memory.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | The remove, search and prune functions and the channel read from an id |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts` | The `/reset` branch of the Telegram inbound path |
| `.skilled/bin/bots.cjs` | The `bots chat` flags, their refusals and the in-run bar |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts` | Automated coverage of `/reset` on every transport, memory kept |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Automated coverage of the chat history verbs |

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-114
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-reset-keeps-memory.md`
