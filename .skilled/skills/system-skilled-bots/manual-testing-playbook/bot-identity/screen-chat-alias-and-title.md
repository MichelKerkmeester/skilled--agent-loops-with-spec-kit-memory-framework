---
title: "BOT-172 -- The Chat pane names its bot by alias and its conversation by title"
description: "This scenario proves that the Chat pane's title reads the bot's alias and the conversation's title, that the turns and the composer name the alias, and that the Chat fields keep the id beside it."
version: 1.0.2.0
---

# BOT-172 -- The Chat pane names its bot by alias and its conversation by title

This document is the execution contract for `BOT-172`. It names the screen, the files and the behaviour it proves, and it gives the bash blocks an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator sends one message to `pb-chat` from the CLI, so the conversation exists with a title made from that message, then opens the screen on it.

### Why This Matters

The pane title is the line that says which bot and which session the operator is typing into. A title that names neither the operator's nickname nor the session's name makes two sessions with one bot look the same.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the pane title reads `helper · Plan the release notes for Friday · 2 messages`, the turns name `helper`, and the fields read `default bot` `helper (pb-chat)`.
- Real user request: `Show which bot and which session I am in at the top of the chat.`
- Prompt: `Show which bot and which session I am in at the top of the chat.`
- Expected execution process: build the world, send one CLI message, open the screen, read the pane title, the turns, the composer and the fields, exit, remove the world.
- Expected signals: the pane title `helper · Plan the release notes for Friday · 2 messages`, a bot turn line starting `helper ·`, a composer top edge naming `helper`, and fields `title` and `default bot  helper (pb-chat)`.
- Desired user-visible outcome: the operator reads both names at the top of the pane.
- Pass/fail: PASS if the title, the turns, the composer and the fields hold. FAIL if any names `pb-chat` alone or the title is missing.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show which bot and which session I am in at the top of the chat.`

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
"$W/pbots" chat pb-chat --message "Plan the release notes for Friday" </dev/null; echo "chat: exit=$?"
# Open the screen at 140 columns by 30 rows, follow the turns below, then press Ctrl+D twice.
cd "$W/checkout" && "$W/pui"
```

```bash
# Last. Remove the throwaway world.
cd / && rm -rf "$W" && unset -f bot
```

### Turn 1 -- the pane title names both

- Action: open the screen at 140 columns by 30 rows. It opens on the Chat tab with `pb-chat`, the bot last chatted with. Copy the pane's first row.
- Expected: the pane's caption reads `helper · Plan the release notes for Friday · 2 messages`.

### Turn 2 -- the turns and the composer name the alias

- Action: copy the transcript and the composer.
- Expected: the human turn's facts line reads `<account> → helper · <age>`, naming the bot by its shown name after the arrow (the line fits whole at 140 columns, so its age stays at the end), the bot turn's facts line starts `helper ·`, and the top edge of the composer's frame names `helper`. No line names `pb-chat`.

### Turn 3 -- the fields keep the id

- Action: press `Esc` and wait one second, press `d` and copy the panel that opens under the transcript.
- Expected: the panel lists `conversation` `pb-chat`, `title` `Plan the release notes for Friday` and `default bot` `helper (pb-chat)`.

### Expected

- Pane title `helper · Plan the release notes for Friday · 2 messages`.
- Turns and composer name `helper`.
- Fields read `title  Plan the release notes for Friday` and `default bot  helper (pb-chat)`.

### Evidence

Copy the pane title, the transcript, the composer and the fields panel. Name the variant.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: the title lacks the conversation title, a turn or the composer names `pb-chat`, or the fields lack the id.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. The title reads `helper · 2 messages`: the list read never landed. Run `"$W/pbots" chat pb-chat --list --json` and look for `"title"`.
2. The screen opens on the picker: the CLI message did not land. Read `chat: exit=` above.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/screen-chat-alias-and-title.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/identity.rs` | `bot_alias`, `bot_name`, `bot_name_with_id`, `conversation_title` and `shown_title` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | `chat_title` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The facts line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | The crate tests for the alias, the title and the rename |

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-172
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/screen-chat-alias-and-title.md`
