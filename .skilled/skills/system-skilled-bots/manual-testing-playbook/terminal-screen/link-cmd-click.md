---
title: "BOT-074 -- A modified click opens a reply's link and a missing opener says why"
description: "This scenario proves that a Cmd-click on macOS, or a Ctrl-click elsewhere, opens an `https` link from a reply in the browser, that a plain click on the link selects nothing, that a double-click selects the link as one word and copies it on release, that a modified click on a file path opens nothing, and that a screen whose `PATH` holds no opener reads `Open failed:` with the reason on the status bar."
version: 1.0.5.0
---

# BOT-074 -- A modified click opens a reply's link and a missing opener says why

This document is the execution contract for `BOT-074`. It names the click that opens, the two clicks that only select, the word that never opens and the line a missing opener draws, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the screen, writes a one-line reply to a stand-in executor's file, and sends the line `links please` to one throwaway chat bot. The reply reads `Docs at https://example.com/docs and the file src/app.rs`, so the transcript holds one `https` link and one file path a click can land on.

The operator then reads the reply row with the mouse. A press with the modifier key the platform takes, `Cmd` on macOS or `Ctrl` elsewhere, opens the link in the browser and draws nothing on the status bar, because the opener runs on a thread of its own and speaks only on a failure. A plain click on the link selects nothing. A double-click selects the link as one word and the release that follows copies it, so the status bar names the copy. A modified click on the file path opens nothing, because only a word starting `https://` or `http://` opens.

The operator leaves, opens the screen again with a `PATH` that holds no opener program, only the node dir and the stand-in dir, and modified-clicks the link once more. The opener's name is not on that `PATH`, so the spawn fails and the status bar reads `Open failed:` with the reason.

### Why This Matters

A link in a reply is text the screen drew and nothing more, unless the screen hands it to the browser. The hand-off has to be exact in both directions: a click that opens too much, a plain click included, turns every read of a transcript into an accident, and a click that opens too little leaves the operator copying the address out by hand. The word boundary is the same boundary the selection uses, so a double-click proves it without a browser at all.

The failure half matters as much as the success half. The opener is spawned by name on a thread of its own, so a machine without the program cannot tell the screen in the moment; the only place it can speak is the status bar, and it has three seconds to say why. An operator who sees nothing happen and no reason learns nothing, and an operator who sees `Open failed:` with the program's name knows exactly which piece their machine lacks.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a modified click on an `https` link in a reply opens it in the browser, that a plain click on it selects nothing, that a double-click selects the link as one word, that a modified click on a file path opens nothing, and that a screen whose `PATH` holds no opener draws `Open failed:` with the reason on the status bar.
- Real user request: `Open the links in my bot's replies with a click, and tell me on the status bar why when nothing opens.`
- Prompt: `Open the links in my bot's replies with a click, and tell me on the status bar why when nothing opens.`
- Expected execution process: build the release binary, write the stand-in reply, open the screen, send `links please`, modified-click the link, plain-click it, double-click it, modified-click the file path, leave with `Ctrl+D` twice, open the screen again with a `PATH` that holds only the node dir and the stand-in dir, modified-click the link again, leave, then read the conversation as JSON.
- Expected signals: the reply row `Docs at https://example.com/docs and the file src/app.rs` under the mark `●`. The browser opening `https://example.com/docs` with no status bar line after the modified click. No selection ink and no copy line after the plain click. The link drawn reversed as one word and a `Copied 24 characters with` line after the double-click. No toast after the file path click, and `Open failed: open not found` on macOS or `Open failed: xdg-open not found` elsewhere after the second launch.
- Desired user-visible outcome: the operator opens a reply's link with the click their terminal already reports, reads a double-click as a one-word selection they can copy, and reads the reason on the status bar when the machine has no opener.
- Pass/fail: PASS if the modified click opens the link and draws nothing, the plain click selects nothing, the double-click selects the link as one word, the file path click opens nothing, and the second launch draws the failed open with the opener's name. FAIL if the browser opens on a plain click, the double-click selects more or less than the link, the file path opens anything, the first open draws a failure, or the second launch opens the browser or draws no `Open failed:` line.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Open the links in my bot's replies with a click, and tell me on the status bar why when nothing opens.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. This scenario sends one line, so the guard applies to it.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, with its own state root and account home, so nothing here touches the operator's own bots.

> **One reserved address.** The only address the open turns can reach is `https://example.com/docs`. The `example.com` domain is reserved for examples in documentation, so a passing run proves the hand-off to the browser without touching a real site. No other turn in this scenario opens anything.

> **The size matters.** Resize the terminal to at least 100 columns by 30 rows before the first turn. The reply draws on one row at this width, so the link is one word under the pointer rather than two halves of a wrap, and a wrapped link is one a modified click cannot open whole.

> **The key and the program differ by platform.** The modified key is `Cmd` on macOS and `Ctrl` elsewhere, and a terminal that reports the key as `Super` is taken as well. The opener program is `open` on macOS and `xdg-open` elsewhere. Read both once in the help panel's `Mouse` section and use this machine's pair throughout.

