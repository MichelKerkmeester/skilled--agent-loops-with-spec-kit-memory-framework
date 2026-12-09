---
title: "BOT-082 -- Several chat turns, the history walk and the clear that keeps its line"
description: "This scenario proves that three sends stack six messages under a climbing title and push the oldest line under the earlier marker, that Up in the empty composer recalls `three` then `two` and Down returns to `three`, that an edited recall sends as the new turn `three again`, that Ctrl+U clears a typed draft and the history keeps it as its newest line for Up to bring back, that the first page up from the window at rest ends on the line that window opened on and the second reaches the top of the conversation, that a Ctrl+J draft of two lines sends as one turn with its line feeds kept, and that the read after exit counts ten messages with the two-line text stored whole."
version: 1.0.7.0
---

# BOT-082 -- Several chat turns, the history walk and the clear that keeps its line

This document is the execution contract for `BOT-082`. It names the keys, the drafts and the transcript it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world holding one chat bot, and opens the screen. It opens on the Chat tab with the bot already chosen and the composer in typing mode, so every key below lands with no key pressed first. The operator sends `one`, `two` and `three`, and the stub answers each with `stub done`, so the pane's title climbs to `pb-chat · one · 6 messages`, naming the conversation by the title its first message gives it, and the oldest line leaves the transcript window, counted by the earlier marker. The operator then walks the history with the arrow keys: `Up` recalls `three`, `Up` again recalls `two`, `Down` returns to `three`, and none of the three sends anything. Typing ` again` onto the recalled line and pressing `Enter` sends it as the new turn `three again`. `Ctrl+U` on a typed draft empties the composer and leaves the line as the history's newest, which `Up` brings back. A draft built with `Ctrl+J` holds a line feed, draws as two composer rows, and `Enter` sends it as one turn whose stored text keeps the line feed. The operator leaves with `Ctrl+D` twice and counts the transcript read: ten messages, five human and five bot, in the order the turns drew.

### Why This Matters

A conversation is more than one send, and a screen that only appends turns the second message into the moment the operator loses their history. The arrows that walk the sent lines are how a correction happens without retyping, and an edited recall that stops being the history's line is how a correction does not silently rewrite what the walk steps over. A clear that keeps its line is the difference between a draft lost to a second thought and a draft parked where one key brings it back. A two-line draft that left as two sends would start two runs and draw two replies where the operator wrote one message, so the line feed has to survive both the composer and the store. The count on disk is the proof that what the screen drew is what the file holds, line feed included.

---

## 2. SCENARIO CONTRACT

- Objective: Prove several sends stack turns under a climbing title and push the oldest line under the earlier marker, the Up and Down arrows walk the sent lines through the composer without sending, an edited recall sends as a new turn, Ctrl+U clears a draft and the history keeps it as its newest line, a Ctrl+J draft sends as one turn with its line feeds kept, and the read after exit counts ten messages in order.
- Real user request: `Send my bot a few messages one after another, then use the arrow keys to pull an older one back, correct it, clear a draft without losing it, send a two-line message, and show me the conversation that was saved.`
- Prompt: `Send my bot a few messages one after another, then use the arrow keys to pull an older one back, correct it, clear a draft without losing it, send a two-line message, and show me the conversation that was saved.`
- Expected execution process: build the binary, make the world with one chat bot, open the screen on the Chat tab with the composer in typing mode, send `one`, `two` and `three` and watch the pane's title climb to six messages, walk the history with `Up`, `Up`, `Down`, edit the recalled line to `three again` and send it, clear a typed draft with `Ctrl+U` and bring it back with `Up`, build a two-line draft with `Ctrl+J` and send it, page the transcript up twice from rest, leave with `Ctrl+D` twice, then read the transcript as JSON and count its messages.
- Expected signals: the pane's title climbs `pb-chat · one · 2 messages`, `pb-chat · one · 4 messages`, `pb-chat · one · 6 messages`, and the third reply pushes the oldest line under the earlier marker `  ↑ 6 lines above · PgUp · one`. The composer recalls `❯ three`, then `❯ two`, then `❯ three` again across `Up`, `Up`, `Down` with nothing sent. The edited send lands `▎ three again` with its sender line `  <account> → pb-chat · now` under the pane's title `pb-chat · one · 8 messages`. `Ctrl+U` falls back to the empty typing row `❯   Message pb-chat` and `Up` brings `❯ spare line` back. The two-line draft draws `❯ first line` over `  second line` and lands as one turn under the pane's title `pb-chat · one · 10 messages` with the marker `  ↑ 18 lines above · PgUp · three`. The first `PgUp` after it puts `  ↑ 8 lines above · PgUp · two` on the window's first row and `  ↓ 3 newer messages · Jump to bottom · End` on its last, and the second reaches the top of the conversation on `▎ one` under `  ↓ 6 newer messages · Jump to bottom · End`. `Second Ctrl+D quits`, then `exit=0` and `messages=10` with five `human` and five `bot` entries, the ninth carrying `"first line\nsecond line"`.
- Desired user-visible outcome: the operator reuses and corrects what they sent from the keyboard alone, parks a draft they changed their mind about where one key returns it, and finds the whole conversation, line feeds included, in the file once the screen is gone.
- Pass/fail: PASS if the three sends stack six messages with the oldest line under the earlier marker, the walk recalls `three`, `two` and `three` in that order and sends nothing, the edited recall lands as the turn `three again`, the cleared draft returns from the history, the two-line draft lands as one turn with both lines drawn, each page up ends on the line the window drew before it, and the read after exit holds ten messages with the two-line text stored whole. FAIL if a turn is missing, the pane's title counts another number, the walk sends a line or recalls the wrong one, the clear loses its line, the two-line draft leaves as two turns or loses its line feed, a page up skips a line the window drew before it, or the read holds another count, order or text.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Send my bot a few messages one after another, then use the arrow keys to pull an older one back, correct it, clear a draft without losing it, send a two-line message, and show me the conversation that was saved.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **Executor stand-in.** `pui` and `pbots` put the shipped test executor first on `PATH`, so `runtime: {kind: cli-codex}` resolves to a stub that never calls a model. The stub answers every send with the one line `stub done`, so no turn here waits on a model.

