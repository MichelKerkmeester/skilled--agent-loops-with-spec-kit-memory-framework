---
title: "BOT-076 -- The phone sizes dock the detail, bare the composer and say the ask in the status row"
description: "This scenario proves that 46x36 docks four detail lines of the selected row under a rule in the pane's last six rows, that the Chat tab keeps the newest turn above a framed composer, that Inbox Enter swaps the dock for the answer panel under one rule at the bottom of the main pane, that 92x12 draws a body of seven rows with no dock and the chat composer as one bare row with the newest turn still in view, and that on a short body the ask and a chat read failure are said in the status row."
version: 1.0.2.0
---

# BOT-076 -- The phone sizes dock the detail, bare the composer and say the ask in the status row

This document is the execution contract for `BOT-076`. It names the two phone sizes, the dock, the bare composer and the rows that carry the ask and a failed read, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world with two bots: a chat bot and an asking bot whose prompt carries the decision marker and two options. The block parks one needs-you item with the asking bot, sends `hello` to the chat bot so the shipped stub executor answers `stub done`, and opens the screen, which chooses the bot the last send went to and finds its transcript already holding both turns.

The operator resizes the window to 46 columns by 36 rows, the portrait shape a phone over SSH gives: the Activity list docks four detail lines of the selected row under a rule in the pane's last six rows, the Chat tab keeps the newest turn above a framed composer, and Inbox Enter gives the bottom of the main pane to the answer panel under one rule, the question wrapping and the two options numbered beside `Deny` and the typed line. The operator then resizes to 92 columns by 12 rows, the landscape shape: a body of seven rows with no dock, the caption gone and the composer as one bare row, with the newest turn still in view.

On the short body the operator drops the chat bot from a second shell and presses `r`: the transcript read fails, and because the composer draws no rules the Chat pane has no notice row of its own, so the status row says the failure, as it has said the ask the whole session. The operator leaves with `Ctrl+D` twice, reads the constants the turns measured and the JSON inbox the session left.

### Why This Matters

A phone over SSH shows about 46 columns by 36 rows in portrait and 92 by 12 in landscape, and a screen that laid the desktop out at those sizes would put the one row the operator needs behind the keyboard or off the pane. The dock is the bargain portrait makes: the list gives up six rows so the selected row's facts stay inside the bottom of the frame, where a phone's keyboard leaves them alone. The landscape body is the opposite bargain: seven rows cannot spare the dock's six, so the composer drops its rules to one bare row and the caption goes with them, because a reply the reader can see is worth more than the count of the replies it cannot.

The status row is the third bargain. On a body that short there is no notice row above the composer to carry a failure, and there is no folded ask row anywhere below the sidebar's width, so both move to the status row; an ask said twice or a failure said nowhere would either double-charge the operator for one question or leave them typing into a read that never lands.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the two phone sizes draw the frames the constants promise: the portrait dock of four detail lines under a rule, the answer panel docked at the bottom of the main pane, the landscape body of seven rows with the composer as one bare row, and the ask and a chat read failure said in the status row on a short body.
- Real user request: `Show me my screen the way a phone sees it: the docked detail and the answer panel in portrait, the bare composer in landscape, and where the ask and a failed read are said.`
- Prompt: `Show me my screen the way a phone sees it: the docked detail and the answer panel in portrait, the bare composer in landscape, and where the ask and a failed read are said.`
- Expected execution process: build the release binary, park one needs-you item and send `hello` in the throwaway world, open the screen, resize to 46x36 and read the Activity dock, the Chat tab and the Inbox answer panel, resize to 92x12 and read the seven-row body, drop the chat bot and press `r` to fail the read, then leave with `Ctrl+D` twice and read the constants and the JSON inbox.
- Expected signals: the dock's rule, four detail lines and blank row at 46x36; `● 1 needs you · Alt+2 → inbox` on the status row; the caption `pb-chat · 2 messages` with `❯ hello` and `• stub done` above the composer's top rule; the panel's `  1. ship now`, `  2. wait for review`, `  3. Deny` and `  4. Type an answer…` under one rule at the bottom of the main pane; at 92x12 the seven-row body with the composer as one bare row and `• stub done` in view; `✗ pb-chat is not a bot in this repository.` on the status row after the failed read; `  Messages from the last successful read stay on screen.` under the turns; `❯ bot-unknown: pb-chat` at rest with no `Enter type` in footer line 1; the constants printed with their lines; the item still open in the JSON.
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
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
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
rg -n 'TOP_COLS|TOP_ROWS|from_the_top' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs"; echo "exit=$?"
# 4. Turn 7: read what the session left in the throwaway state root.
pbots inbox --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- 46 columns by 36 rows dock the selected row's detail

