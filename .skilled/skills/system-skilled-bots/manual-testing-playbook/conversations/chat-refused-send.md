---
title: "BOT-080 -- A send to a disabled bot draws the refused run's turn and the send's exit line, and the next send after enable works"
description: "This scenario proves that a chat send to a bot a disabled switch holds is refused by the run and not by the verb, so the line lands and the refusal comes back as the turn `✗ failed: disabled` with the send's exit line beside `Enter send again` on the notice row, and that after `pbots enable` and a refresh the next send lands `• stub done` while the file after exit holds four messages."
version: 1.0.3.0
---

# BOT-080 -- A send to a disabled bot draws the refused run's turn and the send's exit line, and the next send after enable works

This document is the execution contract for `BOT-080`. It names the switch, the keys and the rows it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world holding one chat bot, and disables the bot after the enable, so the runtime's disabled switch holds it. The screen opens on the Chat tab with the bot already chosen and the composer holding the keys, so the operator types `are you there` and presses `Enter` with no other key. The verb does not refuse the send: a disabled bot is read when the run starts, not when the line is sent, so the line is appended, one run is dispatched, and the run is refused under the disabled switch before any executor starts. The drain appends one bot message whose text is `failed: disabled`, the pane draws that turn under `✗`, and it draws the send's exit line beside `Enter send again` on the notice row directly above the composer's top rule. The sent line comes back in the draft, because a send whose run failed after the message was appended puts its text back for `Enter` to send again, so the operator clears it with `Ctrl+U` before typing the second line, and the line stays as the newest composer history line.

The operator then enables the bot from a second shell, presses `Esc` and `r` in the screen, and the pane redraws the same two turns. The next send lands the stub's reply `stub done`, and the file after exit holds four messages: the line, the refused run's reply, the second line and the reply.

### Why This Matters

A disabled bot is the state an operator creates on purpose and then forgets, and the screen carries no flag for it: the status read this build makes reports the bot `ok` while the switch holds, so the first thing that names the state is the refusal itself. The turn names the reason word, and the notice row names the send's own exit, so the operator can tell a refused run from a lost line and from a bot that has not answered yet. The line the two classes draw is the other half. A verb refusal, exit 2 or 4, appends nothing and puts the text back in the composer, and a run refusal, exit 1, has already appended the line and puts the text back as well, behind a key that sends it again, so the two are read apart by the turn the refusal drew rather than by where the text went. The recovery from the run refusal is an enable and a new send, and this scenario clears the returned line rather than sending it twice.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a chat send to a bot a disabled switch holds is refused by the run and not by the verb, so the line lands and the refusal comes back as the turn `✗ failed: disabled` with the send's exit line beside `Enter send again` on the notice row, and that after `pbots enable` and a refresh the next send lands its reply.
- Real user request: `Send my bot a message while it is disabled, show me the refusal on the screen, then enable it and show me the next message gets through.`
- Prompt: `Send my bot a message while it is disabled, show me the refusal on the screen, then enable it and show me the next message gets through.`
- Expected execution process: build the binary, make the world with one chat bot, disable the bot after the enable, open the screen at 80 columns by 24 rows with the composer holding the keys, type `are you there` and press `Enter`, read the refused run's turn, the line back in the draft and the notice row, clear the draft with `Ctrl+U`, enable the bot from a second shell, press `Esc` and `r`, type `still there?` and send it, watch the reply land, leave with `Ctrl+D` twice, then read the transcript as JSON.
- Expected signals: the working line `⠋ pb-chat is working… 0s` and the pane's title `pb-chat · 0 messages · working` on the pane's top rule while the send is out; the refused run's turn `✗ failed: disabled` with the facts line `  pb-chat · now` under the pane's title `pb-chat · are you there · 2 messages`; the notice row `✗ bots: chat --message exited 1 · Enter send again`; the sent line back in the draft as `❯ are you there`, then the composer's words `❯   Message pb-chat` once `Ctrl+U` clears it, with that line kept as the newest history line; `bots: pb-chat no longer disabled` with `exit=0` from the second shell and the same two turns redrawn after `r`; the reply `• stub done` with `  pb-chat · now` under the pane's title `pb-chat · are you there · 4 messages` and the refused send's notice row cleared to a blank row; `exit=0` and one transcript object carrying `"version": 1`, `"conversationId": "pb-chat"` and four messages whose texts are `are you there`, `failed: disabled`, `still there?` and `stub done`.
- Desired user-visible outcome: the operator sees the disabled bot's refusal as a turn that names the reason and a row that names the send's own exit, enables the bot from a second shell, and finds the next message answered.
- Pass/fail: PASS if the refused run's turn, the notice row with the exit line and `Enter send again`, the redraw after the enable and the landed reply all draw as named here, and the read after exit holds the four messages. FAIL if the turn is missing or names another reason word, the notice row is missing or names another line or key, the enable fails, the reply is missing or the file holds another count, order or text.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Send my bot a message while it is disabled, show me the refusal on the screen, then enable it and show me the next message gets through.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, with its own state root and account home, so nothing here touches the operator's own bots or conversations. The disable in step 1 writes a switch under that state root and nothing anywhere else.

