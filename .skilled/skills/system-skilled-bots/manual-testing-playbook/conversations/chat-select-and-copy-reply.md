---
title: "BOT-084 -- A copied reply returns through the composer as text or as one chip"
description: "This scenario proves that a triple click copies the reply's own text and a double click the file path inside it as one word, each leaving `Copied N characters with pbcopy` on the status bar while `pbpaste` in a second shell prints what was taken, that a short paste lands in the composer as its text and a paste over ten lines lands as one chip that one `Backspace` takes whole, and that the send draws the pasted text as typed under its sender line with the stand-in reply under it, and the read after exit holds four messages, human, bot, human, bot."
version: 1.0.5.0
---

# BOT-084 -- A copied reply returns through the composer as text or as one chip

This document is the execution contract for `BOT-084`. It names the send, the two clicks that copy, the two pastes that land in the composer and the rows each one draws, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, writes the stand-in executor's reply file, and opens the screen on a throwaway world that holds one chat bot. The operator sends `how do I test it?`, and the stand-in answers with the one line `Run cargo test --locked in the crate folder, then open target/release/bots-ui.`, so the transcript holds a reply with a drawn row worth copying.

The operator then takes the reply apart with the mouse. A triple click takes the whole drawn row, and the release copies the message's own text, the reply mark and the space after it left out, so the status bar names the count and the tool it took while `pbpaste` in a second shell prints the line. A double click on the path inside that row takes it as one word that ends before the sentence's full stop, and the release copies that too.

The operator then hands the copy back through the composer. `Enter` drops the selection the double click drew and the paste lands in the draft as its text, because a paste only draws as the chip `[pasted N lines]` over ten lines. A second paste of twelve staged lines lands as one chip, and one `Backspace` takes the chip whole and leaves the path before it. `Enter` sends the pasted text, the reply lands again, and the read after exit holds the two exchanges, the pasted text stored as it was typed.

### Why This Matters

A reply is the one text the operator does not want to retype: it names the command, the path and the order the bot just gave. A transcript that cannot hand that text to the clipboard makes the operator copy it out by hand, and a copy whose count or tool the screen does not name leaves them guessing which clipboard holds it. The paste side is where the screen can betray them the other way: a paste that sent itself would start one run per line, a paste drawn as its own twelve lines would bury the draft, and a `Backspace` that took half a chip would send half a paste. The count on the status bar and the chip that leaves whole are how the operator knows the round trip carried exactly the text they selected and nothing else.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a triple click copies the reply's own text and a double click the path in it as one word, each leaving `Copied N characters with pbcopy` on the status bar, that a short paste lands in the composer as its text and a paste over ten lines as one chip that `Backspace` takes whole, and that the send draws the pasted text as typed with the reply under it.
- Real user request: `Copy a line out of my bot's reply, paste it back into the message box, and send it.`
- Prompt: `Copy a line out of my bot's reply, paste it back into the message box, and send it.`
- Expected execution process: build the release binary, write the stand-in reply, open the screen at 100 columns by 30 rows, send `how do I test it?`, triple-click the reply row and read `pbpaste`, double-click the path and read `pbpaste`, press `Enter` and paste the path, stage twelve lines and paste them, press `Backspace`, press `Enter` to send, leave with `Ctrl+D` twice, then read the transcript as JSON.
- Expected signals: the reply row `● Run cargo test --locked in the crate folder, then open target/release/bots-ui.` whole on one row. `Copied 78 characters with pbcopy` after the triple click and `pbpaste` printing the reply's own text, its mark left out. `Copied 22 characters with pbcopy` after the double click and `pbpaste` printing the path without the full stop. The composer row `❯ target/release/bots-ui` after the short paste. The chip row `❯ target/release/bots-ui[pasted 12 lines]` and the row `❯ target/release/bots-ui` after one `Backspace`. The working line `⠋ pb-chat · working… 0s · Esc to stop` and the caption on the pane's first row `pb-chat · how do I test it? · 2 messages · working` while the send is out. The human turn `▎ target/release/bots-ui` with the sender line `  <account> → pb-chat · now` and the reply again under the pane's title `pb-chat · how do I test it? · 4 messages`. `exit=0` and four messages, human, bot, human, bot, from the read.
- Desired user-visible outcome: the operator takes a reply apart with the mouse, hands a piece of it back through the composer, and sees the round trip land on the screen and in the file exactly as selected.
- Pass/fail: PASS if each click copies the message's own text it marks, the reply row's mark left out of the triple click's copy, with the count it names, the short paste lands as its text and the long one as one chip that `Backspace` takes whole, and the send draws the pasted text as typed with the reply under it and the read holds four messages. FAIL if a click copies text the row does not hold or names another count, the short paste draws a chip or the long one draws its own lines, `Backspace` leaves part of a chip, the human turn draws other text than was pasted, or the read holds another count, order or role.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Copy a line out of my bot's reply, paste it back into the message box, and send it.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. Both sends in this scenario are covered by that guard, and only a real terminal reports a triple click, a double click and a paste.

