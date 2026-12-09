---
title: "BOT-111 -- A Slack chat follows its own conversation across three turns"
description: "This scenario validates the conversations for `BOT-111`. It sends a three-line fixture conversation through the Slack transport's local stand-in, runs each line with the real drain on the stub executor and on pi GLM 5.3 Flash, and proves each later run was handed the earlier lines and their replies."
version: 1.0.3.0
---

# BOT-111 -- A Slack chat follows its own conversation across three turns

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-111`.

---

## 1. OVERVIEW

A person types three lines into one linked Slack chat. Each line arrives as a Socket Mode envelope the transport receives as a frame, so it takes the transport's real inbound path: the link check, the approver check, the address, the secret check, the append to the chat's own conversation file and the queued request that names that conversation. The real `bots drain` then renders the conversation block from that file just before the run, so the second line's run sees the first line and its reply, and the third sees both exchanges. The three lines are a fixture conversation in `$W/conversation.txt`, so the stub run and the live run send the same text.

### Why This Matters

Before this, a Slack message reached its bot as one line with nothing before it, so a person could never ask a follow-up. The conversation file is the record both the bot and the operator read, and rendering it at dispatch is what makes the follow-up answerable.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-111` and confirm the expected signals without contradictory evidence.

- Objective: Prove a Slack chat keeps one conversation, that every addressed line is stored before it is queued, and that each later run is handed the earlier lines and their replies.
- Real user request: `I talk to my bot on Slack. When I ask a follow-up, it should remember what I said a moment ago in the same chat.`
- Prompt: `I talk to my bot on Slack. When I ask a follow-up, it should remember what I said a moment ago in the same chat.`
- Expected execution process: build the world and the fixture conversation, link the chat through the stand-in, then send each line and drain it, read the roles and the transcript, read the stub prompts or the live replies, read the quarantine folder, then remove the world.
- Expected signals: one conversation id `slack-<chat>-<10 hex>` for every turn, three drains naming `ran` with `exit=0`, roles `human,bot,human,bot,human,bot`, with the stub `prompts holding turn 1: 3` and `prompts holding a reply: 2`, with the external executor a second reply naming `teal` and a third naming `Ada`, and an empty quarantine folder.
- Desired user-visible outcome: the operator sees the bot answer a follow-up with the earlier turn in view, in the same chat.
- Pass/fail: PASS if every drain names `ran`, the roles read three answered pairs, the stub counts read 3 and 2 or the live replies name teal and Ada, and nothing is quarantined. FAIL if a line is not stored, a later run lacks an earlier line, a reply is missing or doubled, or a request is quarantined.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `I talk to my bot on Slack. When I ask a follow-up, it should remember what I said a moment ago in the same chat.`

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
printf '@pb-chat My name is Ada and my favourite colour is teal.\n@pb-chat What is my favourite colour? Answer with the colour only.\n@pb-chat And what is my name?\n' > "$W/conversation.txt"
line() { sed -n "${1}p" "$W/conversation.txt"; }
# 2. Turn 1: link the chat, send the first line through the stand-in, then drain.
standin setup slack; echo "exit=$?"
CONV="$(standin send slack "$(line 1)" | tee "$W/send1.txt" | sed -n 's/^conversation=//p')"; cat "$W/send1.txt"; echo "conversation: $CONV"
pbots drain; echo "exit=$?"
roles "$CONV"
# 3. Turn 2: the follow-up that refers back to turn 1.
standin send slack "$(line 2)"; echo "exit=$?"
pbots drain; echo "exit=$?"
# 4. Turn 3: a second reference back.
standin send slack "$(line 3)"; echo "exit=$?"
pbots drain; echo "exit=$?"
# 5. Read the conversation, and with the stub, the prompts the three runs were handed.
roles "$CONV"
pbots chat pb-chat --transcript --conversation "$CONV"
if [ "$VARIANT" = stub ]; then
  echo "prompts holding turn 1: $(grep -l 'favourite colour is teal' "$W"/acct/stub-receipts/*.json | wc -l | tr -d ' ')"
  echo "prompts holding a reply: $(grep -l '<bot> stub done' "$W"/acct/stub-receipts/*.json | wc -l | tr -d ' ')"
