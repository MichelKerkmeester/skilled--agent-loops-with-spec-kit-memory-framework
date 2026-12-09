---
title: "BOT-075 -- Every size from the floor to a wide desktop draws its own frame"
description: "This scenario proves that 23x8 and 24x7 draw the one line `Too small · Ctrl+D exit` with `Ctrl+D` the only bound key, that 24x8 draws the three bands with a pane of four text rows, that 60x24 draws the list alone while the status bar keeps whole labels by priority, that 100x24 stands the detail pane beside the list, that 132x30 adds the bots column under its caption `Bots 1`, that 140x40 keeps the bots column and seats the Chat transcript on the composer with the empty rows above the turns, that the tab strip takes its four forms as the width shrinks, and that a typed draft survives every resize."
version: 1.1.4.0
---

# BOT-075 -- Every size from the floor to a wide desktop draws its own frame

This document is the execution contract for `BOT-075`. It names the sizes, the bands, the columns and the drawn lines the frame gives at each breakpoint, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world with one chat bot, and opens the screen on the Chat tab. The operator resizes the window through every breakpoint in turn: 23 columns by 8 rows and 24 columns by 7 rows draw the one too-small line, 24 by 8 draws the shell at its floor with a single pane of four text rows, 60 by 24 draws the list alone, 100 by 24 stands the detail pane beside the list, 132 by 30 adds the bots column, and 140 by 40 keeps the bots column and seats the Chat transcript on the composer, with the empty rows above the turns. One message is sent on the way, so the Activity list holds a row and the transcript holds a turn whose place in the pane can be read. The operator then watches the tab strip take its four forms as the width shrinks, types a draft and carries it through every size again, and leaves with `Ctrl+D` twice.

### Why This Matters

Every one of these sizes is a real window: a tmux pane beside an editor, a phone-width terminal over SSH, a laptop at 100 columns and a wide monitor at 140. The breakpoints are the difference between a frame an operator can read in the room they have and a frame that tries to draw the wide layout in six columns of space. The too-small floor matters most because it is the one size where drawing less is the whole point: a shell that kept drawing panes at 23 columns would garble the screen the operator is trying to read. The status bar's label priority is the same bargain at a slightly larger size, where the exit and help labels have to survive a row too narrow for the quicker keys. And the draft that survives a resize is what keeps a half-written message from being the price of moving the window.

---

## 2. SCENARIO CONTRACT

- Objective: Prove each size breakpoint draws the frame it promises, from the one too-small line under the floor to the bots column and the transcript seated on the composer on a wide desktop, with the tab strip's four forms and a draft that survives every resize.
- Real user request: `Show me what my screen does when I shrink and grow the terminal, and that what I typed is still there afterwards.`
- Prompt: `Show me what my screen does when I shrink and grow the terminal, and that what I typed is still there afterwards.`
- Expected execution process: build the binary, open the screen, then resize through 23x8, 24x7, 24x8, 100x24, 60x24, 100x24, 132x30, 140x40 and down again, sending one message on the Chat tab, then leave with `Ctrl+D` twice and read the conversation as JSON.
- Expected signals: `Too small · Ctrl+D exit` alone at 23x8 and at 24x7. The three bands with a pane of four text rows at 24x8. The list alone at 60x24 with the status bar drawing whole labels only. The detail pane beside the list at 100x24 with `d` drawing nothing. The bots column under its caption `Bots 1` at 132x30, with `pb-chat` inside it, no state mark after a bot at rest and no `▌` mark and no `┬` tee anywhere. The caption `pb-chat · resize check · 2 messages` on the chat pane's first row with the turns just above the composer and the empty rows above them at 140x40 and at 60x24. The tab strip in its full, right-hand-free, compact and compact bare forms at 140, 55, 40 and 24 columns, with the age of the screen's read at its right end while the form has room for it. `❯ draft survives` in the composer after the resize round trip. `Second Ctrl+D quits and drops the unsent draft to pb-chat` at the right end of the status bar on the first `Ctrl+D`. The transcript read printing the sent line and `stub done` with `exit=0`.
- Desired user-visible outcome: the operator shrinks and grows the window through every breakpoint and sees the frame give way exactly where the size table says it does, with the message they typed still in the composer at the end.
- Pass/fail: PASS if every turn draws the line, the form and the column named for its size, `d` opens the detail page below 100 columns and does nothing at 100, the status bar cuts no label in half, and the draft is still in the composer after the round trip. FAIL if a size draws another size's frame, the status bar cuts a label in half, the bots column or the detail pane draws at a width that does not allow it, the tab strip takes a form out of order, the draft is lost by a resize, or the transcript read holds no reply.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me what my screen does when I shrink and grow the terminal, and that what I typed is still there afterwards.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. Turn 4 sends a line, so it needs a plain shell.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, and `pbots` and `pui` both read that folder's state root, so nothing here touches the operator's own bots.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`, which needs the `pi` CLI logged in to llmgateway and network access. Only the reply's words differ between the two.

