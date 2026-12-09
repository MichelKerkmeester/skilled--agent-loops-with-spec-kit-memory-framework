---
title: "BOT-061 -- The composer edits, stashes and holds a draft without sending it"
description: "This scenario proves that the Chat composer grows a row per line feed and stops at six, that `Ctrl+J`, a backslash then `Enter`, `Ctrl+W`, `Ctrl+K`, `Ctrl+Y`, `Ctrl+A`, `Ctrl+E`, `Ctrl+S`, `Ctrl+U`, `Esc` and `Enter` edit, set aside, clear and keep the draft, and that no line is sent."
version: 1.0.5.0
---

# BOT-061 -- The composer edits, stashes and holds a draft without sending it

This document is the execution contract for `BOT-061`. It names the keys, the drawn rows and the composer state it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator opens the screen at 100 columns by 30 rows and writes a draft in the Chat composer: `first line`, `Ctrl+J`, `second line`, then a backslash and `Enter` to open a third row. The operator edits the draft with `Ctrl+W` and `Ctrl+K`, puts both deletes back with `Ctrl+Y`, and moves the caret with `Ctrl+A` and `Ctrl+E`. The operator then sets the draft aside with `Ctrl+S` and brings it back with a second `Ctrl+S`, clears it with `Ctrl+U` and recalls it with `Up`, leaves typing with `Esc` and returns with `Enter`, and finally fills the composer past six rows to watch the cap and the `↑ 1 more line` count. No turn sends a line, so the pane's title stays on zero messages and the transcript read at the end holds none.

### Why This Matters

A composer that can only append and send cannot hold a paragraph, and a `Ctrl+J` that sends turns every line break into a message the bot answers. A draft that cannot be edited or set aside makes the operator retype what they already wrote, and a second `Ctrl+S` that clears instead of restoring loses the only copy. The six row cap is what keeps the transcript in view while a long draft is written: the rows past the window are counted on the frame's edges, so a row is never dropped without a number that says so.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the composer's line feed keys, its readline edits and puts back, its stash and recall, its leave and return, and the six row cap, with nothing sent.
- Real user request: `Show me that the chat composer can write and edit a multi line message, set it aside and get it back, and never send it.`
- Prompt: `Show me that the chat composer can write and edit a multi line message, set it aside and get it back, and never send it.`
- Expected execution process: build the binary, open the screen at 100x30, do the twelve turns in it, leave with `Ctrl+D` twice, then read the conversation as JSON.
- Expected signals: the composer draws one, two, three and six rows and never seven. The top edge of the composer's frame opens `╭─ pb-chat ─`, ends `stash ─╮` only while the draft is set aside and ends `↑ 1 more line ─╮` for the seventh row. Every edit and put back lands the named word. The pane's caption reads `pb-chat · 0 messages` at every turn. The transcript read prints `"messages": []` with `exit=0`.
- Desired user-visible outcome: the operator writes and edits a multi line message, sets it aside and gets it back, and leaves the screen with the conversation still empty.
- Pass/fail: PASS if every turn draws the rows, the caret and the text named below and the transcript read holds no message. FAIL if a row or a word differs, the composer draws a seventh row, the `stash` mark stays while the stash is empty, or the transcript holds a message.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me that the chat composer can write and edit a multi line message, set it aside and get it back, and never send it.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. This scenario sends nothing, so no executor runs at all.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, and `pbots` and `pui` both read that folder's state root, so nothing here touches the operator's own bots.

> **The size matters.** Resize the terminal to 100 columns by 30 rows before the first turn. The composer draws its rounded frame and grows its rows by the body height, so a smaller window draws fewer than six rows.

### Commands

Run from the repository root in a POSIX shell. One block, twelve turns: the block builds the binary once, opens the screen, and reads the transcript once the screen has exited. The second block removes the world.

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
# 3. Read the transcript to confirm the screen sent nothing.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the composer takes the keys on the Chat tab

- Action: resize the terminal to 100 columns by 30 rows and leave it on the Chat tab.
- Expected: the screen opens on the Chat tab already typing, so the composer's one row reads `❯   Message pb-chat` once the first read has chosen the bot. The at rest row `❯ Enter to type` is not drawn at the open: Turn 10's `Esc` draws it.
- Expected: the pane's caption on its first row reads `pb-chat · 0 messages`. The chat pane draws no rule around itself.
- Expected: the composer stands in one rounded frame whose top edge opens `╭─ pb-chat ─` and holds no `stash` word and no `↑` count, because 100x30 leaves 26 text rows and the composer draws its frame from nine. The status line under the frame names the message count, and from 90 columns up the keys the input takes.

### Turn 2 -- Ctrl+J puts the draft on two rows

