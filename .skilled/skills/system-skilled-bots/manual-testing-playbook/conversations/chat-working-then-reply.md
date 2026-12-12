---
title: "BOT-078 -- A send out draws the working line and the waiting draft sends once the reply lands"
description: "This scenario proves that a send out draws the working line with its spinner and its elapsed count while the composer draws no hint and Enter sends nothing, that a line typed meanwhile waits as the queued row above the composer and keeps its text, that the whole reply lands at once after about six seconds with the sender line under the operator's turn, and that the waiting line sends itself as the second turn the moment the reply lands."
version: 1.0.5.0
---

# BOT-078 -- A send out draws the working line and the waiting draft sends once the reply lands

This document is the execution contract for `BOT-078`. It names the keys, the drawn rows and the composer states it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator sends one line to a chat bot whose stand-in executor waits six seconds before it answers. While the send is out the transcript's one line is the working line, which steps a spinner a quarter second at a time and counts the seconds since the send, and the composer draws no hint. The operator types a second line meanwhile: `Enter` holds it on the row above the composer as the one line waiting behind the send, and sends nothing while the send is out. When the answer lands it lands whole, the working line goes, and the waiting line goes out by itself as the second turn. A read of the throwaway state root then holds both exchanges in order.

### Why This Matters

A send that takes seconds is the one moment a chat screen can invite a mistake: a composer that keeps its hint asks for a second Enter that cannot send, and a transcript that hides the wait reads as a dead screen. The working line answers both by standing where the reply will stand, naming the bot and counting the cost of the wait. The draft half matters because an operator who keeps writing while the bot works must not lose the words when the reply lands: `Enter` holds the line as one queued row, that row keeps its text through the landing, and the landing sends it as the next turn, while a second `Enter` can never start a send of its own because one line waits at a time. The reply landing whole is the third fact, because this chat streams no tokens: an operator watching the transcript needs the whole reply to replace the working line in one step, never in pieces.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the working line, the silent composer and the `Enter` that sends nothing while a send is out, the line that waits on the row above the composer meanwhile, the reply that lands whole when the stand-in answers, and the second turn that waiting line becomes without another `Enter`.
- Real user request: `Send my bot a check and show me it is working while it waits, keep my next line typed meanwhile, and send it once the reply lands.`
- Prompt: `Send my bot a check and show me it is working while it waits, keep my next line typed meanwhile, and send it once the reply lands.`
- Expected execution process: build the world with a stand-in executor that answers after six seconds, open the screen, send `check main`, watch the working line and the composer while the send is out, type `and the release notes` and press `Enter` to hold it as the queued line, wait for the reply and the second send it starts, press `Enter` again on the empty composer, wait for the second reply, then leave the screen and read the conversation.
- Expected signals: the working line draws a spinner frame and `pb-chat · working… 0s · Esc to stop` with the frames stepping every 250 ms and the seconds climbing, the composer's row holds the prompt alone and the status bar swaps its `Enter send` label for `Enter queue` while the send is out, a second `Enter` sends nothing and holds the line on the row above the composer as `  queued · and the release notes`, the reply `● Checked the three merges. All green.` lands whole after about six seconds under the operator's turn `▎ check main` with `  <account> → pb-chat · now` under it, the queued row goes and its line goes out as the second turn the moment that reply lands, the caption on the pane's first row counts `pb-chat · check main · 4 messages` once both exchanges have landed, and the transcript read holds four messages in order.
- Desired user-visible outcome: the operator sees the wait counted where the reply will stand, sees the line they typed meanwhile wait on the row above the composer and go out as the next turn, and sees both exchanges in the conversation on disk.
- Pass/fail: PASS if the working line counts the send out while the composer draws no hint and `Enter` sends nothing, the line typed meanwhile waits as the queued row, keeps its text and survives the reply landing to go out as the second turn on its own, the reply lands whole, and the transcript read holds both exchanges. FAIL if the composer keeps its hint while the send is out, an `Enter` during the send starts a second send while the first is out, sends the line out of order or loses it, the queued row never goes out, the reply never lands or lands in pieces, or the transcript read misses an exchange.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Send my bot a check and show me it is working while it waits, keep my next line typed meanwhile, and send it once the reply lands.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **Executor stand-in.** This scenario writes its own executor at `$W/bin/codex`, ahead of the shipped stub on PATH, because the shipped stub answers at once and the scenario needs a send that stays out. The stand-in answers `--version`, reads the prompt from stdin and discards it, waits six seconds and prints `$W/reply.md`, so no model is called.

### Commands

Run from the repository root in a POSIX shell. One block, seven turns: the block builds the binary once, writes the stand-in, opens the screen once and reads the conversation after it. The second block removes the world.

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
# 2. Write the stand-in executor: it answers --version, reads the prompt from stdin and discards it, waits six seconds, then prints the reply.
printf 'Checked the three merges. All green.\n' > "$W/reply.md"
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\nsleep 6\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 3. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 4. Turn 7: read the conversation the screen left in the throwaway state root.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens with the bot chosen and the composer holding the keys

- Action: open the screen and wait for the first status read to choose the bot.

