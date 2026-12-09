---
title: "BOT-059 -- Start-up opens on Chat with the composer focused"
description: "This scenario proves that the screen opens on the Chat tab with `pb-chat · 1 bot ready`, `No run yet`, the five key lines `type + Enter`, `Alt+1 2 3`, `?`, `Esc /` and `click`, and `Message pb-chat` in the composer, that typing `1 2 3 ?` keeps every character in the draft with no tab change and no help panel, that Ctrl+U clears the draft and `?` then opens the key list with the `Ctrl+U clear` row, that Esc closes help and Esc again leaves typing to `Enter to type`, that a bare `1` outside typing resolves to no action, and that Ctrl+D twice exits."
version: 1.0.5.0
---

# BOT-059 -- Start-up opens on Chat with the composer focused

This document is the execution contract for `BOT-059`. It names the frame, the keys and the requirement it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary once, builds a throwaway world holding one chat bot, and opens the screen at 100 columns by 30 rows or larger. Inside the screen the operator reads the launch frame, types `1 2 3 ?`, presses Ctrl+U, presses `?`, presses Esc twice, presses `1`, and presses Ctrl+D twice. The Evidence section records what each turn showed.

### Why This Matters

The first key an operator presses is often the first character of a message, and that character can be a digit. If a bare digit switched tabs in the main context, the first character would leave the composer and the operator would be typing into a view they did not choose. The screen keeps tab switching on `Alt+1` to `Alt+4` and on the bracket keys, keeps `?` as a letter while the draft holds text, and opens help only on an empty draft. Opening on Chat with the composer already typing means the first frame is the one the operator can act in, and the two-press exit gives the operator a frame to read before the screen leaves.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the launch frame on the Chat tab, the typing path that keeps every character in the draft, the empty-draft help key, the two Esc steps out of help and typing, the unbound bare digit in the main context, and the two-press exit.
- Real user request: `Open the bots screen and show me it starts on Chat with the composer taking what I type, that a message can start with a digit, and that two Ctrl+D presses leave.`
- Prompt: `Open the bots screen and show me it starts on Chat with the composer taking what I type, that a message can start with a digit, and that two Ctrl+D presses leave.`
- Expected execution process: build the release binary, build the throwaway world, open the screen at 100x30 or larger, then read the launch frame, type `1 2 3 ?`, press Ctrl+U, press `?`, press Esc twice, press `1`, and press Ctrl+D twice.
- Expected signals: `pb-chat · 1 bot ready`, `No run yet`, `type + Enter`, `Alt+1 2 3`, `?`, `Esc /`, `click` and `Message pb-chat` on the launch frame; the draft `1 2 3 ?` in the composer with the Chat tab still active and no help panel; the `Ctrl+U clear` row in the key list after Ctrl+U and `?`; `Enter to type` in the composer after the second Esc; an unchanged frame after `1`; the screen closing after the second Ctrl+D; an empty transcript.
- Desired user-visible outcome: the operator sees the screen open on Chat with the composer taking the first character, every typed character kept, help only on an empty draft, and the screen leaving on the second Ctrl+D.
- Pass/fail: PASS if every named string appears in the turn named for it, typing keeps `1 2 3 ?` in the draft, `?` opens help only on the empty draft, the second Esc draws `Enter to type`, a bare `1` changes nothing, two Ctrl+D presses close the screen and the transcript stays empty. FAIL if the screen opens on another tab, a typed character is swallowed, a tab changes or help opens while the draft holds text, `?` fails to open help on the empty draft, the composer text differs, a bare `1` acts, one Ctrl+D leaves, or the transcript holds a message.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Open the bots screen and show me it starts on Chat with the composer taking what I type, that a message can start with a digit, and that two Ctrl+D presses leave.`

Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **Screen size.** Open the terminal at 100 columns by 30 rows or larger. Under three rows, or where a key line does not fit the width, the welcome block folds to the single line `? help`, so a smaller screen cannot show the strings this scenario reads.

### Commands

Run from the repository root in a POSIX shell. One block, five turns.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot.
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-chat" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
echo "screen exit=$?"
# 3. Read the conversation file the screen would have written to: it typed and cleared, and sent nothing.
pbots chat pb-chat --transcript --json; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the first frame opens on Chat

- Expected: once the first status and chat reads have landed, the tab row names `1 Activity`, `2 Inbox`, `3 Routines` and `4 Chat`, `4 Chat` is drawn in the active tab's role, and the body below is the Chat pane carrying the welcome block and the composer.
- Expected: the welcome block's heading reads `pb-chat · 1 bot ready`, and the line under it reads `No run yet`.
- Expected: the key lines read `type + Enter` beside `send to pb-chat`, `Alt+1 2 3` beside `Activity Inbox Routines`, `?` beside `every key`, `Esc /` beside `command menu`, and `click` beside `any tab, row, button`.
- Expected: the composer reads `❯   Message pb-chat`, the prompt glyph and the hint after the caret cell.

### Turn 2 -- typing `1 2 3 ?` keeps every character in the draft

- Expected: the composer reads `❯ 1 2 3 ?`, so every key landed in the draft, digits included.
- Expected: the tab row still marks `4 Chat`, no other tab opens, no help panel is drawn, and the welcome block stays, because a draft is not a turn.

### Turn 3 -- Ctrl+U clears the draft and `?` opens help

- Expected: after Ctrl+U the draft is gone and the composer reads `❯   Message pb-chat` again, with the screen still typing.
- Expected: then `?` opens the help panel, whose Chat key list holds the row `Ctrl+U clear` with its description `Clear the whole draft and keep it in the history`, so the key opened on the empty draft.

### Turn 4 -- Esc closes help, Esc again leaves typing, and a bare `1` does nothing

- Expected: the first Esc closes the help panel and the composer still reads `❯   Message pb-chat`, so the screen is still typing with an empty draft.
- Expected: the second Esc leaves typing and the composer reads `❯ Enter to type`.
- Expected: `1` leaves the frame unchanged: the Chat pane stays, the tab row still marks `4 Chat`, and the composer still reads `❯ Enter to type`.
- Expected: the source agrees with the frame. The main context binds `Alt+1` to `Alt+4` and the bracket keys for tabs, and the only digit row is the overlay's `1-9 pick`, so a bare `1` in the main context matches no row and resolves to no action.

### Turn 5 -- Ctrl+D twice leaves the screen

- Expected: the first Ctrl+D draws `Second Ctrl+D quits` on the status bar and the screen stays.
- Expected: the second Ctrl+D, pressed inside the two seconds the hint stands, closes the screen and returns to the shell, with `screen exit=0`.
- Expected: the transcript read prints a JSON object whose `"messages"` array is empty, with `exit=0`, because the screen typed a draft, cleared it and sent nothing.

### Expected

- The launch frame carries `pb-chat · 1 bot ready`, `No run yet`, the five key lines, the active `4 Chat` tab and `❯   Message pb-chat`.
- Turn 2 keeps `1 2 3 ?` in the draft with no tab change and no help panel.
- Turn 3 clears the draft and opens the key list with its `Ctrl+U clear` row.
- Turn 4 returns the composer to `❯ Enter to type`, and a bare `1` changes nothing.
- Turn 5 draws `Second Ctrl+D quits`, then closes the screen with `screen exit=0` and an empty transcript.

### Evidence

Each turn's screen text as it appeared: the launch frame in full, the composer row after every key in turn 2, the composer row and the `Ctrl+U clear` row of the key list after Ctrl+U and `?`, the composer row after each Esc and the unchanged frame after `1`, the status bar after the first Ctrl+D, the shell prompt with `screen exit=0`, and the transcript JSON with its empty `messages` array and its `exit=0`. The whole terminal transcript of the command block, with every `exit=` line, is the record of the run.

### Pass / Fail

- **Pass**: every string named for turn 1 is on the launch frame, the draft holds `1 2 3 ?` with the Chat tab still active and no help panel, Ctrl+U empties the composer, `?` on the empty draft opens the key list with its `Ctrl+U clear` row, the first Esc closes it, the second Esc draws `Enter to type`, `1` changes nothing, and two Ctrl+D presses close the screen with `screen exit=0` and an empty transcript.
- **Fail**: the screen opens on another tab, a typed character is swallowed, a tab changes or help opens while the draft holds text, `?` does not open help on the empty draft, the composer text differs, a bare `1` acts, one Ctrl+D leaves, or the transcript holds a message.
- **Skip**: only when no interactive terminal is available, `cargo` is missing, or the release binary fails to build, naming which of the three is the blocker.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is absent. Read the crate list in the phase 003 spec.
2. A compile error: read the error and the file it names before running the screen again.
3. The welcome block reads `? help`: the pane is under three rows or a key line does not fit. Resize to 100x30 or larger.
4. The welcome block reads `Loading the conversation.`: the first chat read has not landed. Wait for the next frame.
5. The screen opens on another tab: read `start_state` and its `active_tab` and `start_on_chat` fields.
6. The composer reads `❯ Enter to type` at launch: the start-up choice did not enter typing. Read the start-up branch that sets `ChatMode::Typing`.
7. A digit in turn 2 changes the tab: a row matches the digit ahead of the printable row. Read the Chat rows in `keys/chat.rs`.
8. `?` opens help with text in the draft: the row lost its empty-draft condition. Read the `?` row in `keys/chat.rs`.
9. One Ctrl+D leaves the screen: the hint was already armed by a press the operator did not intend, or the two presses were more than two seconds apart. Read the exit arm and the hint lifetime.
10. The transcript holds a message: a key sent the draft. Read the send row and the keys the run pressed.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/startup-chat-first.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs` | The start-up state |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The composer's typing mode |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/shell.rs` | The help close |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs` | The exit hint |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/` | The typing rows, the empty-draft help row, the exit row and the overlay's digit row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | The heading, the last-run line and the key lines |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The `Message <bot>` and `Enter to type` composer lines |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | The four tabs and the active cell |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/help_panel.rs` | Draws the key list the `?` opens |

The four tabs, the bracket pair and `Ctrl+D` are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/spec.md:205]. Digits picking only inside an overlay is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/spec.md:206]. The start-up state is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs:549], the typing choice at start-up is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:322], and the exit hint is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs:42].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-059
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/startup-chat-first.md`
