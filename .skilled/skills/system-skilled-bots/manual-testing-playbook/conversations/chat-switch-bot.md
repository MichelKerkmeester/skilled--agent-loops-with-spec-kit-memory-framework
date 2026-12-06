---
title: "BOT-083 -- Switching bots in the chat gives each bot its own conversation"
description: "This scenario proves that `Esc` then `b` opens the bot picker over the chosen bot with the rows `❯ pb-chat` and `  pb-two` under the note `  The bot you pick is the default bot of its own conversation.`, that `Enter` on `pb-two` draws `pb-two · 0 messages` on the pane's rule with its own empty block and `❯   Message pb-two`, that choosing `pb-chat` again brings its `❯ hi one` turns back under `pb-chat · hi one · 2 messages`, that `Esc` and `Ctrl+C` in the picker keep the bot chosen before, that a typed draft crosses the switch, and that a line beginning `@pb-two` sent to `pb-chat` appends its two turns to `pb-chat`'s conversation under `pb-two`."
version: 1.0.9.0
---

# BOT-083 -- Switching bots in the chat gives each bot its own conversation

This document is the execution contract for `BOT-083`. It names the keys, the rows and the two conversations it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world holding two enabled chat bots, `pb-chat` and `pb-two`, neither of them ever run. The screen opens on the Chat tab with `pb-chat` chosen and the composer holding the keys, so the operator types `hi one` and presses `Enter` with no other key first. The operator then leaves typing, opens the bot picker, walks to `pb-two` and chooses it, and the pane draws that bot's own conversation, which is empty, with its own title on the pane's rule and its own empty block. A send there lands in `pb-two`'s file. Opening the picker once more and choosing `pb-chat` brings the first bot's two turns back, read from the file rather than held in memory. Two attempts to leave the picker without choosing leave the bot exactly as it was. A draft typed under one bot is still there after the switch, and a line beginning `@pb-two` typed in `pb-chat`'s chat is appended to `pb-chat`'s conversation under `pb-two`. The operator leaves with `Ctrl+D` twice and reads both conversations as JSON.

### Why This Matters

One composer serves every bot, so the title on the pane's rule, the transcript and the send must all move together when the picker chooses another bot. A pane that keeps the old transcript under the new title reads as a conversation that was silent when it was not, and a pane that sends to the bot it used to show delivers a message to the wrong bot with nothing on screen to say so. The picker's close keys matter for the same reason in reverse: a key that quietly retargets the composer, or that quits the screen when the operator meant to back out of a list, costs work that was never confirmed. The draft is kept across a switch by the source, and that is worth proving rather than assuming, because it means the next `Enter` sends the old bot's half-written line to the new bot. An at-bot prefix is the other place a single composer carries a line somewhere unexpected: the line is stored in the conversation the operator is looking at while the bot that answers it is named inside the text, so the facts lines and the file, not the title, are what say where it went.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the bot picker moves the chat between two bots with each bot's own transcript and empty state, that the picker's close keys keep the bot chosen before, that a typed draft crosses the switch, and that a line beginning `@pb-two` sent to `pb-chat` appends both of its turns to `pb-chat`'s conversation under `pb-two`.
- Real user request: `Show me each bot's own conversation when I switch between them, and tell me where a line that names another bot goes.`
- Prompt: `Show me each bot's own conversation when I switch between them, and tell me where a line that names another bot goes.`
- Expected execution process: build the release binary, make the world with two enabled chat bots, open the screen on the Chat tab with `pb-chat` chosen and the composer holding the keys, send `hi one`, leave typing and open the picker with `b`, walk to `pb-two` and choose it, send `hi two`, open the picker again and choose `pb-chat`, reopen the picker twice and close it with `Esc` and with `Ctrl+C` without choosing, type a draft and carry it through a switch, then send `@pb-two hi there` to `pb-chat`, leave with `Ctrl+D` twice and read both conversations as JSON.
- Expected signals: at the open the pane's title reads `pb-chat · 0 messages` with the composer row `❯   Message pb-chat`. The picker draws the title `choose a bot`, the rows `❯ pb-chat` and `  pb-two` and the note `  The bot you pick is the default bot of its own conversation.` After the pick the pane's title reads `pb-two · 0 messages` with the block heading `pb-two · 2 bots ready`, the line `No run yet` and the send line `send to pb-two`, and the composer row reads `❯   Message pb-two` once it takes the keys back. The turns `❯ hi two` and `• stub done` draw under `pb-two · hi two · 2 messages`, and `❯ hi one` comes back under `pb-chat · hi one · 2 messages` after the switch back. The same title survives `Esc` and `Ctrl+C` in the picker. The draft row `❯ draft kept` draws on `pb-two`, and the addressed turns `❯ @pb-two hi there` and `• stub done` draw under `pb-chat · hi one · 4 messages` with their facts lines naming `pb-two`. Both transcript objects name `"botId"` `pb-chat` for the first two messages and `pb-two` for the addressed pair.
- Desired user-visible outcome: the operator watches the pane change bots in one key path and reads, from the pane's title, the facts lines and the two files, which conversation each line went into and which bot answered it.
- Pass/fail: PASS if each bot draws its own title on the pane's rule, its own transcript and its own empty state, the picker's close keys keep the bot chosen before, the draft is still held after a switch, the addressed turns carry `pb-two` in their facts lines and in the file while the conversation stays `pb-chat`'s, and both reads exit 0 with the message counts above. FAIL if a transcript survives a switch, a title names another bot than the transcript, a close key changes the bot or quits the screen, the draft is gone, or the addressed line reaches `pb-chat` instead of `pb-two`.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me each bot's own conversation when I switch between them, and tell me where a line that names another bot goes.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **Executor stand-in.** `pui` and `pbots` put the shipped test executor first on `PATH`, so both bots' `runtime: {kind: cli-codex}` resolves to a stub that never calls a model. The stub answers every send with the one line `stub done`, so both bots reply with the same words and the facts lines are what tell them apart here.