> **Executor stand-in.** `pui` and `pbots` put the shipped test executor first on `PATH`, so `runtime: {kind: cli-codex}` resolves to a stub that never calls a model. The stub answers every send with the one line `stub done`. The refused first send never reaches it, because the disabled switch is read before any executor starts, so no audit note runs for that send.

> **The size matters.** Open the screen at 80 columns by 24 rows. The tab strip, the status bar and the pane's two rules take four rows, so the pane holds 20 text rows, terminal rows minus 4. The pane's title stands on its top rule at every size that draws the rule. With 8 text rows or fewer the composer is one bare row with no rules, so a failure has no row of its own above the composer and its line moves to the status bar's right end. A terminal under 24 columns or 8 rows draws `Too small · Ctrl+D exit` alone. The longest row this scenario reads is the notice row, and at 80 columns it draws its sentence and its key label without a `…`.

> **A send is fast.** The refusal reads a switch under the run's lease and the stub answers in well under a second, so the working line and the working word in the pane's title are drawn for a frame at most and a slow eye may never catch them. The turns, the pane's title and the notice row are the pass; the working line is read from the frame that catches it.

### Commands

Run from the repository root in a POSIX shell. One block, five turns: the block builds the binary once, disables the bot, opens the screen and reads the conversation once the screen has exited. The command that has to run in a second shell is given in Turn 3, and the second block removes the world.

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
# The switch this scenario proves: the bot is disabled after the enable, so its next run is refused.
pbots disable pb-chat 2>/dev/null; echo "exit=$?"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 5. Read what the scenario changed: the four messages the two sends appended.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens on the chat with the bot disabled and the composer holding the keys

- Action: in the shell where step 1 defined `pui`, run `pui`, and look at the Chat tab once the first reads have landed. Step 1 printed `bots: pb-chat disabled` with `exit=0`, so the switch holds before the screen opens.
- Expected: the screen draws nothing for the disable. The status read this build makes reports the bot `ok` while the switch holds, so the pane looks like any conversation that holds no message.
- Expected: the pane's title reads `pb-chat · 0 messages` on the pane's top rule, the chosen bot's id and the count of a conversation that holds no message. The title stands on that rule, not on a row of its own.
- Expected: the welcome block stands on the page under the pane's top rule while the transcript holds no turn, and its send line reads `send to pb-chat` under the key `type + Enter`, so the block names the send before the operator makes one.
- Expected: the composer's row, between its two quiet rules, reads `❯   Message pb-chat`, the words a composer draws while it holds the keys and no send is out. Typing goes to `pb-chat` with no key pressed first.

```text
 ╭─ pb-chat · 0 messages ─────────────────────────────────────────────────────╮
❯   Message pb-chat
```

The welcome block stands between the pane's top rule and the composer row, so the block above quotes those two strings rather than the rows between them. The rule above the composer carries the bot's own name at its right end.

### Turn 2 -- the send to the disabled bot comes back as the refused run's turn and the notice row

- Action: with the composer focused, type `are you there` and press `Enter` once.
- Expected: while typing, the composer draws the draft as it was typed, `❯ are you there`, because the words that say what Enter does give way to the text it acts on.
- Expected: while the send is out, the transcript holds one row, the working line where the reply will land, and the pane's title adds the working word. The working line reads `⠋ pb-chat is working… 0s`, where the mark is one of `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, stepping every 250 ms, and the elapsed label counts whole seconds since the send.

```text
 ╭─ pb-chat · 0 messages · working ───────────────────────────────────────────╮
⠋ pb-chat is working… 0s
```