fi
ls "$W"/state/*/requests/quarantine
# 6. Turn 4: a line sent inside a thread is a conversation of its own, answered in that thread.
THREAD="$(standin send slack "@pb-chat In this thread, say hello." 1764104800.000100 | sed -n 's/^conversation=//p')"; echo "thread: $THREAD"
pbots drain; echo "exit=$?"
roles "$THREAD"
grep -ho '"delivery": "[^"]*"' "$W"/state/*/requests/done/*.json | sort | uniq -c
if [ "$VARIANT" = stub ]; then echo "prompts without turn 1: $(grep -L 'favourite colour is teal' "$W"/acct/stub-receipts/*.json | wc -l | tr -d ' ')"; fi
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots standin roles
```

### Turn 1 -- the first line is stored and answered

- Expected: the enable step prints `exit=0`; `standin setup slack` prints `linked=slack:D0STANDIN1`, `conversation=slack-<chat>-<10 hex>` and `exit=0`.
- Expected: the send prints the same `conversation=` id, `requests=1` and `chat-hears=Received, run started.`, the receipt line the chat hears at once.
- Expected: the drain prints `<request id> ran` with `exit=0`, and `roles: human,bot`.

### Turn 2 -- the follow-up carries turn 1 and its reply

- Expected: the send prints `requests=1` and the receipt line again, and the drain prints `ran` with `exit=0`.
- External: the reply names `teal`, which the model can only know from turn 1 in its conversation block.

### Turn 3 -- the second reference back

- Expected: the drain prints `ran` with `exit=0`.
- External: the reply names `Ada`.
- Expected: `roles: human,bot,human,bot,human,bot`, and the readable transcript shows the three fixture lines, each followed by one bot message.
- Stub: `prompts holding turn 1: 3` and `prompts holding a reply: 2`, so the second and third runs were each handed the earlier exchange, and every run its own line.
- Expected: the quarantine listing is empty.

### Turn 4 -- a thread is a conversation of its own

- Expected: `thread: slack-D0STANDIN1-t1764104800_000100-<10 hex>`, a different id from the chat's own.
- Expected: the drain names one request `ran` with `exit=0`, and `roles: human,bot` for the thread.
- Expected: the delivery count prints `3` requests for `"delivery": "slack:D0STANDIN1"` and `1` for `"delivery": "slack:D0STANDIN1#1764104800.000100"`, so the thread's reply goes back into the thread.
- Stub: `prompts without turn 1: 1`, the thread's run, so the chat's history never reached the thread.


### Expected

- `linked=slack:D0STANDIN1` and one conversation id of the form `slack-<chat>-<10 hex>` for every turn.
- Three drains, each naming one request `ran` with `exit=0`, and the roles `human,bot,human,bot,human,bot`.
- Stub: `prompts holding turn 1: 3` and `prompts holding a reply: 2`.
- External: the second reply names `teal` and the third names `Ada`.
- An empty quarantine folder.
- A thread line stored under its own `-t` id, answered with the delivery target `slack:D0STANDIN1#1764104800.000100`, and with the stub, its prompt holding no line of the chat.

### Evidence

The setup and send lines, each drain line with its exit, each `roles:` line, the readable transcript, the two stub counts or the two live replies, and the quarantine listing.

### Pass / Fail

- **Pass**: three answered pairs in one conversation, with the stub counts 3 and 2, or live replies that name teal and Ada, and no quarantine.
- **Fail**: a send that prints no `conversation=` or no `requests=`, a drain that quarantines, a roles line other than three answered pairs, a stub count below 3 or 2, or a live reply that ignores the earlier turn while the stub variant passed.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard failed a run, which a drain or a chat send reports as a failed run and never as exit 3, or, for the external variant, when `pi` is missing or its llmgateway login lists no `glm-5.3-flash`, naming that blocker.

### Failure Triage

1. The send prints `chat-hears=This message names no bot this host runs`: the bot id in the fixture does not match `pb-chat`. Read `$W/conversation.txt`.
2. The send prints `requests=0` and no receipt: the chat is not linked or its actor is not on the roster. Read the setup line.
3. The stub count `prompts holding a reply` reads `0`: the drain ran on the send-time block. Read `promptAtDispatch` in `runtime/lib/request-drain.ts`.
4. A drain prints `quarantined`: read the reason, then the run record under `$W/state`.
5. A drain line reads `<request-id> quarantined: recursion-guard-<layer>`: the recursion guard failed the run, which a drain reports as a failed run and never as exit 3. Start the block from a clean shell.
6. External, `No API key found for llmgateway`: the login is missing. Judge the run by its text, never by its exit alone.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/slack-chat-follows-its-history.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | The channel conversation id, the stored message and the block rendered at dispatch |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Renders the block from the conversation file just before the run and appends the one reply |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/chat-standin.ts` | The local stand-in that feeds a typed line through the transport |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts` | Automated coverage: a second message carries the first and its reply on every transport |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts` | The Slack inbound path: link, approver check, store, queue |

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-111
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/slack-chat-follows-its-history.md`
