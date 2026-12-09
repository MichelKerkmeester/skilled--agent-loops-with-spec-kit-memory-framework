---
title: "BOT-062 -- A send out draws the working line and a refusal holds the composer"
description: "This scenario proves that a send out draws the working line with its spinner and its elapsed count while the composer draws no hint and a second Enter sends nothing, that the reply lands when the stand-in executor answers after eight seconds, and that a bot dropped from the checkout while the screen is open refuses the next send, keeps the draft, draws the refusal and its next step on the notice row, and holds the composer at rest with `Enter` unbound."
version: 1.0.5.0
---

# BOT-062 -- A send out draws the working line and a refusal holds the composer

This document is the execution contract for `BOT-062`. It names the keys, the drawn rows and the composer states it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator sends one line to a chat bot whose stand-in executor waits eight seconds before it answers. While the send is out the transcript's one line is the working line, which steps a spinner a quarter second at a time and counts the seconds since the send, the composer draws no hint, and a second Enter sends nothing. When the answer lands the two turns replace the working line and the composer offers the line again, and a read of the throwaway state root holds both turns. The operator then drops the bot from the checkout in a second shell while the screen stays open and sends again: the runtime refuses the send as `bot-unknown`, the notice row draws the refusal and the next step, the draft is kept, and once the composer is at rest it draws the refusal in place of the draft and `Enter` is unbound.

### Why This Matters

A send that takes seconds is the one moment a chat screen can invite a mistake: a composer that keeps its hint asks for a second Enter that cannot send, and a transcript that hides the wait reads as a dead screen. The working line answers both by standing where the reply will stand, naming the bot and counting the cost of the wait, and the composer's empty row is the honest half of the same fact. The held side matters because a refusal no typed line can fix must not leave an operator typing into a row that cannot send: the words in the composer's place, the sentence on the notice row and the next step under it all have to come from the refusal itself, and Enter has to stand down until the hold is lifted.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the working line, the silent composer and the dead second Enter while a send is out, the reply that lands, and the words, the notice sentence, the next step and the unbound Enter row a held composer's refusal carries.
- Real user request: `Send my bot a slow question and show me it is working while it waits, then show me what the composer does once the bot is gone.`
- Prompt: `Send my bot a slow question and show me it is working while it waits, then show me what the composer does once the bot is gone.`
- Expected execution process: build the world with a stand-in executor that answers after eight seconds, open the screen, send `slow one`, watch the working line and the composer while the send is out, wait for the reply, drop the bot from the checkout in a second shell while the screen stays open, send again, then leave typing.
- Expected signals: the working line draws a spinner frame and `pb-chat · working…` with the elapsed seconds while the composer's row holds the prompt alone and a second Enter sends nothing, the reply `● done after a pause` lands after about eight seconds, the stored conversation holds both turns, and after the drop the refused send keeps the draft while the next poll's read is refused with the notice row reading `✗ pb-chat is not a bot in this repository. · Esc r retry` over `Press b to choose another bot, or run /bots:create.`, and the send's own line, `✗ bots: bot-unknown: pb-chat · Enter sends it again`, passes for the frame before that poll, and at rest the notice row reads `✗ pb-chat is not a bot in this repository. · r retry` while the composer reads `❯ bot-unknown: pb-chat` and the status bar offers no `Enter type`.
- Desired user-visible outcome: the operator sees the wait counted where the reply will stand, sees the composer stand down while it waits, and sees a refused send keep the draft and say what to do next.
- Pass/fail: PASS if the working line counts the send out while the composer draws no hint and a second Enter sends nothing, the reply lands, and the dropped bot's send is refused with the notice sentence, the next step, the kept draft and the held composer at rest. FAIL if the composer keeps its hint while the send is out, a second Enter sends a line, the reply never lands, the refused send drops the draft or appends a turn, or the held composer still offers `Enter type`.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Send my bot a slow question and show me it is working while it waits, then show me what the composer does once the bot is gone.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **Executor stand-in.** This scenario writes its own executor at `$W/bin/codex`, ahead of the shipped stub on PATH, because the shipped stub answers at once and the scenario needs a send that stays out. The stand-in answers `--version`, reads the prompt from stdin and discards it, waits eight seconds and prints `$W/reply.md`, so no model is called.

> **Two shells.** Turns 1 to 6 run in one `pui` session and turn 7 leaves it and reads the state root. Turn 5 drops the bot from a second shell while the screen stays open: step 1 echoes the world path, and the second shell sets `W` to it before running the drop line printed in turn 5.

### Commands

