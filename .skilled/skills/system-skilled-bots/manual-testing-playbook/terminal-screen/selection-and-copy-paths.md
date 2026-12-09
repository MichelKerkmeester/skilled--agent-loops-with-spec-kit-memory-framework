---
title: "BOT-073 -- Every selection the body marks is copied, and the status bar names the path it took"
description: "This scenario proves that a drag across a reply reverses its cells and on release leaves `Copied 9 characters with pbcopy` on the status bar while `pbpaste` prints `stub done`, that a double click takes the word and a triple click the whole drawn line, that `Ctrl+Shift+C` copies the held selection again and does nothing with nothing selected, that an arrow key, `Enter`, a typed character, a wheel step, a click, a tab change and a resize each clear the selection, and that the copy names `pbcopy and tmux`, `OSC 52` or `Copy failed: pbcopy not found` as the environment says."
version: 1.0.5.0
---

# BOT-073 -- Every selection the body marks is copied, and the status bar names the path it took

This document is the execution contract for `BOT-073`. It names the three selection gestures, the key that copies again, the seven triggers that clear a selection and every path a copy takes, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and opens the screen on a throwaway world that holds one chat bot. The operator sends `hello`, and the stub executor answers `stub done`, so the transcript holds an operator turn and a reply with text to select.

The operator then works every gesture on that reply: a drag across two of its words, a double click on one word and a triple click on the row. Each gesture reverses the cells it covers, and the release copies the text they hold, so the status bar names the tool that took the copy and the number of characters it took. A copy from the transcript leaves the turn's mark out, so the triple click reverses `● stub done` and copies `stub done`. The operator checks the same text with `pbpaste`.

The operator then proves the copy key and the clearing rules: `Ctrl+Shift+C` copies the held selection again and does nothing with nothing selected, while an arrow key, `Enter`, a typed character, a wheel step, a click, a tab change and a resize each drop the selection. The operator relaunches the screen inside a private tmux server, then with `SSH_CONNECTION` set, then with a PATH that holds only the folder node lives in, and reads the status bar each time: the tmux buffer takes the copy as well, the SSH launch goes out as OSC 52, and the bare PATH leaves `Copy failed:` with the reason.

### Why This Matters

A copy is invisible work. The text either lands somewhere the operator can paste it or it does not, and the only evidence on the screen is the one line the status bar's right end holds for three seconds. A row that said only that a copy happened would leave the operator to guess which clipboard holds it, and on a host reached over SSH the wrong guess is the remote machine's clipboard, a place they will never paste from.

The selection mark matters for the same reason. The release copies the cells the operator sees reversed and nothing else, so a mark that drifted from the text under it would copy a different line than the one they read.

The clearing rules keep the mark honest. A selection that outlived a scroll, a resize or a tab change would cover text that had moved, and the next release would copy it. A copy that fails is the case with least to go on, so the row names every path that failed and why, rather than saying nothing and letting the lost text look copied.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a drag, a double click and a triple click each select the body cells under the pointer and copy the text they hold on release, that `Ctrl+Shift+C` copies the held selection again, that seven triggers clear it, and that the status bar names the copy path or the reasons it failed.
- Real user request: `Show me selecting and copying text on the bot screen, every path a copy can take, and what the screen says when a copy fails.`
- Prompt: `Show me selecting and copying text on the bot screen, every path a copy can take, and what the screen says when a copy fails.`
- Expected execution process: build the release binary, open the screen on a throwaway world, send `hello`, drag, double click and triple click on the reply, press `Ctrl+Shift+C` with and without a held selection, clear the selection each way, relaunch inside a private tmux server, then with `SSH_CONNECTION` set and then with a PATH that holds only the node folder, and read the conversation as JSON.
- Expected signals: the reversed cells, `Copied 9 characters with pbcopy`, `pbpaste` printing `stub done`, `Copied 4 characters with pbcopy` for the word, the same 9 for the line because the turn's mark stays out of a transcript copy, `Copied 9 characters, sent with OSC 52`, `Copied 9 characters with pbcopy and tmux` with `tmux show-buffer` printing the text, `✗ Copy failed: pbcopy not found`, and no toast at all with nothing selected.
- Desired user-visible outcome: the operator sees exactly the cells a release will copy, reads where the copy went, and knows why a copy that failed did.
- Pass/fail: PASS if every gesture reverses the cells it covers, the release copies the message text they hold, the count and the path in the row match the environment, the copy key copies only a held selection, every clearing trigger drops the mark and the copy, and the failing launch draws `Copy failed:` with its reasons. FAIL if a gesture copies other text, the row names a path the environment does not take, `Ctrl+Shift+C` acts with nothing selected, a clearing trigger leaves the mark, or the failing launch draws nothing.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me selecting and copying text on the bot screen, every path a copy can take, and what the screen says when a copy fails.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. This scenario sends one line, `hello`, so the guard covers that send, and only a real terminal reports a drag, a double click and a wheel.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, with its own state root and account home, so nothing here touches the operator's own bots.