> **The size matters.** Open the screen at 80 columns by 24 rows. The transcript window this scenario reads holds 15 rows at that size, and a page of it is 10 lines, because a scrolled window gives four rows to its markers and a page keeps one line in view. The marker rows it draws depend on it too, so a taller terminal hides the walk of the oldest messages and a shorter one draws the composer as one bare row with no rules.

> **A send is fast.** The stub answers in well under a second, so the working line `⠋ pb-chat · working… 0s · Esc to stop`, where the mark is one of `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` stepping every 250 ms, and the working word the pane's title adds stand for a frame at most. The landed rows, the title and the read are the pass. The working line is read from the frame that catches it.

> **The notice row stays empty.** A send that exits 0 still writes the executor's audit line, `[executor-audit] child stdout N bytes, not echoed`, to its own stderr, but `bots-ui` drops every audit note before it picks a warning, and on a send that exits 0 a notice may carry only the first line the bots CLI wrote itself, marked `bots: `, so a send that appended its two messages draws no notice row and leaves the counts as they are.

### Commands

Run from the repository root in a POSIX shell. One block, six turns: the block builds the binary and the world once, opens the screen, and reads and counts the transcript once the screen has exited. The second block removes the world.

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
# 3. Read what the scenario changed: the five sends and their five replies, counted.
pbots chat pb-chat --transcript --json > "$W/transcript.json"; echo "exit=$?"
"$NODE" -e 'const t = require(process.argv[1]); console.log("messages=" + t.messages.length); for (const m of t.messages) console.log(m.role + " " + JSON.stringify(m.text));' "$W/transcript.json"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens on the chat with the composer in typing mode

- Action: in the shell where step 1 defined `pui`, run `pui`, and look at the Chat tab once the first reads have landed.
- Expected: the screen opens on the Chat tab, and the pane's caption, on the pane's first row, reads `pb-chat · 0 messages`, the chosen bot's id and the count of a conversation that holds no message, with no title segment because no human message has given the conversation one yet. The welcome block stands under the title while the transcript holds no turn, its send line reading `send to pb-chat` under the key `type + Enter`.
- Expected: the composer's row, inside its rounded frame, reads `❯   Message pb-chat`, the words a composer draws while it holds the keys, so the composer is already in typing mode and every key of this scenario lands with no `Enter` pressed first.

```text
pb-chat · 0 messages

❯   Message pb-chat
```

The welcome block stands between the title and the composer row, so the block above quotes the caption on the pane's first row and the composer row rather than three adjacent rows.

### Turn 2 -- three sends stack six messages and the oldest line leaves the window