> **The sizes are exact.** Every turn names the columns and rows the frame is read at, because each breakpoint sits on a constant. A window one column or one row away from the size a turn names draws the neighbouring frame, so read the size the terminal reports before reading the frame.

### Commands

Run from the repository root in a POSIX shell. One block, eleven turns: the block builds the binary once, opens the screen, and reads the conversation once the screen has exited. The second block removes the world.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot. VARIANT=stub uses the
#    shipped stand-in executor and VARIANT=external a cli-pi bot on llmgateway glm-5.3-flash.
VARIANT="${VARIANT:-stub}"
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
if [ "$VARIANT" = external ]; then
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 180}\n---\nYou are a test bot. Do not run tools, edit files or ask a question. Reply with exactly this one word and nothing else: done\n' > "$W/checkout/bots/pb-chat/BOT.md"
else
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
# The external variant keeps the operator's HOME and PATH, where pi and its login live.
if [ "$VARIANT" = external ]; then
  penv() { env SKILLED_BOTS_STATE_ROOT="$W/state" "$@"; }
else
  penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
fi
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# One run before the screen opens, so the first status read already names pb-chat and the strip's
# right end reads an age from the first frame.
pbots run pb-chat; echo "exit=$?"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 3. While the screen is open, resize the terminal window to each size the turns name, and read the
#    size the terminal reports when a frame does not match. Inside tmux a second shell can do it,
#    naming the window the screen runs in (`tmux display-message -p '#{window_id}'` prints it):
#    tmux resize-window -t <window> -x 23 -y 8, and the same command at each other size.
# 4. Read what the scenario changed: the one send and its reply.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- 23 columns by 8 rows draws the one too-small line

- Action: resize the window to 23 columns by 8 rows and read the whole frame.
- Expected: the first row reads `Too small · Ctrl+D exit` and every row under it is blank, so no tab strip, no pane rule and no status bar draw.
- Expected: that sentence is 23 columns wide, so it fits exactly at the narrowest frame that still draws it, and a narrower terminal cuts its tail rather than wrapping it.

### Turn 2 -- 24 columns by 7 rows draws the same line and no other key acts

- Action: resize to 24 columns by 7 rows, press `?`, `/`, `r` and `j` one at a time, then resize back to 100 columns by 24 rows.
- Expected: the frame still draws the one line `Too small · Ctrl+D exit` and nothing else, because the floor needs 24 columns and 8 rows and 7 rows is one row under it.
- Expected: none of the four keys draws anything, and the widened frame shows no help panel and no command menu open, so the too-small context binds one key and the other keys never reach a list or a read.
- Expected: do not press `Ctrl+D` to try it here. The too-small row quits at once, with no second-press hint, so that press ends the screen instead of arming it.

### Turn 3 -- 24 columns by 8 rows draws the shell at its floor

