---
title: "BOT-163 -- An alias addresses a bot like its id and is shown in its replies"
description: "This scenario proves that `@<alias>` in a chat message routes to the bot that carries the alias, that `bots chat <alias>` takes the alias as the positional bot, that the reply and the working notice show the alias, and that the run record keeps the bot id."
version: 1.0.3.0
---

# BOT-163 -- An alias addresses a bot like its id and is shown in its replies

This document is the execution contract for `BOT-163`. It names the verb, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The world holds two bots, and `pb-other` carries `alias: ada`. The operator holds a three-line test conversation: an addressed line from `pb-chat`'s conversation, a direct line to `ada`, and a line to an alias nobody carries.

### Why This Matters

An alias is only worth having if it reaches the bot it names and the operator sees it where they read the bot. If a record took the alias instead of the id, a later rename of the alias would orphan the bot's history.

---

## 2. SCENARIO CONTRACT

- Objective: Prove `@ada` and `bots chat ada` both reach `pb-other`, both replies and notices read `ada`, the records name `pb-other`, the list JSON carries both, and an unknown alias is refused.
- Real user request: `Let me call my bot by a nickname and address it that way.`
- Prompt: `Let me call my bot by a nickname and address it that way.`
- Expected execution process: build two bots, one with an alias, send the three conversation lines, read the records and the list JSON, then remove the world.
- Expected signals: `ada › ` replies with `· ada · working…` notices and exit 0, `bots: bot-unknown: nobody` with exit 4, two records naming `pb-other`, and `list: botId=pb-other alias=ada conversations=pb-other,pb-chat`.
- Desired user-visible outcome: the operator talks to a bot by its nickname and reads the nickname back.
- Pass/fail: PASS if both addressed lines reach `pb-other` under the alias display and the unknown alias is refused. FAIL if a line reaches `pb-chat`, the reply shows `pb-other`, a record names `ada` or the unknown alias appends a line.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Let me call my bot by a nickname and address it that way.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH so `runtime: {kind: cli-codex}` answers `stub done` without a model, and once with `VARIANT=external`, where `mkbot` gives each bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. Its two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply beyond what Expected names.

### Test Conversation

The conversation is three lines in `$W/conversation.txt`: `@ada say hello in one word` sent with `bots chat pb-chat`, `say goodbye in one word` sent with `bots chat ada`, and `@nobody hi` sent with `bots chat pb-chat`. The checks are the reply head and notice on the first two and the refusal on the third.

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
mkbot pb-other $'alias: ada\n' 'Answer the newest chat message in one word.' 'You are a test chat bot. Answer the newest chat message with one word. Do not run tools or edit files.'
commit
pbots enable pb-chat >/dev/null 2>&1; pbots enable pb-other >/dev/null 2>&1; echo "enable: exit=$?"
printf '@ada say hello in one word\nsay goodbye in one word\n@nobody hi\n' > "$W/conversation.txt"
line() { sed -n "${1}p" "$W/conversation.txt"; }
pbots chat pb-chat --message "$(line 1)" </dev/null; echo "chat: exit=$?"
pbots chat ada --message "$(line 2)" </dev/null; echo "chat: exit=$?"
pbots chat pb-chat --message "$(line 3)" </dev/null; echo "chat: exit=$?"
records
pbots chat ada --list --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);console.log("list: botId="+j.botId+" alias="+j.alias+" conversations="+j.conversations.map(c=>c.conversationId).join(","))})'
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- `enable: exit=0`.
- The first send prints `· ada · working…` on stderr, one reply line opening `ada › ` and `chat: exit=0`. Stub: `ada › stub done`.
- The second send prints the same notice, one reply line opening `ada › ` and `chat: exit=0`.
- The third send prints `bots: bot-unknown: nobody` and `chat: exit=4`.
- `records` prints two rows, each naming `pb-other`, and none naming `ada` or `pb-chat`.
- `list: botId=pb-other alias=ada conversations=pb-other,pb-chat`: the direct line was stored in a conversation named after the id, newest first, and `pb-chat`'s conversation is listed too because it holds the addressed line and its reply, both under `pb-other`.

### Evidence

The three sends with their notices, replies and exits, the two record rows and the list line.

### Pass / Fail

- **Pass**: both addressed lines reach `pb-other` under `ada`, the unknown alias is refused with exit 4 and the records keep the id.
- **Fail**: a reply head reads `pb-other` or `pb-chat`, a record names `ada`, or the third line appends anything.
- **Skip**: only when `node` or `git` is missing, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the run, naming the blocker.

### Failure Triage

1. `bots: bot-unknown: ada`: `resolveBotAddress` must search the aliases when the token names no id.
2. The reply head reads `pb-other`: the reply head must go through `botDisplayName`.
3. A conversation named `ada` appears: the positional alias must be resolved to the id before the default conversation is named.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/alias-address-and-display.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | `resolveBotAddress`, `botAliases` and `botDisplayName` |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | The `alias` key and its grammar |
| `.skilled/bin/bots.cjs` | The positional alias, the reply head and the notices |

The design this scenario proves is [SOURCE: specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions/decision-record.md:150].

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-163
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/alias-address-and-display.md`
