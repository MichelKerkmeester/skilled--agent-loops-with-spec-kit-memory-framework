---
title: "BOT-063 -- The notice row above the composer names a failed send and a failed read"
description: "This scenario proves that a chat send which appends a failed turn draws its exit line and `Enter sends it again` on the notice row above the composer, that the failed send keeps its line in the draft so `Enter` sends it again, that a send whose only stderr line is the executor's audit note clears the row instead of drawing it, and that a failed conversation read draws the row with `r retry`, or `Esc r retry` while typing, until the file is readable again."
version: 1.0.7.0
---

# BOT-063 -- The notice row above the composer names a failed send and a failed read

This document is the execution contract for `BOT-063`. It names the sends, the reads and the keys that put a line on the Chat notice row, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the screen, writes a stand-in executor that prints nothing and exits 1, and sends the line `will fail` to one throwaway chat bot. The send appends a bot turn whose text begins `failed: `, so the transcript draws that turn under the failed mark, and the notice row directly above the composer's top rule names the send's exit and offers `Enter sends it again` at its right. The failed run also puts `will fail` back in the draft, so the operator sends the kept line once more with `Enter` and reads the second failed turn. They then clear the draft, remove the stand-in so the shipped stub answers `stub done`, and read the row again: it is gone this time, because the audit note the runtime wrote for that send is a diagnostic the screen drops and never a warning to draw.

The operator then makes the conversation file unreadable with `chmod 000`, presses `r` at rest, and reads the failed read on the same row beside `r retry`. Typing again changes the label to `Esc r retry`, because `r` is a letter of a draft. Restoring the file with `chmod 600` and pressing `r` once more clears the row.

### Why This Matters

A failed send is the moment the operator has least to go on. The reply they expected is not there, and the only record of why is the line the CLI wrote to stderr, which the screen captured to a file and then removed. The notice row is where a kept line reaches the operator, and the key label beside it is what turns the failure into an action: send the kept line again, or read the conversation again.

A row that named a failure without the key would leave the operator to guess which of the two the screen expects. A row that drew nothing would let a refused send look like a bot that had simply not answered yet, and the operator would sit in front of a working screen that had already given up. The two modes matter for the same reason: while the composer holds the keys to the draft, `r` is text, so the row has to say the two keys it takes to reach the read.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a send that appends a failed turn and a conversation read that fails are each named on the notice row directly above the composer's top rule, with the key that acts on each, and that a readable conversation clears the row.
- Real user request: `Show me why my chat message and my conversation read both failed, on the row above the composer, and which key fixes each one.`
- Prompt: `Show me why my chat message and my conversation read both failed, on the row above the composer, and which key fixes each one.`
- Expected execution process: build the release binary, write a stand-in executor that prints nothing and exits 1, open the screen at 100 columns by 30 rows, send `will fail`, press `Enter` again on the line the failed send kept, clear the draft with `Ctrl+U`, remove the stand-in so the stub answers, make the conversation file unreadable and press `r`, read the typing form of that key, restore the file and press `r` again, leave with `Ctrl+D` twice, then read the conversation as JSON.
- Expected signals: the failed bot turn drawn under the mark `✗` with a text beginning `failed: `, the notice row reading `✗ bots: chat --message exited 1 · Enter sends it again`, the kept line drawn in the draft as `❯ will fail` after each failed send, a second failed turn after that line is sent again, no notice row after the stub's successful send while the status bar reads `✓ pb-chat done`, the failed read's row ending `· r retry` at rest and `· Esc r retry` while typing, and no notice row once the file is readable again.
- Desired user-visible outcome: the operator sees why a send and a read failed, on the row above the composer where the Chat pane already puts its notices, and the key that acts on each failure is in reach.
- Pass/fail: PASS if each failed send and the failed read draw the row named below with the mark, the sentence and the key label it names, the stub's send leaves no row, the transcript keeps every turn it held, and the restored read leaves no row. FAIL if a named row is missing, its sentence or its key label differs, a row stays after the send or the read that clears it, or the transcript loses a turn.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me why my chat message and my conversation read both failed, on the row above the composer, and which key fixes each one.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. This scenario sends three lines, so the guard applies to every one of them.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, with its own state root and account home, so nothing here touches the operator's own bots.

> **The size matters.** Resize the terminal to 100 columns by 30 rows before the first turn. The notice row draws only while the composer draws its rounded frame, which needs a body of at least `COMPOSER_FRAMED_ROWS` rows, and a wider window fits more of a failure's line before the `…`.

### Commands

Run from the repository root in a POSIX shell. One block, six turns: the block builds the binary once, writes the stand-in that fails the first sends, opens the screen, and reads the conversation once the screen has exited. The second block removes the world.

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
# The stand-in for this scenario: it prints nothing and exits 1, so every send appends a failed turn.
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\nexit 1\n' > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 3. Read the conversation back once the screen has exited.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- a send that appends a failed turn draws the notice row