> **The size matters.** Open the screen at 80 columns by 24 rows, which leaves the pane 20 text rows, the terminal's rows less the tab strip, the status bar and the pane's two rules. The composer draws between two rules from 9 text rows and as one bare row at 8 or fewer, and a terminal under 24 columns or 8 rows draws `Too small · Ctrl+D exit` alone, so the rows this scenario reads need the room.

> **A send is fast.** The stub answers in well under a second, so the working line is drawn for a frame at most and a slow eye may never catch it. The turns, the pane title and the two reads are the pass, and the working line is read from the frame that catches it.

### Commands

Run from the repository root in a POSIX shell. One block, three steps: the block builds the binary and the world once, opens the screen, and reads both conversations once the screen has exited. The second block removes the world.

```bash
# 1. Build the binary once, then a throwaway world with two chat bots.
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/checkout/bots/pb-chat" "$W/checkout/bots/pb-two" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
printf -- '---\nid: pb-two\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the second chat.\n' > "$W/checkout/bots/pb-two/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "two chat bots"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
pbots enable pb-two >/dev/null 2>&1; echo "exit=$?"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 3. Read what the scenario changed: the two conversations the turns appended to.
pbots chat pb-chat --transcript --json; echo "exit=$?"
pbots chat pb-two --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens on the chat with pb-chat chosen and the composer holding the keys

- Action: in the shell where step 1 defined `pui`, run `pui`, and look at the Chat tab once the first reads have landed.
- Expected: the screen opens on the Chat tab with `pb-chat` chosen. The start-up path takes a bot whatever the count, last chatted first, so the picker does not open on this first visit, and with no last bot recorded the choice falls to the first bot in the picker's order (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:247`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:271`).
- Expected: the title on the chat pane's top rule reads `pb-chat · 0 messages`, the chosen bot's id and the count of a conversation that holds no message. A conversation with no human line yet has no title of its own, so the rule carries the bot and the count alone, and the middle field this scenario reads from Turn 2 on appears once a human line gives the conversation its title (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs:107`, `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:1164`).
- Expected: the empty block stands on the page inside the pane's rule with the heading `pb-chat · 2 bots ready` over `No run yet`, then the send line `type + Enter` with `send to pb-chat` under it (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs:235`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs:252`).
- Expected: the composer takes the keys at start-up, so its row reads `❯   Message pb-chat`, the words a composer draws only while it holds the keys, and the two rules around it draw with the upper one ending in `pb-chat` (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs:44`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:251`).

```text
pb-chat · 0 messages

❯   Message pb-chat
```

The empty block is centred in the pane, so the fence above draws the pane's title, the block's own rows and the composer row, not four adjacent rows of one run of text.

### Turn 2 -- hi one goes to pb-chat and its reply lands

