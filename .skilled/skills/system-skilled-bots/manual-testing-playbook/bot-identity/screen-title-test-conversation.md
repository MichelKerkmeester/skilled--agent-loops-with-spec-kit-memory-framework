---
title: "BOT-179 -- A scripted conversation names itself, is renamed from the screen and keeps the name"
description: "This scenario proves through a scripted conversation typed into the screen that a new conversation takes its first message as its title in the pane, that `t` renames it, and that a later message keeps the operator's title."
version: 1.0.1.0
---

# BOT-179 -- A scripted conversation names itself, is renamed from the screen and keeps the name

This document is the execution contract for `BOT-179`. It names the screen, the files and the behaviour it proves, and it gives the bash blocks an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator opens the screen on a world with no conversation, chooses `helper (pb-chat)` in the picker, and types the scripted lines below.

### Why This Matters

A new session is named by what was said first, so the operator should see that name as soon as the reply lands, and a name they gave should survive the next message. A title that only shows after reopening the screen looks like no title at all.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the pane title reads `helper · Plan the release notes for Friday · 2 messages` after turn 1, `helper · Release notes · 2 messages` after turn 2, `helper · Release notes · 4 messages` after turn 3, and the list JSON carries `titleSource` `operator`.
- Real user request: `Name my new chat for me, and let me rename it from the screen.`
- Prompt: `Name my new chat for me, and let me rename it from the screen.`
- Expected execution process: build the world, open the screen, choose the bot, type the scripted lines, read the pane title after each, read the list JSON, exit, remove the world.
- Expected signals: the three pane titles above in order and `"titleSource": "operator"` in the list JSON.
- Desired user-visible outcome: the operator sees the session named and renamed in place.
- Pass/fail: PASS if the three titles and the JSON hold. FAIL if a title is missing after its turn, the third message replaces the rename, or the JSON says `auto`.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Name my new chat for me, and let me rename it from the screen.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, which replies `stub done`, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access, and the wording of a real reply is not graded.

> **The world.** Three bots: `pb-chat` carries `alias: helper`, `pb-hal` carries `alias: hal` and `pb-plain` carries no alias.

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
# Open the screen at 140 columns by 30 rows, follow the turns below, then press Ctrl+D twice.
cd "$W/checkout" && "$W/pui"
```

```bash
# Last. Remove the throwaway world.
cd / && rm -rf "$W" && unset -f bot
```

### Test Conversation

The scripted lines below are typed into the screen's message line in order, one per turn, exactly as written. They are the conversation the scenario grades.

| Turn | Line typed | What it proves |
|---|---|---|
| 1 | `Plan the release notes for Friday` | The first message names the conversation and the pane title follows |
| 2 | (the `t` key) `Release notes` | A rename from the screen replaces the title |
| 3 | `What goes in first?` | A later message keeps the operator's title |

### Turn 1 -- the first message names the conversation

- Action: open the screen at 140 columns by 30 rows. If the picker opens, select `helper (pb-chat)` and press `Enter`. Otherwise the screen already chose `pb-chat`, the first bot. Press `Enter` to type, type line 1 and press `Enter`. Wait for the reply and copy the pane caption.
- Expected: within a few seconds of the reply the caption reads `helper · Plan the release notes for Friday · 2 messages`.

### Turn 2 -- the rename from the screen

- Action: press `Esc`, press `t`, type `Release notes`, press `Enter` and copy the status bar and the caption.
- Expected: `Renamed to Release notes`, then `helper · Release notes · 2 messages`.

### Turn 3 -- a later message keeps the name

- Action: press `Enter`, type line 3, press `Enter`, wait for the reply and copy the caption.
- Expected: `helper · Release notes · 4 messages`.

### Turn 4 -- the CLI agrees

- Action: press `Esc`, `Ctrl+D` twice, and run `"$W/pbots" chat pb-chat --list --json`.
- Expected: the `pb-chat` entry carries `"title": "Release notes"` and `"titleSource": "operator"`.

### Expected

- The caption reads the first message as the title after turn 1.
- The rename shows after turn 2 and survives turn 3.
- The list JSON carries `titleSource` `operator`.

### Evidence

Copy the caption after each turn, the toast and the list JSON. Name the variant.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: a title is missing after its turn, the third message brings back the first title, or the JSON source is not `operator`.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. The caption reads `helper · 2 messages` after turn 1: the list read on landing did not run. Run `"$W/pbots" chat pb-chat --list --json`.
2. `t` types into the message: press `Esc` first.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/screen-title-test-conversation.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | `list_owed_conversations`, `open_rename`, `rename_key` and `on_renamed` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/identity.rs` | `bot_alias`, `bot_name`, `bot_name_with_id`, `conversation_title` and `shown_title` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | The crate tests for the alias, the title and the rename |

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-179
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/screen-title-test-conversation.md`