- Action: resize to 24 columns by 8 rows and read the frame from its first row to its last.
- Expected: three bands draw: the tab strip on the first row, the body under it and the status bar on the last row, with no rule row under the strip and no second footer line, because the shell draws two chrome rows around a body of six.
- Expected: the body holds the chat pane open on the page with no rule drawn, and the pane keeps the row a rule would take above and below its text, so the pane has 4 text rows, which is what 24x8 gives once the strip, the status bar and those two rows are taken.
- Expected: the screen opens on the Chat tab, so once the first status read has landed, which the pane's title `pb-chat · 0 mes…` shows, the strip takes its compact bare form ` 1  2  3  4 Chat`: every tab keeps its digit, only the active tab keeps its label, the brand is gone, and the age of the read has no room beside them, so the right end of the row is blank.
- Expected: the composer's one bare row reads `❯   Message pb-ch…`, the hint cut with the pane's own ellipsis because 24 columns leave 18 text cells in the pane and the hint needs 19, and the bot's name stays whole on the pane's caption above it, so the floor still names the bot the send will go to; the composer draws no frame around it, because the framed composer needs 9 text rows and this pane has 4.
- Expected: the pane's caption sits on the pane's first row, where a rule's title would stand, so a title too long for 24 columns is cut with the pane's own ellipsis.

### Turn 4 -- one send puts a row in Activity and a turn in the transcript

- Action: at 100 columns by 24 rows on the Chat tab, press `Enter` if the composer reads `❯ Enter to type`, type `resize check`, press `Enter`, and wait for the reply.
- Expected: while the send is out the working line reads `pb-chat · working…` with the elapsed time after it, drawn where the reply will land.
- Expected: the reply lands under the sent line marked `●`, with the text `stub done` on the stub variant and the model's one line on the external one, and the pane's caption on its first row reads `pb-chat · resize check · 2 messages`, one message for the send and one for the reply, because the list read titles the conversation by its first human message and the pane's title carries that title after the bot's name.
- Expected: the right end of the status bar names the finished run as `✓ pb-chat done` for about five seconds and then goes blank, because the age of the last read stands at the right end of the tab strip and no second line draws under the bar.
- Expected: within one poll the Activity tab holds a row for that run beside the row of the block's own run, which is what the next two turns read the detail pane from.

### Turn 5 -- 60 columns by 24 rows draws the list alone and keeps whole status labels

- Action: at 60 columns by 24 rows press `Alt+1` for the Activity tab, read the pane and the status bar on the last row, press `d`, read the status bar again, press `Esc`, then resize to 40 columns by 24 rows and read the status bar once more.
- Expected: the pane's title on the top rule reads `Activity · 2 rows`, the block's run and the send's, with no needs-you, working or failed count beside it because nothing in this world is waiting on an answer or running. The list draws inside that pane's rule with no detail pane beside it and no detail docked under it, because 60 columns is under the 100 the pane needs and the pane's 20 text rows are under the 28 a dock needs.
- Expected: the status bar holds the keys that act now, each key in the accent and bold and its label quiet, with spaces between the pairs and no `·` between them. `[ ] cycle`, `jk select` and `PgUp/PgDn page` are not named even though those keys still work.
- Expected: `d` draws the selected row's detail page over the body, its title on the rule naming the bot and what it does now, and the status bar names `d/Esc close` with `Ctrl+D exit` after it, because `d detail` binds only where no detail pane is drawn; `Esc` returns to the list with the same row selected.
- Expected: at 40 columns the status bar still names `? help` and `Ctrl+D exit`, the two labels that survive every width down to the floor, and every label it drops is dropped whole rather than cut, so no pair of cells holds half a word.

### Turn 6 -- 100 columns by 24 rows stands the detail pane beside the list