Run from the repository root in a POSIX shell. One block, seven turns: the block builds the binary once, opens the screen twice, and reads the conversation and the source between the two sessions. The second block removes the world.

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
# 2. Write the stand-in reply the chat send answers with: it waits eight seconds, then prints.
printf 'done after a pause\n' > "$W/reply.md"
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\nsleep 8\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 3. Open the screen. Do turns 1 to 6 in it, then press Ctrl+D twice to leave.
pui
# 4. Turn 7: read the conversation the screen left in the throwaway state root. The drop took the bot
# out of the checkout, so the chat verb refuses its address and the stored file is the read.
CHAT="$W/state/local%2Fbots-playbook/conversations/pb-chat.jsonl"
grep -c '"role"' "$CHAT"; echo "exit=$?"
grep -o '"role":"[a-z]*","text":"[^"]*"' "$CHAT"; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the composer takes the keys on the Chat tab

- Action: open the screen and wait for the first status read to choose the bot.
- Expected: once the bot is chosen the composer holds the keys, and its one row reads `❯   Message pb-chat`.
- Expected: the welcome block above the transcript names the bot and its count, `pb-chat · 1 bot ready`, with `No run yet` under it once the conversation read has landed.

### Turn 2 -- the send goes out and the working line stands where the reply will

- Action: type `slow one` and press `Enter`.
- Expected: the draft leaves the composer and the transcript's one line becomes the working line: a spinner frame, a space, then `pb-chat · working… 0s · Esc to stop`.
- Expected: the chat pane's caption on its first row reads `pb-chat · 0 messages · working`, and the welcome block clears for as long as the send is out, so it never covers the working line.

### Turn 3 -- the send is out: the spinner steps, the composer draws no hint and Enter sends nothing

