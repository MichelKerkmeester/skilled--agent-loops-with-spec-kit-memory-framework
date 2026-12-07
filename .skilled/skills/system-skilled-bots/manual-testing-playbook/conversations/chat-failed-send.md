---
title: "BOT-081 -- A failed chat send draws the failed turn and the notice row, and the resend lands the reply"
description: "This scenario proves that a chat send whose executor prints `partial output` to stderr and exits 1 draws the failed turn `✗ failed: crash` with its facts line, puts the send's exit line beside `Enter send again` on the notice row above the composer's top rule, keeps the sent line in the draft and in the history, so a `Ctrl+U` clear followed by `Up` brings it back, and that the resend against a succeeding stand-in lands `• The report is ready.` while the file after exit holds four messages with the failed reply and the good reply both kept."
version: 1.0.4.0
---

# BOT-081 -- A failed chat send draws the failed turn and the notice row, and the resend lands the reply

This document is the execution contract for `BOT-081`. It names the send, the keys and the rows it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world holding one chat bot, and writes a stand-in `codex` that prints `partial output` to its stderr and exits 1 without printing a reply. The screen opens on the Chat tab with the bot already chosen and the composer holding the keys, so the operator types `run the report` and presses `Enter` with no other key. The runtime appends the human message, dispatches the run, the executor exits 1, and the run appends one bot message whose text is `failed: crash`. The pane draws that turn under `✗`, and it draws the send's exit line with `Enter send again` on the notice row directly above the composer's top rule. The failed send puts the line back in the draft, so `Enter` is what sends it again with no recall. `Ctrl+U` clears that draft and leaves the line as the newest history line, so `Up` is what brings it back onto the screen.

The operator then swaps the stand-in, from a second shell, for one that prints `$W/reply.md`, presses `Ctrl+U`, then `Up` and `Enter` in the screen, and the line goes out again. This time the run completes, the transcript gains `• The report is ready.`, and the notice row is gone, because the only line that send wrote to stderr was the executor's audit note, which the screen drops. The operator leaves with `Ctrl+D` twice and reads the conversation as JSON, which holds four messages: the line, the failed reply, the line again and the reply.

### Why This Matters

A failed run is the moment the screen has the least to show and the operator has the most to guess. The turn says only that the run failed, and the words on the notice row are the one place the send's own exit line reaches the operator, because the CLI wrote it to a temporary stderr file that the screen then removes. A send that drew no turn would look like a bot that had not answered yet, and an operator would sit in front of a screen that had already given up.

The resend is the other half. A failed turn is not a lost message: the line is still in the draft and in the composer's history, so `Enter` sends it again with no recall, and a second run appends a second reply. Reading the file after exit is how the operator learns that the failed reply was kept rather than rolled back, because a transcript that quietly dropped a failed turn would read as a conversation that had never failed at all.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a chat send whose run failed draws the failed turn and the notice row with the send's exit line and `Enter send again`, that the sent line is kept for a resend, and that the resend against a working executor lands its reply with both replies kept in the file.
- Real user request: `Send my bot a line, show me the failure on the screen when the run fails, then send the same line again once the executor works and show me both replies were kept.`
- Prompt: `Send my bot a line, show me the failure on the screen when the run fails, then send the same line again once the executor works and show me both replies were kept.`
- Expected execution process: build the binary, make the world with one chat bot, write the stand-in that fails every run, open the screen at 120 columns by 30 rows with the composer holding the keys, type `run the report` and press `Enter`, read the failed turn and the notice row, swap the stand-in from a second shell for one that prints `$W/reply.md`, press `Ctrl+U`, then `Up` and `Enter`, watch the reply land, leave with `Ctrl+D` twice, then read the transcript as JSON.
- Expected signals: the working line `⠋ pb-chat is working… 0s` and the pane's title `pb-chat · 0 messages · working` on the pane's top rule while the send is out; the failed turn `✗ failed: crash` with the facts line `  pb-chat · now` under the pane's title `pb-chat · run the report · 2 messages`; the notice row `✗ bots: chat --message exited 1: partial output · Enter send again`; the kept draft `❯ run the report`, the composer's bare row `❯   Message pb-chat` once `Ctrl+U` clears that draft, then the draft `❯ run the report` back after `Up`; the pane's title `pb-chat · run the report · 4 messages` on the pane's top rule with the reply `• The report is ready.`, the notice row cleared and `✓ pb-chat done` at the status bar's right end; `exit=0` and one transcript object carrying `"version": 1`, `"conversationId": "pb-chat"` and four messages whose texts are `run the report`, `failed: crash`, `run the report` and `The report is ready.`.
- Desired user-visible outcome: the operator sees the failed send as a turn and a line that says why, clears that draft, recalls the line with `Up` and sends it again, and finds both replies in the file once the screen is gone.
- Pass/fail: PASS if the failed turn, the notice row with the exit line and `Enter send again`, the kept draft, the landed reply and the four stored messages all draw and read as named here. FAIL if the failed turn is missing, the notice row is missing or names another line or key, the line is gone from the draft after the failed send, `Up` after a `Ctrl+U` clear brings nothing back, the reply is missing or the file holds another count, order or text.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Send my bot a line, show me the failure on the screen when the run fails, then send the same line again once the executor works and show me both replies were kept.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, with its own state root and account home, so nothing here touches the operator's own bots or conversations.

