---
title: "BOT-076 -- The phone sizes dock the detail, bare the composer and say a failed read on the status bar"
description: "This scenario proves that 46x36 docks four detail lines of the selected row under a rule in the pane's last six rows, that the Chat tab keeps the newest turn above a framed composer, that Inbox Enter swaps the dock for the answer panel under one rule at the bottom of the main pane, that 92x12 draws a pane of eight text rows with no dock and the chat composer as one bare row with the newest turn still in view, and that on a short body a chat read failure is said at the status bar's right end."
version: 1.0.8.0
---

# BOT-076 -- The phone sizes dock the detail, bare the composer and say a failed read on the status bar

This document is the execution contract for `BOT-076`. It names the two phone sizes, the dock, the bare composer and the rows that carry a failed read, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world with two bots: a chat bot and an asking bot whose prompt carries the decision marker and two options. The block parks one needs-you item with the asking bot, sends `hello` to the chat bot so the shipped stub executor answers `stub done`, and opens the screen, which chooses the bot the last send went to and finds its transcript already holding both turns.

The operator resizes the window to 46 columns by 36 rows, the portrait shape a phone over SSH gives: the Activity list docks four detail lines of the selected row under a rule in the pane's last six rows, the Chat tab keeps the newest turn above a framed composer, and Inbox Enter gives the bottom of the main pane to the answer panel under one rule, the question wrapping and the two options numbered beside `Deny` and the typed line. The operator then resizes to 92 columns by 12 rows, the landscape shape: a pane of eight text rows under its caption with no dock and the composer as one bare row, with the newest turn still in view.

On the short body the operator drops the chat bot from a second shell and, with the composer at rest, presses `r`: the transcript read fails, and because the composer draws no frame the Chat pane has no notice row of its own, so the status bar says the failure at its right end. The operator leaves with `Ctrl+D` twice, reads the constants the turns measured and the JSON inbox the session left.

### Why This Matters

A phone over SSH shows about 46 columns by 36 rows in portrait and 92 by 12 in landscape, and a screen that laid the desktop out at those sizes would put the one row the operator needs behind the keyboard or off the pane. The dock is the bargain portrait makes: the list gives up six rows so the selected row's facts stay inside the bottom of the frame, where a phone's keyboard leaves them alone. The landscape body is the opposite bargain: eight text rows cannot spare the dock's six, so the composer drops its frame to one bare row, because a reply the reader can see is worth more than the count of the replies it cannot.

The status bar is the third bargain. On a pane that short there is no notice row above the composer to carry a failure, so the failure moves to the status bar's right end. The ask is never said there: the tab strip counts it as `2 Inbox (1)` and the Activity title counts it again, so one question is never charged twice on one row.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the two phone sizes draw the frames the constants promise: the portrait dock of four detail lines under a rule, the answer panel docked at the bottom of the main pane, the landscape pane of eight text rows with the composer as one bare row, and a chat read failure said on the status bar on a short body.
- Real user request: `Show me my screen the way a phone sees it: the docked detail and the answer panel in portrait, the bare composer in landscape, and where the ask and a failed read are said.`
- Prompt: `Show me my screen the way a phone sees it: the docked detail and the answer panel in portrait, the bare composer in landscape, and where the ask and a failed read are said.`
- Expected execution process: build the release binary, park one needs-you item and send `hello` in the throwaway world, open the screen, resize to 46x36 and read the Activity dock, the Chat tab and the Inbox answer panel, resize to 92x12 and read the eight-row pane, drop the chat bot and press `r` to fail the read, then leave with `Ctrl+D` twice and read the constants and the JSON inbox.
- Expected signals: the dock's rule, four detail lines and blank row at 46x36; `Activity · 1 needs you` opening the Activity title and no count on the status bar; the chat caption `pb-chat · hello · 2 messages` on the pane's first row, the bot, then the conversation's own title taken from its first human line, then the count, with `▎ hello` and `● stub done` above the top edge of the composer's frame; the panel's `  1. ship now`, `  2. wait for review`, `  3. Deny` and `  4. Type an answer…` under one rule at the bottom of the main pane; at 92x12 the eight text rows with the composer as one bare row and `● stub done` in view; `✗ pb-chat is not a bot in this repository.` at the status bar's right end after the failed read; `  Messages from the last successful read stay on screen.` under the turns; `❯ bot-unknown: pb-chat` at rest with no `Enter type` on the status bar; the constants printed with their lines; the item still open in the JSON.
- Desired user-visible outcome: the operator sees a phone-sized frame keep the selected row, the newest reply and the one question that waits on them exactly where a phone can reach, and sees a failed read say itself where the short body still has room.
- Pass/fail: PASS if the portrait dock, the answer panel, the landscape bare row and the status-row lines draw as named, the newest turn stays above the composer at both sizes, and the constants match the frames. FAIL if a size draws another size's frame, a detail or a reply is cut where the turn says it is whole, the panel draws without its rule or its numbered rows, the failed read leaves no line, or the constants disagree with the turns.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me my screen the way a phone sees it: the docked detail and the answer panel in portrait, the bare composer in landscape, and where the ask and a failed read are said.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. The two sends of step 1 are CLI sends, so the guard covers them both.