> **Executor stand-in.** `pui` and `pbots` put the shipped test executor first on `PATH`, and the block then puts the scenario's own stand-in first of all, so `runtime: {kind: cli-codex}` resolves to a shell script that never calls a model. The stand-in answers every send with the one line of `$W/reply.md`, so no turn here waits on a model. The bot's body names that same line and forbids a question there, so a copy of this block on a real executor answers with the line the turns copy instead of parking a clarifying question, whose needs-you mark and held second send would leave every count unmet.

> **The size matters.** Resize the terminal to 100 columns by 30 rows before the first turn. The reply draws on one row at this width, so the triple click takes the whole line and the path is one word under the pointer rather than two halves of a wrap.

> **The copies are real.** The triple click and the double click replace the contents of the operator's own clipboard, because that is the only way to prove the text arrived, and `pbpaste` reads it back. The staged paste replaces the clipboard a third time. The toast lasts three seconds, so read the status bar's right end at once after each release.

> **The paste chord is the terminal's.** The screen turns bracketed paste on, so `Cmd+V` on macOS arrives as one paste; most Linux terminals paste with `Ctrl+Shift+V`. A terminal that does not mark a paste sends the same text as a fast run of keys, and a run whose keys arrive within 8 ms of each other lands as one paste the same way.

### Commands

Run from the repository root in a POSIX shell. One block, three steps: the block builds the binary once, writes the throwaway world and the stand-in reply, and opens the screen. The turns below happen in it, with a second shell beside it for `pbpaste` and the staged paste, and the read runs once the screen has exited. The second block removes the world.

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
printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat. Do not run tools or edit files. Reply with exactly this one line and nothing else: Run cargo test --locked in the crate folder, then open target/release/bots-ui. Ask nothing and print no decision line, because there is nothing to decide.\n' > "$W/checkout/bots/pb-chat/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# The stand-in for this scenario: it prints the reply whose line the turns copy and paste back, so every send appends that turn.
printf 'Run cargo test --locked in the crate folder, then open target/release/bots-ui.\n' > "$W/reply.md"
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 3. Read what the scenario changed: the two exchanges the two sends appended.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the send draws the reply with a row worth copying

- Action: type `how do I test it?` and press `Enter` once, then watch the pane until the reply lands. The composer holds the keys from start-up, so no other key is pressed first.
- Expected: while typing, the composer draws the draft after its prompt, `❯ how do I test it?`. While the send is out, the caption on the pane's first row adds the working word, so that row reads `pb-chat · 0 messages · working`, and the working line `⠋ pb-chat · working… 0s · Esc to stop` stands on its own row inside the pane where the reply will land, its mark stepping every 250 ms.

- Expected: when the send returns, the operator's turn and the reply draw inside the pane with a blank row between them, and the caption on the pane's first row names the bot, the conversation's own title and the count, `pb-chat · how do I test it? · 2 messages`, because the runtime names a conversation after its first human message. The operator's turn opens on the bar `▎`, the reply opens on the mark `●`, each with one muted facts line under it, and both stand as plain text on the page with no fill behind them:

```text
▎ how do I test it?
  <account> → pb-chat · now

● Run cargo test --locked in the crate folder, then open target/release/bots-ui.
  pb-chat · now
```