> **The copies are real.** The plain, tmux and SSH launches replace the contents of the operator's own clipboard, because that is the only way to prove the text arrived. The failing launch replaces nothing, which is the point of it.

> **The size matters.** Resize the terminal to 100 columns by 30 rows before the first turn, so the tab strip, the transcript and the status bar all draw, and the reply's row holds `● stub done` whole.

### Commands

Run from the repository root in a POSIX shell. One block, eleven turns: the block builds the binary once, writes the throwaway world, opens the screen, relaunches it three times for the copy paths, and reads the conversation once every screen has exited. The second block removes the world.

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
penv() { env -u TMUX HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. Open the screen outside tmux, so the plain launches take the local tool alone. Do turns 1 to 7 in it, then press Ctrl+D twice to leave.
pui
# 3. Turn 8: a private tmux server with no user config, so the world's copies never touch the operator's own session, and a PATH that holds the tmux the screen loads its paste buffer with.
TMUX_BIN="$(command -v tmux)"
TMUX_DIR="$(dirname "$TMUX_BIN")"
penv "$TMUX_BIN" -L bots-copy -f /dev/null new -s bots-copy -c "$W/checkout" "env HOME='$W/acct' SKILLED_BOTS_STATE_ROOT='$W/state' PATH='$W/bin:$STUB_DIR:$(dirname "$NODE"):$TMUX_DIR:/usr/bin:/bin' '$UI' --repo '$W/checkout' --skilled-tree '$REPO_ROOT'; printf '\ntmux buffer: '; '$TMUX_BIN' show-buffer; exec sh"; echo "exit=$?"
# 4. Turn 9: over SSH, outside tmux, the copy goes out as OSC 52, with the local tools left out of the plan.
penv SSH_CONNECTION="1 2 3 4" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT"; echo "exit=$?"
# 5. Turn 10: a PATH with no clipboard tool and no tmux leaves the failure on the status bar.
env -u TMUX HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$(dirname "$NODE")" TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT"; echo "exit=$?"
# 6. Turn 11: read the conversation the screen left in the throwaway state root.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the send lands, so the transcript holds a reply to select

- Action: type `hello` and press `Enter`, then wait for the reply.
- Expected: the transcript draws the operator's turn `▎ hello` and, under a blank line, the reply `● stub done`, each with one muted facts line under it.
- Expected: the composer's hint comes back after the send, so its row reads `❯   Message pb-chat`, and the caption on the pane's first row reads `pb-chat · hello · 2 messages`, the conversation's title taken from its first message and drawn between the bot and the count.

### Turn 2 -- the drag marks the cells and the release copies them

- Action: press on the `s` of `stub done`, drag to the `e`, then release.
- Expected: while the button is held every cell from the press to the pointer draws reversed, with its glyphs and its ink kept, because the selection role patches the cells it covers rather than repainting them.
- Expected: the pointer stops at the body's edge, so a drag past the reply row cannot reach the tab strip or the status bar.
- Expected: on release the right end of the status bar reads `Copied 9 characters with pbcopy` on macOS, and on Linux it names the first tool that took the copy, one of `wl-copy`, `xclip` and `xsel`.
- Expected: `pbpaste` in a second shell prints `stub done`, and the text stays on the clipboard after the row's three seconds are gone.

### Turn 3 -- the double click takes the word, and the same run takes a path or a link

- Action: double click on `done`.
- Expected: the word `done` draws reversed and nothing beside it, because the double click takes the run of non-blank cells under the pointer and drops the punctuation that ends a sentence.
- Expected: on release the right end of the status bar reads `Copied 4 characters with pbcopy`, and `pbpaste` prints `done`.
- Expected: a file path or a link is one run of non-blank cells, so the same double click takes it whole; this reply holds neither, so the word is the case this turn observes.

### Turn 4 -- the triple click takes the whole drawn line

- Action: triple click on the reply row.
- Expected: the whole drawn row reverses, the reply mark and the space after it included, so the cells the selection covers read `● stub done`.
- Expected: on release the right end of the status bar reads `Copied 9 characters with pbcopy`, and `pbpaste` prints `stub done`, because a copy from the transcript leaves the turn's mark out and copies the message text alone.
- Expected: the muted facts line under the reply is not part of the selection, because the triple click takes the one row under the pointer.

### Turn 5 -- `Ctrl+Shift+C` copies the held selection again, and does nothing with nothing selected

- Action: drag `stub done` again and release, press `Ctrl+Shift+C`, then press `Up` and `Ctrl+Shift+C` again.
- Expected: the release leaves `Copied 9 characters with pbcopy`, and `Ctrl+Shift+C` leaves the same line a second time, taken from the selection the release kept.
- Expected: `Up` recalls the last sent line `hello` into the draft and drops the mark, because a key that moves the draft clears the selection.
- Expected: the second `Ctrl+Shift+C` draws no toast and changes no cell, because with nothing selected the copy key does nothing.
- Action: press `Ctrl+U` to empty the draft, then `Ctrl+C` once.
- Expected: `Ctrl+U` empties the draft the recall filled, and `Ctrl+C` then leaves typing rather than copying or quitting, so the composer reads `❯ Enter to type`, the footer swaps to its at-rest keys `↑↓ scroll` and `Enter type`, and the status bar draws no copy toast.
- Action: press `Ctrl+C` again, then `Esc`.
- Expected: with the composer left and the draft empty, `Ctrl+C` is this screen's exit key, so the right end of the status bar reads `Second Ctrl+C quits`, which is the key `Ctrl+Shift+C` did not act as, and `Esc` puts the hint away without quitting.
- Action: press `Enter` to type again.
- Expected: `Enter` returns to the composer on the empty draft, so its row reads `❯   Message pb-chat` and the footer is back to `Enter send`.

### Turn 6 -- an arrow key, `Enter` and a typed character each clear the selection

- Action: drag `stub done`, release, then press `Up`.
- Expected: the release copies, and `Up` recalls the last sent line `hello` into the draft and drops the mark.
- Action: press `Ctrl+U` to empty the draft, drag again, release, then press `Enter` with the draft empty.
- Expected: the mark drops and nothing is sent, because a send with an empty line is dropped, so the transcript still holds its two turns.
- Action: drag again, release, then type `x`.
- Expected: the mark drops and `x` lands in the draft, because a printable key is text while the composer holds the keys; `Backspace` removes it and sends nothing.

### Turn 7 -- a wheel step, a click, a tab change and a resize each clear the selection

- Action: drag `stub done`, then roll the wheel one notch up.
- Expected: the mark drops at the notch, and the transcript does not move, because its two turns come to five lines and the window holds twenty-two rows at 100 by 30, so a transcript that fits its window whole takes no scroll and keeps the cut it drew: `▎ hello` with its facts line, the blank row, then `● stub done` with its facts line, and no row naming `lines above` or `newer messages`, because a transcript that fits its window draws neither marker.
- Action: drag again, then click a blank row of the transcript.
- Expected: the mark drops and the click selects nothing, because a blank row is no target.
- Action: drag again, then press `Alt+2` and `Alt+1`.
- Expected: the mark is gone when Chat draws again, because a tab change clears the selection.
- Action: drag again, then resize the terminal window.
- Expected: the mark is gone after the redraw, because a resize clears the selection and the press it came from.
- Expected: `Ctrl+Shift+C` after any of these draws no toast, which is the proof the selection is gone rather than merely unmarked.

### Turn 8 -- inside tmux the copy reaches the tmux paste buffer too

- Action: run the block's step 3, drag `stub done` in the screen it opens, press `Ctrl+D` twice, then read the buffer line the session prints.
- Expected: the right end of the status bar reads `Copied 9 characters with pbcopy and tmux` on macOS, or the same line with the local tool the host took on Linux, because the tmux buffer is taken as well as the local tool rather than instead of it.
- Expected: once the screen has left, the session prints `tmux buffer: stub done`, which is `tmux show-buffer` printing the text the release put in the paste buffer.
- Expected: the private server leaves the operator's own tmux sessions and their paste buffers alone.

### Turn 9 -- over SSH the copy goes out as OSC 52

- Action: run the block's step 4, drag `stub done`, read the status bar, then press `Ctrl+D` twice.
- Expected: the right end of the status bar reads `Copied 9 characters, sent with OSC 52`, because a non-empty `SSH_CONNECTION` takes every local tool out of the plan and writes the sequence instead, and the row says the sequence was sent rather than that it landed.
- Expected: the launch runs outside tmux, so the row names OSC 52 alone; inside tmux the screen writes no sequence at all and the buffer alone carries the copy, reading `Copied 9 characters with tmux (set-clipboard on or external)`, because tmux drops an application's OSC 52 by default, and the launch is pinned outside tmux for the check this turn makes.
- Expected: whether the text reaches the operator's clipboard is their terminal's business, because OSC 52 is a sequence a terminal may honour or drop; the row names the path the screen took.
- Expected: no `pbcopy`, `wl-copy`, `xclip` or `xsel` runs on this launch, because the plan holds no local tool over SSH.

### Turn 10 -- a PATH with no clipboard tool leaves `Copy failed:` with the reason

- Action: run the block's step 5, drag `stub done`, read the status bar, then press `Ctrl+D` twice.
- Expected: the right end of the status bar opens on the failed mark and reads `✗ Copy failed: pbcopy not found` on macOS, because the PATH holds the node folder alone and the plan's one local tool cannot start.
- Expected: on Linux the row names every tool the plan held, each with `not found`, so `✗ Copy failed: xclip not found, xsel not found`, or `✗ Copy failed: wl-copy not found, xclip not found, xsel not found` when a Wayland display is set.
- Expected: the failed row lasts its three seconds like any other toast, and no paste buffer takes the copy, because the launch unsets `TMUX` even where the operator's shell runs inside tmux.

### Turn 11 -- the conversation holds only the one send

- Action: read the block's step 6.
- Expected: the transcript read prints `exit=0` and a JSON whose `messages` array holds two entries, the human one carrying `"text": "hello"` and the bot one carrying `"text": "stub done"`.
- Expected: no copy changed the conversation, because a copy reads cells and writes a clipboard, not the conversation file.

### Expected

- A drag reverses the cells it covers, and the release leaves `Copied 9 characters with pbcopy` with `pbpaste` printing `stub done`.
- A double click leaves `Copied 4 characters with pbcopy`, and a triple click the same 9, because a transcript copy leaves the turn's mark out.
- `Ctrl+Shift+C` copies a held selection again, and with nothing selected it draws no toast and does not quit, while `Ctrl+C` leaves the composer instead of copying.
- An arrow key, `Enter`, a typed character, a wheel step, a click, a tab change and a resize each drop the mark, and the copy key then finds nothing.
- Inside tmux the row reads `Copied 9 characters with pbcopy and tmux` and `tmux show-buffer` prints the text.
- Over SSH the row reads `Copied 9 characters, sent with OSC 52`.
- The bare PATH leaves `✗ Copy failed: pbcopy not found` on the status bar, and the conversation still holds the one send.

### Evidence

Copy the whole frame at seven decisive moments: the reply row with the drag's reversed cells still held; the status bar after the release; the word and the line each reversed before their release; the bare status bar after the second `Ctrl+Shift+C` with nothing selected, beside the row that reads `Second Ctrl+C quits`; and the failing launch's row with its failed mark. Keep the `pbpaste` output from the plain, tmux and SSH launches, the `tmux buffer:` line the session prints, the three relaunch exits, and the transcript read with its two messages.

### Pass / Fail

- **Pass**: every gesture reverses the cells it covers, the release copies the message text they hold, each row names the count and the path the environment takes, `Ctrl+Shift+C` copies only a held selection, every clearing trigger drops the mark, and the bare PATH draws `Copy failed:` with its reasons.
- **Fail**: a gesture copies text it did not mark, a row names a path the environment does not take, `Ctrl+Shift+C` draws a toast with nothing selected or quits, a clearing trigger leaves the mark, the tmux buffer holds nothing, or the failing launch draws no row.
- **Skip**: only when `cargo` is unavailable or the release binary fails to build, when no interactive terminal is at hand, or when the host has neither `tmux` nor a clipboard tool, naming the missing piece as the blocker.

### Failure Triage

1. `command not found: cargo`: the Rust toolchain is absent. Install it and rerun step 1, which builds the one binary every turn reads.
2. The screen opens with no bot and an error line: the status read failed. Run `pbots status --json` and read its exit and message before blaming the copy.
3. The status bar draws no toast after a release: the row is held by the exit hint, or the three seconds passed. Read `exit_hint_text` before the toast in the status bar's lead order and `TOAST_MS`.
4. `Copy failed: pbcopy not found` on a host that has `pbcopy`: the launch inherited a PATH without `/usr/bin`. Read the launch line and the way `run_helper` names a program it could not start.
5. The drag copies nothing: the press started outside the body, the drag ended on its anchor, or the mouse was never captured. Read `press_cell`, `on_drag` and the capture rule.
6. The word copies fewer characters than the row draws: the row's first or last cell is blank, so the selection stopped short. Read `word_at`. A line copy of a turn row is shorter than the drawn row by that turn's mark and the space after it, which a transcript copy leaves out by design.
7. Inside tmux the row names only `pbcopy`: `TMUX` was empty for the screen, so the plan took no paste buffer. Read the tmux line in `Clipboard::plan`.
8. Over SSH the row names `pbcopy`: `SSH_CONNECTION` was empty when the screen started. Read the OSC 52 line in `Clipboard::plan` and the sequence `osc52` writes.
9. `Ctrl+C` leaves the composer or draws the exit hint where a copy was expected: the terminal sent `Ctrl+C` without Shift, so the key arrived as its own key rather than as the copy key. Read the copy arm in `event.rs` and the key table.
10. `duplicate session: bots-copy`: the private server from an earlier attempt is still running. Run `tmux -L bots-copy kill-server` and rerun step 3.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/selection-and-copy-paths.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/clipboard.rs` | Chooses the copy paths from the environment and writes the result line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs` | Holds the selection |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | The copy key, the clearing messages and the release copy |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/selection.rs` | Reads the selected cells, the word and the line from the drawn frame |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/selection_mark.rs` | Patches the selection role over the cells it covers |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | Draws the copy's toast on the status bar |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | Turns `Ctrl+Shift+C` into the copy key and leaves `Ctrl+C` alone |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs` | Runs each clipboard tool and names why one failed |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/end_to_end.rs` | Asserts the local tool, the tmux buffer, the OSC 52 path and the failure row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | Asserts the toast's text and that it expires |

The operator-facing contract for the gestures is [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:1376]. The result line is `toast_text` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/clipboard.rs:159], and the paths it names are chosen per environment [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/clipboard.rs:73].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-073
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/selection-and-copy-paths.md`