- Action: type `will fail`, then press `Enter`.
- Expected: while the send is out, the working line stands where the reply will land and reads `pb-chat · working…` with the elapsed time after it, the pane's title ends `· working`, and the composer's own row is empty because the draft left with the send, while the hint row under the frame reads `Enter queue` where the resting screen reads `Enter send`.
- Expected: the stand-in prints nothing and exits 1, so the send appends one bot turn whose text begins `failed: `. The transcript draws that turn under the mark `✗`, the mark every reply that begins `failed: ` opens on, followed by the bot's name and the age.
- Expected: the notice row is the last body row above the composer's top rule, and it reads `✗ bots: chat --message exited 1 · Enter sends it again`. At 100 columns the whole sentence and the key label fit on that row with no `…`, because the exit sentence carries no stderr text after it.
- Expected: the sentence is the send's own exit line, which is `bots: chat --message exited 1` and then `: ` and the first line the runtime wrote to stderr. Nothing follows the exit here, because the only line this send wrote to stderr was the executor's audit note `[executor-audit] child stdout 0 bytes, not echoed`, and the screen drops every audit note: it reports how much child output the run kept back, which is a diagnostic of a send that went through and never a sentence the failure row draws.
- Expected: the label at the row's right is `Enter sends it again`, because the chat is still typing, and `Enter` is the key that label names. At rest the same row would read `Enter type`.
- Expected: the line came back to the draft, because the run failed after the message was appended, so the row's key has something to send: the composer's one row reads `❯ will fail`, the hint row under the frame reads `Enter send` at its left, and the status bar at its right reads `✗ pb-chat failed`.

### Turn 2 -- the recalled line is sent again and the row names that send

- Action: press `Up`, then press `Enter`.
- Expected: the draft the failed send refilled already reads `❯ will fail`, and `Up` recalls that same line, because the send kept it as the newest history line, so the composer draws the line under its prompt either way.
- Expected: `Enter` sends it a second time: a second bot turn whose text begins `failed: ` lands in the transcript under `✗`, and the notice row keeps the same mark, sentence and label, because this send wrote the same exit and the same first stderr line.
- Expected: the second failed send puts the line back again, so the composer's one row still reads `❯ will fail` and the row still reads `✗ bots: chat --message exited 1 · Enter sends it again` while the status bar reads `✗ pb-chat failed`.

### Turn 3 -- a send that succeeds clears the row though the audit note was written

- Action: press `Ctrl+U` to clear the kept line, press `Ctrl+Z` to suspend the screen, run `rm "$W/bin/codex"` in the shell so the shipped stub answers next, run `fg` to resume the screen, then type `stub send` and press `Enter`.
- Expected: the stub answers `stub done`, so the transcript gains a plain bot turn drawn under the bullet `●` with that text, and the send appends the reply, so the draft is empty.
- Expected: the notice row is gone, and the status bar's right side reads `✓ pb-chat done`. The CLI exited 0 and appended the reply, and the only line it wrote to stderr was the audit note for the stub's ten bytes, which this send's warning path drops because an audit note is never a warning.
- Expected: this is the observed behaviour to check: a send that worked leaves no notice row, so the row's absence and the `✓ pb-chat done` status agree with the `● stub done` reply. Read the transcript, not the row, to judge a send that exits 0.

### Turn 4 -- a failed conversation read draws the row with `r retry`

- Action: press `Esc` to leave typing, so a letter is a key rather than text, press `Ctrl+Z`, run `chmod 000 "$W/state/local%2Fbots-playbook/conversations/pb-chat.jsonl"`, run `fg` to resume, then press `r`.
- Expected: the read fails, and the notice row reads `✗ bots: chat --transcript --json exited 1: ` then the runtime's own error naming the file it could not open, then ` · r retry`. The row clips the sentence with `…` before the key label where the whole line does not fit, which a full path usually makes happen.
- Expected: the label is `r retry`, because the chat is at rest and `r` reaches the refresh key there.
- Expected: the transcript keeps every turn it held, because a failed read records its line and leaves the rows alone.
- Expected: the status bar does not repeat the failure, because the row above the composer carries it. On a body too short for the composer's frame the same line moves to the status bar, so the failure is never lost.

### Turn 5 -- the same failure names two keys while the composer is typing

- Action: press `Enter` to type again, read the label, then press `Esc`.
- Expected: after `Enter` the label reads `Esc r retry`, because a printable key goes into the draft while the composer is focused, so the read takes two keys.
- Expected: after `Esc` the label is `r retry` again, because `Esc` leaves typing and keeps the draft, and the row's sentence is unchanged.
- Expected: the notice row stays through both presses. Nothing but a send or a read replaces it.

### Turn 6 -- a readable conversation clears the notice row

- Action: press `Ctrl+Z`, run `chmod 600 "$W/state/local%2Fbots-playbook/conversations/pb-chat.jsonl"`, run `fg`, then press `r`. Then press `Ctrl+D`, read the hint, and press `Ctrl+D` again inside its two second window.
- Expected: the read lands, so the notice row is gone and the transcript's last turn is the body's last row again.
- Expected: the transcript draws the same turns it drew before the read failed, including both failed turns and the stub's answer.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` on the status bar and does not quit, because no draft is waiting. The second leaves the screen.
- Expected: back in the shell, `pbots chat pb-chat --transcript --json` prints `"version": 1`, `"conversationId": "pb-chat"` and every message the transcript drew, each `will fail` line followed by a reply beginning `failed: ` and `stub send` followed by `stub done`, with `exit=0`.

