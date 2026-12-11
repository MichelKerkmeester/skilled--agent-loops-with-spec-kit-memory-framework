---
title: "BOT-060 -- The welcome block, the first run page and the bot last chatted with"
description: "This scenario proves that a repository with no bot greets the Chat tab with `No bots in this repository yet.` and a list tab with the first run check page titled `Your AI teammate`, that a first visit with two enabled bots chooses one silently and keeps the picker closed, and that after a chat with the other bot the screen opens on the bot last chatted with."
version: 1.0.5.0
---

# BOT-060 -- The welcome block, the first run page and the bot last chatted with

This document is the execution contract for `BOT-060`. It names the verbs, the records and the requirement it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world whose checkout holds a config and no bot. The first visit opens the Chat tab on the welcome block for a repository with no bot, and `Alt+1` shows the first run check page the list tabs draw instead of rows. The operator leaves the screen, adds two bots of one shape, commits them and enables both, and opens the screen again: one bot is chosen without the picker opening, the first of the two sorted ids. The operator opens the picker, moves the mark to the second bot, chooses it and sends `hi`; the stub executor answers `stub done`. The third visit opens Chat on the bot last chatted with, with the conversation drawn and the picker closed. The operator then reads the conversation from the CLI.

A separate visit uses `--skilled-tree /nonexistent-tree`. Its failed status read must appear on Activity, Inbox and Routines, and Chat must show the error instead of its no-bot welcome.

### Why This Matters

