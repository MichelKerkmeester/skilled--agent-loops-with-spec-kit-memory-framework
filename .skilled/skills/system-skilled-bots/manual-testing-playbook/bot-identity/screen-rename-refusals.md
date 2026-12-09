---
title: "BOT-176 -- A refused rename shows the CLI's reason on the notice row and keeps the title"
description: "This scenario proves that a rename the CLI refuses, an empty title, a title over 80 characters, a title holding a stored secret and a conversation with no file, shows the CLI's line on the Chat notice row and changes no title."
version: 1.0.2.0
---

# BOT-176 -- A refused rename shows the CLI's reason on the notice row and keeps the title

This document is the execution contract for `BOT-176`. It names the screen, the files and the behaviour it proves, and it gives the bash blocks an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator stores a secret, then tries four renames from the screen: three on `pb-chat`'s conversation and one on `pb-plain`, which holds no message yet.

### Why This Matters

A rename the CLI refuses must say why on the screen, or the operator thinks it landed. A secret in a title would show in every list, so the refusal is the only thing between the secret and the screen.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the four lines `bots: chat --rename needs a title`, `bots: title-too-long: 81 of 80 characters`, `bots: title-secret` and `bots: conversation-missing: pb-plain` each show on the notice row and the title stays `Plan the release notes for Friday`.
- Real user request: `Tell me when a rename is refused and why.`
- Prompt: `Tell me when a rename is refused and why.`
- Expected execution process: build the world, store a secret, send one CLI message, open the screen, try four renames, read the CLI list, exit, remove the world.
- Expected signals: the four refusal lines on the notice row above the message line, and a list line still ending `  Plan the release notes for Friday`.
- Desired user-visible outcome: the operator reads why a rename failed and the old name stays.
- Pass/fail: PASS if each refusal shows its line and no title changes. FAIL if a refusal is silent, a toast says `Renamed`, or the title changes.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Tell me when a rename is refused and why.`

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
printf 'zq-planted-7781abc\n' | "$W/pbots" secret set pb-token --store file; echo "secret: exit=$?"
# Open the screen at 140 columns by 30 rows, follow the turns below, then press Ctrl+D twice.
cd "$W/checkout" && "$W/pui"
```

```bash
# Last. Remove the throwaway world.
cd / && rm -rf "$W" && unset -f bot
```

### Turn 1 -- an empty title

- Action: open the screen at 140 columns by 30 rows on `pb-chat`, press `Esc` and wait one second, press `t`, then `Enter` with nothing typed, and copy the row above the message line.
- Expected: `bots: chat --rename needs a title`.

### Turn 2 -- a title over 80 characters

- Action: press `t`, type 81 `x` characters (`tmux send-keys -l "$(printf 'x%.0s' $(seq 1 81))"`), press `Enter` and copy the row.
- Expected: `bots: title-too-long: 81 of 80 characters`.

### Turn 3 -- a title holding a stored secret

- Action: press `t`, type `login zq-planted-7781abc`, press `Enter` and copy the row and the pane caption.
- Expected: the row starts `bots: title-secret`, and the pane caption still reads `helper · Plan the release notes for Friday · 2 messages`.

### Turn 4 -- a conversation with no file

- Action: press `b`, select `pb-plain`, press `Enter`, then `t`, type `x`, press `Enter` and copy the row.
- Expected: `bots: conversation-missing: pb-plain`.

### Turn 5 -- nothing was renamed

- Action: press `Ctrl+D` twice and run `"$W/pbots" chat pb-chat --list`.
- Expected: the `pb-chat` line ends `  Plan the release notes for Friday`.

### Expected

- Four refusal lines on the notice row, in turn order.
- No `Renamed` toast, and the list title unchanged.

### Evidence

Copy the notice row after each turn, the pane caption at turn 3 and the CLI list. Name the variant.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: a refusal shows no line, a toast says `Renamed`, the pane title changes or the list title changes.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. Turn 1 shows `option --rename needs a value`: the screen sent a title starting with `-`. Type nothing at all.
2. Turn 3 renames: the secret was not stored. Read `secret: exit=` above.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/screen-rename-refusals.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | `list_owed_conversations`, `open_rename`, `rename_key` and `on_renamed` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | `chat_notice` puts the refusal on the notice row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | The crate tests for the alias, the title and the rename |

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-176
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/screen-rename-refusals.md`
