---
title: "BOT-069 -- A reply's markdown and fenced code draw as structure, and Alt+H drops the code colour"
description: "This scenario proves that a reply's headings draw without their hashes, that its bullets draw on the sheet's `◦`, that bold, italic and inline code take their own look, that a nested list, a numbered list, a rust, a python and a diff fence, an untagged fence, a table, a blockquote and a link each draw as the screen reads them, and that `Alt+H` turns the block colouring off and back on with every character unchanged, while the operator's own line draws as it was typed."
version: 1.0.6.0
---

# BOT-069 -- A reply's markdown and fenced code draw as structure, and Alt+H drops the code colour

This document is the execution contract for `BOT-069`. It names the reply, the marks and the one key that changes an ink, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the screen, writes one markdown reply to a stand-in executor's file, and sends the line `show me everything` to one throwaway chat bot. The reply holds a heading of each level, a paragraph with a bold word, an italic word and an inline code span, a nested bullet list, a numbered item, a rust fence, a python fence, a diff fence, an untagged fence, a table row, a quoted line and a link. The operator reads the frame: the markdown markers are gone, each run carries the ink its meaning names, the bullet opens on the sheet's own glyph, the table row keeps the characters it was written with, the quoted line opens on the sheet's own bar and the link draws its text and then its target. The operator then presses `Esc` and `Alt+H` once and reads the same frame again, and presses `Alt+H` a second time and reads it a third time.

### Why This Matters

A reply is written in markdown and read as a screen. If the markers reach the cell, the reader pays for a `#` and a backtick on every line, and a wall of code is a wall of punctuation before it is a program. The reverse error costs more: a renderer that guessed at a form would drop the characters the writer typed, and the operator would read a sentence the bot never wrote. The screen rewrites only the markup it has a rule for: a quote takes the sheet's bar in place of its `>` and a link takes its text and then its target in place of its square brackets, while a table row with no separator line under it keeps every character it was written with.

Colour is the one part of that reading the operator can switch. `Alt+H` has to move the ink and nothing else, because a key that also moved the text would leave the reader unable to trust the toggle at all. That is why the turns read the same rows three times.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a reply's markdown draws as structure with no markers in the frame, that a table row with no separator stays plain text while the quoted line takes the sheet's bar and the link takes its text then its target, that `Alt+H` changes block colouring alone, and that the operator's own line is never rendered.
- Real user request: `Show me how a reply's markdown and code draw on the screen, and prove Alt+H turns the code colour off and back on without changing a character.`
- Prompt: `Show me how a reply's markdown and code draw on the screen, and prove Alt+H turns the code colour off and back on without changing a character.`
- Expected execution process: build the release binary, write the markdown reply the stand-in prints, open the screen at 120 columns by 45 rows, send `show me everything`, read the reply, press `Esc` and `Alt+H` and read the same rows, press `Alt+H` again and read them once more, leave with `Ctrl+D` twice, then read the conversation as JSON.
- Expected signals: the reply's first row reads `Everything` with no hash, its bullets open on `◦` and never on `-` or `*`, the paragraph draws its words with no star and no backtick, the rust, python and diff blocks draw their runs without a fence character, the untagged block and the table row draw as plain text with their own characters kept, the quoted line opens on the sheet's bar `▎` with no `>` in the row, the link draws its text then its target with no bracket, and the first `Alt+H` leaves every drawn character in its column while the block runs lose their inks, with the second `Alt+H` putting them back.
- Desired user-visible outcome: the operator reads a reply as structure, sees a plain table row kept as written while a quote and a link draw as the screen reads them, and holds one key that moves the ink without moving a character.
- Pass/fail: PASS if every row named below draws as named, the operator's row opens on the accent bar `▎` with its text as typed, and both presses of `Alt+H` move the inks alone. FAIL if a marker reaches the frame, the table row is rewritten or dropped, the quoted row keeps its `>` or loses its bar, the link row keeps its brackets or loses its target, a run takes the wrong ink, a press of `Alt+H` changes a character or a column, or the operator's row does not open on `▎`.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me how a reply's markdown and code draw on the screen, and prove Alt+H turns the code colour off and back on without changing a character.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. This scenario sends one line, so the guard applies to it.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, with its own state root and account home, so nothing here touches the operator's own bots.

> **The size matters.** Resize the terminal to at least 120 columns by 45 rows before the first turn. The reply draws seventeen text rows and the two turns around it draw four more, so a 45 row body holds the whole exchange at once and the three frames are compared without a scroll. On a shorter body the pane keeps the newest rows and `↑` scrolls back through the reply, which is still a usable read but a worse comparison.

### Commands

Run from the repository root in a POSIX shell. One block, four turns: the block builds the binary once, writes the reply the stand-in prints, opens the screen, and reads the conversation once the screen has exited. The second block removes the world.

````bash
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
# The stand-in for this scenario: it prints this reply, so every send appends one markdown turn.
cat > "$W/reply.md" <<'REPLY'
# Everything
## Lists
Plain text with **bold words**, *italic words* and `code span` inside.
- first bullet
  - deeper bullet