- Action: type `one` and press `Enter`, wait for the reply, then type `two` and press `Enter` and wait, then type `three` and press `Enter` and wait.
- Expected: each send puts the line out, draws the working line where the reply will land for the frames it is out, and adds the working word to the pane's title; the stub answers fast, so the landed state is what an eye follows.
- Expected: the pane's title climbs with each exchange, `pb-chat · one · 2 messages`, then `pb-chat · one · 4 messages`, then `pb-chat · one · 6 messages`, one count per human message and its reply. The middle segment is the conversation's own title, `one`, which its first human message gives it. The conversation list read draws it between the bot and the count, so the caption reads `pb-chat · 0 messages` until the first send and carries the title beside the bot from then on. Each turn opens on its own mark, the operator's on `▎` and the reply on `●`, with the facts line two columns in under it.
- Expected: after the third reply, the six messages and the blank rows between them take seventeen rows and no longer fit the window of 15 rows this size holds, so whole turns leave the window from the top and the earlier marker counts the lines they took. The rows the window draws, top first:

```text
  ↑ 6 lines above · PgUp · one

▎ two
  <account> → pb-chat · now

● stub done
  pb-chat · now

▎ three
  <account> → pb-chat · now

● stub done
  pb-chat · now
```

- Expected: the marker counts the six lines the window gave up, the first exchange `▎ one` and its reply with their facts lines and the blank row after each, and names `PgUp` as the way back to them, followed by `one`, the newest operator line among the messages wholly above the window. The count is of display lines, blank rows included, so a line the window still draws is never counted. `<account>` is the operator's own account name, the name `bots` records in the message's `by` key, so the line reads the login of whoever ran the screen and not a fixed word. The age reads `now` because a turn under a minute old never counts seconds. An older turn keeps the unit its age rounds to.

### Turn 3 -- Up walks the sent lines back and an edited recall sends as a new turn

- Action: press `Up` twice and `Down` once, then type ` again` onto the recalled line and press `Enter`, and wait for the reply.
- Expected: the first `Up` recalls the newest sent line into the empty composer, so the composer's row reads `❯ three`. The second `Up` recalls the line before it, `❯ two`. `Down` steps forward again, `❯ three`. The walk sends nothing and changes no turn: the transcript and the pane's title stand as Turn 2 left them while it runs.
- Expected: the edit lands on the recalled line, so the composer reads `❯ three again`, and the recalled line stops being the history's the moment its text changes. `Enter` sends it as its own turn, and the reply lifts the pane's title to `pb-chat · one · 8 messages`. The window now holds the third and fourth exchanges whole:

```text
  ↑ 12 lines above · PgUp · two

▎ three
  <account> → pb-chat · now

● stub done
  pb-chat · now

▎ three again
  <account> → pb-chat · now

● stub done
  pb-chat · now
```

- Expected: the marker now counts the twelve lines above the window, the exchanges for `one` and `two` with their blank rows, and names the newest operator line among them, `two`, after `PgUp`. The sent line under the new turn is the edit the operator made, not the line the walk recalled.

### Turn 4 -- Ctrl+U clears a typed draft and the history keeps it as its newest line

- Action: type `spare line`, then press `Ctrl+U`, then press `Up`.
- Expected: with the draft typed, the composer reads `❯ spare line`. `Ctrl+U` empties the draft and keeps it as the history's newest line, so the composer falls back to the empty typing row and the pane's title stays `pb-chat · one · 8 messages`:

```text
❯   Message pb-chat
```

- Expected: `Up` brings the cleared line back, `❯ spare line`, because the clear left it where the walk starts. The cleared line was never sent, so it appears in no transcript and draws in no turn; only the history inside the composer holds it.

### Turn 5 -- a two-line draft sends as one turn with its line feeds kept

- Action: press `Ctrl+U` once to empty the recalled line, then type `first line`, press `Ctrl+J`, type `second line`, and press `Enter`. Wait for the reply, then press `Esc` to leave typing and press `PgUp` twice.
- Expected: the second `Ctrl+U` empties the composer without growing the history, because a line equal to the newest one is not kept twice. `Ctrl+J` inserts a line feed at the caret, so the composer draws the draft as two rows, the first after the prompt and the second hanging two columns in:

```text
❯ first line
  second line
```

- Expected: `Enter` sends the draft as one turn, not one turn per line. The turn draws both of its lines, each behind the operator's bar `▎`, with one facts line for the whole turn, and the reply lands under it. The pane's title counts ten messages, and the window now holds the tail of the conversation:

```text
  ↑ 18 lines above · PgUp · three

▎ three again
  <account> → pb-chat · now

● stub done
  pb-chat · now

▎ first line
▎ second line
  <account> → pb-chat · now

● stub done
  pb-chat · now
```