- Action: type `first line`, press `Ctrl+J`, then type `second line`.
- Expected: the composer draws two rows: `❯ first line` and `  second line`, and the caret sits at the end of the second.
- Expected: the frame's top edge still names `pb-chat` with no `↑` and no `stash`, because every draft row is drawn.
- Expected: the pane's caption still reads `pb-chat · 0 messages`.

### Turn 3 -- a backslash before Enter adds a third row

- Action: type `\`, press `Enter`, then type `third line`.
- Expected: the backslash leaves the draft and a line feed takes its place, so a third row reads `  third line`.
- Expected: no line is sent, so the pane's caption still reads `pb-chat · 0 messages`.

### Turn 4 -- Ctrl+W takes the last word and Ctrl+Y puts it back

- Action: press `Ctrl+W`, then press `Ctrl+Y`.
- Expected: the third row reads `  third` and the caret sits one cell past it, because `Ctrl+W` took the word `line`.
- Expected: after `Ctrl+Y` the row reads `  third line` again and the caret sits at the end of it.

### Turn 5 -- Ctrl+A and Ctrl+K take the whole third line, and Ctrl+Y puts it back

- Action: press `Ctrl+A`, then press `Ctrl+K`, then press `Ctrl+Y`.
- Expected: `Ctrl+A` puts the caret at the start of the third row, so `Ctrl+K` takes the whole `third line` and the third row draws blank rather than a suffix.
- Expected: after `Ctrl+Y` the third row reads `  third line` again and the caret sits at the end of it.

### Turn 6 -- Ctrl+A and Ctrl+E move the caret to the line ends

- Action: press `Ctrl+A`, type `A`, press `Ctrl+E`, type `E`, then press `Backspace` twice, then press `Ctrl+A` and `Ctrl+K`, then type `third line`.
- Expected: the third row reads `  Athird lineE`, so `Ctrl+A` put the caret before `third` and `Ctrl+E` put it after `line`.
- Expected: the two `Backspace` presses take the character before the caret, so the row reads `  Athird lin`: `E` goes first and then the `e` of `line`, and the `A` at the line start survives, because `Backspace` never reaches past the caret.
- Expected: `Ctrl+A` then `Ctrl+K` blanks the third row, and typing `third line` draws `  third line` again with the caret at the end of it.

### Turn 7 -- Ctrl+S sets the draft aside and the frame's top edge reads stash

- Action: press `Ctrl+S`.
- Expected: the composer's one row reads `❯   Message pb-chat`, because the draft is empty and the composer is still typing.
- Expected: the frame's top edge opens `╭─ pb-chat ─` and ends `stash ─╮`.
- Expected: the pane's caption still reads `pb-chat · 0 messages`.

### Turn 8 -- a second Ctrl+S brings the draft back

- Action: press `Ctrl+S`.
- Expected: the three rows return: `❯ first line`, `  second line` and `  third line`, with the caret at the end of the third.
- Expected: the frame's top edge names `pb-chat` and holds no `stash` word, because the stash is empty again.

### Turn 9 -- Ctrl+U clears the draft and Up recalls it

- Action: press `Ctrl+U`, then press `Up`.
- Expected: after `Ctrl+U` the composer's one row reads `❯   Message pb-chat`, the draft holds nothing and the frame's top edge holds no count.
- Expected: `Up` recalls the draft the clear kept as the newest history line, so the three rows return as `❯ first line`, `  second line` and `  third line`.

### Turn 10 -- Esc leaves typing and keeps the draft, and Enter returns

- Action: press `Esc`, then press `Enter`.
- Expected: after `Esc` the composer's one row reads `❯ Enter to type`, because a composer at rest names what `Enter` does instead of drawing the draft.
- Expected: the draft is kept, so `Enter` returns to typing and draws the three rows again with their text unchanged.

### Turn 11 -- the composer stops at six rows

- Action: press `Ctrl+U`, then type `one`, `Ctrl+J`, `two`, `Ctrl+J`, `three`, `Ctrl+J`, `four`, `Ctrl+J`, `five`, `Ctrl+J`, `six`, `Ctrl+J`, `seven`.
- Expected: the composer draws six rows and never a seventh: `❯ two`, `  three`, `  four`, `  five`, `  six` and `  seven`. The prompt stands on the first row the frame shows, so the scrolled draft still opens on it.
- Expected: the frame's top edge ends `↑ 1 more line ─╮`, so the seventh row is counted rather than dropped, and the frame's bottom edge holds no `↓` count.
- Expected: the pane's caption still reads `pb-chat · 0 messages`.

### Turn 12 -- nothing was sent and the screen exits

- Action: press `Ctrl+D`, read the hint, then press `Ctrl+D` again inside its two second window.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits and drops the unsent draft to pb-chat` at the status bar's right end and does not quit.
- Expected: the second `Ctrl+D` leaves the screen, and back in the shell `pbots chat pb-chat --transcript --json` prints `"messages": []` with `exit=0`.