> **Executor stand-in.** `pbots` puts the shipped test executor first on PATH, so `runtime: {kind: cli-codex}` resolves to a stub that never calls a model: the asking bot's prompt carries the `STUB:decide=` marker and two `STUB:option=` lines, and the chat bot answers `stub done`.

> **Two shells.** Turns 1 to 5 run in one `pui` session and turns 6 and 7 read from the shell. Turn 5 drops the chat bot from a second shell while the screen stays open: step 1 echoes the world path, and the second shell sets `W` to it before running the drop line printed in turn 5.

> **The sizes are exact.** Turn 1 resizes the window to 46 columns by 36 rows and turn 4 to 92 columns by 12 rows. A window one column or one row away draws the neighbouring frame, because each breakpoint sits on a constant; over SSH a phone's portrait window gives the first size directly.

### Commands

Run from the repository root in a POSIX shell. One block, seven turns: the block builds the binary once, parks the item and sends the line, opens the screen, and reads the constants and the JSON inbox once the screen has exited. The second block removes the world.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot and one asking bot.
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-chat" "$W/checkout/bots/pb-ask" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
printf -- '---\nid: pb-ask\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAsk a question.\nSTUB:decide=Ship the release notes now or wait for review?\nSTUB:option=ship now\nSTUB:option=wait for review\n' > "$W/checkout/bots/pb-ask/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
pbots enable pb-ask >/dev/null 2>&1; echo "exit=$?"
# Park one item with the asking bot, then send hello to the chat bot, so the screen opens on the
# chat bot with the item waiting and the transcript already holding both turns.
pbots chat pb-ask --message "Ask a question."; echo "exit=$?"
pbots chat pb-chat --message "hello"; echo "exit=$?"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 3. Turn 6: read the constants the turns measured.
rg -n 'DOCK_FROM_ROWS|DOCK_ROWS|DOCK_LINES|COMPOSER_FRAMED_ROWS|CHAT_ASK_ROWS' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs"; echo "exit=$?"
rg -n 'fn transcript_pad' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs"; echo "exit=$?"
# 4. Turn 7: read what the session left in the throwaway state root.
pbots inbox --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- 46 columns by 36 rows dock the selected row's detail

- Action: resize the terminal window to 46 columns by 36 rows, press `Alt+1`, and wait for the Activity read to land.
- Expected: the pane holds 32 text rows, the terminal's rows less the tab strip, the status bar and the pane's two rules, and the pane's last six text rows are the dock: one rule row of `─` across the text, the selected row's detail on the four lines under it and a blank row that keeps the detail off the pane's bottom rule.
- Expected: the list draws alone above the rule in the 26 rows the dock leaves, because 46 columns is under the 100 the detail column needs and 32 text rows are over the 28 a dock needs.
- Expected: the Activity pane's title opens with `Activity · 1 needs you`, cut with `…` where the 46 columns run out, and the status bar holds keys alone, because the counts live on the title and the tab strip and never on the status bar.

### Turn 2 -- the Chat tab keeps the newest turn above the composer

- Action: press `Alt+4` and wait for the pane's title to count two messages.
- Expected: the pane's first row carries the caption `pb-chat · hello · 2 messages`, with no rule around the chat pane, the bot, then the conversation's own title taken from its first human line, then the count, and the two turns `▎ hello` and `● stub done`, each with one muted facts line under it, stand at the bottom of the transcript directly above the top edge of the composer's frame, because the screen puts a short transcript's empty rows above its first turn at every size.
- Expected: the composer draws its rounded frame and its row reads `❯   Message pb-chat`, and no folded ask row stands above the frame's top edge.

### Turn 3 -- Inbox Enter docks the answer panel at the bottom of the main pane