- Expected: `<account>` is the operator's own account name, the name the conversation records in the message's `by` key, so the line reads the login of whoever ran the screen and not a fixed word. The ages read `now` because a turn under a minute old never counts seconds.
- Expected: watch the notice row, the row directly above the composer's top rule. `bots-ui` drops the executor's audit note, `[executor-audit] child stdout 79 bytes, not echoed`, before it picks a warning, and on a send that exits 0 a notice may carry only a line the bots CLI wrote itself, marked `bots: `, so after a send that appended both messages the row stands empty and the two messages and the count stay as they are.

### Turn 2 -- the triple click copies the reply row whole

- Action: press the left button three times on the reply row, the presses within half a second on the same cell, then let go. Read the copy in the second shell with `pbpaste`.
- Expected: the whole drawn row reverses while it is selected, the reply mark and the space after it included, and the muted facts line under it is not part of the selection, because a triple click takes the one drawn row under the pointer.
- Expected: on release the status bar's right end holds the toast `Copied 78 characters with pbcopy` for the three seconds the toast holds it, while the keys that act now stay on its left.

- Expected: `pbpaste` in the second shell prints `Run cargo test --locked in the crate folder, then open target/release/bots-ui.`, the reply's own text rather than the drawn row, because a copy leaves the turn's mark out: the row is 80 cells and the copy holds its 78 characters of text, and the text stays on the clipboard after the row's three seconds are gone.
- Expected: on Linux the toast names the first tool that took the copy, one of `wl-copy`, `xclip` and `xsel`, and inside tmux it appends `and tmux`.

### Turn 3 -- the double click copies the path as one word

- Action: press the left button twice on `target/release/bots-ui` in the reply row, the two presses within half a second on the same cell, then let go. Read the copy with `pbpaste` again.
- Expected: the path draws reversed as one selection that ends before the sentence's full stop, because a double click takes the run of non-blank cells under the pointer and drops the punctuation that ends a sentence, and the `/` and `-` of the path are word characters to it.
- Expected: on release the status bar's right end holds the toast `Copied 22 characters with pbcopy`.

- Expected: `pbpaste` prints `target/release/bots-ui`, the path without the full stop, because the drop happened before the copy and not in the paste.

### Turn 4 -- the short paste lands in the composer as its text

- Action: press `Enter` once, then paste with the chord the terminal carries, `Cmd+V` on macOS and `Ctrl+Shift+V` in most Linux terminals.
- Expected: the press drops the selection the double click drew, because `Enter` is one of the keys that clear a selection, and it sends nothing, because the draft is empty and an empty send is dropped. The composer row still reads `❯   Message pb-chat`, the words it draws while it holds the keys, which it has held since the screen chose its bot at start-up.
- Expected: the paste lands in the draft at the caret as its text. A paste of ten lines or fewer is never a chip; a paste only draws as the chip `[pasted N lines]` over ten lines. The composer draws the pasted path after its prompt:

```text
❯ target/release/bots-ui
```

- Expected: the composer cannot tell a bracketed paste from a fast key run: the bracketed paste arrives as one paste message, and the detector in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/paste_burst.rs` folds a run whose keys arrive within 8 ms of each other into one paste that lands the same way, so the draft holds the path either way.

### Turn 5 -- a paste over ten lines draws as one chip, and Backspace takes it whole

- Action: in the second shell stage twelve lines on the clipboard, `seq 1 12 | pbcopy` on macOS, or the same pipe into `wl-copy`, `xclip -selection clipboard` or `xsel --clipboard --input` where the platform takes one of those. Then paste with the same chord as Turn 4.
- Expected: twelve lines are over ten, so the paste lands as one chip naming its line count and the draft never shows the twelve lines. The chip is one unit, and the composer draws it after the path the draft already holds:

```text
❯ target/release/bots-ui[pasted 12 lines]
```

- Action: press `Backspace` once.
- Expected: the caret stood just after the chip, so the whole chip goes and the path before it stays, and the composer reads:

```text
❯ target/release/bots-ui
```

- Expected: no half a chip survives the delete, and the paste the chip stood for leaves the store with it, because the draft no longer holds the chip it was kept for.

### Turn 6 -- the send draws the pasted text as typed and the reply again

- Action: press `Enter` once, then watch the pane until the reply lands.
- Expected: while the send is out, the caption on the pane's first row adds the working word, `pb-chat · how do I test it? · 2 messages · working`, and the working line `⠋ pb-chat · working… 0s · Esc to stop` stands where the reply will land.

- Expected: when the send returns, the human turn draws the pasted text as typed, because an operator's turn never draws as markdown, and the reply lands again under its mark, with the caption on the pane's first row counting four, `pb-chat · how do I test it? · 4 messages`. The first exchange stands above these rows, so the block below is the newest exchange rather than six adjacent rows from the title down:

```text
▎ target/release/bots-ui
  <account> → pb-chat · now