### Expected

- The failed send draws a bot turn under `✗` whose text begins `failed: `, the notice row reads `✗ bots: chat --message exited 1 · Enter sends it again`, and the sent line comes back in the draft as `❯ will fail`.
- The recalled line sends again and draws a second failed turn with the same row.
- The stub's send draws `stub done` under `●`, leaves no notice row, and puts `✓ pb-chat done` on the status bar.
- The unreadable conversation draws `✗ bots: chat --transcript --json exited 1: ` and the runtime's error, ending `· r retry`, and `· Esc r retry` while the composer is typing.
- The readable conversation leaves no notice row, the transcript keeps every turn, and the transcript read prints the whole conversation with `exit=0`.

### Evidence

Copy the whole frame at five decisive moments: after Turn 1, where the failed turn and the row with `Enter sends it again` both stand. After Turn 2, where the second failed turn stands. After Turn 3, where no notice row is left beside a `stub done` reply. After Turn 4, where the row names the read and `r retry`, and after Turn 6, where no row is left. Copy the label alone after Turn 5, both the `Esc r retry` form and the `r retry` form. Keep the build's `exit=0`, the two `chmod` exits, and the whole transcript read with its `exit=0`.

### Pass / Fail

- **Pass**: each failed send and the failed read draw the row with the mark, the sentence and the key label named above, the stub's send leaves no row, the transcript keeps every turn it held, and the restored read leaves no row.
- **Fail**: a named row is missing, its sentence or its key label differs from the turn, a row stays after the send or the read that clears it, the transcript loses a turn, or the row outlives the readable read.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate list in the phase 003 spec before running any turn.
2. No notice row, and the status bar carries the failure instead: the body is under `COMPOSER_FRAMED_ROWS` rows, so the composer draws no rules and the row has nowhere to stand. Resize to 30 rows and repeat the turn.
3. The transcript gains no turn and the row names a refusal: the send appended nothing, which is exit 2 or 4, so the text came back to the draft. Read the sentence, then press `Enter` to send the kept line again.
4. The row reads `bots: chat --message exited 1` and the reply is a failed line that names `recursion-guard`: the recursion guard failed the run because the screen ran inside an AI session, and a chat send reports that as a failed run, never as exit 3. Run it from a plain terminal.
5. The stub send still fails after the stand-in is removed: the `rm` did not remove the file the screen resolves, or it ran in another shell. The stand-in carries the program name the bot's `runtime.kind` resolves, which is `codex` for `cli-codex`, so a bot moved to another runtime needs its stand-in under that runtime's program name. Run `ls "$W/bin"` while the screen is suspended, remove the entry there, then resume and send again.
6. The row reads a stale line that names no step you just took: the screen keeps one error line and the newest send or read replaces it, so compare the sentence with the file and the exit it names before reading it as this turn's result.
7. `chmod 000` does not fail the read: a `000` file denies its own owner too, so only a session running as root reads it. Keep the screen on your own user, and check the file the runtime's error names against `$W/state/local%2Fbots-playbook/conversations/pb-chat.jsonl`.
8. The row never appears after `chmod 000`: `r` was pressed while the composer was typing, where it is a letter of the draft. Press `Esc` first, then `r`, or wait for the next poll, which reads the conversation on its own.
9. The row stays after `chmod 600` and `r`: the read failed again, so read the newest sentence. A read whose stderr is empty is what clears a read line.
10. The mark draws as `x`, the bullet as `+` and the separator as `-`: the screen is in its `--ascii` form, so every glyph falls back. Run without `--ascii`.
11. The working line never appears: the stand-in answers in milliseconds, so the send can return before a frame draws the line. Nothing is wrong with the screen.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/notice-row.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | `chat_notice` picks the line and the key |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | `notice_key_label` names the key in each mode |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | `on_chat_sent` draws the warning and puts the text back only for a send that appended nothing |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs` | `read_failure_text` composes the read's words |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The notice row's mark, its clipped sentence and the separator before the key label, and the click target on that label |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` | `chat_send_in` maps exit 2 and 4 to no appended message and composes the exit line the row draws |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The failed mark a reply whose text begins `failed: ` opens on |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | The status bar leaves out a failure the notice row carries, and folds it in on a short body |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The hint row the composer draws at rest and while typing |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs` | The failed glyph, the reply bullet, the separator and the ellipsis |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs` | The `r refresh` row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | The `Ctrl+Z suspend`, `Up` history and `Esc leave` rows |
| `.skilled/bin/bots.cjs` | `sendMessage` appends the line, writes the working line and returns the run's exit |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | The audit note a send writes to stderr, with the byte count it reports, which the screen drops |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor/codex-stub.cjs` | The stub's `stub done` line, ten bytes |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | `tx_26_a_chat_failure_draws_on_the_notice_row` pins the row, its key and the fold onto the status bar |

The row, its key and its two modes are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/decision-record.md:1540]. The click that runs the row's key is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:188].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-063
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/notice-row.md`