### Expected

- The composer draws one row, then two, then three, and six at most, inside its rounded frame at 100x30.
- The frame's top edge names `pb-chat` at every turn, ends `stash ─╮` while the draft is set aside and ends `↑ 1 more line ─╮` for the seventh row.
- `Ctrl+W` takes `line`, `Ctrl+K` takes the whole third line, and `Ctrl+Y` puts each back where the caret was.
- `Ctrl+A` and `Ctrl+E` reach the line ends, proved by the letters landing before `third` and after `line`.
- `Ctrl+U` keeps the draft as the newest history line and `Up` recalls it.
- `Esc` keeps the draft and `Enter` draws it again.
- The pane's caption reads `pb-chat · 0 messages` at every turn and the transcript read prints no message.

### Evidence

Copy the frame at four decisive moments: the two row composer after Turn 2, the `stash` edge and empty composer after Turn 7, the six row composer with `↑ 1 more line` after Turn 11, and the exit hint at the status bar's right end after the first `Ctrl+D` in Turn 12. Keep the build's `exit=0`, and the whole transcript read with its `"messages": []` line and its `exit=0`.

### Pass / Fail

- **Pass**: every turn draws the rows, the caret and the text named above, the `stash` mark appears only while the draft is set aside, the composer stops at six rows with `↑ 1 more line` for the seventh, and the transcript read holds no message.
- **Fail**: a row or a word differs from the turn, the composer draws a seventh row or drops a row without a count, the `stash` mark stays or is missing, or the transcript holds a message.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate list in the phase 003 spec before running any turn.
2. The composer draws one bare row with no frame: the body is under `COMPOSER_FRAMED_ROWS`, so the terminal is too short. Resize to 30 rows and read the size breakpoints.
3. The composer draws fewer than six rows with a seven line draft: `chat_draft_drawn_rows` takes its room from the transcript window, so a short body caps the rows below `COMPOSER_MAX_ROWS`. Resize and compare the drawn count with the constant.
4. `Ctrl+J` sends the line instead of opening a row: the terminal did not grant the disambiguated key, so the line feed arrived as `Enter`. The screen asks for it at start-up with `DISAMBIGUATE_ESCAPE_CODES`; note the terminal as the environment cause, and use the backslash then `Enter` row, which works in every terminal.
5. A backslash then `Enter` sends: the backslash was not the character before the caret, so the `AfterBackslash` condition never held. Put the caret just after the backslash and press `Enter` again.
6. `Ctrl+W` removes nothing: the caret sits at a line start. Move it into the word and repeat.
7. `Ctrl+Y` puts nothing back: the `killed` buffer is empty because no `Ctrl+W` or `Ctrl+K` has removed text yet. Do the delete first, then the put back.
8. `Ctrl+A` or `Ctrl+E` seems to do nothing: the caret alone moves, so watch the cursor cell rather than the text, or repeat the Turn 6 letters that land on either side of the word.
9. The `stash` mark never appears: the draft was empty and the stash was empty, where the key does nothing. Type a draft first.
10. `Up` moves the caret up a row instead of recalling: recall happens only from the first row. Recall after `Ctrl+U`, where the draft is empty.
11. The exit hint reads `Ctrl+D again drops draft`: the status bar is too narrow for the long form. Widen the terminal to 100 columns.
12. The pane's caption counts a message or the transcript lists one: a key sent the draft. Read the turn that sent it and check the key table against the terminal's report of it.
13. The frame draws `>` in place of `❯` and `-` in place of `─` and `+` in place of `╭`: the screen is in mono or ASCII form, so the glyph falls back. Run at a colour terminal without `--ascii`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/composer-editing-and-stash.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | The Chat rows: `Ctrl+J`, the backslash `Enter`, `Ctrl+S`, `Ctrl+U`, the word and line deletes, the puts back and the caret moves |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/` | The stash swap, the clear that keeps the draft, the history recall, the readline edit and the six row cap |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The drawn draft rows, the caret, the rounded frame and the `stash` mark on its top edge |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs` | `COMPOSER_FRAMED_ROWS` and `COMPOSER_MAX_ROWS` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The pane's title and its message count |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | The key mapping `Ctrl+J` and the backslash `Enter` depend on |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | The `tx_13`, `tx_02` and `ui_18` cases that drive the same keys through the reducer |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` | The KEYS table rows for the composer |
| `.skilled/bin/bots.cjs` | The `chat --transcript --json` read that prints the conversation |

The readline keys are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/spec.md:123], the backslash line feed is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/spec.md:136] and the stash key is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/spec.md:138]. The five row cap with the counted hidden rows is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md:815].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-061
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/composer-editing-and-stash.md`