- Action: resize to 100 columns by 24 rows, read the Activity pane, then press `d`.
- Expected: the list stands inside its own thin rounded rule one blank column in from the frame's left edge, and the selected row's facts draw in a pane of their own beside it, each pane in its own rule with one blank column between the two, so one row reads as the list line on the left and its facts on the right.
- Expected: `d` draws nothing, because the detail pane is already drawn and the key is unbound there, and `Esc` is likewise not the key that closes anything.
- Expected: the facts are cut to the 45 columns the detail pane keeps for its text at this size, and every label the status bar draws at this width is drawn whole.

### Turn 7 -- 132 columns by 30 rows adds the bots column

- Action: resize to 132 columns by 30 rows and read the frame's left side and the pane that carries the bots.
- Expected: the bots column draws at the body's left edge open on the page with no box, behind one thin rule at its right edge, its caption on its first row reads `Bots 1`, and its first text row opens with that bot's tile and then `pb-chat` with no state mark after the name, because a bot at rest carries none, and its second line under it reads `Run ended` and the age of that run, as `Run ended 1m ago`.
- Expected: the bots column takes the frame's columns 1 to 30 with its thin `│` rule at column 30, one blank column follows it, and the list pane's rule starts at column 32, so no `┬` tee draws anywhere on the frame.
- Expected: the bot the main pane draws stands on the selection band, and no `▌` mark sits in front of its name.
- Expected: the list pane keeps its fixed 48 columns of text with the detail pane beside it, so 132 columns draws the bots column, the list and the detail at once.

### Turn 8 -- 140 columns by 40 rows keeps the bots column and seats the transcript on the composer

- Action: resize to 140 columns by 40 rows, press `Alt+4` for the Chat tab, and read the pane from the row that carries its caption down, then resize to 60 columns by 24 rows and read it again.
- Expected: the bots column still draws at this width, so 140 columns keeps every part 132 columns gave.
- Expected: the pane's caption on its first row reads `pb-chat · resize check · 2 messages`, and the turns sit at the bottom of the transcript just above the composer: the operator's turn stands behind the accent bar `▎` and reads `resize check`, its facts line sits under it, then a blank row and the reply marked `●` with `stub done` and its own facts line, the newest row the transcript draws.
- Expected: the rows between the caption and the operator's turn are empty, because the screen puts a short transcript's empty rows above its first turn at every size, so the newest turn meets the composer. No empty run stands between the last turn and the composer.
- Expected: at 60 columns by 24 rows the same turns draw at the bottom of the pane just above the composer, with the empty rows above them, the same anchoring 140 columns gave in a shorter pane.

### Turn 9 -- the tab strip takes its four forms as the width shrinks

- Action: at 140 columns by 40 rows press `Alt+1` for the Activity tab and read the tab strip, then resize to 55, to 40 and to 24 columns, reading the strip at each, then press `Alt+2` at 24 columns.
- Expected: at 140 columns the full form draws, opening with ` bots` and naming every tab as `1 Activity`, `2 Inbox`, `3 Routines` and `4 Chat`, with the age of the screen's read at its right end one column in from the edge, as `read 0s ago`. No `(N)` stands beside the Inbox tab, because nothing in this world waits on an answer.
- Expected: at 55 columns the same labels stay and the right-hand text is gone, because the row without it is the second form the strip tries.
- Expected: at 40 columns the compact form draws ` 1 Activity  2  3  4` with the read age back at the right edge, so only the active tab keeps its label and the brand is gone.
- Expected: at 24 columns the compact bare form draws ` 1 Activity  2  3  4` with no right-hand text, because the age no longer fits beside the labels and the strip drops it whole rather than cutting it, so every tab keeps its digit at the narrowest frame that draws a shell.
- Expected: `Alt+2` moves the label to the tab it selects, so the word `Inbox` follows the digit `2` and every other tab stays a bare digit.

### Turn 10 -- a draft typed in the composer survives every resize