- Action: resize the terminal window to 46 columns by 36 rows, press `Alt+1`, and wait for the Activity read to land.
- Expected: the body is 31 rows, the terminal's rows less the five chrome rows, and the pane's last six rows are the dock: one rule row of `─` across the pane, the selected row's detail on the four lines under it and a blank row that keeps the detail off the status row.
- Expected: the list draws alone above the rule in the 23 rows the dock leaves, because 46 columns is under the 100 the detail column needs and 31 body rows are over the 28 a dock needs.
- Expected: the status row reads `● 1 needs you · Alt+2 → inbox`, because the row is too narrow to hold the working count beside the notice and drops the count whole, and the folded ask row itself draws only beside the bots sidebar, which needs 132 columns.

### Turn 2 -- the Chat tab keeps the newest turn above the composer

- Action: press `Alt+4` and wait for the caption to count two messages.
- Expected: the caption reads `pb-chat · 2 messages` on the pane's first row with a blank row under it, and the two turns `❯ hello` and `• stub done`, each with one muted facts line under it, stand at the bottom of the transcript directly above the composer's top rule, because 46 columns is under the 80 that start a transcript at the top of its pane.
- Expected: the composer draws its two rules and its row reads `❯   Message pb-chat`, and no folded ask row stands above the top rule.

### Turn 3 -- Inbox Enter docks the answer panel at the bottom of the main pane

- Action: press `Alt+2`, wait for the item's row, read the dock under it, then press `Enter`.
- Expected: before `Enter`, the item's row draws the needs-you mark `●`, the question and the age at its end, and the item's own detail docks under the same six rows the Activity list gave its selected row.
- Expected: `Enter` gives the bottom of the main pane to the answer panel under one rule: the panel opens on a title line that reads `Question` with `pb-ask` and the ask's age beside it, the question `Ship the release notes now or wait for review?` wraps onto a second line at this width, and the numbered rows read `  1. ship now`, `  2. wait for review`, `  3. Deny` and `  4. Type an answer…`.
- Expected: the list above the panel is laid out in the rows the panel leaves, too few for the 28 a dock needs, so the list draws alone while the panel holds the bottom.
- Action: press `Esc`.
- Expected: the panel closes, the list is laid out in the whole body again and the item's detail docks under its rule a second time.

### Turn 4 -- 92 columns by 12 rows draw the seven-row body and the bare composer

- Action: press `Alt+4`, then resize the terminal window to 92 columns by 12 rows.
- Expected: the body holds seven rows: the five transcript rows that carry `❯ hello` and `• stub done` whole with their facts lines, one blank row, and the composer as the body's seventh row, one bare row with no rule above or below it, because seven body rows are under the eight the composer's rules and the caption need.
- Expected: no caption draws above the transcript and no detail docks anywhere, because seven body rows are under the 28 a dock needs, and the newest turn stays in view above the bare row, because 92 columns is over the 80 but seven rows are under the 20 the top form needs.
- Expected: the status row reads `● 1 needs you · Alt+2 → inbox` at its right edge, with the working count at its left, because the folded ask row still draws only beside the sidebar.

### Turn 5 -- a chat read failure on the short body is said in the status row

- Action: in a second shell, set `W` to the world path step 1 printed and run `git -C "$W/checkout" rm -rq bots/pb-chat && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -qm drop; echo "exit=$?"`. Back in the screen, press `r`.
- Expected: the drop prints `exit=0`, and the transcript read fails, because the runtime refuses the conversation of a bot the checkout no longer defines.
- Expected: the status row reads `✗ pb-chat is not a bot in this repository.`, because on a short body the composer draws no rules, the Chat pane has no notice row of its own, and the status row carries the failure instead.
- Expected: the transcript keeps the turns of the last successful read and draws `  Messages from the last successful read stay on screen.` under them, so `• stub done` stays in view above the bare composer row.
- Action: press `Esc`.
- Expected: at rest the bare composer row reads `❯ bot-unknown: pb-chat`, and footer line 1 reads `Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page` with no `Enter type`, because the read's refusal holds the composer and the main `Enter` row binds only while the composer is not held.

### Turn 6 -- the constants the turns measured

- Action: press `Ctrl+D`, read the status row, then press `Ctrl+D` again inside its two second window, and run the block's step 3.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` on the status row and does not quit, because the draft is empty.
- Expected: the two `rg` lines print the size claims: `DOCK_FROM_ROWS` 28, `DOCK_ROWS` 6 and `DOCK_LINES` 4 in `metrics.rs`, `COMPOSER_FRAMED_ROWS` 8 and `CHAT_ASK_ROWS` 28 beside them, and `TOP_COLS` 80 with `TOP_ROWS` 20 in `chat.rs`, each at the line the turns read the frame from.

### Turn 7 -- the item the session parked is still open

- Action: run the block's step 4.
- Expected: the JSON holds one item whose `state` reads `open`, with the question and both options, because the session opened the panel and closed it without answering.

### Expected

