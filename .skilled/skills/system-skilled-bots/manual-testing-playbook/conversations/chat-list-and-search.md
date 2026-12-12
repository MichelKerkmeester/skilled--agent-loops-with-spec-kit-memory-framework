---
title: "BOT-115 -- Chat list names each conversation's channel and search finds stored text literally"
description: "This scenario validates the conversations for `BOT-115`. It holds one Telegram exchange through the local stand-in and one shell exchange, then proves `bots chat --list` names each conversation with its channel and `bots chat --search` finds stored messages literally, ignoring case, newest first, within a second, on the stub executor and on pi GLM 5.3 Flash."
version: 1.0.5.0
---

# BOT-115 -- Chat list names each conversation's channel and search finds stored text literally

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-115`.

---

## 1. OVERVIEW

A bot holds two conversations: one Telegram chat, held through the transport's local stand-in, and one shell conversation. `bots chat pb-chat --list` prints each with the channel read from its id. `bots chat pb-chat --search deploy` prints every stored message that holds the text, whatever its case, newest first, across both conversations. A search for `.*` finds nothing, because the needle is text and never a pattern. Search is a read, so a bot run may use it.

### Why This Matters

Once chats from every channel keep history, an operator needs to find what was said without opening each file. A pattern search would turn a typed question into a regular expression; a literal one finds what was typed.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-115` and confirm the expected signals without contradictory evidence.

- Objective: Prove the list shows the channel column and the search is literal, case-insensitive, newest first, under one second and open inside a bot run.
- Real user request: `Which of my bot's chats mentioned the deploy? Show me the lines, from Telegram and from the shell.`
- Prompt: `Which of my bot's chats mentioned the deploy? Show me the lines, from Telegram and from the shell.`
- Expected execution process: build the world, hold a Telegram exchange through the stand-in and a shell exchange, list, search in text and JSON, search for `.*`, time a search, then search inside a bot run.
- Expected signals: the list rows `pb-chat  cli` and `telegram-81234567-<10 hex>  telegram`, the search rows naming both conversations, `human hits: 2`, `pattern hits: 0`, `search ms:` under 1000 and `exit=0` for the in-run search.
- Desired user-visible outcome: the operator finds a phrase across every chat of a bot in one command.
- Pass/fail: PASS if the list carries the channel column, the search finds both human lines and no pattern hit, the search runs under a second and the in-run search exits 0. FAIL if a channel is missing or wrong, a hit is missing, `.*` matches, or the in-run search is refused.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Which of my bot's chats mentioned the deploy? Show me the lines, from Telegram and from the shell.`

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
# 2. Turn 1: one Telegram exchange through the stand-in and one shell exchange.
standin setup telegram; echo "exit=$?"
standin send telegram "@pb-chat The deploy window is Thursday at noon."; echo "exit=$?"
pbots drain; echo "exit=$?"
pbots chat pb-chat --message "Note that the DEPLOY checklist lives in the wiki."; echo "exit=$?"
# 3. Turn 2: the list names each conversation with its channel, newest first.
pbots chat pb-chat --list; echo "exit=$?"
# 4. Turn 3: search is literal, ignores case and runs newest first.
pbots chat pb-chat --search deploy; echo "exit=$?"
pbots chat pb-chat --search deploy --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const t=JSON.parse(s);console.log("human hits: "+t.hits.filter(h=>h.message.role==="human").length)})'
echo "pattern hits: $(pbots chat pb-chat --search '.*' | wc -l | tr -d ' ')"
START="$("$NODE" -e 'console.log(Date.now())')"; pbots chat pb-chat --search deploy >/dev/null; END="$("$NODE" -e 'console.log(Date.now())')"; echo "search ms: $((END - START))"
# 5. Turn 4: a search is a read, so it stays open inside a bot run; a list never creates a file.
SKILLED_BOT_RUN_ID=pb-child pbots chat pb-chat --search deploy >/dev/null; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots standin roles
```

### Turn 1 -- two conversations

- Expected: the setup and the send print `exit=0`, the drain prints `ran` with `exit=0`, and the shell send prints `pb-chat › <reply>` with `exit=0`.

### Turn 2 -- the list names the channel

- Expected: two lines, newest first: `pb-chat  cli  <time>  Note that the DEPLOY checklist lives in the wiki.` and `telegram-81234567-<10 hex>  telegram  <time>  The deploy window is Thursday at noon.`, then `exit=0`.

### Turn 3 -- the search

- Expected: at least two lines of the form `<conversation id>  <time>  <role>  <text>` (` [<title>]` follows the id when the conversation has a title, and a text longer than 160 characters is cut to 160 characters ending in `…`), one holding `The deploy window is Thursday at noon.` in the Telegram conversation and one holding `DEPLOY checklist` in `pb-chat`, the shell line first, then `exit=0`.
- Expected: `human hits: 2`, because the match ignores case; with the external executor a reply may add bot hits.
- Expected: `pattern hits: 0`, because `.*` is matched as text, not as a pattern.
- Expected: `search ms:` under `1000`, the whole CLI call over this fixture.

### Turn 4 -- a read inside a bot run

- Expected: `exit=0`, with no `child-write-refused` line.


### Expected

- The list with the `cli` and `telegram` channel columns.
- Search rows from both conversations, `human hits: 2` and `pattern hits: 0`.
- `search ms:` under 1000.
- The in-run search with `exit=0`.

### Evidence

The setup, send, drain and shell send lines, the list, the search rows, the two counts, the timing line and the in-run exit.

### Pass / Fail

- **Pass**: the list names both channels, the search finds both human lines literally, the timing is under a second and the in-run search is open.
- **Fail**: a missing or wrong channel, a missing hit, any pattern hit, a search over a second, or a refused in-run search.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard failed a run, which a drain or a chat send reports as a failed run and never as exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. The list shows no channel column: `listVerb` in `.skilled/bin/bots.cjs` no longer prints it.
2. `human hits: 1`: the match is case-sensitive. Read `searchConversations` in `runtime/lib/conversation.ts`.
3. `pattern hits:` above 0: the needle is read as a pattern.
4. The in-run search exits 2: the chat bar treats the search as a write.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-list-and-search.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | The remove, search and prune functions and the channel read from an id |
| `.skilled/bin/bots.cjs` | The `bots chat` flags, their refusals and the in-run bar |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Automated coverage of the chat history verbs |
| `.skilled/skills/system-skilled-bots/runtime/tests/conversation.vitest.ts` | Automated coverage of the literal, case-insensitive search |

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-115
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-list-and-search.md`