- Expected: the marker counts the eighteen lines the window gave up, the first three exchanges with their blank rows, and names the newest operator line among them, `three`, after `PgUp`, and the window at rest draws no message without its mark. The window is one row short of full here, so one empty row stands above the marker, between the pane's caption and the first row of the window.

- Expected: `Esc` leaves typing and keeps the empty draft, so the composer's prompt row reads `❯ Enter to type` and the pane's title stays `pb-chat · one · 10 messages`. `PgUp` pages the transcript only at rest, and a page is one window less one line, so it is 10 lines at this size and the top of the conversation stands two presses away. The first press lifts the window so it ends on `▎ three again`, the line the at-rest window opened on, and no line of the conversation falls between the two frames. The scrolled window is cut by line rather than at the start of a turn, so its first line is the blank row between the turn for `two` and its reply, under the marker's own blank row:

```text
  ↑ 8 lines above · PgUp · two


● stub done
  pb-chat · now

▎ three
  <account> → pb-chat · now

● stub done
  pb-chat · now

▎ three again

  ↓ 3 newer messages · Jump to bottom · End
```

- Expected: that window's first row counts the eight lines above it, the exchange for `one` and the turn for `two`, and names `two` after `PgUp` because it is the newest operator line among the messages wholly above it. Its last row counts the three messages below it, and the window fills all 15 rows it has. The second press asks for another page past the 19-line scroll the 30-line transcript allows, so it stops at the top of the conversation, where the first two rows are blank, one in place of the earlier marker and one under it, because nothing is above the window:

```text
▎ one
  <account> → pb-chat · now

● stub done
  pb-chat · now

▎ two
  <account> → pb-chat · now

● stub done
  pb-chat · now

  ↓ 6 newer messages · Jump to bottom · End
```

- Expected: the top of the conversation draws no earlier marker, so `▎ one` stands under the two blank rows with nothing above it, and a third press draws the same frame, so the page stops once the conversation's first line reaches the top of the window.

### Turn 6 -- the screen is left and the conversation is counted

