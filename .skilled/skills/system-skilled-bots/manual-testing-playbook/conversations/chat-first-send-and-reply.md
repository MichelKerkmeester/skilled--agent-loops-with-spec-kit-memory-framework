---
title: "BOT-077 -- The first chat send draws the human turn, the working line and the reply"
description: "This scenario proves that a first chat send from the composer draws the operator's turn `▎ hello there` with its sender line, the working line `⠋ pb-chat · working… 0s · Esc to stop` while the send is out, the reply `● stub done` with `pb-chat · now` under the pane's title `pb-chat · hello there · 2 messages`, and that the transcript read after exit holds two messages, `human` then `bot`."
version: 1.0.5.0
---

# BOT-077 -- The first chat send draws the human turn, the working line and the reply

This document is the execution contract for `BOT-077`. It names the keys, the rows and the transcript it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world holding one chat bot, and opens the screen. It opens on the Chat tab with the bot already chosen and the composer holding the keys, so the operator types `hello there` and presses `Enter` with no other key. The send goes out, the working line stands where the reply will land while it is out, and the two turns then draw: the operator's line with its sender line, and the reply `stub done` with its own facts line, under a pane title that counts two messages. The operator leaves with `Ctrl+D` twice and reads the conversation as JSON, which holds the same two messages, the human one first.

### Why This Matters

The first send is the one an operator uses to find out whether the screen talks to the bot at all. A send that draws nothing, a title that never counts the new turn, and a file that holds one message each leave three different faults that look the same from the composer, and the operator cannot tell a slow bot from a broken one or a send that never left. The sender line and the pane's title are how the operator knows the line went to the bot they meant, and the read after exit is how they know it was written rather than only drawn.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a first chat send from the composer draws the operator's turn, the working line while the send is out and the bot reply under a pane title counting two messages, and that the read after exit holds two messages, `human` then `bot`.
- Real user request: `Send my bot a first message from the screen and show me it answered, then show me the conversation that was saved.`
- Prompt: `Send my bot a first message from the screen and show me it answered, then show me the conversation that was saved.`
- Expected execution process: build the binary, make the world with one chat bot, open the screen on the Chat tab with the composer holding the keys, type `hello there` and press `Enter`, watch the turns land, leave with `Ctrl+D` twice, then read the transcript as JSON.
- Expected signals: the composer row `❯   Message pb-chat` before the send. The working line `⠋ pb-chat · working… 0s · Esc to stop` and the pane's title `pb-chat · 0 messages · working` while the send is out. The operator's turn `▎ hello there` with the sender line `  <account> → pb-chat · now`. The reply `● stub done` with `  pb-chat · now`. The pane's title `pb-chat · hello there · 2 messages`. `exit=0` and one transcript object carrying `"version": 1`, `"conversationId": "pb-chat"` and two messages whose `"role"` values are `human` then `bot`.
- Desired user-visible outcome: the operator sees the line they typed turn into a reply under a pane title that counts both, and finds the same two messages in the file once the screen is gone.
- Pass/fail: PASS if the two turns draw in that order with their facts lines, the title counts two messages and the read after exit holds two messages with roles `human` then `bot`. FAIL if a turn is missing, the title counts another number, a facts line names another bot or the read holds another count, order or role.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Send my bot a first message from the screen and show me it answered, then show me the conversation that was saved.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **Executor stand-in.** `pui` and `pbots` put the shipped test executor first on `PATH`, so `runtime: {kind: cli-codex}` resolves to a stub that never calls a model. The stub answers every send with the one line `stub done`, so no turn here waits on a model.

> **The size matters.** Open the screen at 80 columns by 24 rows. A body of 8 text rows or fewer draws the composer as one bare row with no rules, and a terminal under 24 columns or 8 rows draws `Too small · Ctrl+D exit` alone, so the rows this scenario reads need the room.