● Run cargo test --locked in the crate folder, then open target/release/bots-ui.
  pb-chat · now
```

- Expected: the sent text is the path without the full stop, the text the selection copied and the draft held, and not the drawn row with its mark, because the double click dropped the full stop before the copy and the paste carried what the clipboard held.

### Turn 7 -- the screen is left and the conversation is read

- Action: press `Ctrl+D`, read the hint, press `Ctrl+D` again, then run the block's step 3.
- Expected: the first `Ctrl+D` holds `Second Ctrl+D quits` at the status bar's right end and the screen stays open, and the second closes the screen with the shell prompt back.
- Expected: the read prints one JSON object with `exit=0`, carrying `"version": 1`, `"conversationId": "pb-chat"` and a `messages` array of four entries in the order they were appended: human `how do I test it?`, bot the reply line, human `target/release/bots-ui`, bot the reply line again.
- Expected: each human entry carries the operator's own account name in `"by"` and `"runId": null`, and each bot entry carries `"by": "bot"` and a `"runId"` naming the run the message answered. The third entry's `"text"` is `target/release/bots-ui`, which is the round trip's proof: the text the triple click and the double click took, held in the draft, sent and stored as typed.

### Expected

- The reply draws on one row at 100 columns, `● Run cargo test --locked in the crate folder, then open target/release/bots-ui.`, under the pane's title `pb-chat · how do I test it? · 2 messages`.
- The triple click leaves `Copied 78 characters with pbcopy` at the status bar's right end and `pbpaste` prints the reply's own text with the turn's mark left out.
- The double click leaves `Copied 22 characters with pbcopy` at the status bar's right end and `pbpaste` prints the path without the full stop.
- The short paste lands as its text, `❯ target/release/bots-ui`, and the twelve-line paste lands as one chip, `❯ target/release/bots-ui[pasted 12 lines]`, which one `Backspace` takes whole.
- The send leaves the working line `⠋ pb-chat · working… 0s · Esc to stop` and the caption on the pane's first row `pb-chat · how do I test it? · 2 messages · working` while it is out, then the human turn `▎ target/release/bots-ui` with the sender line `  <account> → pb-chat · now` and the reply again under the pane's title `pb-chat · how do I test it? · 4 messages`.
- `Second Ctrl+D quits` at the status bar's right end on the first press, the shell prompt after the second, and `exit=0` with four messages, human, bot, human, bot, from the read, the third carrying `"text": "target/release/bots-ui"`.

### Evidence

Copy the frame that catches the working line and the working title of the first send, and the frame with the two turns and the title `pb-chat · how do I test it? · 2 messages` on the pane's first row. Copy the status bar's right end after each release with its count, and the `pbpaste` output of both. Copy the composer row after the short paste, after the chip paste and after the `Backspace`. Copy the frame with the second exchange and the title `pb-chat · how do I test it? · 4 messages`, and note whether the notice row drew the executor audit line. Copy the whole transcript object with `exit=0`, and note the third message's `"text"`, the `"by"` of each entry and the run id each bot message carries.

### Pass / Fail

- **Pass**: each click copies the message's own text it marks with the count it names, the short paste lands as its text, the long paste lands as one chip that `Backspace` takes whole, the send draws the pasted text as typed with the reply under it, and the read prints `exit=0` with four messages whose roles are human, bot, human, bot.
- **Fail**: a click copies text the row does not hold or names another count, the short paste draws a chip, the long paste draws its own lines, `Backspace` leaves part of a chip or takes the path with it, the human turn draws other text than was pasted, or the read holds another count, order or role.
- **Skip**: only when there is no interactive terminal at hand, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing, or the release build failed. Read step 1's exit and its output before running any turn.
2. The screen opens on another tab, or the composer row reads `❯ Enter to type`: the first status read has not landed, or it lists no bot. Wait one poll, then run `pbots status --json` and read the bots it names.
3. The status bar draws no toast after a release: the toast's three seconds passed, or the exit hint held the right end. Read the right end at once after the release, before touching any key.
4. The triple click toast names a count other than 78: the terminal is narrower than the size note asks, so the reply wrapped and the triple click took the one drawn row under the pointer. Resize to 100 columns by 30 rows and rerun the scenario from a fresh world.
5. Either count differs from the row it names while the reply is on one row: the stand-in printed a line other than the one this scenario fixes. Read `$W/reply.md` and the block's stand-in lines.
6. The short paste drew a chip, or the twelve-line paste drew its own lines: the chip threshold did not hold. Read `PASTE_CHIP_LINES` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/draft.rs:18` and the paste arm in `chat_on_paste` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs`.
7. `Backspace` left part of the chip behind, or took the path with it: the delete did not take the chip whole. Read the `DeleteChar` arm and `keep_chips_whole` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs`.
8. The human turn draws other text than the path: the draft held something else when `Enter` sent. Read the composer row before the send, then the third message's `"text"` in the read.
9. The read holds three messages, or five: one send appended nothing, or one sent twice. Read the notice row and the enable step's exit, then the `messages` array's `"at"` order.
10. The notice row reads `✗ [executor-audit] child stdout 79 bytes, not echoed · Enter sends it again` after a send that appended both messages: the send's own stderr line became its warning and the pane drew it as a failure. Do not press `Enter` to send again, because the messages are already there and the empty draft sends nothing. Report the row against the notice's warning path.
11. `bots: bot-unknown: pb-chat`: the checkout does not define the bot the config read names. Read `$W/checkout/bots/pb-chat/BOT.md` and the enable step's exit.
12. The pane's caption names the bot and the count only, `pb-chat · 2 messages`, with no conversation title: the bot's list read has not landed since the first message, so the title the runtime derives from that message is not in the screen's state yet. Wait for the next read, so the top bar's `read Ns ago` starts over, and read the caption again.
13. The triple click copies 80 characters and `pbpaste` prints the row with its mark: the copy took the drawn row rather than the message's own text. Read `transcript_rows` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` and `text_in` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/selection.rs`, which leave the turn's mark out of a copy.
14. The reply draws `● needs you:` in the needs-you ink instead of a plain `●` reply, and the second send draws `✗ failed: held-needs-you`: the executor asked a question instead of answering the body's line, so the runtime parked the turn, and a request for a bot with an open question is quarantined rather than run. Read `reply_mark` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` and the `awaiting-decision-hold` arm in `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts`. Answer the item on the Inbox tab and rerun the scenario, because its Expected rows hold only on the fixed reply the body names.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-select-and-copy-reply.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/selection.rs` | Reads the drawn row a triple click takes and the word a double click takes, with the drop of the punctuation that ends a sentence |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/clipboard.rs` | Runs the copy tools and writes the `Copied N characters with` line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | Holds the copy's toast at the status bar's right end for its three seconds |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/paste_burst.rs` | Folds a fast run of keys into one paste for terminals without bracketed paste |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | Lands a paste in the draft and takes a chip whole on `Backspace` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/draft.rs` | The chip threshold a paste of more than ten lines crosses and the spans a chip draws in |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | Draws the hint row and the draft row the pastes land in |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The human turn drawn as typed and the reply turn under its mark, with the facts line under each |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line a send in flight draws where the reply will land |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The pane's title: the bot, the conversation's own title and the message count |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The transcript rows a copy reads, each message's text named from the column after the turn's mark |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | Turns a bracketed paste into one paste message and never a key |

The send that appends one human and one bot message is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:152]. The nine message keys, with `runId: null` on a human message and `by: "bot"` on a bot message, are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:154]. The transcript read is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:157]. The selection gestures are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:192] and the copy paths with the toast are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:193]. The paste chip and the whole-chip delete are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:115] with the row that builds them at [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing/spec.md:97]. The spinner frames and the 250 ms tick are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:114].

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-084
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-select-and-copy-reply.md`