- Action: press `Alt+2`, wait for the item's row, read the dock under it, then press `Enter`.
- Expected: before `Enter`, the item's row draws the needs-you mark `●`, the question and the age at its end, and the item's own detail docks under the same six rows the Activity list gave its selected row.
- Expected: `Enter` gives the bottom of the main pane to the answer panel under one rule: the panel opens on a title line that reads `Question` with `pb-ask` and the ask's age beside it, the question `Ship the release notes now or wait for review?` wraps onto a second line at this width, and the numbered rows read `  1. ship now`, `  2. wait for review`, `  3. Deny` and `  4. Type an answer…`.
- Expected: the list above the panel is laid out in the rows the panel leaves, too few for the 28 a dock needs, so the list draws alone while the panel holds the bottom.
- Action: press `Esc`.
- Expected: the panel closes, the list is laid out in the whole body again and the item's detail docks under its rule a second time.

### Turn 4 -- 92 columns by 12 rows draw eight text rows and the bare composer

- Action: press `Alt+4`, then resize the terminal window to 92 columns by 12 rows.
- Expected: the pane holds eight text rows under its caption: the transcript rows that carry `▎ hello` and `● stub done` whole with their facts lines, a blank row, and the composer as the last text row, one bare row with no frame around it, because eight text rows are under the nine the composer's frame needs.
- Expected: no detail docks anywhere, because eight text rows are under the 28 a dock needs, and the newest turn stays in view above the bare row, because the screen seats a transcript's newest turn on the composer at every size.
- Expected: the status bar names no count and no notice; the tab strip's `2 Inbox (1)` carries the ask.

### Turn 5 -- a chat read failure on the short body is said on the status bar

- Action: in a second shell, set `W` to the world path step 1 printed and run `git -C "$W/checkout" rm -rq bots/pb-chat && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -qm drop; echo "exit=$?"`. Back in the screen, press `Esc` if the composer is typing, because a typed `r` is text, then press `r`.
- Expected: the drop prints `exit=0`, and the transcript read fails, because the runtime refuses the conversation of a bot the checkout no longer defines.
- Expected: the status bar's right end reads `✗ pb-chat is not a bot in this repository.`, because on a short body the composer draws no frame, the Chat pane has no notice row of its own, and the status bar carries the failure instead.
- Expected: the transcript keeps the turns of the last successful read and draws `  Messages from the last successful read stay on screen.` under them, so `● stub done` stays in view above the bare composer row.
- Action: press `Esc`.
- Expected: at rest the bare composer row reads `❯ bot-unknown: pb-chat`, and the status bar names `↑↓ scroll` with no `Enter type`, because the read's refusal holds the composer and the main `Enter` row binds only while the composer is not held.

### Turn 6 -- the constants the turns measured

- Action: press `Ctrl+D`, read the status bar, then press `Ctrl+D` again inside its two second window, and run the block's step 3.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` at the status bar's right end and does not quit, because the draft is empty.
- Expected: the two `rg` lines print the size claims: `DOCK_FROM_ROWS` 28, `DOCK_ROWS` 6 and `DOCK_LINES` 4 in `metrics.rs`, `COMPOSER_FRAMED_ROWS` 9 and `CHAT_ASK_ROWS` 28 beside them, and `fn transcript_pad` in `chat.rs`, the one rule that seats the newest turn on the composer, each at the line the turns read the frame from.

### Turn 7 -- the item the session parked is still open

- Action: run the block's step 4.
- Expected: the JSON holds one item whose `state` reads `open`, with the question and both options, because the session opened the panel and closed it without answering.

### Expected

- At 46x36 the Activity pane's last six rows are the dock: one rule row of `─`, four detail lines of the selected row and a blank row, with the list alone above it.
- The Activity title opens with `Activity · 1 needs you` at 46x36, and the status bar names no count at either size.
- At 46x36 the Chat tab draws the caption `pb-chat · hello · 2 messages` on its first row, the bot, then the conversation's title taken from its first human line, then the count, and keeps `▎ hello` and `● stub done` above the top edge of the composer's frame, and the composer's row reads `❯   Message pb-chat`.
- Inbox Enter docks the answer panel under one rule at the bottom of the main pane, reading `Question` with `pb-ask` and its age, the question wrapped, and `  1. ship now`, `  2. wait for review`, `  3. Deny` and `  4. Type an answer…`; `Esc` gives the dock back.
- At 92x12 the pane holds eight text rows with no dock, the composer is one bare row with no frame, and `● stub done` stays in view.
- The failed read draws `✗ pb-chat is not a bot in this repository.` at the status bar's right end, the stale note `  Messages from the last successful read stay on screen.` under the turns, and at rest `❯ bot-unknown: pb-chat` in the bare composer with no `Enter type` on the status bar.
- The constants print: `DOCK_FROM_ROWS` 28, `DOCK_ROWS` 6, `DOCK_LINES` 4, `COMPOSER_FRAMED_ROWS` 9, `CHAT_ASK_ROWS` 28, then `fn transcript_pad` in `chat.rs`.
- The JSON inbox holds the one item open with its question and both options.