- Action: press `Ctrl+D` twice, the second press while the exit hint stands, then run the read of step 3 in the shell.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` at the status bar's right end and the screen stays open, because the draft is empty and no draft warning names a bot. The second closes the screen with the shell prompt back.
- Expected: the read prints one JSON object with `exit=0`, carrying `"version": 1`, `"conversationId": "pb-chat"` and a `messages` array of ten entries in the order they were appended. The count line and the texts the node step prints:

```text
messages=10
human "one"
bot "stub done"
human "two"
bot "stub done"
human "three"
bot "stub done"
human "three again"
bot "stub done"
human "first line\nsecond line"
bot "stub done"
```

- Expected: the ninth entry is the two-line turn with its line feed kept in the stored text, so the file holds what the screen drew. Each `human` entry carries the operator's own account name in `"by"` and `"runId": null`, because a human message belongs to no run; each `bot` entry carries `"by": "bot"` and a `"runId"` naming the run the message answered.

### Expected

- The pane's title climbing `pb-chat · one · 2 messages`, `pb-chat · one · 4 messages` and `pb-chat · one · 6 messages` across the three sends, with the oldest line under `  ↑ 6 lines above · PgUp · one` at six.
- The walk `❯ three`, `❯ two`, `❯ three` from `Up`, `Up`, `Down`, sending nothing and moving no turn.
- The edited recall sent as `▎ three again` with the sender line `  <account> → pb-chat · now`, under the pane's title `pb-chat · one · 8 messages`.
- `Ctrl+U` falling back to `❯   Message pb-chat` with the draft kept as the history's newest line, and `Up` bringing `❯ spare line` back.
- The two-row composer `❯ first line` over `  second line`, sent as one turn under the pane's title `pb-chat · one · 10 messages` with the marker `  ↑ 18 lines above · PgUp · three`.
- The page up from that window, on the marker `  ↑ 8 lines above · PgUp · two` and ending on `▎ three again` over `  ↓ 3 newer messages · Jump to bottom · End`, and the second press at the top of the conversation, on `▎ one` under `  ↓ 6 newer messages · Jump to bottom · End` with a third press drawing the same frame.
- `Second Ctrl+D quits` on the first press, the shell prompt after the second, and `exit=0` with `messages=10`, five `human` and five `bot` entries, the ninth text carrying the line feed.

### Evidence

Copy the first landed frame with the pane's title and the composer row. Copy the frame after the third reply with the pane's title `pb-chat · one · 6 messages` and the earlier marker. Copy the composer row at each step of the walk and after the edit, and the frame after the edited send with the pane's title `pb-chat · one · 8 messages`. Copy the composer before and after `Ctrl+U` and after the `Up` that brings the line back, the two-row composer, and the frame after the two-line send with the pane's title `pb-chat · one · 10 messages` and the marker, then the frame the first `PgUp` press draws, whose last conversation line is `▎ three again` and whose last row is `  ↓ 3 newer messages · Jump to bottom · End`, and the frame the second press draws, on the conversation's first line `▎ one` under two blank rows with `  ↓ 6 newer messages · Jump to bottom · End` as its last row, plus the frame a third press draws over it. Copy the status bar with the exit hint, the whole transcript object with `exit=0`, and the count line with the ten role and text lines.

### Pass / Fail

- **Pass**: the three sends stack six messages with the oldest line under the earlier marker, the walk recalls `three`, `two` and `three` in that order and sends nothing, the edited recall lands as the turn `three again`, the cleared draft returns from the history, the two-line draft lands as one turn with both lines drawn, each page up ends on the line the window drew before it, and the read holds ten messages with the two-line text stored whole.
- **Fail**: a turn is missing, the pane's title counts another number, the walk sends a line or recalls the wrong one, the clear loses its line, the two-line draft leaves as two turns or loses its line feed, a page up skips a line the window drew before it, a facts line names another bot, or the read holds another count, order or text.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the 020 terminal UX build spec before running any turn.
2. The screen opens on another tab, or the composer row reads `❯ Enter to type`: the first status read has not landed, or it lists no bot. Wait one poll, then read `chat_first_choice` for the mode the read sets.
3. The pane's title counts another number after the three sends: a send drew nothing or a read landed between a send and its reply, which can catch the human message alone. Count the transcript read against the six messages the turns drew; the next poll settles it.
4. `Up` leaves the composer empty: the press went to the transcript scroll, which means the composer was not in typing mode. Press `Enter` once to take the keys, then walk again, because `Up` at rest scrolls and `Up` in typing walks the history.
5. The walk recalls the wrong line or skips one: the history holds a line this scenario did not send, for example a line a paste left or an earlier run in the same world. Read `seed_history` and the pushes a send and a clear make; the world is throwaway, so rebuild it.
6. `three again` lands as two turns, or the ninth text loses its line feed: the line feed did not reach the draft. Check the key the terminal sends for `Ctrl+J`, then read `wrap_draft` and `chat_text_lines` for the split the screen draws and `SendText` for the trim the send makes.
7. The earlier marker never draws: the terminal is not 80 by 24, so the window holds more rows. Read `chat_window_rows` for the size the marker math needs and resize the terminal.
8. The notice row reads `✗ [executor-audit] child stdout N bytes, not echoed · Enter sends it again` after a send that appended both messages: the screen picked an audit note as a warning, which it should drop. Do not press `Enter` to send again, because the messages are already there and the empty draft sends nothing, and report the row against `without_progress` in `src/cli/write.rs`.
9. `bots: bot-unknown: pb-chat`: the checkout does not define the bot the config read names. Read `$W/checkout/bots/pb-chat/BOT.md` and the `exit=` of the enable step.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-multi-turn-and-history.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | The rows that bind `Enter send`, `Ctrl+J new line`, `↑↓ history` and `Ctrl+U clear` in chat typing |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs` | The history a conversation's first read seeds |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The history every send and clear grows, with the recall, the clear and the send |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | The window and marker math the transcript lines take |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The prompt row, the hint words and the draft rows the composer draws, with its tests |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The operator's turn on the page, the reply's bullet and the facts line under each, with its tests |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line a send in flight draws where the reply will land |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs` | The earlier marker that counts the display lines above the window and names the newest operator line among the messages wholly above it |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The pane's title that names the bot, the conversation's title and the message count |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The order the pane's title, the transcript, the marker and the composer draw in, with its tests |
| `.skilled/bin/bots.cjs` | The chat verb and the transcript read the last step counts |

The send that appends one human and one bot message per turn is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:152]. The message keys, with the actor a human message carries in `by`, `runId: null`, and the line feeds a stored text keeps, are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:154]. The transcript envelope the count reads is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:157]. The walk the approved map rules, `Up` on the first draft row and `Down` on the last putting a sent line in the draft, is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md:119]. The spinner frames and the 250 ms tick are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:114].

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-082
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-multi-turn-and-history.md`