- At 46x36 the Activity pane's last six rows are the dock: one rule row of `─`, four detail lines of the selected row and a blank row, with the list alone above it.
- The status row reads `● 1 needs you · Alt+2 → inbox` at 46x36, and the working count stands beside it at 92x12.
- At 46x36 the Chat tab draws the caption `pb-chat · 2 messages` and keeps `❯ hello` and `• stub done` above the composer's top rule, and the composer's row reads `❯   Message pb-chat`.
- Inbox Enter docks the answer panel under one rule at the bottom of the main pane, reading `Question` with `pb-ask` and its age, the question wrapped, and `  1. ship now`, `  2. wait for review`, `  3. Deny` and `  4. Type an answer…`; `Esc` gives the dock back.
- At 92x12 the body is seven rows with no dock and no caption, the composer is one bare row with no rules, and `• stub done` stays in view.
- The failed read draws `✗ pb-chat is not a bot in this repository.` on the status row, the stale note `  Messages from the last successful read stay on screen.` under the turns, and at rest `❯ bot-unknown: pb-chat` in the bare composer with no `Enter type` in footer line 1.
- The constants print: `DOCK_FROM_ROWS` 28, `DOCK_ROWS` 6, `DOCK_LINES` 4, `COMPOSER_FRAMED_ROWS` 8, `CHAT_ASK_ROWS` 28, `TOP_COLS` 80, `TOP_ROWS` 20.
- The JSON inbox holds the one item open with its question and both options.

### Evidence

Copy the frame at six decisive moments: the Activity dock at 46x36 with its rule, its four detail lines and the status row's notice; the Chat tab at 46x36 with the caption and the two turns above the composer's top rule; the open answer panel at 46x36 with its rule and its numbered rows; the seven-row Chat body at 92x12 with the bare composer; the frame after the failed read with the status row's failure and the stale note; and the held bare composer at rest with footer line 1. Keep the build's `exit=0`, the park's `exit=5`, the send's `exit=0`, both `rg` exits and the JSON inbox read.

### Pass / Fail

- **Pass**: the portrait dock, the answer panel, the landscape bare row and the status-row lines draw as named, the newest turn stays above the composer at both sizes, the failed read says itself in the status row and holds the composer at rest, and the constants match the frames the turns read.
- **Fail**: a size draws another size's frame, a detail or a reply is cut where the turn says it is whole, the panel draws without its rule or its numbered rows, the caption or the dock survives at 92x12, the failed read leaves no line or draws a notice row the short body cannot hold, or the constants disagree with the turns.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate list in the phase 003 spec before running any turn.
2. The screen opens on the no-bot welcome: the first status read failed. Run `pbots status --json` and read its exit before resizing.
3. The park exits other than 5: the decision marker was not read. Read the bot's prompt in `$W/checkout/bots/pb-ask/BOT.md` and confirm the `STUB:decide=` and both `STUB:option=` lines are there.
4. The dock never draws after the resize: the window did not take the resize, because nothing is drawn until a resize arrives. Resize again and read the size the terminal reports; inside tmux run `tmux resize-window -t <window> -x 46 -y 36`.
5. The status row carries no needs-you notice: the inbox read has not landed, the item expired or a panel covers the row. Press `r`, wait for the read, and close any panel before reading the row.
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
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs` | `DOCK_FROM_ROWS` 28 at 49, `DOCK_ROWS` 6 at 53, `DOCK_LINES` 4 at 57, `COMPOSER_FRAMED_ROWS` 8 at 78 and `CHAT_ASK_ROWS` 28 at 82 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | `TOP_COLS` 80 at 45, `TOP_ROWS` 20 at 48, `from_the_top` at 79 and the pane assembly at 394 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/pane.rs` | The dock geometry: `docked` at 95 and the dock rectangle at 107 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | Draws the dock's rule, its four detail lines and the blank row under them |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs` | `dock` at 178, the panel content at 231, the numbered replies at 350 and `title` at 423 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | `chat_composer_framed` at 100, `chat_captioned` at 112, `chat_ask_item` at 122 and `chat_notice` at 147 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs` | `read_failure_text` at 112 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/mod.rs` | `wrap` at 157 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | The failure line at 44, the lead order at 143 and the notice beside the count at 227 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/banner.rs` | The needs-you notice and the forms it shortens to at 51 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/lists.rs` | The `Enter open` row on an Inbox tab at 74 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/overlay.rs` | The overlay's `Esc close` row at 149 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/wide.rs` | `vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows` at 523, `vr_15_landscape_draws_every_screen_without_a_cut_key` at 615 and `vr_15_a_turn_redraws_the_whole_frame` at 728 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | The folded ask beside the sidebar only at 713 and the short body's bare composer at 779 |

The phone sizes and the rows a phone's keyboard leaves are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:279] and [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:282]. The dock, the bare composer and the redraw across the two sizes are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:139]. The panel docked under one rule is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:134]. The two frames the sizes draw are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:383] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:384].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-076
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/phone-grid.md`