- Action: with the composer holding the keys, type `hi one` and press `Enter` once, then watch the pane until the reply lands.
- Expected: while typing, the composer draws the draft as it was typed, `❯ hi one`, and the words `Message pb-chat` give way to it.
- Expected: while the send is out, the title adds the working word and the working line stands where the reply will land, its mark one of `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, stepping every 250 ms (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs:50`).

```text
pb-chat · 0 messages · working

⠋ pb-chat is working… 0s
```

- Expected: when the send returns, both turns draw, a blank row between them keeps the reply off the message above, and the title counts two. The title reads `pb-chat · hi one · 2 messages`, because the conversation list read now gives this conversation the title its first human line gave it and the pane draws that title between the bot and the count (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs:107`, `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:1164`).

```text
pb-chat · hi one · 2 messages

❯ hi one
  <account> → pb-chat · now

• stub done
  pb-chat · now
```

- Expected: `<account>` is the operator's own account name, the name `bots` records in the message's `by` key, so the line reads the login of whoever ran the screen and not a fixed word. The age reads `now` because a turn under a minute old never counts seconds (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:61`).
- Expected: the turns stand on the page with no band or raised sheet behind them, so the operator's row ends at its last character and no pad cell closes it (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:135`).
- Expected: if a read lands while the send is still out, the operator's turn may draw alone with `· no reply yet` after its age until the reply lands (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:89`). Record which of the two the run draws.
- Expected: watch the notice row, the row directly above the composer's top rule. `bots-ui` keeps the first stderr line of a send that exited 0 as that send's warning, so the row may read `✗ [executor-audit] child stdout 10 bytes, not echoed · Enter send again` after a send that appended both messages. That line is the executor audit's own note, written by the audited spawn and not by the pane (`.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1860`). Record which state the run draws. The row reports an audit line and not a refusal, so it leaves the two messages and the count as they are.

### Turn 3 -- Esc then b opens the picker over the bot already chosen

- Action: press `Esc` once to leave typing, then press `b`.
- Expected: `b` reaches the picker only from the main context. A printable `b` while typing is the letter `b` (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:243`), and `Esc` leaves typing while keeping the draft (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:151`).
- Expected: the title on the pane's top rule gives way to the picker's own title `choose a bot` (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs:62`).
- Expected: the rows are every listed bot in the picker's order, `pb-chat` then `pb-two`, each drawn as the focus mark and the id when it is the highlighted bot, and as two spaces and the id otherwise (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs:251`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/picker_row.rs:47`). The highlight starts on the bot already chosen, so the list opens on the conversation on screen (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:410`).
- Expected: a blank row and the note follow the rows, the note saying what a pick actually does (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/picker_row.rs:26`).

```text
choose a bot

❯ pb-chat
  pb-two

  The bot you pick is the default bot of its own conversation.
```

- Expected: no composer row draws while the picker is open, because the pane gives its body to the rows, so the pane ends on the note and the conversation left behind is named nowhere on screen.

### Turn 4 -- Down and Enter choose pb-two and draw its own empty conversation

- Action: press `Down` once, so the mark moves to `pb-two`, then press `Enter`.
- Expected: `Down` walks the highlight one row and `Enter` chooses the highlighted row (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:450`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:459`).
- Expected: the choice clears the transcript of the conversation left behind before the new read is issued, so `hi one` and `stub done` never draw under `pb-two`'s title (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:329`).
- Expected: for the frame before the read lands the title names the bot alone, `pb-two`, and the block reads `pb-two · 2 bots ready` over `Loading the conversation.`.
- Expected: once the read lands the title reads `pb-two · 0 messages` and the block draws `pb-two · 2 bots ready` over `No run yet`, then the send line `type + Enter` with `send to pb-two`.
- Expected: the composer is at rest after a pick, because choosing a bot returns the pane to the main context (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:349`). Read `❯ Enter to type` first, then press `Enter` once to take the keys back, when the row reads `❯   Message pb-two`.

```text
pb-two · 0 messages

pb-two · 2 bots ready
No run yet

type + Enter   send to pb-two

❯   Message pb-two
```

The empty block is centred, and its remaining key lines, `Alt+1 2 3`, `?`, `Esc /` and, while the mouse is captured, `click`, follow the send line (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs:158`).

### Turn 5 -- hi two goes to pb-two and its reply lands

