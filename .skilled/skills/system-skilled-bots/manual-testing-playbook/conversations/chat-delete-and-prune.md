---
title: "BOT-116 -- Chat delete removes one conversation and prune removes only the old ones"
description: "This scenario validates the conversations for `BOT-116`. It holds two shell conversations and seeds one 400 days old, proves `--prune` refuses a missing or bad day count with exit 2 before anything is removed and a bot run may not prune, then removes only the old conversation with `--older-than 30` and one named conversation with `--delete`, on the stub executor and on pi GLM 5.3 Flash."
version: 1.0.4.0
---

# BOT-116 -- Chat delete removes one conversation and prune removes only the old ones

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-116`.

---

## 1. OVERVIEW

Nothing expires on its own: a conversation is removed only when an operator or a routine asks. The world holds two fresh shell conversations and one whose newest message is 400 days old. A prune with no day count, `0`, `-3` or `ten` is refused with exit 2 and removes nothing. A prune of 30 days removes `old-talk` and nothing else. A delete removes the named `standup` conversation, and a second delete reports there is none and still exits 0.

### Why This Matters

Retention that deletes on a number nobody chose loses a person's history; retention nobody can run fills the disk. Explicit verbs with a refusal before any remove give the operator both control and safety.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-116` and confirm the expected signals without contradictory evidence.

- Objective: Prove the prune refusals exit 2 before any remove, that a bot run may not prune, that prune removes only conversations older than the day count, and that delete removes one named conversation.
- Real user request: `Delete my standup chat with the bot, and clear out any of its conversations older than a month.`
- Prompt: `Delete my standup chat with the bot, and clear out any of its conversations older than a month.`
- Expected execution process: build the world, hold two shell conversations, seed one old conversation, list, try four bad prunes and count the files, prune inside a bot run, prune 30 days, delete one conversation twice, then list.
- Expected signals: four refusals with `exit=2` and the count still `3`, the in-run prune refused with `exit=2`, `removed old-talk`, `removed standup`, `no conversation standup, nothing removed` and a final list of one row.
- Desired user-visible outcome: the operator removes what they name and keeps everything else.
- Pass/fail: PASS if every refusal exits 2 with the count unchanged, the in-run prune is refused, the prune removes only `old-talk` and the delete only `standup`. FAIL if a refusal removes a file, the in-run prune runs, the prune removes a fresh conversation or the delete removes another.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Delete my standup chat with the bot, and clear out any of its conversations older than a month.`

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
# 2. Turn 1: two shell conversations and one seeded 400 days back.
pbots chat pb-chat --message "first talk"; echo "exit=$?"
pbots chat pb-chat --message "standup notes" --conversation standup; echo "exit=$?"
CONVS="$(ls -d "$W"/state/*/conversations)"
"$NODE" -e 'const fs=require("fs");const at=new Date(Date.now()-400*864e5).toISOString();fs.writeFileSync(process.argv[1]+"/old-talk.jsonl",JSON.stringify({schemaVersion:1,id:"msg-old-1",conversationId:"old-talk",botId:"pb-chat",role:"human",text:"from long ago",at,runId:null,by:"ada"})+"\n",{mode:0o600})' "$CONVS"
pbots chat pb-chat --list
# 3. Turn 2: a prune with a missing or bad day count exits 2 before anything is removed.
pbots chat pb-chat --prune; echo "exit=$?"
pbots chat pb-chat --prune --older-than 0; echo "exit=$?"
pbots chat pb-chat --prune --older-than -3; echo "exit=$?"
pbots chat pb-chat --prune --older-than ten; echo "exit=$?"
ls "$CONVS" | wc -l | tr -d ' '
# 4. Turn 3: a prune of 30 days removes only the old conversation; a bot run may not prune.
SKILLED_BOT_RUN_ID=pb-child pbots chat pb-chat --prune --older-than 30; echo "exit=$?"
pbots chat pb-chat --prune --older-than 30; echo "exit=$?"
# 5. Turn 4: a delete removes one named conversation, and a second delete says there is none.
pbots chat pb-chat --delete --conversation standup; echo "exit=$?"
pbots chat pb-chat --delete --conversation standup; echo "exit=$?"
pbots chat pb-chat --list
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots standin roles
```

### Turn 1 -- three conversations

- Expected: both sends print `pb-chat › <reply>` with `exit=0`, and the list prints three rows: `standup`, `pb-chat` and `old-talk`, each with the channel `cli`.

### Turn 2 -- the refusals

- Expected: `bots: chat --prune needs --older-than <days>` then `exit=2`; `bots: --older-than takes a whole number of days, 1 or more` then `exit=2` for `0` and for `ten`; `bots: option --older-than needs a value` then `exit=2` for `-3`, because a value that starts with a dash is read as a missing value.
- Expected: the folder count still reads `3`.

### Turn 3 -- the prune

- Expected: inside a bot run, `bots: child-write-refused: chat runs no write inside a bot run` and `exit=2`.
- Expected: `removed old-talk` and `exit=0`.

### Turn 4 -- the delete

- Expected: `removed standup` and `exit=0`, then `bots: no conversation standup, nothing removed` and `exit=0`.
- Expected: the list holds one row, `pb-chat  cli  <time>  first talk`.


### Expected

- Four prune refusals with `exit=2` and the file count `3`.
- The in-run prune refused with `exit=2`.
- `removed old-talk`, then `removed standup` and the second delete saying nothing was removed.
- A final list holding only `pb-chat`.

### Evidence

Both sends, the first list, every refusal line with its exit, the file count, the in-run line, the prune and delete lines with their exits, and the final list.

### Pass / Fail

- **Pass**: every refusal exits 2 before any remove, the in-run prune is refused, and the prune and the delete remove exactly what they name.
- **Fail**: a refused prune removes a file, a bot run prunes, a fresh conversation is pruned, or a delete removes the wrong conversation.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard failed a run, which a drain or a chat send reports as a failed run and never as exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. A refusal exits 0: read `checkChat` in `.skilled/bin/bots.cjs`.
2. The prune removes `pb-chat`: the cutoff is wrong. Read `pruneConversations` in `runtime/lib/conversation.ts`.
3. The seeded file does not list: its line did not validate. Read the node line and `validateMessage`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-delete-and-prune.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | The remove, search and prune functions and the channel read from an id |
| `.skilled/bin/bots.cjs` | The `bots chat` flags, their refusals and the in-run bar |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Automated coverage of the chat history verbs |

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-116
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-delete-and-prune.md`