- Action: watch the working line, then press `Enter` a second time.
- Expected: the mark steps through the frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` one frame every 250 ms, and the words count the seconds since the send, `pb-chat · working… 1s · Esc to stop`, then `2s`, climbing while the stand-in sleeps.
- Expected: the composer draws no hint: its row holds the prompt `❯` alone, with no `Message pb-chat` after it.
- Expected: the second `Enter` sends nothing: the send stays out and the draft stays empty, because the `Enter send` row is bound only while no send is out.

### Turn 4 -- the reply lands after about eight seconds

- Action: wait under the working line.
- Expected: after about eight seconds the working line gives its row back and the transcript draws the operator's turn `▎ slow one` and, under a blank line, the reply `● done after a pause`, each with one muted facts line under it.
- Expected: the chat pane's caption on its first row reads `pb-chat · slow one · 2 messages`, the bot, then the conversation's own title taken from its first message, then the count, and the composer offers the line again: its row reads `❯   Message pb-chat`.

### Turn 5 -- the bot is dropped while the screen is open and the send is refused

- Action: in a second shell, set `W` to the world path step 1 printed and run `git -C "$W/checkout" rm -rq bots/pb-chat && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -qm drop; echo "exit=$?"`. Back in the screen, type `are you there` and press `Enter`.
- Expected: the drop prints `exit=0`.
- Expected: the runtime refuses the send as `bot-unknown`, so no turn is appended and the draft is kept: the composer still reads `❯ are you there`.
- Expected: the notice row reads `✗ pb-chat is not a bot in this repository. · Esc r retry`, and the row under it reads `Press b to choose another bot, or run /bots:create.` For the moment before the next poll the row may instead read the send's own line, `✗ bots: bot-unknown: pb-chat · Enter sends it again`. Either form passes.
- Expected: a second `Enter` sends the kept line again and is refused the same way, so the transcript still holds its two turns and the composer still reads `❯ are you there`.

### Turn 6 -- at rest the composer is held and Enter is unbound

- Action: press `Esc`, then press `r` to read the conversation again.
- Expected: the composer's row reads `❯ bot-unknown: pb-chat`, the refusal drawn in place of the draft.
- Expected: the read that `r` asks for is refused as `bot-unknown`, so the notice row says the refusal in words with the retry key at rest, `✗ pb-chat is not a bot in this repository. · r retry`, and the row under it reads `Press b to choose another bot, or run /bots:create.`
- Expected: the status bar names `Alt+1..4 tabs` first and keeps `↑↓ scroll`, `/ commands`, `? help`, `b bot`, `t title` and `Ctrl+D exit`, with no `Enter type`, because the main `Enter` row binds only while the composer is not held, so `Enter` does nothing. The bar no longer names `[ ] cycle` or `PgUp/PgDn page`, which still work.
- Expected: `b` opens the bot picker, the way out the next step names. Press `Esc` to close it.

### Turn 7 -- the conversation on disk holds both turns and no refused line

- Action: press `Ctrl+D`, read the hint, then press `Ctrl+D` again inside its two second window, and run the block's read of the stored conversation.
- Expected: the first `Ctrl+D` draws the exit hint at the status bar's right end and does not quit: `Second Ctrl+D quits`, or its unsent-draft form `Second Ctrl+D quits and drops the unsent draft to pb-chat` while the refused draft is kept.
- Expected: the stored conversation holds two messages, because the refused send appended nothing: the read prints `2` over `exit=0`, then the human entry `"role":"human","text":"slow one"` over the bot entry `"role":"bot","text":"done after a pause"`, over `exit=0`.

### Expected

- The working line counts the send out, its spinner stepping every 250 ms and its seconds climbing, while the composer draws no hint and a second `Enter` sends nothing.
- The reply `● done after a pause` lands after about eight seconds and the stored conversation holds both turns.
- After the drop, the refused send keeps `are you there` and a second `Enter` sends it again into the same refusal, so the notice row reads `✗ pb-chat is not a bot in this repository. · Esc r retry` over `Press b to choose another bot, or run /bots:create.`, with the send's own line, `✗ bots: bot-unknown: pb-chat · Enter sends it again`, passing for the frame before that poll, and at rest the row reads `✗ pb-chat is not a bot in this repository. · r retry` over the same step.
- At rest the composer reads `❯ bot-unknown: pb-chat` and the status bar offers no `Enter type`.

### Evidence

Copy the frame at five decisive moments: the working line with its spinner and elapsed count while the composer holds the prompt alone, the two turns after the reply lands, the refused send with the draft kept and the send's own line on its notice row for the frame before the next poll, the failed read's sentence with the step under it, and the held composer at rest with its status bar. Keep the build's `exit=0`, the drop's `exit=0` and the stored conversation's two messages, which the refused send did not grow.

### Pass / Fail

- **Pass**: the working line counts the send out while the composer draws no hint and a second `Enter` sends nothing, the reply lands, the stored conversation holds both turns, the refused send keeps the draft and a second `Enter` sends it again into the same refusal, the failed read draws the sentence and the next step, the send's own line with `Enter sends it again` passes for the frame before that poll, and the held composer at rest reads `❯ bot-unknown: pb-chat` with no `Enter type` on the status bar.
- **Fail**: the composer keeps its hint while the send is out, a second `Enter` sends a line, the reply never lands, the stored conversation misses a turn, the refused send drops the draft or appends a turn, or the held composer still offers `Enter type`.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate list in the phase 003 spec before running any turn.
2. The screen opens on the no-bot welcome and stays there: the first status read failed or lists no bot. Read the status read the screen issues and confirm the checkout lists `pb-chat`.
3. The working line never draws and the composer keeps its hint: the send never went out. Read the send effect the screen issues and confirm the executor at `$W/bin/codex` is the one first on PATH.
4. The working line draws no elapsed count: the send's clock never started. Read the send's start time and the elapsed label the working line formats from it.
5. A second `Enter` sends a second line: the `Enter send` row lost its no-send condition. Read the row in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` and confirm it binds only while no send is out.
6. The reply never lands and the send stays out past the eight seconds: the stand-in never printed. Run `cat "$W/reply.md"` and confirm the reply file exists and the stand-in prints it.
7. The send after the drop is answered: the drop was not committed, so the checkout still defines the bot. Run `git -C "$W/checkout" log --oneline -1` and confirm the `drop` commit.
8. The composer at rest shows the draft instead of `bot-unknown: pb-chat`: the refusal was not one the composer holds for. Read `HELD_REASONS` and `chat_held` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/composer-held-and-sending.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | Draws the working line, its spinner mark and the elapsed count |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | Draws the composer's hint, drops it while a send is out and draws the held refusal in its place |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | Draws the pane title's count and the working word |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | Draws the welcome block the pane shows before the first send |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | Assembles the chat pane: the welcome block, the notice row, the step row and the composer |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | Holds the send in flight, the held-composer words and the refusal's next step |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The EnterText guard a held composer refuses |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | Binds `Enter send` while no send is out and the main `Enter` row while the composer is not held |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs` | Holds the spinner frames and the glyphs the turns and the notice draw |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | Ticks the working mark every 250 ms while a send is out |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | Asserts a held composer offers no typing and keeps its step |

The spinner frames and the 250 ms tick are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/spec.md:119]. The working line, the pane title and the composer's rules are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:133]. The main `Enter` row with no `Enter type` while the composer is held is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md:228].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-062
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/composer-held-and-sending.md`