### Evidence

Copy the frame at six decisive moments: the Activity dock at 46x36 with its rule, its four detail lines and the Activity title's count; the Chat tab at 46x36 with its caption and the two turns above the composer's frame; the open answer panel at 46x36 with its rule and its numbered rows; the eight-row Chat pane at 92x12 with the bare composer; the frame after the failed read with the status bar's failure and the stale note; and the held bare composer at rest with the status bar. Keep the build's `exit=0`, the park's `exit=5`, the send's `exit=0`, both `rg` exits and the JSON inbox read.

### Pass / Fail

- **Pass**: the portrait dock, the answer panel, the landscape bare row, the titles and the status bar draw as named, the newest turn stays above the composer at both sizes, the failed read says itself on the status bar and holds the composer at rest, and the constants match the frames the turns read.
- **Fail**: a size draws another size's frame, a detail or a reply is cut where the turn says it is whole, the panel draws without its rule or its numbered rows, a dock or the composer's frame survives at 92x12, the failed read leaves no line or draws a notice row the short body cannot hold, or the constants disagree with the turns.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate list in the phase 003 spec before running any turn.
2. The screen opens on the no-bot welcome: the first status read failed. Run `pbots status --json` and read its exit before resizing.
3. The park exits other than 5: the decision marker was not read. Read the bot's prompt in `$W/checkout/bots/pb-ask/BOT.md` and confirm the `STUB:decide=` and both `STUB:option=` lines are there.
4. The dock never draws after the resize: the window did not take the resize, because nothing is drawn until a resize arrives. Resize again and read the size the terminal reports; inside tmux run `tmux resize-window -t <window> -x 46 -y 36`.
5. The Activity title carries no needs-you count: the inbox and activity reads have not landed, or the item expired. Press `r` and wait for the read before reading the title.
6. The answer panel draws no numbered rows: the item's options did not reach the overlay. Run `pbots inbox --json` and read the `options` the item carries.
7. The failed read never draws: the drop was not committed, so the checkout still defines the bot. Run `git -C "$W/checkout" log --oneline -1` and confirm the `drop` commit.
8. The composer keeps `Message pb-chat` at rest after the failed read: the read's refusal was not one the composer holds. Read `HELD_REASONS` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` and confirm `bot-unknown` is among them.
9. The reply never landed and the transcript holds one turn: the stub executor did not run. Confirm the fixture folder is on `PATH` as the world block sets it.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/phone-grid.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs` | `DOCK_FROM_ROWS` 28 at 63, `DOCK_ROWS` 6 at 67, `DOCK_LINES` 4 at 71, `COMPOSER_FRAMED_ROWS` 9 at 95 and `CHAT_ASK_ROWS` 28 at 99 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | `transcript_pad` at 124, which puts a short transcript's empty rows above its first turn at every size, and the pane assembly `chat_pane` at 586 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | `chat_title` at 90 draws the conversation's shown title between the bot and the count at 107 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/pane.rs` | The dock geometry: `docked` at 154 and the dock rectangle at 168 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | Draws the dock's rule, its four detail lines and the blank row under them |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs` | `dock` at 179, the panel content at 231, the numbered replies at 350 and `title` at 425 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | `chat_composer_framed` at 103, `chat_ask_item` at 115 and `chat_notice` at 140 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs` | `read_failure_text` at 127 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/mod.rs` | `wrap` at 157 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | The failure line at 35, the lead order at 115 and the bar's right end at 191 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/lists.rs` | The `Enter open` row on an Inbox tab at 74 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/overlay.rs` | The overlay's `Esc close` row at 149 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/wide.rs` | `vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows` at 528, `vr_15_landscape_draws_every_screen_without_a_cut_key` at 620 and `vr_15_a_turn_redraws_the_whole_frame` at 735 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | The folded ask beside the sidebar only at 713 and the short body's bare composer at 779 |

The phone sizes and the rows a phone's keyboard leaves are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:279] and [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:282]. The dock, the bare composer and the redraw across the two sizes are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:139]. The panel docked under one rule is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:134]. The two frames the sizes draw are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:383] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:384].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-076
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/phone-grid.md`