- Expected: the verb appends the line and dispatches one run, and the run is refused under the disabled switch before any executor starts, so no reply of the stub's kind exists for this send. The drain appends one bot message whose text begins `failed: `, and the transcript draws that turn under the mark `✗`, the mark every reply that begins `failed: ` opens on, followed by the reason the run recorded, which is `disabled` for the switch `pbots disable pb-chat` wrote. The facts line under it names the bot and the age, two columns in, as it does under every reply. The title counts two messages.

```text
 ╭─ pb-chat · are you there · 2 messages ─────────────────────────────────────╮
❯ are you there
  <account> → pb-chat · now

✗ failed: disabled
  pb-chat · now
```

- Expected: `<account>` is the operator's own account name, the name `bots` records in the message's `by` key, so the line reads the login of whoever ran the screen and not a fixed word. The age reads `now` because a turn under a minute old never counts seconds. The operator's row is drawn inside the pane's `│` sides and padded with blanks out to the right rule, because a turn stands on the page with no fill behind it.
- Expected: the notice row is the last body row above the composer's top rule, and it opens on the same failed mark, then the send's exit line, then the separator and the key. The exit line is the CLI's `bots: chat --message exited 1` with no sentence after the colon, because a run refused under the switch wrote nothing to the send's stderr beyond the working line the screen drops. The key label reads `Enter send again`, because the chat is still typing.

```text
✗ bots: chat --message exited 1 · Enter send again
```

- Expected: the send appended the line and the run then failed under the switch, so the line comes back in front of the draft: the composer draws `❯ are you there` and `Enter` sends that line again. The notice row keeps its key while a draft is there for `Enter` to send. The line is the newest composer history line too, so `Up` recalls it once it has left the draft.
- Action: press `Ctrl+U` once, the key that clears the whole draft, and read the composer and the notice row.
- Expected: the draft is empty and the composer draws its words again, `❯   Message pb-chat`. The notice row keeps the refused send's line and drops its key label, reading `bots: chat --message exited 1` with no failed mark in front of it, because the resend key stands only while a draft is there for `Enter` to send.

### Turn 3 -- a second shell enables the bot and a refresh reads the conversation again

- Action: leave the screen running and, in a second terminal, run the enable from the repository root. The path in `W` is the one the first shell printed after `world:` at step 1.

```bash
# Second shell, from the repository root. W is the path the first shell printed after `world:`.
W="<world path from the first shell>"
node .skilled/bin/bots.cjs enable pb-chat --repo "$W/checkout" 2>/dev/null; echo "exit=$?"
```

- Expected: the enable prints `bots: pb-chat no longer disabled` with `exit=0`, so the switch that held the bot is gone. The world's own config names the state root, so the enable needs `--repo` and nothing else from the first shell.
- Expected: the screen draws nothing new for the enable. A switch is read when a run starts, not pushed to a running screen, so the pane is unchanged until the operator acts.
- Action: back in the screen, press `Esc` once, then press `r` once.
- Expected: `Ctrl+U` left the composer typing with an empty draft, so `Esc` leaves typing first. At rest the row the composer draws reads `❯ Enter to type`, and the notice row's key comes back with the mode as `Enter type`, because at rest `Enter` focuses the composer rather than sending.

```text
❯ Enter to type
```

- Expected: `r` is the refresh key at rest, labeled `r refresh` in help, and it reads every surface again, the transcript included. The pane redraws the same two turns under the pane's title `pb-chat · are you there · 2 messages`, because a refresh reads, it does not clear a send's line: the notice row keeps standing with the exit line and the key, back as `Enter type` while the chat is at rest.

### Turn 4 -- the next send after the enable lands its reply

- Action: press `Enter` once, type `still there?`, then press `Enter` once.
- Expected: the first `Enter` puts the composer in typing mode, and the row reads `❯   Message pb-chat` again. The notice row's key leaves while the draft is empty and returns as `Enter send again` on the first typed letter, because the resend key stands only while a draft is there for `Enter` to send. The draft then draws as it is typed, `❯ still there?`.
- Expected: while the send is out, the transcript holds the two turns it read and the working line where the reply will land, and the pane's title adds the working word to the count and the conversation title it has.

```text
 ╭─ pb-chat · are you there · 2 messages · working ───────────────────────────╮
⠋ pb-chat is working… 0s
```

- Expected: this run is not refused, because the switch is gone. The stub answers `stub done`, the drain appends one bot message for the answer, and the turn draws under the reply bullet `•` with its facts line, under the pane's title `pb-chat · are you there · 4 messages`.