> **Executor stand-in.** `pui` and `pbots` put the world's `bin` and the shipped test executor first on `PATH`, so `runtime: {kind: cli-codex}` resolves to the stand-in this scenario writes rather than to a model. The first stand-in prints one line to its stderr and exits 1, so the send appends a failed turn.

> **The size matters.** Open the screen at 120 columns by 30 rows. The wholeness of the row is the point: at 120 columns the pane is 118 columns wide, and the notice row comes to 66 columns, so it is not cut and no `…` stands on it. The tab strip, the status bar and the pane's two rules take four rows, so the pane holds 26 text rows, the terminal's rows less 4, and the composer draws between its two quiet rules from 9 text rows out. With 8 text rows or fewer the composer is one bare row with no rules, so a failure has no row of its own above it and its line moves to the status bar's right end.

### Commands

Run from the repository root in a POSIX shell. One block, five turns: the block builds the binary once, writes the failing stand-in, opens the screen and reads the conversation once the screen has exited. The command that has to run in a second shell is given in Turn 3, and the second block removes the world.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot.
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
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
# The stand-in for this scenario: it prints one line to stderr and exits 1 instead of a reply.
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0-standin"; exit 0; fi\ncat >/dev/null\necho "partial output" >&2\nexit 1\n' > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 5. Read what the scenario changed: the four messages the two sends appended.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens on the chat with the composer holding the keys

- Action: in the shell where step 1 defined `pui`, run `pui`, and look at the Chat tab once the first reads have landed.
- Expected: the screen opens on the Chat tab, and the pane's title, on the top rule of the pane, reads `pb-chat · 0 messages`, the chosen bot's id and the count of a conversation that holds no message. The title stands on that rule, not on a row of its own.
- Expected: the welcome block stands on the page under the pane's top rule while the transcript holds no turn, and its send line reads `send to pb-chat` under the key `type + Enter`, so the block names the send before the operator makes one.
- Expected: the composer's row, between its two quiet rules, reads `❯   Message pb-chat`, the words a composer draws while it holds the keys and no send is out. Typing goes to `pb-chat` with no key pressed first.

```text
 ╭─ pb-chat · 0 messages ─────────────────────────────────────────────────────────────────────────────────────────────╮
❯   Message pb-chat
```

The welcome block stands between the pane's top rule and the composer row, so the block above quotes those two lines rather than the rows between them. The rule above the composer carries the bot's own name at its right end.

### Turn 2 -- the run fails and the pane draws the failed turn and the notice row

- Action: with the composer focused, type `run the report` and press `Enter` once.
- Expected: while typing, the composer draws the draft as it was typed, `❯ run the report`, because the words that say what Enter does give way to the text it acts on.
- Expected: while the send is out, the transcript holds one row, the working line where the reply will land, and the pane's title adds the working word. The working line reads `⠋ pb-chat is working… 0s`, where the mark is one of `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, stepping every 250 ms, and the elapsed label counts whole seconds since the send.

