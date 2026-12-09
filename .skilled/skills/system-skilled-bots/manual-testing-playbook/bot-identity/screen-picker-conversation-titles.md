---
title: "BOT-173 -- The bot picker lists a bot with its id and a conversation by its title"
description: "This scenario proves that the bot picker reads each bot with an alias as `<alias> (<id>)`, lists a named conversation as `<title> (<name>)`, and that choosing it puts the title in the pane title."
version: 1.0.2.0
---

# BOT-173 -- The bot picker lists a bot with its id and a conversation by its title

This document is the execution contract for `BOT-173`. It names the screen, the files and the behaviour it proves, and it gives the bash blocks an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator makes a named conversation `standup` for `pb-chat` and renames it `Standup notes` from the CLI, then opens the picker on the screen.

### Why This Matters

The picker is where the operator chooses a session. A row that shows only `standup` hides the name the operator gave it, and a bot row that drops the id leaves no place on screen to read the name the CLI takes.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the picker rows read `helper (pb-chat)`, `hal (pb-hal)`, `pb-plain` and `Standup notes (standup)`, and the chosen conversation's pane reads `helper · Standup notes · 2 messages`.
- Real user request: `Let me pick a session by its name.`
- Prompt: `Let me pick a session by its name.`
- Expected execution process: build the world, make and rename one named conversation, open the screen, open the picker, choose the conversation, exit, remove the world.
- Expected signals: picker rows `helper (pb-chat)`, `hal (pb-hal)` and `pb-plain`, a conversation row `Standup notes (standup)`, and the pane title `helper · Standup notes · 2 messages`.
- Desired user-visible outcome: the operator picks a session by the name they gave it.
- Pass/fail: PASS if the rows and the pane title read as above. FAIL if a conversation row reads only `standup` or a bot row drops the id.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Let me pick a session by its name.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, which replies `stub done`, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access, and the wording of a real reply is not graded.

> **The world.** Three bots: `pb-chat` carries `alias: helper`, `pb-hal` carries `alias: hal` and `pb-plain` carries no alias.

> **The screen opens with the message line holding the keys.** The Chat tab opens in typing mode, so a letter typed there goes into the message. A turn that presses `t`, `b` or `d` first presses `Esc` and waits one second, so the screen is at rest and the status bar names `b bot` and `t title`.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and opens the screen, the second removes the world.

```bash
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
# bot <id> <alias, or - for none> <stub body> <external body>
bot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$2" = - ]; then A=''; else A="alias: $2\n"; fi
  if [ "$VARIANT" = external ]; then
    printf -- "---\nid: %s\n${A}trigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 180}\n---\n%b\n" "$1" "$4" > "$W/checkout/bots/$1/BOT.md"
  else
    printf -- "---\nid: %s\n${A}trigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\n%b\n" "$1" "$3" > "$W/checkout/bots/$1/BOT.md"
  fi
}
bot pb-chat helper "Answer the newest chat message." "You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files."
bot pb-hal hal "Answer the newest chat message." "You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files."
bot pb-plain - "Answer the newest chat message." "You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files."
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
for b in $(ls "$W/checkout/bots" | grep -v config.json); do "$W/pbots" enable "$b" >/dev/null 2>&1; echo "enable $b: exit=$?"; done
"$W/pbots" chat pb-chat --message "Draft the standup" --conversation standup </dev/null; echo "chat: exit=$?"
"$W/pbots" chat pb-chat --rename "Standup notes" --conversation standup; echo "rename: exit=$?"
# Open the screen at 140 columns by 30 rows, follow the turns below, then press Ctrl+D twice.
cd "$W/checkout" && "$W/pui"
```

```bash
# Last. Remove the throwaway world.
cd / && rm -rf "$W" && unset -f bot
```

### Turn 1 -- the bot rows keep the id

- Action: open the screen at 140 columns by 30 rows, press `Alt+4`, press `Esc` and wait one second, press `b` and copy the picker.
- Expected: bot rows reading `helper (pb-chat)`, `hal (pb-hal)` and `pb-plain`.

### Turn 2 -- the conversation row reads its title

- Action: select `helper (pb-chat)` and wait for its conversations to list under it, then copy the picker.
- Expected: a conversation row reading `Standup notes (standup)`.

### Turn 3 -- the chosen conversation's title

- Action: select that row, press `Enter` and copy the pane's first row.
- Expected: `helper · Standup notes · 2 messages`.

### Expected

- Bot rows `helper (pb-chat)`, `hal (pb-hal)` and `pb-plain`.
- Conversation row `Standup notes (standup)`.
- Pane title `helper · Standup notes · 2 messages`.

### Evidence

Copy the picker at both turns and the pane caption. Name the variant.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: a bot row drops its id, the conversation row lacks the title, or the pane title lacks it.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. No conversation lists: the list read failed. Run `"$W/pbots" chat pb-chat --list --json`.
2. The row reads `standup` alone: the list carries no `title`. Read `rename: exit=` above.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/screen-picker-conversation-titles.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/identity.rs` | `bot_alias`, `bot_name`, `bot_name_with_id`, `conversation_title` and `shown_title` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/picker_row.rs` | The bot and conversation rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | The crate tests for the alias, the title and the rename |

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-173
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/screen-picker-conversation-titles.md`