- Action: with `pb-two` chosen and the composer holding the keys, type `hi two` and press `Enter`, then watch the pane until the reply lands.
- Expected: while the send is out the title reads `pb-two · 0 messages · working` and the working line reads `⠋ pb-two is working… 0s`.
- Expected: when it lands the title counts two and the facts lines name `pb-two` under both turns. The title reads `pb-two · hi two · 2 messages`, its middle field the title that this conversation's own first human line gave it.

```text
pb-two · hi two · 2 messages

❯ hi two
  <account> → pb-two · now

• stub done
  pb-two · now
```

- Expected: the send went to `pb-two`'s own conversation, so none of it appears in `pb-chat`'s conversation, and step 3's two reads settle that by naming `pb-two` in both of this send's entries.

### Turn 6 -- opening the picker again and choosing pb-chat brings its own conversation back

- Action: press `Esc` to leave typing, then press `b`.
- Expected: the highlight starts on the bot already chosen, which is now `pb-two`, so the list opens on its second row while the first row stays unmarked (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:410`).

```text
choose a bot

  pb-chat
❯ pb-two

  The bot you pick is the default bot of its own conversation.
```

- Action: press `Up` once, so the mark moves to `pb-chat`, then press `Enter`.
- Expected: the title names the bot alone, `pb-chat`, for the frame before the read lands, then reads `pb-chat · hi one · 2 messages`.
- Expected: the two turns that were there before the switch draw again, read from the conversation file rather than held in the view, because a change of bot clears the rows and reads the chosen conversation again (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:339`).
- Expected: the age on those facts lines reads `now` while each turn is under a minute old and the formatter's own unit after that, so read the shape of the line and not the word (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:61`).

```text
pb-chat · hi one · 2 messages

❯ hi one
  <account> → pb-chat · <age>

• stub done
  pb-chat · <age>
```

### Turn 7 -- Esc and Ctrl+C in the picker keep the bot chosen before

- Action: press `b`, press `Down` once so the highlight leaves `pb-chat` for `pb-two`, then press `Esc`.
- Expected: `Esc` closes the picker and keeps the bot chosen before, so the title still reads `pb-chat · hi one · 2 messages` and the transcript still holds `hi one`. The reducer's own words for the arm are that the bot chosen before is kept (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:716`).
- Action: press `b` again, press `Down` once, then press `Ctrl+C` once.
- Expected: `Ctrl+C` closes the picker the same way and does not quit the screen, so the shell prompt is not back and the title still reads `pb-chat · hi one · 2 messages` (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:477`).
- Expected: no exit hint appears at the right end of the status bar, because the key took the picker's close row and not the main context's exit row, which draws `Second Ctrl+D quits` on the first `Ctrl+D`. A hint here means the wrong row was resolved.

```text
pb-chat · hi one · 2 messages

❯ hi one
  <account> → pb-chat · <age>
```

### Turn 8 -- a typed draft crosses the switch and comes back on the other bot

- Action: press `Enter` to take the keys, type `draft kept`, press `Esc` to leave typing, press `b`, press `Down` once, press `Enter` to choose `pb-two`, then press `Enter` once more to take the keys.
- Expected: leaving typing keeps the draft, which is the arm's stated reason for existing (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:151`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:660`).
- Expected: the pick keeps it too. `choose_chat_bot` and `clear_transcript` name the bot, the conversation, the transcript, the error and the scroll, and neither names the draft field, so a switch leaves it held (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:339`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:329`).
- Expected: the source's answer to whether a draft survives a switch is therefore yes, it is kept, and it is drawn only while the composer holds the keys. At rest the composer draws `Enter to type` and the draft shows again the moment `Enter` takes the keys back.
- Expected: the row reads `❯ draft kept` under `pb-two · hi two · 2 messages`, so the draft typed under one bot is now the draft under the other one.

```text
pb-two · hi two · 2 messages

❯ draft kept
```

- Expected: name the consequence in the evidence: `Enter` here would send `draft kept` to `pb-two`, and `Esc` then `b` then `Up` then `Enter` would carry the same draft back to `pb-chat` without sending it. Clear it with `Ctrl+U` (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:279`), then press `Esc`, before the next turn.

### Turn 9 -- the @pb-two line sent to pb-chat lands in pb-chat's conversation under pb-two