```text
pb-chat · 1 bot ready
No run yet
```

- Expected: the two rows above are the welcome block's heading, centred over the transcript, with its key lines under it: `type + Enter`, `Alt+1 2 3`, `?`, `Esc /` and, while the mouse is captured, `click`.
- Expected: the composer holds the keys, and its one row reads `❯   Message pb-chat`.

### Turn 2 -- the send goes out and the working line stands where the reply will

- Action: type `check main` and press `Enter`.

```text
⠋ pb-chat · working… 0s · Esc to stop
```

- Expected: the draft leaves the composer and the transcript's one line becomes the working line: a spinner frame, a space, then `pb-chat · working… 0s · Esc to stop`.
- Expected: the caption on the pane's first row reads `pb-chat · 0 messages · working` and the welcome block folds for as long as the send is out.
- Expected: the composer draws no hint: its row holds the prompt `❯` alone, with no `Message pb-chat` after it.
- Expected: the status bar swaps its `Enter send` label for `Enter queue`, because a typed line would wait behind the send, and keeps `Ctrl+J new line`, `Esc leave`, `? every key` and `Ctrl+D exit`.

### Turn 3 -- the draft waits as the queued line and Enter sends nothing while the send is out

- Action: type `and the release notes`, then press `Enter`.

```text
⠸ pb-chat · working… 1s · Esc to stop
  queued · and the release notes
╭─ pb-chat ───────╮
│ ❯               │
```

- Expected: the block catches one instant of the working line: the mark steps through the frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` one frame every 250 ms, and the words count the seconds since the send, `pb-chat · working… 1s · Esc to stop`, then `2s`, climbing while the stand-in sleeps.
- Expected: the typing went into the draft first, so the composer's row reads `❯ and the release notes` until `Enter`.
- Expected: the `Enter` sends nothing and holds the line instead: the draft leaves the row the operator typed it in, the row directly above the composer reads `  queued · and the release notes` in the muted ink, the composer's row holds the prompt `❯` alone, and the first send stays the only send out.
- Expected: the status bar offers no `Enter` row at all while a line waits, because one line waits at a time: it reads `Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit`.
- Expected: a transcript read the screen polls may land while the send is out, because the conversation file already holds the sent line. When it does, the operator's turn `▎ check main` draws above the working line with `  <account> → pb-chat · now` under it and the caption on the pane's first row counts it, `pb-chat · check main · 1 message · working`. Before that read lands the title reads `pb-chat · 0 messages · working`, with no title segment yet because the conversation list has not been read since the first line was appended, and neither form counts the queued line.

### Turn 4 -- the reply lands whole and the queued line goes out

- Action: wait under the working line.

```text
▎ check main
  <account> → pb-chat · now

● Checked the three merges. All green.
  pb-chat · now

⠋ pb-chat · working… 0s · Esc to stop
```

- Expected: after about six seconds the working line gives its row back and the transcript draws the two turns: the operator's `▎ check main` and, under a blank line, the reply `● Checked the three merges. All green.`, each with one muted facts line under it.
- Expected: the facts line under the operator's turn names the sender the send records, the operator's own account name, so it reads `  <account> → pb-chat · now` with `<account>` the account the screen runs under; the reply's facts line reads `  pb-chat · now`. Each facts line reads `now` while its turn is under a minute old.
- Expected: the whole reply lands at once: no row of it draws before the read the send's landing issues brings it, because this chat streams no tokens.
- Expected: the queued line leaves its row and goes out by itself: the `queued` row above the composer is gone, the composer's row holds the prompt `❯` alone, and the second working line stands under a blank line after the first exchange, counting `pb-chat · working… 0s · Esc to stop` and climbing.
- Expected: the caption on the pane's first row reads `pb-chat · check main · 2 messages · working`, or `pb-chat · check main · 3 messages · working` when the read the landing issues already holds the queued line, counting the turns that read holds and keeping the `working` word for the send the queued line started.
- Expected: the operator's turn stands on the page with no band and no raised sheet behind it, so the transcript reads as plain text inside the chat pane, and `▎` alone names the operator's turn while `●` alone names the reply.

### Turn 5 -- Enter on the empty composer holds nothing while the second send is out

- Action: press `Enter` while the second send is out.

```text
⠙ pb-chat · working… 1s · Esc to stop
❯
```

- Expected: the `Enter` sends nothing and holds nothing: the draft is empty, so no `queued` row appears above the composer, the composer's row keeps the prompt `❯` alone, and the status bar keeps `Enter queue`.
- Expected: the second send stays the only send out, because an empty draft queues nothing: the working line keeps its row with its seconds climbing, and the caption on the pane's first row reads `pb-chat · check main · 2 messages · working` until a polled read catches the queued line, then `pb-chat · check main · 3 messages · working` with `▎ and the release notes` and its sender line drawn above the working line.

### Turn 6 -- the second reply lands and the conversation holds two exchanges

- Action: wait under the working line again.

```text
▎ check main
  <account> → pb-chat · now

● Checked the three merges. All green.
  pb-chat · now

▎ and the release notes
  <account> → pb-chat · now