> **The toast lasts three seconds.** A copy line and a failed open line each hold the status bar for three seconds. Read the row at once after the click that draws it.

### Commands

Run from the repository root in a POSIX shell. One block, two launches: the block builds the binary once, writes the stand-in reply, opens the screen for Turns 1 to 5, opens it again without an opener for Turn 6, and reads the conversation once the screen has exited. The second block removes the world.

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
# The stand-in for this scenario: it prints the reply whose one line holds the link and the file path, so every send appends that turn.
printf 'Docs at https://example.com/docs and the file src/app.rs\n' > "$W/reply.md"
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 3. Turn 6: the same screen with a PATH that holds no opener, only the node dir and the stand-in dir. Press Ctrl+D twice to leave.
env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" TERM="${TERM:-xterm-256color}" PATH="$W/bin:$(dirname "$NODE")" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT"
# 4. Read what the scenario changed once the screen has exited.
pbots chat pb-chat --transcript --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const o=JSON.parse(s);console.log(o.conversationId, o.messages.length);console.log(o.messages[o.messages.length-1].text)})'
````

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the send draws the reply with the link and the file path

- Action: type `links please`, then press `Enter`.
- Expected: the operator's own line draws as typed behind the accent bar `▎`, so the row reads `▎ links please`.
- Expected: the stand-in prints `$W/reply.md`, so the send appends one bot turn that draws under the mark `●` and reads `Docs at https://example.com/docs and the file src/app.rs`, the line whole on one row.
- Expected: the facts row under the reply names `pb-chat` and the age of the turn, and no row of the reply draws a backtick.

### Turn 2 -- the modified click opens the link

- Action: move the pointer over `https://example.com/docs` in the reply row, hold the modifier key this platform takes, `Cmd` on macOS or `Ctrl` elsewhere, and press the left button once.
- Expected: the browser opens `https://example.com/docs`, and nothing else changes: the opener runs on a thread of its own and sends a line only when it fails, so the status bar holds what it held before the click and no toast is drawn.
- Expected: no selection is drawn, because a modified press opens and never starts one.

### Turn 3 -- a plain click on the link selects nothing

- Action: press the left button once on the link with no modifier held, then let go.
- Expected: nothing is selected and no ink is drawn: a plain press on the body holds the press for a drag and draws nothing of its own, and the release copies nothing, so the status bar names no `Copied` line.
- Expected: the link does not open, because only a press with `Ctrl` or `Super` held opens, and a plain press is a click and nothing more.

### Turn 4 -- a double-click selects the link as one word

- Action: press the left button twice on the link, the two presses within half a second on the same cell, then let go.
- Expected: the link draws reversed as one selection that starts on its first `h` and ends on its last `s`, the word whole, because a double-click selects the word under the pointer and the URL's `:`, `/` and `.` are word characters to the selection.
- Expected: the release copies the selection, and the status bar answers with a copy line, `Copied 24 characters with` the tools this machine and session take. On a machine with no clipboard tool the row reads `Copy failed:` naming what it lacks, which is the copy's business and not the selection's.
- Expected: the browser does not open, because a double-click is two plain presses and neither opens.

### Turn 5 -- a modified click on the file path opens nothing

- Action: press `Down` once at the transcript's bottom, where the window cannot scroll further, to drop the selection Turn 4 left; the frame does not move. Then modified-click the file path at the reply row's end.
- Expected: the selection ink is gone from the link, dropped by the arrow key as a terminal drops its own.
- Expected: nothing opens and no toast is drawn, because only a word starting `https://` or `http://` opens, and a file path is any other word.
- Expected: the transcript does not move and the reply row stays where it was.

### Turn 6 -- a missing opener names itself on the status bar

- Action: press `Ctrl+D`, read the hint `Second Ctrl+D quits`, press `Ctrl+D` again, then run the block's third step, which opens the screen with a `PATH` that holds only the node dir and the stand-in dir. In that screen, modified-click `https://example.com/docs` in the reply row once more.
- Expected: the status bar reads `Open failed: open not found` on macOS or `Open failed: xdg-open not found` elsewhere, drawn with the failed mark the sheet holds, `✗` in the coloured form and `x` in the ASCII form, because the opener is spawned by name and the name is not on this `PATH`.
- Expected: the browser opens nothing, and within three seconds the status bar returns to what it drew before the click, because that is the toast's whole life.
- Expected: the reply row is unchanged, because a failed open draws a line and nothing else.

### Turn 7 -- the transcript holds the one exchange

- Action: press `Ctrl+D` twice to leave, then read the block's last command.
- Expected: the read prints `pb-chat 2`, the one send and the one reply, and the reply's text reads `Docs at https://example.com/docs and the file src/app.rs` exactly as it was written.
- Expected: that read is the proof that the open turns opened and selected and never rewrote: two clicks, one double-click and one failed open appended no turn and changed no stored text.

### Expected

