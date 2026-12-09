---
title: "BOT-175 -- The t key renames the conversation on screen and Esc cancels"
description: "This scenario proves that `t` on the Chat tab opens a title prompt, that `Enter` renames the conversation through the CLI and the pane title follows, that `Esc` closes the prompt with nothing run, and that the key is listed on the status bar and in help."
version: 1.0.4.0
---

# BOT-175 -- The t key renames the conversation on screen and Esc cancels

This document is the execution contract for `BOT-175`. It names the screen, the files and the behaviour it proves, and it gives the bash blocks an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator opens the screen on `pb-chat`'s conversation, renames it from the screen, then opens and cancels a second rename.

### Why This Matters

Renaming a session from the screen saves a trip to the CLI. If the prompt ran on `Esc`, or the pane kept the old name after a rename, the operator would not know which name the session holds.

---

## 2. SCENARIO CONTRACT

- Objective: Prove `Renamed to Release notes` shows, the pane title reads `helper · Release notes · 2 messages`, the CLI list agrees, a cancelled rename changes nothing, a paste fills the prompt as one line, and a click on another bot while the prompt is open leaves the chat where it was.
- Real user request: `Let me rename this chat from the screen.`
- Prompt: `Let me rename this chat from the screen.`
- Expected execution process: build the world, send one CLI message, open the screen, rename, cancel a second rename, read the CLI list, exit, remove the world.
- Expected signals: `t title` on the status bar, a `title:` prompt row, `Renamed to Release notes`, the pane title `helper · Release notes · 2 messages`, `title: Paste notes_` after a paste, the caption still on `helper` after a click on `hal`, and a list line ending `  Release notes`.
- Desired user-visible outcome: the operator renames a session in place.
- Pass/fail: PASS if the rename lands, the pane follows and the cancel runs nothing. FAIL if the rename does not land, the pane keeps the old title, or `Esc` renames.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Let me rename this chat from the screen.`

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
# Open the screen at 140 columns by 30 rows with the mouse on, follow the turns below, then press Ctrl+D twice.
cd "$W/checkout" && "$W/pui" --mouse
```

```bash
# Last. Remove the throwaway world.
cd / && rm -rf "$W" && unset -f bot
```

### Turn 1 -- the key is listed

- Action: open the screen at 140 columns by 30 rows and copy the status bar. Press `?`, copy the help panel's rows, and press `Esc`.
- Expected: the status bar lists `t title` between `b bot` and `Ctrl+D exit`. The help panel lists `t title` with `Rename the conversation on screen`.

### Turn 2 -- the prompt opens and renames

- Action: press `Esc` and wait one second, press `t` and copy the row above the composer. Type `Release notes`, copy the row again, then press `Enter` and copy the status bar and the pane caption.
- Expected: the row reads `title: _ · Enter rename · Esc cancel`, then `title: Release notes_ · Enter rename · Esc cancel`. After `Enter` the row is gone, the status bar reads `Renamed to Release notes`, and within a few seconds the pane caption reads `helper · Release notes · 2 messages`.

### Turn 3 -- Esc cancels

- Action: press `t`, type `Nope`, press `Esc` and copy the pane caption.
- Expected: the prompt row is gone and the caption still reads `helper · Release notes · 2 messages`.

### Turn 4 -- a paste fills the prompt as one line

- Action: press `t`, then paste a two-line text: in tmux, `set-buffer` with the text `Paste` and `notes` on two lines, then `paste-buffer -p -t run`. Copy the row above the composer, then press `Esc`.
- Expected: the row reads `title: Paste notes_ · Enter rename · Esc cancel`, the two lines joined by one space, and nothing goes into the message line. After `Esc` the row is gone.

### Turn 5 -- a click on another bot leaves the prompt on the conversation shown

- Action: press `t` and type `Kept`. Find the cell where `hal` starts in the bots column on the last capture (1-based column and row), and click it with the terminal's own mouse bytes: a press then a release, `1b 5b 3c 30 3b <column digits> 3b <row digits> 4d` and the same with `6d`, each digit as its hex byte, so column 7 row 6 is `send-keys -H 1b 5b 3c 30 3b 37 3b 36 4d 1b 5b 3c 30 3b 37 3b 36 6d`. Copy the screen, then press `Esc`.
- Expected: the pane caption still reads `helper · Release notes · 2 messages`, so the chat did not move to `hal`, and the prompt row still reads `title: Kept_ · Enter rename · Esc cancel`. After `Esc` nothing was renamed.

### Turn 6 -- the CLI agrees

- Action: press `Ctrl+D` twice, then run `"$W/pbots" chat pb-chat --list` and `"$W/pbots" chat pb-hal --list`.
- Expected: the list line for `pb-chat` ends `  Release notes`, and `pb-hal` lists no conversation titled `Kept`.

### Expected

- `t title` on the status bar and in help.
- The prompt row, `Renamed to Release notes`, and the pane title `helper · Release notes · 2 messages`.
- `Esc` renames nothing and the CLI list ends `  Release notes`.
- A paste reads `title: Paste notes_`.
- A bots-column click with the prompt open leaves the chat on `helper` and the prompt on `Kept`.

### Evidence

Copy the status bar, the help rows, the prompt row at turns 2, 4 and 5, the toast, the pane caption after each turn and the CLI lists. Name the variant.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: the key is missing, the rename does not land, the pane keeps the old title, the cancel renamed, a paste does not reach the prompt, or a click moves the chat while the prompt is open.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. `t` types a `t` into the message: the composer held the keys. Press `Esc` first, so the screen is at rest.
2. The toast shows and the title does not follow: the list read after the rename failed. Run `"$W/pbots" chat pb-chat --list --json`.
3. A click does nothing at any time: the screen was opened with `--no-mouse`, under `TERM=dumb` or with a stdin or stdout that is not a terminal, or the bytes name the wrong cell; the column and row are 1-based.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/screen-rename-key.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | `list_owed_conversations`, `open_rename`, `rename_key` and `on_renamed` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | The `t` row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` | `rename` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | The crate tests for the alias, the title and the rename |

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-175
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/screen-rename-key.md`