● Checked the three merges. All green.
  pb-chat · now
```

- Expected: after about six more seconds the second working line goes and the second exchange stands under the first in the same shapes: `▎ and the release notes` with its facts line, a blank line, then `● Checked the three merges. All green.` with `  pb-chat · now`.
- Expected: the caption on the pane's first row reads `pb-chat · check main · 4 messages` and the composer offers the line again: its row reads `❯   Message pb-chat`.
- Expected: both replies read the same words, because the stand-in prints the one reply file it wrote, so the transcript holds two exchanges, `check main` and `and the release notes`, with one reply under each.
- Expected: the first exchange's facts lines read `now` while its turns are under a minute old, then keep the age formatter's unit, `4m ago` and the like.

### Turn 7 -- the conversation on disk holds both exchanges in order

- Action: press `Ctrl+D`, read the hint, then press `Ctrl+D` again inside its two second window, and run the block's transcript read.
- Expected: the first `Ctrl+D` draws the exit hint on the status bar and does not quit: `Second Ctrl+D quits`, with no drop form, because no line is queued and no draft is unsent, the waiting line having gone out as the second turn.
- Expected: the transcript read prints `exit=0` and a JSON whose `messages` array holds four entries in order: `human` `check main`, `bot` `Checked the three merges. All green.`, `human` `and the release notes`, `bot` `Checked the three merges. All green.`.

### Expected

- The working line counts the send out, its spinner stepping every 250 ms and its seconds climbing, while the composer draws no hint and `Enter` sends nothing.
- The line typed meanwhile waits as `  queued · and the release notes` above the composer, keeps its text through the reply landing and goes out as the second turn without another `Enter`.
- The reply `● Checked the three merges. All green.` lands whole after about six seconds, the working line goes, and the facts line under the operator's turn reads `  <account> → pb-chat · now`.
- The transcript read holds four messages in order.

### Evidence

Copy the frame at four decisive moments: the working line with its spinner and elapsed count while the composer holds the prompt alone, the queued row above the composer with the dead `Enter` while the send is out, the two turns after the reply lands with their facts lines and the second working line under them, and the second exchange after the second send returns. Keep the build's `exit=0` and the transcript read with its four messages.

### Pass / Fail

- **Pass**: the working line counts the send out while the composer draws no hint and `Enter` sends nothing, the line typed meanwhile waits as the queued row, keeps its text and survives the reply landing to go out as the second turn on its own, the reply lands whole, and the transcript read holds four messages.
- **Fail**: the composer keeps its hint while the send is out, an `Enter` during the send starts a second send while the first is out, sends the line out of order or loses it, the queued line is lost or never goes out, the reply never lands or lands in pieces, or the transcript read misses an exchange.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` before running any turn.
2. The screen opens on the no-bot welcome and stays there: the first status read failed or lists no bot. Read the status read the screen issues and confirm the checkout lists `pb-chat`.
3. The working line never draws and the composer keeps its hint: the send never went out. Confirm the executor first on PATH is the stand-in at `$W/bin/codex`, which `penv` puts ahead of the shipped stub.
4. The working line draws no elapsed count: the send's clock never started. Read the send's start time and the elapsed label the working line formats from it at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/age.rs:60`.
5. A line typed during the send goes out at once or is lost: the chat rows lost their conditions. Read the `Enter send` row at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:151` and confirm `When::NotSending` is still on it, then the `Enter queue` row at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:160` and confirm `When::Sending` and `When::NotQueued` are still on it.
6. The reply never lands and the send stays out past the six seconds: the stand-in never printed. Run `cat "$W/reply.md"` and confirm the reply file exists and the stand-in prints it.
7. The queued row never goes out when the reply lands: the landing lost its second send. Read `on_chat_sent` at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:891` and the send it starts from the waiting line at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1053`.
8. The transcript read holds another count: an exchange never landed or the read named another conversation. Run the read again and compare it against the four messages the turns drew.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-working-then-reply.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | Draws the working line, its spinner mark and the elapsed count |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | Draws a turn's text and the muted facts line under it |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | Draws the draft and drops the hint while a send is out |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | Draws the pane title's conversation title, count and working word |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | Draws the welcome block the pane shows before the first send |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | Assembles the chat pane the turns draw in, with the queued row above the composer |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | Holds the send in flight, the draft the composer draws and the one line queued behind it |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The send's landing, the read it issues and the waiting line it sends |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | Binds `Enter send` while no send is out and `Enter queue` while one is |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | Ticks the working mark every 250 ms while a send is out |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | Asserts a send stays with its bot, a typed line queues while a send is out and a failed send restores its draft |

The working line's mark, words and elapsed count are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs:29]. The facts line under a turn is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:73]. The `Enter send` row bound only while no send is out is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:151] and the `Enter queue` row that holds the typed line is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:160]. The `queued` row on the line directly above the composer is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:435]. The hint the composer drops while a send is out is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs:30]. The pane title's conversation title, count and working word are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs:90]. The spinner frames are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs:152] and the 250 ms working tick is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs:31]. The send's landing, the read it issues and the waiting line it sends are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:891] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1053].

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-078
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-working-then-reply.md`