- The reply draws under `●` as `Docs at https://example.com/docs and the file src/app.rs`, with the operator's line above it behind `▎`.
- The modified click opens `https://example.com/docs` in the browser and draws nothing on the status bar.
- The plain click draws no selection, names no copy line and opens nothing.
- The double-click draws the link reversed as one word, and the release draws `Copied 24 characters with` the tools this machine takes, or `Copy failed:` where it has none.
- The modified click on the file path opens nothing and draws no toast.
- The second launch draws `Open failed: open not found` on macOS or `Open failed: xdg-open not found` elsewhere with the failed mark, and the browser opens nothing.
- The transcript read prints `pb-chat 2` and the reply's line as written.

### Evidence

Copy the whole frame at five moments: after Turn 1, where the operator's row and the reply row stand; after Turn 3, where the link is uninked and the status bar is bare; after Turn 4, where the link draws reversed and the status bar names the copy; after Turn 5, where the link's ink is gone and nothing opened; and after Turn 6, where the status bar reads `Open failed:` with the failed mark. Keep the build's `exit=0`, the enable's `exit=0`, and the whole transcript read with its two lines.

### Pass / Fail

- **Pass**: the modified click opens the link and draws nothing, the plain click selects nothing, the double-click selects the link as one word and the release names the copy, the file path click opens nothing, and the second launch draws the failed open with the opener's name, with the transcript still holding the one exchange.
- **Fail**: the browser opens on a plain click, the double-click selects more or less than the link, the file path click opens anything or draws a toast, the first open draws a failure, or the second launch opens the browser or draws no `Open failed:` line.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause; the open turn alone is skipped in addition when the machine has no desktop session or browser to open a link in, because the proof of that turn is the browser itself.

### Failure Triage

1. `error: manifest path ... does not exist`: the phase 003 crate is missing. Read the crate list in the phase 003 spec before running any turn.
2. Every click does nothing and no selection ever draws: capture is off for this launch. Check the launch line for `--no-mouse` or `TERM=dumb` and relaunch plainly, because only a capturing screen reports the mouse.
3. The send appends a turn whose text is `stub done`: `$W/bin/codex` did not win on `PATH`, so the shipped stub answered and the reply holds no link. Run `ls "$W/bin"`, rewrite the stand-in and send again.
4. The modified click opens nothing in the first screen: the reply wrapped so the link is two half words, the press landed off the body, or the terminal did not report the modifier. Widen the terminal so the reply holds one row, click the middle of the URL and read the key the help panel's `Mouse` section names for this terminal.
5. The link opens on the plain click of Turn 3: a modifier was still held or the terminal reports one stuck on. Release every modifier and press once more.
6. The double-click selects only part of the link: the two presses landed more than half a second apart or on different cells, so the screen counted two single clicks. Press twice, fast, on the same cell.
7. `Copy failed:` where `Copied` was expected in Turn 4: the machine has no clipboard tool, which is the copy's business and not the selection's. Read the tools the row names, install one, or read the reversed selection as the turn's subject.
8. The failing opener turn opens the browser anyway: the node directory on this machine also holds `open` or `xdg-open`, so the restricted `PATH` still finds one. Nothing is broken; run the turn on a machine whose node dir holds no opener, and read this machine's reason as the proof of shape.
9. The send draws no turn and the composer keeps the line: the send appended nothing, which is exit 2 or 4. Read the notice row for the exit line, then send the kept line again.
10. The send fails with `chat --message exited 1` and a failed reply that names `recursion-guard`: the recursion guard failed the run because the screen ran inside an AI session, and a chat send reports that as a failed run, never as exit 3. Run it from a plain terminal.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/link-cmd-click.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | The one match that turns a left press with `Ctrl` or `Super` held into the open message and a plain left press into the click message |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | The open effect keeps the cell inside the body and hands it to the link read, the multi-click arm selects the double-clicked word, and the click and release arms hold the plain click and the copy on release |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/selection.rs` | The word reader that makes a URL one word, the sentence punctuation it drops, and the link read that opens only words starting `https://` or `http://` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` | The opener defaults to `open` on macOS and `xdg-open` elsewhere, the open spawns it on a thread of its own and leaves the `Open failed:` toast on a failure, and the half second a double-click has |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/child.rs` | The helper runner that spawns the opener program by name, so a program the `PATH` lacks fails as the program's name and `not found` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | Draws the toast on the status bar, the failed mark with the text, ahead of every other line the row holds |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/clipboard.rs` | The copy toast's words, `Copied N characters with` and `Copy failed:`, and `no clipboard tool` where it found none |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The reply's mark and the facts row under a turn |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | `tx_26_a_modified_click_opens_a_web_link_and_a_plain_click_selects_nothing`, which maps `Ctrl` and `Super` to the open and a plain press to a click, and `tx_26_a_double_click_selects_a_word_and_a_triple_click_its_line` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/end_to_end.rs` | `tx_26_a_ctrl_click_runs_the_opener_with_the_link`, which runs a fake opener and then a missing one and asserts the `Open failed:` toast |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | The mouse paragraph, whose sentence names the plain click on a link that selects nothing |

The link rule is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:195]. The open's shape, the schemes that open and the failure toast are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/decision-record.md:1721]. The acceptance row that names the two tests is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/acceptance-criteria.md:91].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-074
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/link-cmd-click.md`
