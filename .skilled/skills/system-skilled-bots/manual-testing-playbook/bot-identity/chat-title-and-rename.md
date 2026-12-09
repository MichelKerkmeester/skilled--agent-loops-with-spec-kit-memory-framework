---
title: "BOT-160 -- A conversation is named by its first message and renamed by the operator"
description: "This scenario proves that a new chat conversation lists a title taken from its first message, that `bots chat <id> --rename <title>` replaces it in `--list`, `--list --json` and `--search`, that a title starting with a dash is taken as the title, and that a rename of a conversation that does not exist is refused."
version: 1.1.2.0
---

# BOT-160 -- A conversation is named by its first message and renamed by the operator

This document is the execution contract for `BOT-160`. It names the verb, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator holds a two-line test conversation with one bot, then reads `bots chat pb-chat --list`, whose last column is the conversation's title, the first message as typed. The operator renames the conversation and reads the list, its JSON form and a search again, tries to rename a conversation that was never started, then gives the conversation a title that starts with a dash and tries a rename with its value left out.

### Why This Matters

Without a title every session reads as its id and a time, so an operator with several conversations cannot tell them apart. The title must come from what was asked without a model call, and a rename must change only the title, never the record of what was said.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the list shows the first message as the title, a rename replaces it everywhere the list and search show it, a title that starts with `-` is taken as the title, a rename with no value is a usage error, and a rename of a missing conversation is refused with nothing written.
- Real user request: `Name my chat sessions so I can tell them apart, and let me rename one.`
- Prompt: `Name my chat sessions so I can tell them apart, and let me rename one.`
- Expected execution process: build one bot, send the two conversation lines, list, rename, list as text and JSON, search, try a missing conversation, rename to `-draft notes` and list, try `--rename` with no value, list the conversations folder, then remove the world.
- Expected signals: two sends with `chat: exit=0`, a list line ending `  Plan the release notes for Friday`, `renamed pb-chat: Release notes` with `rename: exit=0`, a list line ending `  Release notes`, `json: title=Release notes source=operator`, a search line starting `pb-chat [Release notes]`, `missing: exit=4` with `conversation-missing`, `renamed pb-chat: -draft notes` with `dash: exit=0` and a list line ending `  -draft notes`, `option --rename needs a value` with `novalue: exit=2`, and the folder holding `pb-chat.jsonl` and `pb-chat.title.json`.
- Desired user-visible outcome: the operator reads each session by what it was about, and by the name they chose once they rename it.
- Pass/fail: PASS if the automatic title, the rename and the refusal all show as named. FAIL if the list shows no title, the rename leaves the old title, the JSON names another source or the missing conversation is renamed.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Name my chat sessions so I can tell them apart, and let me rename one.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH so `runtime: {kind: cli-codex}` answers `stub done` without a model, and once with `VARIANT=external`, where `mkbot` gives each bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. Its two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply beyond what Expected names.

### Test Conversation

The conversation is two lines written to `$W/conversation.txt` and sent one per `bots chat --message`: `Plan the release notes for Friday`, then `What goes first?`. The checks are one reply per line, the first line as the listed title, then the renamed title in the list, its JSON and a search.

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
printf 'Plan the release notes for Friday\nWhat goes first?\n' > "$W/conversation.txt"
while IFS= read -r line; do pbots chat pb-chat --message "$line" </dev/null; echo "chat: exit=$?"; done < "$W/conversation.txt"
pbots chat pb-chat --list; echo "list: exit=$?"
pbots chat pb-chat --rename "Release notes"; echo "rename: exit=$?"
pbots chat pb-chat --list; echo "list: exit=$?"
pbots chat pb-chat --list --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const c=JSON.parse(s).conversations[0];console.log("json: title="+c.title+" source="+c.titleSource)})'
pbots chat pb-chat --search "friday"; echo "search: exit=$?"
pbots chat pb-chat --rename "Other" --conversation never-was; echo "missing: exit=$?"
# A title may start with a dash: the value after --rename is taken as typed.
pbots chat pb-chat --rename "-draft notes"; echo "dash: exit=$?"
pbots chat pb-chat --list; echo "list: exit=$?"
# With the value left out, the next token is a flag (pbots appends --repo), so it is a usage error.
pbots chat pb-chat --rename 2>&1 | head -1; echo "novalue: exit=${PIPESTATUS[0]}"
ls "$W"/state/*/conversations
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- `enable: exit=0`, then two replies each opening `pb-chat › ` with `chat: exit=0`. Stub: each reply reads `pb-chat › stub done`.
- The first list prints one line `pb-chat  cli  <time>Z  Plan the release notes for Friday` and `list: exit=0`.
- `renamed pb-chat: Release notes` and `rename: exit=0`.
- The second list prints one line ending `  Release notes` and `list: exit=0`.
- `json: title=Release notes source=operator`.
- The search prints a line starting `pb-chat [Release notes]  ` and ending `human  Plan the release notes for Friday`, then `search: exit=0`. Every search line carries the same `[Release notes]` label; with a real model a reply that also says Friday adds a second `bot` line, which is expected.
- The missing rename prints a line naming `conversation-missing` on stderr and `missing: exit=4`.
- `renamed pb-chat: -draft notes` and `dash: exit=0`, then a list line ending `  -draft notes` and `list: exit=0`.
- `bots: option --rename needs a value` and `novalue: exit=2`.
- The folder listing holds `pb-chat.jsonl` and `pb-chat.title.json`, and nothing named `never-was`.

### Evidence

Both replies with their exits, both list lines, the rename line, the JSON line, the search line, the refusal line with its exit, the dash rename and its list line, the no-value line with its exit and the folder listing.

### Pass / Fail

- **Pass**: the first message lists as the title, the rename shows in the list, the JSON and the search, the missing conversation is refused with exit 4, the dash-leading title is set and listed, and the rename with no value exits 2.
- **Fail**: a list line has no title, the renamed title does not show, the JSON source is not `operator`, a `never-was` file appears, the conversation file is rewritten, the dash-leading title is refused or the rename with no value exits 0.
- **Skip**: only when `node` or `git` is missing, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the run, naming the blocker.

### Failure Triage

1. No title column: read `listVerb` in `.skilled/bin/bots.cjs` and `listConversations` in the conversation module.
2. The title is the reply rather than the question: `autoTitle` must take the first human message only.
3. `bots: unknown option: --rename`: the chat verb's option table lacks `rename`.
4. A `never-was.title.json` appears: `renameConversation` must refuse before it writes.
5. `option --rename needs a value` for `-draft notes`: `rename` must be in `FREE_TEXT_OPTIONS` in `.skilled/bin/bots.cjs`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/chat-title-and-rename.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | `autoTitle`, `renameConversation`, `titleFile` and the title on list and search |
| `.skilled/bin/bots.cjs` | The `--rename` form, the title column and the search label |
| `.skilled/skills/system-skilled-bots/runtime/tests/bot-identity.vitest.ts` | The title, rename and refusal tests |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | The dash-leading rename and the refusals around it |

The design this scenario proves is [SOURCE: specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions/decision-record.md:40].

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-160
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/chat-title-and-rename.md`
