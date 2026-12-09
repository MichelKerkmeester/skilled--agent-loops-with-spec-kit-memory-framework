---
title: "BOT-162 -- A long first message is cut to a short title and a secret never becomes one"
description: "This scenario proves that a long first message lists as a title of at most 60 characters ending in an ellipsis, that a conversation whose first message holds a value later stored in the vault lists no title, and that a rename holding that value is refused `title-secret`. It also proves the chat loop's opening line shows no such title, and that a list with an unreadable vault answers with every title withheld."
version: 1.1.2.0
---

# BOT-162 -- A long first message is cut to a short title and a secret never becomes one

This document is the execution contract for `BOT-162`. It names the verb, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator sends a long first message in one conversation and a message holding a token-like value in another. The operator then stores that value as a vault secret with the file store and lists again: the second conversation now shows no title. A rename to a title holding the value is refused naming the key, never the value.

### Why This Matters

A title shows in every listing and on the screen, so it must stay one short line and must never show a secret, even one stored after the message was sent.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the cut and the ellipsis, the missing title for a message that holds a stored value in the list and in the chat loop's opening line, the `title-secret` refusal, and a list that still answers with titles withheld when the vault cannot be read.
- Real user request: `Keep my session names short and never show a secret in one.`
- Prompt: `Keep my session names short and never show a secret in one.`
- Expected execution process: build one bot, send the long line, send the token line to a second conversation, store the value, list, try the rename, then remove the world.
- Expected signals: a list line whose title ends with `…` and holds at most 60 characters, a list line for `pb-secret` that ends after its time, `title-secret` with `rename: exit=4` and no copy of the value in the refusal, an opening line naming the long title for `pb-chat` and none for `pb-secret`, and `bots: titles withheld` with `withheld list: exit=0`.
- Desired user-visible outcome: the operator reads short titles and never meets a secret in one.
- Pass/fail: PASS if the long title is cut with an ellipsis, the second conversation has no title once the value is stored, and the rename is refused naming the key. FAIL if a title passes 60 characters, the value shows in any line, or the rename is stored.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Keep my session names short and never show a secret in one.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH so `runtime: {kind: cli-codex}` answers `stub done` without a model, and once with `VARIANT=external`, where `mkbot` gives each bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. Its two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply beyond what Expected names.

### Test Conversation

The conversation is two lines in `$W/conversation.txt`: a 120-character first message about a release checklist sent to `pb-chat`, then `use zq-planted-7781abc for the login` sent with `--conversation pb-secret`. The checks are the cut title of the first and no title for the second once its value is stored.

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
printf 'Please draft the release checklist for the Friday launch covering docs, changelog, tags, the announcement and the rollback plan\nuse zq-planted-7781abc for the login\n' > "$W/conversation.txt"
line() { sed -n "${1}p" "$W/conversation.txt"; }
pbots chat pb-chat --message "$(line 1)" </dev/null; echo "chat: exit=$?"
pbots chat pb-chat --message "$(line 2)" --conversation pb-secret </dev/null; echo "chat: exit=$?"
printf 'zq-planted-7781abc\n' | pbots secret set pb-token --store file; echo "secret: exit=$?"
pbots chat pb-chat --list > "$W/list.txt"; echo "list: exit=$?"; cat "$W/list.txt"
"$NODE" -e 'for(const l of require("fs").readFileSync(process.argv[1],"utf8").trim().split("\n")){const p=l.split("  ");console.log(p[0]+" title="+(p[3]===undefined?"none":JSON.stringify(p[3]))+" length="+(p[3]||"").length)}' "$W/list.txt"
pbots chat pb-chat --rename "login zq-planted-7781abc" --conversation pb-secret; echo "rename: exit=$?"
grep -rc 'zq-planted-7781abc' "$W"/state/*/conversations/*.title.json 2>/dev/null; echo "title files holding it: done"
# The chat loop at a terminal opens with one line naming the conversation and its title. `script` gives it a terminal,
# and the piped end of input closes the loop at once.
ptty() {
  if [ "$VARIANT" = external ]; then set -- env PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@"
  else set -- env HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@"; fi
  printf '/exit\n' | script -q /dev/null "$@" --repo "$W/checkout" --skilled-tree "$W/skilled" | tr -d '\r' | grep -a '^bots: chat '
}
ptty chat pb-chat; echo "opening: done"
ptty chat pb-chat --conversation pb-secret; echo "opening secret: done"
# A vault that cannot be read withholds every title and the list still answers.
printf 'not json\n' > "$(ls -d "$W"/state/*/secrets)/index.json"
pbots chat pb-chat --list; echo "withheld list: exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- `enable: exit=0`, both sends `chat: exit=0` with one reply line each, and `secret: exit=0`.
- The node line for `pb-chat` reads `pb-chat title="Please draft the release checklist for the Friday launch…" length=<n>` with `<n>` at most 60 and the title ending in `…`.
- The node line for `pb-secret` reads `pb-secret title=none length=0`, and no line of the list holds `zq-planted-7781abc`.
- The rename prints a line naming `title-secret` and `key vault:pb-token`, never the value, and `rename: exit=4`.
- The grep prints no file holding the value before `title files holding it: done`.
- The first opening line reads `bots: chat pb-chat · conversation pb-chat "Please draft the release checklist for the Friday launch…" · 2 messages · /help lists the commands`, then `opening: done`.
- The second opening line reads `bots: chat pb-chat · conversation pb-secret · 2 messages · /help lists the commands`, with no title and no `zq-planted-7781abc`, then `opening secret: done`.
- With the vault index broken, the list prints `bots: titles withheld: the secret vault could not be read (...)` on stderr, two lines that each end after the time, and `withheld list: exit=0`.

### Evidence

The list, the two node lines, the refusal line with its exit and the grep line.

### Pass / Fail

- **Pass**: the long title is cut to 60 characters or fewer with an ellipsis, the secret conversation shows no title in the list or the opening line, the rename is refused naming the key, and the list with a broken vault answers with exit 0 and no titles.
- **Fail**: a title passes 60 characters, any line shows `zq-planted-7781abc`, or a title file is written for `pb-secret`.
- **Skip**: only when `node` or `git` is missing, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the run, naming the blocker.

### Failure Triage

1. The second conversation still shows its text as a title: the CLI must pass every stored value to `listConversations`, read through `collectAllKnownSecrets`.
2. The refusal names the value: `renameConversation` must name only the key or prefix the detector matched.
3. The second send is refused `body-secret`: the value was stored before the send, so store it after, as the block does.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/chat-title-cut-and-secret-free.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | `autoTitle`, its cut, its ellipsis and its secret scan |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | `findSecretLiteral`, the one secret detector |

The design this scenario proves is [SOURCE: specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions/decision-record.md:40].

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-162
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/chat-title-cut-and-secret-free.md`