- Action: with the draft cleared and `pb-two` chosen, press `b`, press `Up` once to `pb-chat`, press `Enter`, press `Enter` to take the keys, type `@pb-two hi there`, then press `Enter`.
- Expected: in the screen `@` is an ordinary printable character with no key row of its own, and the operator's own turn draws as it was typed, never as markdown, so the draft and the turn both read `@pb-two hi there` (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:243`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:43`).
- Expected: the routing happens at the send, in the CLI and not in the pane. The pane runs `bots chat pb-chat --message "@pb-two hi there"`, whose conversation is `pb-chat`, and the address parser splits the leading token, refuses a name with no `BOT.md` as `bot-unknown` and a bare `@pb-two` as `address-without-message`, and returns `pb-two` as the bot the message routes to while the address stays in the stored text (`.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:535`).
- Expected: so the human line is appended to `pb-chat`'s conversation file with `"botId": "pb-two"`, `pb-two`'s run answers it, and the reply is appended to that same file with `"botId": "pb-two"`. The bot recorded as the last one chatted with is `pb-chat`, the conversation's own bot and not the addressed one (`.skilled/bin/bots.cjs:1359`).
- Expected: the title reads `pb-chat · hi one · 4 messages` and both new facts lines name `pb-two`, while the title's bot field still names `pb-chat`, which is what tells the operator where the line went. The title's middle field stays `hi one`, because the title comes from the conversation's first human line and not from its newest one.

```text
pb-chat · hi one · 4 messages

❯ @pb-two hi there
  <account> → pb-two · now

• stub done
  pb-two · now
```

- Expected: the two turns of turn 2 stand above these, their ages grown since that send.
- Expected: while the send is out the working line takes the bot of the newest human line the pane holds, so it reads `pb-chat is working…` until a read carrying the addressed line lands and `pb-two is working…` after that (`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs:29`). Record which name the frame draws.
- Expected: `conversations/at-bot-routing.md` proves the same routing from the CLI alone, so the two scenarios rest on one mechanism and a disagreement between them is a real defect.

### Turn 10 -- the screen is left and both conversations are read