> **A send is fast.** The stub answers in well under a second, so the working line and the working title are drawn for a frame at most and a slow eye may never catch them. The turns, the title and the read are the pass; the working line is read from the frame that catches it.

### Commands

Run from the repository root in a POSIX shell. One block, three turns: the block builds the binary and the world once, opens the screen, and reads the transcript once the screen has exited. The second block removes the world.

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
# 3. Read what the scenario changed: the two messages the first send appended.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens on the chat with the composer holding the keys

- Action: in the shell where step 1 defined `pui`, run `pui`, and look at the Chat tab once the first reads have landed.
- Expected: the screen opens on the Chat tab, and the pane's caption, on the pane's first row, reads `pb-chat · 0 messages`, the chosen bot's id and the count of a conversation that holds no message.
- Expected: the welcome block stands under the title while the transcript holds no turn, its send line reading `send to pb-chat` under the key `type + Enter`, so the block names the send before the operator makes one.
- Expected: the composer's row, inside its rounded frame, reads `❯   Message pb-chat`, the words a composer draws only while it holds the keys. Typing goes to `pb-chat` with no key pressed first.

```text
pb-chat · 0 messages

❯   Message pb-chat
```

The welcome block stands between the title and the composer row, so the block above quotes the caption on the pane's first row and the composer row rather than four adjacent rows.

### Turn 2 -- the typed line goes out and its reply lands

- Action: with the composer focused, type `hello there` and press `Enter` once, then watch the pane until the reply lands.
- Expected: while typing, the composer draws the draft as it was typed, `❯ hello there`, and the words `Message pb-chat` give way to it, because the words say what the next key does and the draft is what it acts on.
- Expected: while the send is out, the transcript holds one row, the working line where the reply will land, and the pane's title adds the working word. The working line reads `⠋ pb-chat · working… 0s · Esc to stop` where the mark is one of `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, stepping every 250 ms, and the elapsed label counts whole seconds since the send.

```text
pb-chat · 0 messages · working

⠋ pb-chat · working… 0s · Esc to stop
```

- Expected: when the send returns, both turns draw, the blank row between them keeping the reply off the message above, and the pane's title names the conversation's own title, taken from its first message, then counts two. The operator's turn opens on `▎` and the reply on `●`, and the facts line under each carries two leading columns, the sender and the bot on the human turn, the bot alone under the reply.

```text
pb-chat · hello there · 2 messages

▎ hello there
  <account> → pb-chat · now

● stub done
  pb-chat · now
```

- Expected: `<account>` is the operator's own account name, the name `bots` records in the message's `by` key, so the line reads the login of whoever ran the screen and not a fixed word. The age reads `now` because a turn under a minute old never counts seconds.
- Expected: a body this short keeps its newest rows at the bottom of the transcript, so these rows stand just above the composer rather than at the top of the pane.
- Expected: watch the notice row, the row directly above the composer's top rule. `bots-ui` drops the executor's audit note, `[executor-audit] child stdout 10 bytes, not echoed`, before it picks a warning, and on a send that exits 0 a notice may carry only a line the bots CLI wrote itself, marked `bots: `, so after a send that appended both messages the row stands empty and the two messages and the count stay as they are.

### Turn 3 -- the screen is left and the conversation is read