```text
 ╭─ pb-chat · 0 messages · working ───────────────────────────────────────────────────────────────────────────────────╮
⠋ pb-chat is working… 0s
```

- Expected: the stand-in exits 1 without printing a reply, so the run appends one bot turn whose text begins `failed: `. The transcript draws that turn under the mark `✗`, the mark every reply that begins `failed: ` opens on, followed by the reason the run recorded, which is `crash` for a child that exited with a status other than 0. The facts line under it names the bot and the age, two columns in, as it does under every reply.

```text
 ╭─ pb-chat · run the report · 2 messages ────────────────────────────────────────────────────────────────────────────╮
❯ run the report
  <account> → pb-chat · now

✗ failed: crash
  pb-chat · now
```

- Expected: `<account>` is the operator's own account name, the name `bots` records in the message's `by` key, so the line reads the login of whoever ran the screen and not a fixed word. The age reads `now` because a turn under a minute old never counts seconds.
- Expected: the notice row is the last body row above the composer's top rule, and it opens on the same failed mark, then the send's exit line, then the separator and the key. The exit line is the CLI's `bots: chat --message exited 1: ` and then `partial output`, the one line the stand-in wrote to its own stderr, because the run echoes its child's stderr to the CLI's own stderr. The key label reads `Enter send again`, because the chat is still typing.

```text
✗ bots: chat --message exited 1: partial output · Enter send again
```

- Expected: the executor's audit note, `[executor-audit] child stdout 0 bytes, not echoed`, is not on the row, though the dispatch wrote it to the send's stderr ahead of the stand-in's line, because the screen drops every audit note before it picks the sentence a row draws. An audit note reports how much child output the run kept back, which is a diagnostic of a send that went through and never a sentence a failure row carries.
- Expected: the draft holds the line again and the composer draws `❯ run the report`, because the send appended a failed turn, and a run that fails after its message was appended puts the text back in front of the draft. The line is also the newest composer history line, so the resend needs one key and no recall, and the clear and `Up` of Turn 4 read that line back out of the history.

### Turn 3 -- a second shell swaps the stand-in for one that answers

- Action: leave the screen running and, in a second terminal, write the reply and the stand-in that prints it. The path in `W` is the one the first shell printed after `world:` at step 1.

```bash
# Second shell. W is the path the first shell printed after `world:`.
W="<world path from the first shell>"
printf 'The report is ready.\n' > "$W/reply.md"
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0-standin"; exit 0; fi\ncat >/dev/null\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
```

- Expected: both commands exit 0, `ls -l "$W/bin/codex"` lists it as executable, and `cat "$W/reply.md"` prints `The report is ready.`.
- Expected: the screen draws nothing new for either command. The world's `bin` comes first on the next send's `PATH`, so the stand-in is resolved again on the next send and the swap costs the screen no key.
- Expected: the notice row is unchanged by the swap. A send or a chat read is what replaces that row, and neither ran here, so it still names the failed send's exit line.

### Turn 4 -- the recalled line goes out again and the reply lands

- Action: in the screen, press `Ctrl+U` once and look at the composer, then press `Up` once and look again, then press `Enter` once. The failed send already put the line back, so `Ctrl+U` is what takes it out of the draft, and `Up` is what puts it back as the newest history line.
- Expected: the frame after `Ctrl+U` draws the composer's bare row, `❯   Message pb-chat`, because the clear empties the draft and the words that say what Enter does stand only while the draft holds no text. The transcript above the composer is unchanged.
- Expected: the frame after `Up` draws `❯ run the report` again, the newest history line recalled into the empty draft, and the transcript above it is unchanged.

```text
 ╭─ pb-chat · run the report · 2 messages ────────────────────────────────────────────────────────────────────────────╮
❯ run the report
```

- Expected: `Enter` sends it a second time. The send appends a second human message and dispatches a second run, and the transcript still holds the two turns it read until the send returns.
- Expected: the stand-in prints `The report is ready.` and exits 0, so the run completes and appends one bot turn for the answer. The turn draws under the reply bullet `•` with its facts line, and the pane's title counts four messages.