- Action: press `Ctrl+D` twice, the second press while the exit hint stands, then run the two reads of step 3 in the shell.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` at the right end of the status bar and the screen stays open, and the second closes it with the shell prompt back.
- Expected: `chat pb-chat --transcript --json` exits 0 and prints one object with `"version": 1`, `"conversationId": "pb-chat"` and four messages in file order. `hi one` and its reply carry `"botId": "pb-chat"`. `@pb-two hi there` and its reply carry `"botId": "pb-two"`.
- Expected: the two human entries carry the operator's account name in `"by"` and `"runId": null`, because a human message belongs to no run, and both bot entries carry `"by": "bot"`.
- Expected: `chat pb-two --transcript --json` exits 0 and prints one object with `"conversationId": "pb-two"` and two messages, both carrying `"botId": "pb-two"`.
- Expected: neither file holds a line the other conversation drew, so the two bots never shared a message and the title's count always matched the file it named.

### Expected

- The composer row `❯   Message pb-chat` with the pane's title `pb-chat · 0 messages` at the open, then the turns `❯ hi one` and `• stub done` under `pb-chat · hi one · 2 messages`.
- The picker's title `choose a bot`, the rows `❯ pb-chat` and `  pb-two`, and the note `  The bot you pick is the default bot of its own conversation.`
- The pane's title `pb-two · 0 messages` with the block heading `pb-two · 2 bots ready`, the line `No run yet` and the send line `send to pb-two`, and the composer row `❯   Message pb-two` once it takes the keys back.
- The turns `❯ hi two` and `• stub done` under `pb-two · hi two · 2 messages`, then `❯ hi one` under `pb-chat · hi one · 2 messages` again after the switch back.
- The pane's title `pb-chat · hi one · 2 messages` after `Esc` and after `Ctrl+C` in the picker, with no exit hint at the status bar's right end on either.
- The draft row `❯ draft kept` drawn on `pb-two` under its title `pb-two · hi two · 2 messages`, which is the source's kept-draft answer shown on screen.
- The turns `❯ @pb-two hi there` and `• stub done` under `pb-chat · hi one · 4 messages`, their facts lines naming `pb-two`.
- `Second Ctrl+D quits` on the first press, the shell prompt after the second, and both reads at `exit=0` with counts `4` and `2` and the `"botId"` values named above.

### Evidence

Copy the open frame with its pane title and composer row, the picker frame with both rows and the note, the `pb-two` empty frame before and after its read, the `hi one` turns on both sides of the switch with their facts lines and ages, the two close-key frames, the draft frame after the switch, and the addressed turns with their `pb-two` facts lines. Note the notice row's state after the first send, and note whether the working line named `pb-chat` or `pb-two` during the addressed send. Copy both transcript objects whole with their exits, and note the account name the sender lines carry against the `"by"` of the human entries.

### Pass / Fail

- **Pass**: each bot draws its own title on the pane's rule, its own transcript and its own empty state, the middle field of that title naming the conversation's own title once a human line gives it one, the picker's `Esc` and `Ctrl+C` both keep the bot chosen before, the draft is still held after a switch, the addressed turns carry `pb-two` in their facts lines and in `pb-chat`'s file while the conversation stays `pb-chat`'s, and both reads exit 0 with four and two messages.
- **Fail**: a transcript survives a switch, a title names another bot than the transcript under it, a close key changes the bot or quits the screen, the draft is gone after the switch, or the addressed line reaches `pb-chat` instead of `pb-two`.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the 020 terminal UX build spec before running any turn.
2. The screen opens on the Chat tab with no bot and `Press b to choose one.`: the first status read listed no bot. Read the two `exit=` lines of the enable step, then `$W/checkout/bots/pb-two/BOT.md`.
3. The screen opens with the picker already open: the start-up path chose a bot only for its own first visit, and a later visit with several bots opens the picker. Confirm step 2 was the first open of a fresh world before calling this a fault.
4. `b` types a `b` into the draft: the composer is still in the typing context, where a printable key is text. Press `Esc` first, then `b`, and read the typing rows in the key table before the picker rows.
5. The picker opens with the mark on the other bot: the highlight starts on the bot already chosen, so an unmarked row above a marked one is the normal second open. Read `picker_highlighted_row` and the `ChatPick` arm.
6. `pb-two`'s pane still draws `hi one` under its title: the transcript was not cleared before the read. Read `clear_transcript` and the two callers that must run before the fetch.
7. The title counts `pb-two · hi two · 4 messages` after the addressed send: the line went to the chosen bot. Read the `"botId"` of the human entry in the `pb-chat` transcript and the address parser, then the argv of the send.
8. The addressed turns' facts lines name `pb-chat`: the address never reached the CLI, so the pane sent plain text. Read the `Effect` the send produced and the message text in the file, where the stored text must still begin `@pb-two`.
9. `bots: bot-unknown: pb-two` on the notice row: the checkout holds no `BOT.md` under `$W/checkout/bots/pb-two`, or the enable step failed. Read the two `exit=` lines and the folder before the code.
10. The draft is empty after the switch: something cleared it between `Esc` and the pick. Read the `Close` arm and `choose_chat_bot`, which hold no draft write, before calling it a screen fault.
11. `Esc` in the picker changed the bot: the picker's close arm was not the one taken. Read the picking arm of the chat action and the key table's picking rows.
12. The notice row reads `✗ [executor-audit] child stdout 10 bytes, not echoed · Enter send again` after a send that appended both messages: the send's own stderr line became its warning and the pane drew it as a failure. Do not press `Enter` to send again, because the messages are already there and the empty draft sends nothing. Report the row against the notice's warning path.
13. The pane's title carries the conversation's own title, so it reads `pb-chat · hi one · 2 messages` rather than `pb-chat · 2 messages`: the list read gives a conversation the title its first human line gave it, and the pane draws that title between the bot and the count. A conversation with no human line yet draws the bot and the count alone, which is why the open and `pb-two`'s empty frame read without a middle field.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-switch-bot.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | The chat's three modes, the picker rows and the highlight they open on |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The pick, the transcript clear and the arm that leaves typing with the draft kept |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/picker_row.rs` | The picker's bot rows, its conversation rows and the note under them |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The operator's turn, the reply and the facts line under each, with the age rule |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line a send in flight draws, named for the bot of the newest human line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The prompt row that names what `Enter` does and the bot it sends to |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The chat's pane title and the picker's own title |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | The empty conversation block, its heading, its last-run line and its key lines |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | The `b`, `Esc`, `Enter`, `Down`, `Ctrl+C` and `Ctrl+U` rows the turns press |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The order the pane title, the picker rows, the transcript and the composer draw in |
| `.skilled/bin/bots.cjs` | The chat verb, the conversation id it resolves and the reply it appends |
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | The address parser and the conversation file |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor` | The stand-in executor, so no model is called |

The pane's transcript read and its send are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/003-chat-pane-and-proof/spec.md:138]. The at-bot grammar, the stored prefix and the refusals are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/spec.md:137].

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-083
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-switch-bot.md`
