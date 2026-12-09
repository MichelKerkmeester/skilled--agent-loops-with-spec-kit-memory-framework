---
title: "BOT-161 -- A reset or a delete drops the title with its conversation"
description: "This scenario proves that `bots chat --reset` and `--delete` remove a renamed conversation's title file with the conversation, and that the next first message names the reset conversation again."
version: 1.0.2.0
---

# BOT-161 -- A reset or a delete drops the title with its conversation

This document is the execution contract for `BOT-161`. It names the verb, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator starts a conversation, renames it, resets it and checks that both its file and its title file are gone. The next message names the conversation again from its own text. A named conversation is renamed and deleted the same way.

### Why This Matters

A title left behind after a reset would name a conversation by something it no longer holds, and the operator cleared the chat to be rid of exactly that text.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a reset and a delete each remove the title file with the conversation, and a reset conversation is named again by its next first message.
- Real user request: `When I clear a chat, drop its old name too.`
- Prompt: `When I clear a chat, drop its old name too.`
- Expected execution process: build one bot, send, rename, reset, list the folder, send again and list, then send to a named conversation, rename it, delete it and list the folder.
- Expected signals: `removed pb-chat` after the reset, a folder with no `pb-chat` file, a list line ending `  second topic`, `removed standup` after the delete and a folder with no `standup` file.
- Desired user-visible outcome: a cleared chat starts fresh, name included.
- Pass/fail: PASS if both title files go with their conversations and the reset conversation lists its new first message. FAIL if a title file stays or the old name comes back.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `When I clear a chat, drop its old name too.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH so `runtime: {kind: cli-codex}` answers `stub done` without a model, and once with `VARIANT=external`, where `mkbot` gives each bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. Its two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply beyond what Expected names.

### Test Conversation

The conversation is three lines in `$W/conversation.txt`, sent in order around the reset and the delete: `first topic`, `second topic`, `standup notes`. The checks are the titles each line gives and the files left after each removal.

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
mkbot pb-chat '' 'Answer the newest chat message in one short sentence.' 'You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files.'
commit
pbots enable pb-chat >/dev/null 2>&1; echo "enable: exit=$?"
printf 'first topic\nsecond topic\nstandup notes\n' > "$W/conversation.txt"
line() { sed -n "${1}p" "$W/conversation.txt"; }
pbots chat pb-chat --message "$(line 1)" </dev/null; echo "chat: exit=$?"
pbots chat pb-chat --rename "Kept name"; echo "rename: exit=$?"
pbots chat pb-chat --reset; echo "reset: exit=$?"
echo "after reset: $(ls "$W"/state/*/conversations | tr '\n' ' ')"
pbots chat pb-chat --message "$(line 2)" </dev/null; echo "chat: exit=$?"
pbots chat pb-chat --list; echo "list: exit=$?"
pbots chat pb-chat --message "$(line 3)" --conversation standup </dev/null; echo "chat: exit=$?"
pbots chat pb-chat --rename "Daily" --conversation standup; echo "rename: exit=$?"
pbots chat pb-chat --delete --conversation standup; echo "delete: exit=$?"
echo "after delete: $(ls "$W"/state/*/conversations | tr '\n' ' ')"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- `enable: exit=0`, each send `chat: exit=0` with one reply line opening `pb-chat › `, and both renames `rename: exit=0`.
- `removed pb-chat` with `reset: exit=0`, then `after reset: ` with no `pb-chat` name after it.
- The list prints one line ending `  second topic`, not `  Kept name`, and `list: exit=0`.
- `removed standup` with `delete: exit=0`, then `after delete: pb-chat.jsonl ` with no `standup` name.

### Evidence

The reset and delete lines with their exits, both folder lines and the list line.

### Pass / Fail

- **Pass**: both removals take the title file with them and the reset conversation lists `second topic`.
- **Fail**: a `.title.json` file survives a removal or the list shows `Kept name`.
- **Skip**: only when `node` or `git` is missing, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the run, naming the blocker.

### Failure Triage

1. A `pb-chat.title.json` after the reset: `removeConversation` must unlink the title file beside the conversation file.
2. The list shows `Kept name`: the title file was not removed, so the stored title still wins.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/chat-title-goes-with-its-conversation.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | `removeConversation`, which unlinks the title file |
| `.skilled/bin/bots.cjs` | The `--reset`, `--delete` and `--rename` forms |

The design this scenario proves is [SOURCE: specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions/decision-record.md:40].

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-161
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/chat-title-goes-with-its-conversation.md`