1. first numbered
```rust
fn main() {
    let x = 1;
}
```
```python
def greet(name):
    return name
```
```diff
-old line
+new line
```
```
an untagged line
```
| Key | Value |
> a quoted line
[docs](https://example.com/docs)
REPLY
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 3. Read the conversation back once the screen has exited.
pbots chat pb-chat --transcript --json; echo "exit=$?"
````

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the reply draws its structure and keeps its plain forms

- Action: type `show me everything`, then press `Enter`.
- Expected: the operator's own line draws as typed, behind the accent bar `▎`, so the row reads `▎ show me everything`. The line the operator sends here holds no marker, so this row fixes the placement alone. The typed path is the only path a human turn takes, and section 4 names the code that takes it.
- Expected: the stand-in prints `$W/reply.md`, so the send appends one bot turn whose text is that file. The reply opens on the mark `●`, so its first row reads `Everything`, the h1's text with no hash in the frame, drawn in the heading look.
- Expected: the h2 draws on the next row as `Lists`, in the heading look, again with no hash.
- Expected: the paragraph draws as `Plain text with bold words, italic words and code span inside.` with `bold words` in the bold look, `italic words` in the italic look and `code span` in the code look, and with no star and no backtick anywhere in the row.
- Expected: the bullet rows open on the sheet's list glyph `◦` and never on the `-` or the `*` that the reply typed, so `first bullet` draws at the item column and `deeper bullet` draws one level further in, still on `◦`.
- Expected: the numbered item keeps its own digits and delimiter, `1. first numbered`, because only a bullet's marker is replaced.
- Expected: the rust fence draws its three lines `fn main() {`, `let x = 1;` and `}` with their indentation and with no fence character, and the `fn` and the `let` take the keyword ink while the `1` takes the number ink.
- Expected: the python fence draws `def greet(name):` and `return name` with their indentation, and `def` and `return` take the keyword ink.
- Expected: the diff fence draws `-old line` and `+new line` with their leading sign kept, the first in the removed ink and the second in the added ink.
- Expected: the untagged fence draws `an untagged line` in the block's one plain ink, because a tag the tokenizer does not know is plain throughout.
- Expected: the table row draws `| Key | Value |` exactly as typed, because a pipe row with no separator line under it is a line of text and loses no cell. The quoted line draws the sheet's quotation bar in place of the `>` it was written with, so the row reads `▎ a quoted line`. The link draws its text and then its target, so the row reads `docs (https://example.com/docs)` with no square bracket in it.
- Expected: the facts row under the reply names `pb-chat` and the age of the turn, and no row of the reply draws a backtick.

### Turn 2 -- Esc and Alt+H draw every block in one ink and move no character

- Action: press `Esc` to leave typing, then press `Alt+H`. The `Esc` is not optional: while the composer holds the keys the Chat context replaces the main one, so the `Alt+H` row is not bound there.
- Expected: the whole reply's text is unchanged, so every row of Turn 1 stands with the same words in the same columns, and the bullet rows still open on `◦`.
- Expected: every fenced block now draws in the one plain block ink, so `fn main() {` and the `let x = 1;` under it share one ink, `def greet(name):` and `return name` share one ink, and `-old line` and `+new line` share one ink with each other and with the rust rows.
- Expected: the untagged block's ink does not change, because it was the plain block ink before the press.
- Expected: the heading, the bold word, the italic word and the code span keep the looks they drew in Turn 1, because `Alt+H` moves block colouring alone.
- Expected: no line is added and no line is lost, so the reply still occupies the same rows it occupied in Turn 1.

### Turn 3 -- Alt+H brings the code colour back

- Action: press `Alt+H` a second time.
- Expected: the frame returns to the Turn 1 frame, row for row, so the rust, python and diff rows take their token inks again while every character keeps its column.
- Expected: the untagged block and the plain rows keep the ink they drew in Turn 1 and in Turn 2, so the only difference between the three frames is the ink of the tagged blocks and the diff.

### Turn 4 -- the transcript still holds the markdown the screen drew

- Action: press `Ctrl+D`, read the hint, press `Ctrl+D` again inside its two second window, then read the block's last command.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` on the status bar and does not quit. The second leaves the screen.
- Expected: back in the shell, `pbots chat pb-chat --transcript --json` prints `"version": 1`, `"conversationId": "pb-chat"` and both messages with `exit=0`, and the reply's own text still holds every hash, every bullet marker and every fence line it was written with.
- Expected: that read is the proof that the render is a drawing step and not a rewrite, because the stored text and the drawn frame differ by exactly the markers and the inks.

### Expected

- The operator's line draws as typed behind `▎`, and the reply draws under `●` with no hash, no bullet marker, no star and no backtick in any row.
- The bullet rows open on `◦`, the nested item sits one level in, and the numbered item keeps `1.` as typed.
- The tagged blocks draw their runs without their fences, coloured by token, and the untagged block draws plain.
- The table row draws as typed, the quoted line opens on `▎` with no `>` in the row, and the link draws its text then its target with no bracket.
- The first `Alt+H` leaves every character in its column and draws all the blocks in the one plain ink, and the second `Alt+H` restores the token inks.
- The transcript read prints the reply's markdown source with `exit=0`.

### Evidence

Copy the whole frame at three moments: after Turn 1, where every mark and every plain form stands, and after Turn 2, where the same rows stand in one block ink, and after Turn 3, where the token inks are back. Keep the operator's own row in each copy, because its `▎` is what fixes the turn above the reply. Keep the build's `exit=0`, the enable's `exit=0`, and the whole transcript read with its `exit=0`.

### Pass / Fail

- **Pass**: every row named above draws as named, the operator's row opens on the accent bar `▎` with its text as typed, the three frames hold the same characters in the same columns, and the transcript read returns the markdown source with `exit=0`.
- **Fail**: a marker reaches the frame, the table row is rewritten or dropped, the quoted row keeps its `>` or loses its bar, the link row keeps its brackets or loses its target, a run takes the wrong ink, either press of `Alt+H` changes a character or a column, or the operator's own row does not open on `▎`.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate list before running any turn.
2. The frame holds the raw `#` and the fence lines: read the transcript read before anything else. A text the screen holds as the operator's own turn draws exactly as it was typed, so a second message with the human role means the reply was appended on the wrong side of the conversation.
3. Every row is one colour and `Alt+H` moves nothing: the screen is drawing under the `mono` theme, which keeps no foreground at all. Run without `--theme mono` and compare the inks again.
4. The bullet draws as `-` and the reply mark as `+`: the screen is in its `--ascii` form, where every glyph falls back to a stand-in. Run without `--ascii`.
5. A fence line still shows its backticks: the reply holds a block the tokenizer did not close, because a closing fence must use the same character and be at least as long as the opening one. Read `$W/reply.md` and close the block.
6. A tagged block draws plain: the tag names no language the tokenizer knows, so check the fence line against `rust`, `python` and `diff`. Capitalisation is not the cause, because the tag is lowercased before it is read.
7. The second `Alt+H` does nothing: the press landed while the composer held the keys, where the Chat context replaces the main one and the row is not bound. Press `Esc` first, then `Alt+H`.
8. Only the bottom of the reply is on screen: the body is shorter than the reply and the pane keeps the newest rows. Press `↑` to scroll back, or resize to 45 rows and read it whole.
9. The send draws no turn and the composer keeps the line: the send appended nothing, which is exit 2 or 4. Read the notice row for the exit line, then send the kept line again.
10. The send appends a turn whose text is `stub done`: `$W/bin/codex` did not win on `PATH`, so the shipped stub answered. Run `ls "$W/bin"` and rewrite the stand-in.
11. The send fails as `bots: chat --message exited 1` with a failed reply that names `recursion-guard`: the recursion guard failed the run because the screen ran inside an AI session, and a chat send reports that as a failed run, never as exit 3. Run it from a plain terminal.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/markdown-and-code-rendering.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs` | `render` turns a reply into display lines with no cell and no look, `Mark` holds the meaning of every run with `QuoteBar` and `Rule` among them, `inline` reads a link as its text then its target and `link_at` finds the target, `quote_body` drops the `>` a quote was written with, `heading_body` drops the opening hashes and the closing run, `bullet_parts` and `item_column` read the two list forms, and `block_lines` tokenizes a block line once before the wrap |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/markdown.rs` | `md_spans` names the ink of each run: the bullet draws the sheet's glyph in place of the marker, the quote bar draws the sheet's bar in place of the `>`, and a block run draws its token's ink while highlighting holds and the one block ink otherwise |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/highlight.rs` | `Token` is the closed set of seven code kinds, `lang` maps `rust`, `python` and `diff` to their tokenizers and returns nothing for any other tag, and the diff walk marks a `-` line removed and a `+` line added |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs` | The sheet's `list_bullet` and `quote_bar` glyphs and their ASCII stand-ins, the six mark inks, and the six code inks the block runs draw in |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | `text_line` sends a reply to `reply_line` with the highlight flag and an operator turn to `human_line`, which draws the typed text unchanged, and `meta_line` draws the facts row under a turn |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | `chat_turn_lines` renders a reply and leaves the operator's own turn as typed |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | The ToggleHighlight arm flips the one field the reply's flag reads |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs` | The `Alt+H` row: `Context::Main`, the Chat tab guard, so it is unbound while the composer holds the keys, and the help label `Alt+H highlight` described as `Turn code colouring in replies off or back on` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | `tx_04_the_operators_own_turn_keeps_its_markers` draws the operator's starred and backticked line as typed while the reply under it drops the same markers |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | The `--ascii` and `--theme` options, and the four theme names the argument parser accepts |
| `.skilled/bin/bots.cjs` | `sendMessage` appends the line, queues the run and drains it, so the reply is appended before the send returns, and `--transcript --json` prints both messages back |

The markdown line renderer is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:97]. The tokenizer and the toggle are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:99]. The rule that an untagged block draws plain is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:243]. The toggle acceptance case is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/acceptance-criteria.md:68].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-069
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/markdown-and-code-rendering.md`