- Action: resize back to 140 columns by 40 rows, press `Alt+4` for the Chat tab, press `Enter` if the composer reads `❯ Enter to type`, type `draft survives`, then resize to 100 by 24, to 60 by 24, to 24 by 8, to 23 by 8, and back to 140 by 40.
- Expected: every frame with room for the composer keeps the draft, so the composer's row reads `❯ draft survives` at 100 by 24 and at 60 by 24.
- Expected: at 24 by 8 the shell still draws and keeps the draft in its one bare row, and at 23 by 8 the frame is the one too-small line, so the draft is out of sight and never lost.
- Expected: back at 140 columns by 40 rows the composer draws `❯ draft survives` again and the pane's caption still reads `pb-chat · resize check · 2 messages`, so no resize sent, cleared or re-read the draft.

### Turn 11 -- the exit hint names the unsent draft and the second press leaves

- Action: at 140 columns by 40 rows press `Ctrl+D`, read the right end of the status bar, press `Ctrl+D` again inside the two seconds, then run the read of step 4 in the shell.
- Expected: the first press draws `Second Ctrl+D quits and drops the unsent draft to pb-chat` at the right end of the status bar and does not leave, because the draft counts as unsent.
- Expected: the second press closes the screen and the shell prompt comes back.
- Expected: `pbots chat pb-chat --transcript --json` holds the sent `resize check`, its reply (`stub done` on the stub variant) and `exit=0`.

### Expected

- `Too small · Ctrl+D exit` alone at 23x8 and at 24x7, with every other row blank.
- Three bands at 24x8 with a pane of four text rows, the tab strip in its compact bare form and the composer in one bare row.
- The list alone at 60x24 under the title `Activity · 2 rows`, with the status bar drawing whole labels only and the detail page after `d` naming `d/Esc close` with `Ctrl+D exit` after it.
- The detail pane beside the list at 100x24 with `d` drawing nothing, and `d` opening the detail page over the body at 60x24.
- `Bots 1` on the bots column's first row with `pb-chat` under it, the column's thin `│` rule at column 30, one blank column after it and the list pane's rule at column 32, with no `┬` tee and no `▌` mark anywhere on the frame.
- The caption `pb-chat · resize check · 2 messages` on the chat pane's first row, with the turns just above the composer and the empty rows above them at 140x40 and at 60x24.
- The tab strip in its full, right-hand-free, compact and compact bare forms at 140, 55, 40 and 24 columns, with `read 0s ago` at its right end while the form has room and no `·` between the status bar's key pairs.
- `❯ draft survives` in the composer after every resize, the long exit hint naming the draft at the right end of the status bar, and the transcript read holding the send and its reply with `exit=0`.

### Evidence