The empty state is the first screen a new operator sees, so a wrong greeting is the first thing they read. The Chat welcome has to say there is no bot and name the one command that writes one, and the list tabs have to show how far the setup got rather than an empty list. The silent first choice matters because a picker that opens uninvited takes the keys before the operator has read anything, while a screen that talks to no bot at all is a dead end. The last-bot record is what makes reopening the screen a return to a conversation instead of a restart, so a screen that opens on the wrong bot breaks the one piece of memory the operator can check by hand.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the no-bot welcome on Chat, the first run check page on Activity, the silent first choice with two enabled bots and the reopening on the bot last chatted with.
- Real user request: `Show me what the screen says before any bot exists, and that it remembers the bot I talked to last.`
- Prompt: `Show me what the screen says before any bot exists, and that it remembers the bot I talked to last.`
- Expected execution process: build the release binary, open the screen on a world with no bot, read the welcome, press `Alt+1` and read the first run page, leave, add two bots and commit and enable them, reopen the screen, open the picker with `Esc` then `b`, choose `pb-two` with `Down` and `Enter`, press `Enter`, type `hi` and send it, leave, open the screen a third time, then read the conversation with the CLI.
- Expected signals: the Chat welcome reads `No bots in this repository yet.` and `Create one with /bots:create.`; the Activity pane draws the page's title `Your AI teammate`, the sentence `No bot in this repository yet.`, the check lines `bots CLI answered the status read`, `status index built` and `bot none installed`, and the setup line `bots setup sets up this repository and its first bot.`; the second visit names `pb-chat · 2 bots ready` with the picker closed; the picker marks `pb-chat` then `pb-two` under the pane title `choose a bot`; the reply `stub done` lands and the third visit reads the pane title `pb-two · 2 messages` with the conversation drawn and no picker.
- Desired user-visible outcome: the operator sees an empty state that says what is missing and what closes it, and comes back to the conversation they left, on the bot they last talked to.
- Pass/fail: PASS if the welcome names the no-bot lines on the first visit, the first run page draws its title, checks and setup line, the second visit chooses one bot silently, the picker moves the mark from `pb-chat` to `pb-two`, the reply lands, and the third visit opens on `pb-two`. FAIL if the welcome greets a bot that does not exist, the page drops its title or its setup line, the picker opens uninvited, the chosen bot is not the last one chatted with, or the conversation is missing on the third visit.
- Additional pass rule: PASS if the failed status error appears on Activity, Inbox, Routines and Chat, the three data panes do not stay on `Loading`, and Chat does not say `No bots in this repository yet.`

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me what the screen says before any bot exists, and that it remembers the bot I talked to last.`

> **A real terminal.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **One stub reply.** The stub executor at `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor` answers every chat send with the one-line reply `stub done`, so the reply's text is fixed whatever the clock.

### Commands

Run from the repository root in a POSIX shell. One block, nine checks; each `pui` line opens the live screen and holds the turns its comment names.

```bash
# 1. Build the binary once, then a throwaway world with a config and no bot.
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
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pui_missing_tree() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree /nonexistent-tree "$@"; }
# 2. Capture the first line of the failed status read, then open the UI with that missing tree.
STATUS_ERROR="$(penv "$NODE" /nonexistent-tree/.skilled/bin/bots.cjs status --json --repo "$W/checkout" 2>&1)"; STATUS_EXIT=$?
STATUS_LINE="$(printf '%s\n' "$STATUS_ERROR" | sed -n '1p' | sed 's/^bots: //')"
ERROR_LINE="bots: status --json exited $STATUS_EXIT: $STATUS_LINE"
printf 'expected status error: %s\n' "$ERROR_LINE"
pui_missing_tree; echo "failed-read ui exit=$?"
# On that screen, inspect Chat first, then press Alt+1, Alt+2 and Alt+3 for the read panes. Press Ctrl+D twice to leave.
# 2. Turn 1: open the screen on the repository with no bot. The Chat tab holds the welcome block.
#    Read it, then press Alt+1 for turn 2, and press Ctrl+D twice to leave.
pui
# 3. Turn 3: add two bots of one shape, commit them and enable both.
mkdir -p "$W/checkout/bots/pb-chat" "$W/checkout/bots/pb-two"
printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
printf -- '---\nid: pb-two\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-two/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "two chat bots"
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
pbots enable pb-two >/dev/null 2>&1; echo "exit=$?"
# 4. Turn 4: open the screen again. One bot is chosen and the picker does not open.
#    Press Esc then b for turn 5, choose pb-two with Down and Enter, then press Enter, type hi
#    and press Enter to send it for turn 6, and press Ctrl+D twice to leave.
pui
# 5. Turn 7: open the screen a third time. The chosen bot is pb-two, the last one chatted with.
#    Read the conversation, then press Ctrl+D twice to leave.
pui
# 6. Turn 8: read the conversation the screen wrote.
pbots chat pb-two --transcript --json; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui pui_missing_tree
```

### Turn 0 -- a failed status read reaches each pane

- Command: `bots-ui --repo "$W/checkout" --skilled-tree /nonexistent-tree`.
- Expected: the Chat tab shows the status error line printed above as `expected status error`, not `No bots in this repository yet.`. After `Alt+1`, `Alt+2` and `Alt+3`, Activity, Inbox and Routines each show `No rows yet. The last read failed.` followed by the same `ERROR_LINE`; none remains on `Loading`. `Ctrl+D` twice leaves and the UI command exits 0.

### Turn 1 -- the welcome block with no bot

- Expected: the Chat tab centres the welcome block: `No bots in this repository yet.`, then `Create one with /bots:create.`, then the key lines `Alt+1 2 3` naming `Activity Inbox Routines`, `?` naming `every key`, `Esc /` naming `command menu` and `click` naming `any tab, row, button`. No `type + Enter` line draws, because no bot is chosen.

### Turn 2 -- the first run check page on Activity

- Expected: after `Alt+1` and the first status read, the Activity pane draws the page from its first row: the title `Your AI teammate`, the sentence `No bot in this repository yet.`, the check lines `bots CLI answered the status read` and `status index built` drawn with the done mark, the check line `bot none installed` drawn with the scheduled mark, the nested command `/bots:create to write the first one` under it, and the setup line `bots setup sets up this repository and its first bot.`, which the page keeps at every height.
- Expected: `Ctrl+D` twice leaves; the first press draws `Second Ctrl+D quits` on the status bar.

### Turn 3 -- two bots of one shape, committed and enabled

- Expected: each `pbots enable` line prints `exit=0`, and the quiet commit prints nothing.

### Turn 4 -- one bot is chosen and the picker does not open

- Expected: once the first status read lands, the Chat pane's welcome names the chosen bot: the heading `pb-chat · 2 bots ready` with `No run yet` under it, and the send line `type + Enter` naming `send to pb-chat`. The composer hint names `Message pb-chat`, because the composer takes the keys at start-up. The picker does not open: the pane title names the bot rather than `choose a bot`, and no picker row draws. The chosen bot is `pb-chat`, the first of the two sorted ids, because no chat record exists yet.

### Turn 5 -- the picker chooses pb-two

- Expected: after `Esc`, the composer hint reads `❯ Enter to type`. After `b`, the pane title reads `choose a bot` and the picker draws the bot rows with the mark on `pb-chat`, `pb-two` under it, and the note `The bot you pick is the default bot of its own conversation.` After `Down`, the mark sits on `pb-two`. After `Enter`, the picker is closed: the welcome names `pb-two · 2 bots ready` with `No run yet` under it, the send line names `send to pb-two`, the composer hint reads `❯ Enter to type`, and the pane title reads `pb-two · 0 messages`.

### Turn 6 -- hi goes to pb-two and the reply lands

- Expected: after `Enter`, the composer hint names `Message pb-two`. Typing `h` and `i` draws the draft `hi` on the composer row. `Enter` sends: the working line names `pb-two · working…` where the reply will sit, the composer draws no hint while the send is out, and the pane title reads `pb-two · 0 messages · working`. When the send lands, the transcript read brings the conversation back: the turn `▎ hi` with its facts line, the reply `● stub done` with its own, and the pane title `pb-two · 2 messages`.
- Expected: `Ctrl+D` twice leaves; the first press draws `Second Ctrl+D quits` on the status bar.

### Turn 7 -- the screen reopens on the bot last chatted with

- Expected: the screen opens on Chat with no picker, and the composer takes the keys at start-up, so its one row reads `❯   Message pb-two` and the status bar names `Enter send` and `Esc leave`. Once the transcript read lands, the transcript draws the conversation `▎ hi` and `● stub done`, and the pane title on the chat pane's first row names `pb-two` and `2 messages`, gaining the conversation's own title as `pb-two · hi · 2 messages` when the conversation list read lands, because the list read names the title a conversation takes from its first message. No welcome block draws, because the conversation holds turns. The chosen bot is `pb-two`, the one the send recorded as the last chatted with.
- Expected: `Ctrl+D` twice leaves.

### Turn 8 -- the CLI reads the conversation the screen wrote

- Expected: the JSON object names `conversationId` `pb-two` and holds two messages, the human turn `hi` and the bot reply `stub done`, with `exit=0`.

### Expected

- The failed-tree UI prints `failed-read ui exit=0`, shows the same status error on all four tabs, and never shows `Loading` in Activity, Inbox or Routines or `No bots in this repository yet.` in Chat.
- `No bots in this repository yet.` and `Create one with /bots:create.` on the first visit's Chat welcome, with no `type + Enter` line.
- The first run page on `Alt+1`: `Your AI teammate`, `No bot in this repository yet.`, the three check lines with `bot none installed` drawn scheduled, the nested `/bots:create to write the first one`, and the setup line.
- `exit=0` from both enables on turn 3.
- The second visit names `pb-chat · 2 bots ready`, hints `Message pb-chat`, and opens no picker.
- The pane title `choose a bot` while the picker is open, the picker's rows marked `pb-chat` then `pb-two`, and its note.
- The working line, then `▎ hi` and `● stub done` with the pane title `pb-two · 2 messages`.
- The third visit names `pb-two` in the pane title and the composer hint, draws the conversation, and opens no picker.
- The CLI transcript read names `pb-two` and holds `hi` and `stub done`.

### Evidence

The failed-read expected error line, all four error panes and the failed-tree UI exit, then the normal screen visits, the enable lines and exits, the last visit's pane title and transcript, and the JSON transcript read with its exit.

The three screen visits with their turns read off the screen, both enable lines with their exits, the third visit's pane title and transcript, and the JSON transcript read with its exit. Every quoted line is checked in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs` and in the files the anchors table names.