```text
 ╭─ pb-chat · run the report · 4 messages ────────────────────────────────────────────────────────────────────────────╮
❯ run the report
  <account> → pb-chat · now

✗ failed: crash
  pb-chat · now

❯ run the report
  <account> → pb-chat · now

• The report is ready.
  pb-chat · now
```

- Expected: the notice row is gone, and no row stands between the last turn and the composer's top rule, because the only line this send wrote to stderr was the executor's audit note for the reply's twenty-one bytes, and the screen drops that note before it picks a warning. The failed send's line goes with it, because a send that draws no warning clears the line a chat send drew before.

```text
• The report is ready.
  pb-chat · now

──────────────────────────────────────────────────────────────────────────────────────────────── pb-chat ──
❯   Message pb-chat
```

The blank row above the rule is where the notice row stood: the failed send's line went with the send that drew none.

- Expected: the status bar's right end reads `✓ pb-chat done` for the five seconds after the reply lands, which is how a send that worked announces itself once its row is gone. Read the transcript, not the status word, to judge what the send stored.
- Expected: the reply text is `The report is ready.`, twenty characters and a line feed, which is the twenty-one bytes the audit note for this send reported.
- Expected: the draft is empty again, because this send appended a turn, so the composer draws `❯   Message pb-chat`.

### Turn 5 -- the screen is left and the conversation is read