- Action: press `Ctrl+D` twice, the second press while the exit hint stands, then run the read of step 3 in the shell.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` at the right end of the status bar and the screen stays open, and the second closes the screen with the shell prompt back.
- Expected: the read prints one JSON object with `exit=0`, carrying `"version": 1`, `"conversationId": "pb-chat"` and a `messages` array of two entries in the order they were appended.
- Expected: the first entry carries `"role": "human"`, `"text": "hello there"`, the operator's own account name in `"by"` and `"runId": null`, because a human message belongs to no run. The second carries `"role": "bot"`, `"text": "stub done"`, `"by": "bot"` and a `"runId"` naming the run the message answered.

### Expected

- The composer row `❯   Message pb-chat` on the first landed frame, with the pane's title `pb-chat · 0 messages`.
- The working line `⠋ pb-chat · working… 0s · Esc to stop` and the pane's title `pb-chat · 0 messages · working` for the frames the send is out.
- The operator's turn `▎ hello there` with the sender line `  <account> → pb-chat · now`, then the reply `● stub done` with `  pb-chat · now`, under the pane's title `pb-chat · hello there · 2 messages`.
- The notice row's state recorded, whether it stands empty or shows the executor audit line with `Enter sends it again`.
- `Second Ctrl+D quits` at the right end of the status bar on the first press, the shell prompt after the second, and `exit=0` with two messages, `human` then `bot`, from the read.

### Evidence

Copy the first landed frame with the pane's title and the composer row. Copy the frame that catches the working line and the working title. Copy the frame with the two turns, their facts lines and the pane's title `pb-chat · hello there · 2 messages`, and note whether the notice row drew the executor audit line. Copy the whole transcript object with `exit=0`, and note the account name the sender line carries against the `"by"` of the human message and the run id the bot message carries.

### Pass / Fail

- **Pass**: the composer holds the keys before the send, the operator's turn and the reply draw in that order with their facts lines, the pane's title reads `pb-chat · hello there · 2 messages`, and the read after exit prints `exit=0` with two messages whose roles are `human` then `bot`.
- **Fail**: the send draws no turn, the reply is missing, the title counts another number, a facts line names another bot, or the read holds another count, another order or another role.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the 020 terminal UX build spec before running any turn.
2. The screen opens on another tab, or the composer row reads `❯ Enter to type`: the first status read has not landed, or it lists no bot. Wait one poll, then read `chat_first_choice` and `welcome_form` for the bot the read lists.
3. The pane's title stays on `pb-chat · 0 messages` and no turn draws: the send was refused, and a refusal puts the text back in the composer and names its reason on the notice row. Read the draft and the notice row before the transcript.
4. The operator's turn draws and no reply follows it: the run failed or parked. Read the notice row, then the transcript read in the shell, where a bot message beginning `failed:` or `needs you:` is the outcome the run wrote.
5. The pane's title reads `pb-chat · hello there · 1 message`: one message was appended, or the pane drew a read that landed before the reply. The read after exit settles it, because two entries there mean the pane drew a stale read.
6. The working line never draws: the stub answered within one frame, so the line stood for less than a tick. Read the line's source before calling it missing, because the row is built only while the send is out.
7. The reply opens on `?` instead of `●`: the stored role word is not `bot`, so the pane draws a role this build does not know. Read the bot message's `"role"` in the JSON read.
8. The notice row reads `✗ [executor-audit] child stdout 10 bytes, not echoed · Enter sends it again` after a send that appended both messages: the send's own stderr line became its warning and the pane drew it as a failure. Do not press `Enter` to send again, because the two messages are already there and the empty draft sends nothing. Report the row against the notice's warning path.
9. `bots: bot-unknown: pb-chat`: the checkout does not define the bot the config read names. Read `$W/checkout/bots/pb-chat/BOT.md` and the `exit=` of the enable step.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-first-send-and-reply.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The operator's turn, the reply turn and the facts line under each, with its tests for the plain operator turn and for the facts line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line a send in flight draws where the reply will land |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The prompt row that names what Enter does and the bot it sends to |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The pane title that names the bot and counts its messages |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The order the pane title, the transcript, the notice row and the composer draw in, with its tests for the title and the turn rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The send and its landing |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | Every transcript line the pane draws |
| `.skilled/bin/bots.cjs` | The chat verb and the transcript read |

The send the turns prove is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:152]. The message keys, with `runId: null` on a human message and `by: "bot"` on a bot message, are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:154]. The transcript envelope is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:157]. The spinner frames and the 250 ms tick are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:114].

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-077
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-first-send-and-reply.md`