Copy the frame at each breakpoint: the one line at 23x8, the three bands at 24x8, the list alone at 60x24, the detail pane at 100x24, the bots column with its caption at 132x30, the transcript seated on the composer at 140x40 and at 60x24. Copy the status bar at 60 and at 40 columns, the tab strip at 140, 55, 40 and 24 columns, the composer after the round trip with `❯ draft survives`, and the exit hint before the second press. Keep the build's and the run's `exit=0`, the whole transcript read with its sent line, its reply and its `exit=0`, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every turn draws the line, the form and the column named for its size, the status bar keeps whole labels by priority, `d` opens the detail page below 100 columns and does nothing at 100, the bots column and the detail pane draw only from their own widths, the tab strip takes its four forms in order, the draft is still in the composer after the round trip, and the transcript read holds the send and its reply.
- **Fail**: a size draws another size's frame, the status bar cuts a label in half, the bots column or the detail pane draws at a width that does not allow it, the tab strip takes a form out of order, a resize loses the draft, the too-small frame draws more than its one line, or the transcript read holds no reply.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, when the release binary fails to build, or for the external variant when `pi` is missing or not logged in to llmgateway, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate list in the phase 003 spec before running any turn.
2. A frame draws at a size another turn named: the window did not take the resize, because nothing is drawn until a resize arrives. Resize again and read the size the terminal reports.
3. A resize to 23 columns or to 7 rows leaves the frame at the old size: the terminal or the window manager kept its own minimum. Resize by hand, or inside tmux set `window-size manual` and run `tmux resize-window` again.
4. The tab strip takes its second form a size earlier or later than the turn says: the right-hand text is not `read 0s ago`, because a read failed, went stale or names a down listener, and a warning is wider than the age. Read the flag, press `r`, and read the forms again on a fresh read.
5. The Activity list holds one row, not two, at 100 columns: the send of Turn 4 has not been read yet. Press `r` or wait one poll.
6. `d` opens the detail page over the body at 100 columns: the key binds only where no detail pane is drawn, and the pane is drawn from 100 columns, so the frame being read is narrower than the terminal reports. Resize to 100 columns and read the size the terminal reports again.
7. `Bots 1` never draws at 132 columns: the status read names no bot, so the pane stays away. Wait one poll or press `r`, then read the frame again.
8. The turns stand under the caption at 140 by 40 rows with empty rows between the last turn and the composer: the binary predates the transcript that seats its newest turn on the composer at every size. Rebuild the release binary from this checkout and read the pane again.
9. The composer's row is empty after a resize: the draft was sent, cleared with `Ctrl+U` or set aside with `Ctrl+S`. Read the composer's hint and type the draft again.
10. The reply never lands and the failure line offers `Enter sends it again`: the executor did not run, the stub on the stub variant or `pi` on the external one. Read the failure line's first stderr line, and check that the fixture folder is on `PATH` as the world block sets it.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/short-and-narrow-terminals.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs` | `MIN_COLS` 24, `MIN_ROWS` 8, `CHROME_ROWS` 2, `BODY_MARGIN` 1, `SIDEBAR_FROM` 132, `SIDEBAR_WIDTH` 30, `DETAIL_FROM` 98, the region a 100-column frame leaves, `DETAIL_WIDTH` 47 and `DOCK_FROM_ROWS` 28, at lines 12, 15, 19, 23, 27, 31, 40, 49 and 54 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/mod.rs` | The branch at line 63 that draws the too-small line and returns before any band |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/too_small.rs` | The one line, drawn on the first row of an area too small for the shell |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/frame.rs` | `TOO_SMALL` at line 25, `PANE_GAP` at 28, the three bands at 60 and `split_body` at 84 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/pane.rs` | `inset` at 83, the text rectangle inside a pane's rule, and `geometry` at 120, which splits a list body into a list pane and a detail pane one page column apart |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs` | `too_small` at 477, `body_rows` at 482, `detail_column` at 496 and `sidebar` at 519 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | `on_resize` at 390 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs` | `exit_hint_text` at 43 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs` | The too-small row at 524 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs` | `label_priority` at 579 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/lists.rs` | The `NoDetailColumn` condition on `d detail` at 104 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` | `key_line` at 119 and `bar_line` at 186, which keep the whole labels that fit by priority |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | `Form` at 54, `Form::ORDER` at 68 and `row` at 142, the first form that fits |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | `transcript_pad` at 124 and `transcript_lines` at 132, which put a short transcript's empty rows above its first turn at every size, and the test `a_wide_and_tall_body_keeps_the_newest_rows_above_the_input` at 1076 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | The `Bots N` caption from `title` at 273, `tile` at 134 and `second_line` at 326, the two lines per bot with the shown bot's tile filled |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | `too_small_draws_resize_line_only` at 662 and `ui_09_too_small_keeps_one_ctrl_d` at 2026 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden.rs` | `BANDS` at 94 and `small_sizes` at 298, the sweep from 1x1 to 40x10 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` | Section 15, the three bands, the 24x8 floor, the bots column and the phone sizes |

The size floor and the one too-small line are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:113]. The four forms the tab strip tries are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:127]. The transcript seated on the composer at every size is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:118], which replaced the top-anchored desktop transcript of [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:133]. The bots column from 132 columns is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:138]. The status bar's label priority is [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md:270].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-075
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/short-and-narrow-terminals.md`