### Pass / Fail

- **Pass**: the welcome names the no-bot lines, the first run page draws its title, checks and setup line, the second visit chooses `pb-chat` silently, the picker moves the mark to `pb-two` and chooses it, the reply lands, and the third visit opens on `pb-two` with the conversation drawn.
- **Fail**: the welcome greets a bot that does not exist, the page drops its title or its setup line, the picker opens uninvited on the second or third visit, the chosen bot on the third visit is not the one the send recorded, or the conversation read holds no turns.
- **Failed-read pass**: Activity, Inbox, Routines and Chat all show the status error, the three data panes do not stay on `Loading`, and Chat does not claim that no bots exist.
- **Skip**: only when no interactive terminal is available to run the live screen, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker.

### Failure Triage

1. `error: manifest path ... does not exist`: phase 003 has not landed. Read the crate list in the phase 003 spec.
2. The first visit's welcome reads `No bot chosen.` or names a bot: a bot folder or a stale status read leaked into the world. Read the no-bot form in `welcome.rs` and rebuild the world fresh.
3. `Alt+1` keeps drawing `Loading activity…`: the first status read never landed. Leave the screen, run `pbots status --json` by hand and read its refusal.
4. The page's title or setup line is missing: the first run body changed. Read `first_run.rs` and restore the title row and the line the page keeps at every height.
5. The picker opens on the second visit: the start-up choice is broken. Read `chat_first_choice` in `update/chat.rs` and its `start_on_chat` branch.
6. The third visit opens `pb-chat`: the send did not record the last bot, or the record does not read. Read the send's record call in the CLI's chat verb and the checkout scope of `pbots status --json`.
7. The working line never becomes a reply: the stub executor is not on PATH. Read the `penv` PATH line and check the stub folder holds the `codex` stand-in.
8. The transcript read prints no messages: the screen sent to another conversation id. Read the conversation the send names in the CLI and compare it with the read's id.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/startup-welcome-and-last-bot.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | The welcome block's forms, its key lines and the folded line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | Copies the initial status error to Activity, Inbox and Routines |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/error_body.rs` | Draws the failed-read text and first error line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs` | Composes the status failure line from the command exit and stderr |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs` | The first run page's title, checks, nested command and setup line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The start-up choice and the send |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | The picker |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs` | The exit hint |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | The key rows the turns press: `Alt+1`, `Esc`, `b`, `Down`, `Enter`, `h`, `i`, `Ctrl+D` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/picker_row.rs` | The picker's bot rows and its note |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The pane title that names the bot and the message count, and reads `choose a bot` while the picker is open, drawn as plain text on the pane's first row, because the open chat pane draws no rule |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The hints `Enter to type` and `Message <bot>`, and no hint while a send is out |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line drawn where the reply will sit |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The marks a human turn and a reply open on |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor/codex-stub.cjs` | The stub reply `stub done` |

The welcome block's forms and its key lines are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:190]. The first run page's plain lines and its kept setup command are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:132]. The last-bot record and the start-up choice are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:164].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-060
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/startup-welcome-and-last-bot.md`