- Action: press `Ctrl+D` twice, the second press while the exit hint stands, then run the read of step 5 in the shell.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` at the status bar's right end and the screen stays open, and the second closes the screen with the shell prompt back.
- Expected: the read prints one JSON object with `exit=0`, carrying `"version": 1`, `"conversationId": "pb-chat"` and a `messages` array of four entries in the order they were appended, so neither reply was dropped or rewritten by the failure.
- Expected: the first entry carries `"role": "human"`, `"text": "run the report"`, the operator's own account name in `"by"` and `"runId": null`; the second carries `"role": "bot"`, `"text": "failed: crash"`, `"by": "bot"` and a `"runId"` naming the run that failed; the third is the human line again, a new message with a new id; the fourth carries `"role": "bot"`, `"text": "The report is ready."`, `"by": "bot"` and the second run's id.

```text
"role": "human", "text": "run the report"
"role": "bot", "text": "failed: crash"
"role": "human", "text": "run the report"
"role": "bot", "text": "The report is ready."
```

The block above is the four messages reduced to the two keys this scenario reads, in the order the object prints them, not a copy of the object's layout.

### Expected

- The composer row `❯   Message pb-chat` and the pane's title `pb-chat · 0 messages` on the pane's top rule in the first landed frame.
- The working line `⠋ pb-chat is working… 0s` and the pane's title `pb-chat · 0 messages · working` for the frames the first send is out.
- The failed turn `✗ failed: crash` with the facts line `  pb-chat · now`, under the pane's title `pb-chat · run the report · 2 messages`.
- The notice row `✗ bots: chat --message exited 1: partial output · Enter send again` on the last body row above the composer's top rule.
- The kept draft `❯ run the report`, then the reply `• The report is ready.` under the pane's title `pb-chat · run the report · 4 messages`, with the notice row cleared and `✓ pb-chat done` at the status bar's right end.
- The composer's bare row `❯   Message pb-chat` once `Ctrl+U` clears the kept draft, then the draft `❯ run the report` back after `Up` recalls it from the history.
- `Second Ctrl+D quits` at the status bar's right end on the first press, the shell prompt after the second, and `exit=0` with four messages in the order human, bot, human, bot, whose bot texts are `failed: crash` and `The report is ready.`.

### Evidence

Copy the first landed frame with the pane's title on its top rule and the composer row. Copy the frame that catches the working line and the working word in the pane's title. Copy the frame with the failed turn, its facts line and the notice row whole, and note the sentence the row carries after its colon. Copy the frame after the clear, with the composer's bare row and no draft text, and the frame after `Up`, with the draft row alone above the composer's rule. Copy the frame with four messages, the reply, the cleared notice row and the status bar's `✓ pb-chat done`. Copy the whole transcript object with `exit=0`, and note the account name the sender line carries against the `"by"` of the human messages and the two run ids the bot messages carry.

### Pass / Fail

- **Pass**: the failed send draws its turn and its notice row with the exit line and `Enter send again`, the line stays in the draft, `Up` after a `Ctrl+U` clear brings it back, the resend lands its reply, and the read after exit prints `exit=0` with four messages whose texts are `run the report`, `failed: crash`, `run the report` and `The report is ready.`.
- **Fail**: the failed turn is missing, the notice row is missing or names another line or key, the line is gone from the draft after the failed send, `Up` after the clear brings nothing back, the reply is missing, or the file holds another count, another order or another text.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the 020 terminal UX build spec before running any turn.
2. No notice row, and the status bar's right end carries the failure instead: the body is under `COMPOSER_FRAMED_ROWS` rows, so the composer draws no rules and the row has nowhere to stand. Resize to 30 rows and repeat the send.
3. The row reads `bots: chat --message exited 1: ` and the turn lands as `failed:`: the recursion guard failed the dispatch because the screen ran inside an AI session, and a chat send reports that as a failed run, never as exit 3. Run it from a plain terminal.
4. The transcript gains no turn and the row names a refusal: the send appended nothing, which is exit 2 or 4, so the text came straight back to the draft. Read the sentence, then press `Enter` to send the kept line again without recalling it.
5. The row reads `✗ bots: chat --message exited 1 · Enter send again`, with no colon and no sentence after it: every line the send wrote to stderr was one the screen drops, so the stand-in printed nothing of its own to its stderr. Check that the stand-in is the one the send resolved with `ls -l "$W/bin/codex"`.
6. The turn reads another reason than `crash`: the audit recorded a different failure for the dispatch, such as a timeout or an unavailable executor. Read the reason word against the audit's own failure rows in the world's state root.
7. The resend still fails after the swap: the second shell wrote to another world, or the file is not executable. Run `ls -l "$W/bin/codex"` and `cat "$W/reply.md"` in the same shell, then send again.
8. The reply lands but the row still names `partial output`: the row was not cleared, so the failed send's line outlived a send that drew no warning. Read `on_chat_sent`, which clears the line a chat send drew when the next send draws none.
9. The draft is empty after the failed send: nothing was put back, so the failed run was read as one that appended nothing. Read `restore_failed_text`, which a run that fails after its message was appended calls, then send again.
10. The mark draws as `x`, the bullet as `+` and the separator as `-`: the screen is in its `--ascii` form, so every glyph falls back. Run without `--ascii`.
11. The working line never appears: the stand-in answers in milliseconds, so the send can return before a frame draws the line. Read the line's source before calling it missing, because the row is built only while a send is out.
12. The status bar briefly reads `✗ pb-chat failed`: a run that just finished holds that end for five seconds. The failure's own line stays on the notice row, which is the row this scenario reads.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-failed-send.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The failed mark a reply whose text begins `failed: ` opens on, and the facts line under a turn |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The notice row's mark, its clipped sentence, the separator and the key label, and the title's place on the pane's top rule |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | `on_chat_sent` puts the text back for a send that appended a failed turn and for one that appended nothing, and clears the line a chat send drew when the next send draws no warning |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | `notice_key_label` names the key in each mode |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | `chat_notice` picks the line and the key while `chat_head_rows` reserves the row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` | `chat_send_in` maps exit 2 and 4 to no appended message and composes the exit line the row draws, and `without_progress` drops the progress line and every executor audit note before a warning is picked |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The draft row, the words a composer draws, and the rule that carries the bot's name |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The title that stands on the pane's top rule, names the bot, appends the conversation's own title and counts its messages |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line a send in flight draws where the reply will land |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | The `Up` history, `Ctrl+U clear`, `Enter send` and `Ctrl+D exit` rows |
| `.skilled/bin/bots.cjs` | `sendMessage` appends the line, writes the working line and returns the run's exit |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | The single appender: a failed run appends the bot message whose text is `failed: <reason>` |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | The run echoes its child's stderr to the CLI's own stderr, which is the sentence a failed send's row carries after its colon |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | The audit note and the byte count the row shows |

The re-sent line being a new message with a new id is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:154]. A failed run appending a bot message whose text is `failed: <exit reason>` is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:158].

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-081
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-failed-send.md`