```text
 ╭─ pb-chat · are you there · 4 messages ─────────────────────────────────────╮
❯ are you there
  <account> → pb-chat · now

✗ failed: disabled
  pb-chat · now

❯ still there?
  <account> → pb-chat · now

• stub done
  pb-chat · now
```

- Expected: the notice row is cleared. A send that exits 0 keeps no warning of its own, and an executor's audit note is dropped before a warning is picked, because the note reports how much child output the run kept back and never a failure to show. So the last body row above the composer's top rule is blank, with no failed mark and no `Enter send again` standing on it.
- Expected: the row's presence, not its mark, is what tells the two sends apart. The refused first send wrote no audit note, because no executor started, so its exit line stood on the row until this send cleared it. A row that offers a key draws the failed mark whatever its line means, so the mark the refusal drew was no verdict on the send. Read the transcript to judge a send.
- Expected: the draft is empty again, because a send that exits 0 puts nothing back, so the composer draws `❯   Message pb-chat`.

### Turn 5 -- the screen is left and the conversation is read

- Action: press `Ctrl+D` twice, the second press while the exit hint stands, then run the read of step 5 in the shell.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` at the status bar's right end and the screen stays open, and the second closes the screen with the shell prompt back.
- Expected: the read prints one JSON object with `exit=0`, carrying `"version": 1`, `"conversationId": "pb-chat"` and a `messages` array of four entries in the order they were appended, so the refused run's reply was kept rather than rolled back.
- Expected: the first entry carries `"role": "human"`, `"text": "are you there"`, the operator's own account name in `"by"` and `"runId": null`, because a human message belongs to no run. The second carries `"role": "bot"`, `"text": "failed: disabled"`, `"by": "bot"` and a `"runId"` naming the run the switch refused. The third is the second human line, a new message with a new id. The fourth carries `"role": "bot"`, `"text": "stub done"`, `"by": "bot"` and the second run's id.

```text
"role": "human", "text": "are you there"
"role": "bot", "text": "failed: disabled"
"role": "human", "text": "still there?"
"role": "bot", "text": "stub done"
```

The block above is the four messages reduced to the two keys this scenario reads, in the order the object prints them, not a copy of the object's layout.

### Expected

- The composer row `❯   Message pb-chat` and the pane's title `pb-chat · 0 messages` on the pane's top rule in the first landed frame, with no row that names the switch.
- The working line `⠋ pb-chat is working… 0s` and the pane's title `pb-chat · 0 messages · working` for the frames the first send is out.
- The refused run's turn `✗ failed: disabled` with the facts line `  pb-chat · now`, under the pane's title `pb-chat · are you there · 2 messages`.
- The notice row `✗ bots: chat --message exited 1 · Enter send again` on the last body row above the composer's top rule.
- The sent line back in the draft as `❯ are you there`, then `Ctrl+U` clearing it to `❯   Message pb-chat` and the row dropping its key to `bots: chat --message exited 1`.
- `bots: pb-chat no longer disabled` with `exit=0` from the second shell, then the same two turns redrawn after `Esc` and `r`, with the row's key back as `Enter type` at rest.
- The reply `• stub done` with `  pb-chat · now` under the pane's title `pb-chat · are you there · 4 messages`, with the refused send's notice row cleared to a blank last body row.
- `Second Ctrl+D quits` at the status bar's right end on the first press, the shell prompt after the second, and `exit=0` with four messages in the order human, bot, human, bot, whose texts are `are you there`, `failed: disabled`, `still there?` and `stub done`.

### Evidence

Copy the first landed frame with the pane's title on its top rule and the composer row. Copy the frame that catches the working line and the working word in the pane's title. Copy the frame with the refused run's turn, its facts line, the line back in the draft and the notice row whole, and note that the exit line has no sentence after its colon. Copy the frame after `Ctrl+U`, with the composer's words back and the row's key gone. Copy the second shell's enable output with its exit. Copy the frame after the refresh, with the row's key back as `Enter type`. Copy the frame with four messages and the reply, and note the blank row where the refusal's line stood. Copy the whole transcript object with `exit=0`, and note the account name the sender lines carry against the `"by"` of the human messages and the two run ids the bot messages carry.

### Pass / Fail

- **Pass**: the refused send draws its turn `✗ failed: disabled` and its notice row with the exit line and `Enter send again`, the sent line comes back in the draft and `Ctrl+U` clears it to `❯   Message pb-chat`, the enable prints `bots: pb-chat no longer disabled`, the refresh redraws the same turns, the next send lands `• stub done` on a blank notice row, and the read after exit prints `exit=0` with four messages whose texts are `are you there`, `failed: disabled`, `still there?` and `stub done`.
- **Fail**: the turn is missing or names another reason word, the notice row is missing or names another line or key, the line does not come back in the draft, the enable fails or prints another word, the reply is missing, a notice row still stands after the reply, or the file holds another count, another order or another text.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the 020 terminal UX build spec before running any turn.
2. No notice row, and the status bar's right end carries the failure instead: the pane holds 8 text rows or fewer, so the composer is one bare row with no rules and a failure has no row of its own above it. Resize to 24 rows and repeat the send.
3. The row reads `bots: chat --message exited 1: ` and the turn lands as `failed:`: the recursion guard failed the dispatch because the screen ran inside an AI session, and a chat send reports that as a failed run, never as exit 3. Run it from a plain terminal.
4. The turn reads `failed: paused`: the bot was paused rather than disabled, so the word names the switch that holds it. The screen flow is the same either way; only the reason word differs.
5. The turn reads another reason than `disabled`, such as `routine-fatigued`: a bot the fatigue threshold switched off reports its own cause. Read the reason word against the switch that is set in the world's state root.
6. The pane stays on `pb-chat · 0 messages` and the row names a refusal sentence: the send appended nothing, which is exit 2 or 4, so the text came straight back to the draft. Read the sentence, then press `Enter` to send the kept line again without recalling it.
7. The row reads `✗ bots: chat --message exited 1: <sentence>` for the refused send: the run wrote a line of its own to stderr, so the exit line carries it after the colon. Read the sentence against the switch the world's state root holds; an executor's audit note is never that sentence, because the screen drops it before a warning is picked.
8. The next send still draws `failed: disabled` after the enable: the enable ran against another checkout, or `W` in the second shell is not the path the first shell printed. Compare the two, then enable and send again.
9. Pressing `Enter` right after `Ctrl+U` sends nothing: the clear emptied the draft. Press `Up` first, which recalls the line, or type the new line.
10. The mark draws as `x`, the bullet as `+` and the separator as `-`: the screen is in its `--ascii` form, so every glyph falls back. Run without `--ascii`.
11. The working line never appears: the refusal and the stub answer in milliseconds, so the send can return before a frame draws the line. Read the line's source before calling it missing, because the row is built only while a send is out.
12. The status bar's right end holds `✓ pb-chat done` for five seconds after a run finishes: a run that just finished holds that end, and the refusal's own words stay on the turn and the notice row, which are the rows this scenario reads.
13. The pane's title carries the conversation's own title, so it reads `pb-chat · are you there · 2 messages` rather than `pb-chat · 2 messages`: the list read derives a title from the conversation's first human line. A conversation with no human line yet draws the bot and the count alone.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-refused-send.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The `✗` mark a reply whose text begins `failed: ` opens on, and the facts line under a turn |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The notice row's mark, its clipped sentence, the separator and the key label, and the row's place above the composer |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | `on_chat_sent` puts the text back for a run that failed after the message was appended and for a send that appended nothing, and `ChatClear` empties a draft for `Ctrl+U` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | `chat_notice` picks the line and the key |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | `notice_key_label` renames the key with the mode |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs` | `refresh` reads again without clearing a send's line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` | The chat send's exit classes, where exit 2 and 4 mean nothing was appended, the exit line the row draws, and the audit note `without_progress` drops before a warning is picked |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The words the composer draws in each mode, and the hint a send in flight hides |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The title that stands on the pane's top rule, names the bot, the conversation's title `state/identity.rs` reads, counts its messages and adds `working` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line a send in flight draws where the reply will land |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | The `Enter type`, `Esc leave`, `Up` history, `Ctrl+U clear`, `r refresh` and `Ctrl+D exit` rows |
| `.skilled/bin/bots.cjs` | `sendMessage` appends the line, drains the request and returns the run's exit |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | The disabled switch read under the run's lease that refuses the run before any executor starts |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | The single appender: a quarantined chat request appends the bot message whose text is `failed: <reason>` |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | The audit note and byte count a run writes to stderr, which the screen drops before a warning is picked |

The message keys, with `runId: null` on a human message and `by: "bot"` on a bot message, are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:154]. A run that is refused or quarantined still appending exactly one bot message, whose text is `failed: <exit reason>` for a failure, is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:158].

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-080
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-refused-send.md`
