---
title: "BOT-071 -- The wheel moves one step at a time and the terminal keeps its own selection"
description: "This scenario proves that with the mouse captured the wheel scrolls the chat transcript one line per notch, also while a draft is typed, moves the Activity selection one row, scrolls the help panel one row and walks the command menu one entry, that the terminal's own selection still works with the drag key the terminal names, and that `--no-mouse`, `--mouse` and `TERM=dumb` each set capture as the flag and the terminal say."
version: 1.0.4.0
---

# BOT-071 -- The wheel moves one step at a time and the terminal keeps its own selection

This document is the execution contract for `BOT-071`. It names the wheel steps, the four panes the wheel moves and the select key each terminal uses, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the screen, seeds one throwaway chat bot with the crate's forty-message conversation, and completes two runs of that bot. The conversation is longer than the transcript window, so Chat has somewhere to scroll, and the two runs put two rows in Activity, so the list has somewhere to move.

The operator opens the screen at 100 columns by 30 rows and rolls the wheel: over the transcript it moves one line per notch, and it keeps moving one line while a draft is typed. Over the Activity tab it moves the selection one row per notch. Over the help panel it moves the list one row per notch. Over the command menu it moves the selection one entry per notch. A drag with the terminal's own select key, held while the screen captures the mouse, then selects text with the terminal rather than with the screen, because the terminal keeps the drag for itself. A terminal that passes the modified report through instead hands the drag to the screen, which selects it and copies it as it copies any drag it receives.

The operator leaves, launches `pui --no-mouse` and finds the wheel belongs to the terminal and a plain drag selects natively. They launch `pui --mouse` and find it identical to the default launch, because capture is already on. They launch `TERM=dumb pui` and find capture off, because a dumb terminal cannot report the mouse.

### Why This Matters

A wheel that scrolls a page at a time loses the line the operator was reading, and a wheel that moves nothing leaves a long transcript unreadable past its first window. One step per report is the pace the reader sets: a detent is one line, and a gesture of twenty reports is twenty lines.

Capture is the trade at the centre of this screen. The wheel scrolls the transcript and the click selects a row only while the screen owns the mouse, and while the screen owns the mouse the terminal cannot paint its own selection without a key held. The help panel says which key that is for the terminal the operator is in, and the three launches prove that the trade is the operator's to make: `--no-mouse`, and a dumb terminal, give the wheel and the selection back to the terminal, and the panel stops naming the mouse the moment it does. A screen that captured the mouse and never said so would take the terminal's selection away with no way to read the trade or undo it.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the captured wheel moves exactly one step over the chat transcript, the Activity list, the help panel and the command menu, keeps its pace while a draft is typed, that the terminal's own selection still works with the terminal's drag key, and that `--no-mouse`, `--mouse` and `TERM=dumb` each set capture as the flag and the terminal say.
- Real user request: `Let me scroll my chat and my lists with the wheel, one line at a time, and tell me how I still select and copy text with my terminal.`
- Prompt: `Let me scroll my chat and my lists with the wheel, one line at a time, and tell me how I still select and copy text with my terminal.`
- Expected execution process: build the release binary, seed one chat bot with the crate's long conversation and two completed runs, open the screen at 100 columns by 30 rows, roll the wheel over the transcript, again with a draft typed, over the Activity list, over the help panel and over the command menu, drag with the terminal's own select key or write the modified report into the pane, leave, then launch `--no-mouse`, `--mouse` and `TERM=dumb` in turn, and read the conversation and the activity back as JSON.
- Expected signals: the transcript's bottom row naming `Jump to bottom` and `End` once it is scrolled, its top row naming the messages above the cut with `earlier messages` and `PgUp`, and every row between the two markers holding a line of the conversation; the draft still in the composer after the wheel; the focus mark `❯` walking the two `pb-chat` rows under the `Done 2` heading; the help panel's `Mouse` section with `wheel scroll` and the one native-select row this terminal uses; the `Commands` title's position and the focus mark `❯` moving one entry per notch; the terminal's own selection at a terminal that keeps the drag, and `Copied <n> characters with pbcopy` where the modified report reaches the screen; and no `Mouse` section under `--no-mouse` or `TERM=dumb`.
- Desired user-visible outcome: the operator scrolls the chat and the lists with the wheel at the pace they set, and knows which key gives the terminal's own selection back without giving up the wheel.
- Pass/fail: PASS if every wheel turn moves exactly one step, every scrolled transcript window fills its rows between its two markers, the draft survives the wheel, a drag made with the terminal's select key is the terminal's own where the terminal keeps the drag and is copied by the screen where the report is passed through, and each of the three launches sets capture as named. FAIL if a step moves more or less than one, a scrolled window leaves empty padding inside the conversation or brings a whole message in or out on one notch, the wheel moves a pane it should not, a draft is lost or sent, `--no-mouse` or `TERM=dumb` still captures the mouse, or `--mouse` refuses to scroll.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Let me scroll my chat and my lists with the wheel, one line at a time, and tell me how I still select and copy text with my terminal.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. This scenario sends no line, so the guard is not what limits it: only a real terminal reports the wheel, and only a real terminal can select text itself.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, with its own state root, account home and run tree, so nothing here touches the operator's own bots or own scrollback.

> **The size matters.** Resize the terminal to 100 columns by 30 rows before Turn 1, and keep it there. The transcript has to be taller than its window for a scroll to show at all, and the help panel has to hold less than its whole list for the wheel to move it. At this height the panel holds about twenty rows of a list that runs past forty.

> **The device matters.** The wheel is the pointing device's: a mouse wheel sends one report per detent, and a trackpad sends as many as the gesture makes. Read the marker after each small gesture rather than after a whole flick.

### Commands

Run from the repository root in a POSIX shell. One block, four launches: the block builds the binary once, seeds the transcript and the runs, opens the screen for Turns 1 to 6, and opens it again for Turns 7, 8 and 9. The second block removes the world.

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
# 2. Seed the transcript with the crate's forty-message fixture, one JSON line per message, and run the bot twice so Activity holds two rows.
CONV="$W/state/local%2Fbots-playbook/conversations"; mkdir -p "$CONV"; "$NODE" -e 'const t=JSON.parse(require("fs").readFileSync(process.argv[1]));for(const m of t.messages)console.log(JSON.stringify(m))' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/long-wrapped.json" > "$CONV/pb-chat.jsonl"
pbots run pb-chat >/dev/null 2>&1; echo "exit=$?"
pbots run pb-chat >/dev/null 2>&1; echo "exit=$?"
# 3. Turns 1 to 6 in a default screen. Then press Ctrl+D twice to leave.
pui
# 4. Turn 7: the same screen with the mouse left to the terminal.
pui --no-mouse
# 5. Turn 8: the flag that is already the default.
pui --mouse
# 6. Turn 9: a dumb terminal, which cannot report the mouse.
TERM=dumb pui
# 7. Turn 10: read what the scenario changed, and what it left alone.
pbots chat pb-chat --transcript --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const o=JSON.parse(s);console.log(o.conversationId, o.messages.length)})'
pbots activity --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const o=JSON.parse(s);const g=o.groups.find((group)=>group.id==="done");console.log(g?g.rows.length:0)})'
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the wheel scrolls the transcript one line per notch

- Action: at 100 columns by 30 rows, with no key pressed, roll the wheel one notch up over the transcript, then one more notch up, then one notch down.
- Expected: the transcript's last row becomes the jump marker, which names the down arrow, `Jump to bottom` and `End`, and the row above it is blank, because a scrolled window gives the marker its own rows. Where a message still lies below the window the marker names the count of those messages first, as `↓ 3 newer messages · Jump to bottom · End`. The marker is the button that returns to the newest turn, so it says so.
- Expected: the scrolled window fills every row it has, so the pane draws no empty padding above the text: the earlier marker with its count holds the top row, the row under it is blank, and then every row down to the blank above the jump marker holds a line of the conversation. The one empty row that sets two turns apart is part of the conversation rather than padding.
- Expected: the window is cut by line rather than at the start of a turn, so a message can be drawn from its middle. The first conversation row can therefore carry no turn mark and can continue a sentence whose earlier part stands above the window, and the newest line, the facts row that stood on the window's last row before the notch, has left, while the line directly above it now stands last above the blank and the marker.
- Expected: the second notch up moves the conversation one more line and changes nothing else: every line still drawn stands one row lower than after the first notch, one older line enters at the top, the line that stood at the bottom leaves, the earlier count is one lower or the same and the newer count is one higher or the same, because a message counts above the window only once its facts line stands above the first drawn line.
- Expected: the notch down moves the conversation one line the other way: every line still drawn stands one row higher, one newer line returns at the bottom, the earlier count is one higher or the same and the newer count is one lower or the same. A notch down at the bottom of the transcript takes the jump marker and the blank above it away, because a window at rest is cut at the start of a turn and draws no jump marker.
- Expected: the earlier marker holds the window's top row from the first notch on, naming the count, `earlier messages` and `PgUp`, and naming the newest question above the cut after a separator where there is one. The count names the messages whose facts line, the muted `pb-chat` row under each turn, stands above the first drawn line.
- Expected: the tab does not change and no draft appears, because the wheel moves the transcript alone.

### Turn 2 -- the wheel scrolls while a draft is typed

- Action: press `Enter` to type, type `draft line`, roll one notch up, then press `Ctrl+U` and press `Esc`.
- Expected: the composer draws `draft line` under its prompt, because a printable key goes into the draft while the composer holds the keys.
- Expected: the notch up moves the conversation exactly one line, by the rule Turn 1 read: the window still fills every row, every line that stays in it stands one row lower, one older line enters at the top, the line that stood at the bottom leaves, and the earlier count is one lower or the same. A turn taller than the window arrives and leaves one line at a time, so no message is dropped whole or drawn whole by the notch. The typed draft takes no row from the window, because `draft line` fills one composer row, and the wheel keeps its pace while a draft is typed rather than walking the draft or the history.
- Expected: the draft is unchanged by the wheel: still `draft line` in the composer, and nothing sent, because a wheel step is not `Enter`.
- Expected: `Ctrl+U` clears the whole draft and keeps it in the history, so the composer's row is its hint again and the transcript does not move.
- Expected: `Esc` leaves typing, so the composer no longer takes the keys and a letter is a key again rather than text.

### Turn 3 -- the wheel moves the Activity selection

- Action: press `Alt+1`, then roll one notch down and one notch up.
- Expected: Activity draws one `Done 2` heading over two `pb-chat` rows, the two runs the block completed before the screen opened.
- Expected: the wheel acts on the open tab, not on the cell under the pointer, so it moves the list wherever the pointer stands, as long as no panel, prompt or detail is open.
- Expected: with no row selected, the first notch down puts the focus mark `❯` on the lower of the two rows, and the notch up puts it on the upper row. One row per notch, never two.
- Expected: the selection the wheel leaves is the one `Enter` would act on, so the wheel never acts on the row by itself.
- Expected: the transcript does not scroll on this tab and the conversation is untouched, because the wheel moved a list rather than the chat.

### Turn 4 -- the wheel scrolls the help panel one row

- Action: press `Alt+4` back to Chat, press `?`, roll the wheel down a notch at a time until the `Mouse` section is in view, roll one notch up and one notch down, then press `Esc`.
- Expected: the panel docks under its one rule at the bottom of the main pane and lists the keys by section, ending with a `Mouse` section and a `Command menu` section.
- Expected: the `Mouse` section names `wheel scroll` with `Scroll the open panel, the list or the transcript one step`, then `click select`, the selection and copy rows, the link row, and exactly one of `Fn-drag native select`, `Option-drag native select` or `Shift-drag native select`.
- Expected: the native-select row is the one this terminal uses: `Fn-drag` under macOS Terminal, `Option-drag` under iTerm2, `Shift-drag` everywhere else, read from the terminal the screen is running in.
- Expected: each notch moves the panel's list one row, so the row that stood second becomes the panel's first row, and a notch at the list's own first row moves nothing at all, because the scroll stops there.
- Expected: the transcript behind the panel does not scroll while the panel is open, because the panel holds the keys.
- Expected: `Esc` closes the panel and the footer names the Chat keys again.

### Turn 5 -- the wheel walks the command menu

- Action: press `/`, roll one notch down, roll one notch up, then press `Esc`.
- Expected: the menu docks under its one rule, and its title line reads `Commands` at its left end and, at its right end, the position of the selected entry, the word `of` and the number of entries.
- Expected: the selected entry opens with the focus mark `❯`, because an empty filter names the top row as the one `Enter` runs.
- Expected: one notch down moves that mark down one entry, so the entry the next `Enter` would run is the second, and the title's position moves with it by exactly one. One notch up puts both back to the first.
- Expected: the number of entries does not change, because a wheel step selects rather than filters, and the filter line under the title stays at `/`.
- Expected: the transcript does not scroll while the menu is open and the selection behind it does not move, because the menu holds the keys.
- Expected: `Esc` closes the menu and the transcript is where it was.

### Turn 6 -- the terminal's own selection past the capture

- Action: with the screen capturing, hold the terminal's own select key, `Fn` in macOS Terminal, `Option` in iTerm2 or `Shift` in most other terminals, before the press and through it, drag across a transcript line, then release. A run that cannot drive a pointing device writes the same report into the pane's input instead, one left press at column 10 of row 20, the drag to column 45 and the release there, each report carrying the modifier bit: `printf '\033[<4;10;20M\033[<36;20;20M\033[<36;30;20M\033[<36;45;20M\033[<4;45;20m'`. Then press `Ctrl+D` twice to leave the screen.
- Expected: a terminal that keeps the drag for itself paints its own selection over the dragged cells, and the screen draws no ink of it, copies nothing and holds no selection, so the status bar's right end stays bare with no `Copied` line.
- Expected: a report that arrives is a report the terminal passed through, so the screen takes it as its own drag: the cells from the press to the pointer draw reversed, and the release copies them, so the status bar's right end reads `Copied <n> characters with pbcopy`, n more than zero and the characters those cells hold. The `Mouse` section names the key for the terminal's own selection rather than telling the screen to drop the drag, and the screen cannot tell a report a terminal passed through from one it kept.
- Expected: copying a selection the terminal painted is the terminal's own business, which by default copies on select in some terminals and waits for the terminal's copy key in others, and `Ctrl+Shift+C` copies only a selection the screen holds.
- Expected: the first `Ctrl+D` draws the exit hint and the second quits the screen, which is what the hint names.

### Turn 7 -- `--no-mouse` leaves the wheel and the selection to the terminal

- Action: launch `pui --no-mouse`, press `?`, read the panel, press `Esc`, roll one notch up over the transcript, make a drag with no modifier held across a transcript line, then press `Ctrl+D` twice.
- Expected: the panel holds no `Mouse` section at all, because help names the wheel and the click only while the screen captures the mouse, and the three native-select rows go with it.
- Expected: the wheel reaches the terminal rather than the screen: no jump marker appears and the transcript does not move one line, because the screen never wrote the capture sequence.
- Expected: what the terminal does with the wheel is the terminal's own: it scrolls its own scrollback, or it turns the wheel into arrow keys. Where it sends arrow keys the composer answers them as `Up` and `Down` and the transcript still does not move, because without capture the wheel is bound to nothing.
- Expected: a drag with no modifier held selects with the terminal's own selection, which is what the flag is for.

### Turn 8 -- `--mouse` is the default, so it changes nothing

- Action: launch `pui --mouse`, press `?`, read the panel, press `Esc`, roll one notch up over the transcript, then press `Ctrl+D` twice.
- Expected: the panel holds the `Mouse` section with the same rows Turn 4 read, because capture is already on.
- Expected: the notch up scrolls the transcript one line with the window Turn 1 drew: every row full, the earlier marker and its count on the top row, a blank row under it, the conversation cut by line, and the jump marker naming `Jump to bottom` and `End` on the last row with a blank row above it.
- Expected: nothing about this launch differs from the launch without a flag, because the flag is accepted and changes nothing.

### Turn 9 -- `TERM=dumb` turns capture off

- Action: launch `TERM=dumb pui`, press `?`, read the panel, press `Esc`, roll one notch up over the transcript, then press `Ctrl+D` twice.
- Expected: the panel holds no `Mouse` section, because a dumb terminal cannot report the mouse, so the screen turns capture off before it writes any mode.
- Expected: the wheel and a plain drag belong to the terminal again, exactly as under `--no-mouse`, so no jump marker appears and the transcript does not move.
- Expected: the screen still draws and still takes the keys, because only the mouse is turned off rather than the whole screen.

### Turn 10 -- the conversation and the runs are what the seed made them

- Action: read the conversation and the activity in the shell.
- Expected: the transcript read prints `pb-chat 40`, because no turn sent a line and every message the block seeded is still there.
- Expected: the activity read prints `2`, the two `done` rows the two runs left.
- Expected: the two run exits the block printed are `exit=0`, so both runs converged and neither left a second group.

### Expected

- The wheel moves the transcript one line per notch, in both directions. A scrolled window fills every row between its two markers, the earlier count falls by one or none per notch up and rises by one or none per notch down, and the jump marker names `Jump to bottom` with `End` once the window is scrolled.
- The draft typed before the wheel is still in the composer afterwards, and the transcript scrolled anyway.
- The focus mark `❯` moves one row per notch between the two `pb-chat` rows under `Done 2`.
- The help panel moves one row per notch, names the `Mouse` section under capture, and names the one native-select row this terminal uses.
- The command menu's focus mark `❯` and its title position move one entry per notch while `Commands` and the entry count stay put.
- A drag with the terminal's select key is the terminal's own where the terminal keeps the drag, with no `Copied` line on the status bar, and is copied by the screen where the report is passed through, with the count and the copy tool named there.
- `--no-mouse` and `TERM=dumb` leave the wheel to the terminal and leave the `Mouse` section out of help, and `--mouse` changes nothing.
- The conversation still holds its forty messages and Activity still holds its two `done` rows.

### Evidence

Copy the whole frame at seven decisive moments. Take one after Turn 1 at the bottom of the transcript, where no marker stands, and one a notch up, where the earlier marker and its count hold the top row, a blank row stands under it, the conversation fills every row down to a blank row and the jump marker naming `Jump to bottom` and `End` holds the last row. Take one after Turn 2, where `draft line` stands in the composer and the scrolled window still fills every row, one after Turn 3, where the focus mark `❯` stands on each of the two rows, one after Turn 4, where the `Mouse` section names `wheel scroll` and this terminal's native-select row, one after Turn 5, where the `Commands` title and the focus mark `❯` hold each of the two positions, and one after Turn 6, where the terminal's own selection is painted and the status bar is bare, or, where the modified report was written into the pane, where the dragged cells draw reversed and the status bar names the copy. Keep the `Mouse` section absent, or the frame that shows it absent, for Turns 7 and 9, and the frame that shows it for Turn 8. Keep the build's `exit=0`, the two run exits, the seed line, and both reads with their outputs.

### Pass / Fail

- **Pass**: every wheel turn moves exactly one step in both directions, every scrolled transcript window fills all of its rows between the earlier marker on its top row and the jump marker on its last row, the draft survives the wheel, a drag made with the terminal's select key is the terminal's own where the terminal keeps the drag and is copied by the screen where the report is passed through, and each of the three launches sets capture as named, with the conversation and the activity unchanged from the seed.
- **Fail**: a step moves more or less than one, a scrolled window leaves empty padding inside the conversation or brings a whole message in or out on one notch, the wheel moves a pane it should not or moves nothing under a capturing launch, a draft is lost or sent, a report the terminal passed through draws no selection and copies nothing, `--no-mouse` or `TERM=dumb` still captures the mouse, `--mouse` refuses to scroll, or the seed's message and row counts differ.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the phase 003 crate is missing. Read the crate list in the phase 003 spec before running any turn.
2. The wheel moves nothing at all and help has no `Mouse` section: capture is off for this launch. Check the launch line for `--no-mouse` or `TERM=dumb`, and check that `pui` runs on a terminal, because a piped stdout or a stdin that is not a terminal turns capture off too.
3. One gesture scrolls many lines: the device sends one report per step it makes, so a flick is many steps. Roll one detent at a time on a wheel, and read the marker after each small gesture on a trackpad.
4. The transcript does not scroll but the composer's history changes: capture is off and the terminal turned the wheel into arrow keys. That is the `--no-mouse` behaviour, so compare the launch line before reading it as a defect.
5. Activity draws `No items yet`: the two runs did not land. Read the two run exits, then read `pbots activity` in the shell and look for the run folder the runner refused.
6. Activity draws `Done 1`: only one run landed, so the group has one row and a wheel step has nowhere to go. Run the bot once more in the shell and press `r` on the Activity tab to read again.
7. The help panel does not move: the whole list fits the pane at this height, so the scroll has nowhere to go. Resize to 30 rows and repeat the turn.
8. The command menu does not move: a confirm line is drawn, which holds the menu still so a step never moves past the verb it names. Press `Esc` to go back one step, then wheel again.
9. The terminal paints no selection of its own while the key is held: the terminal's own key is not the one help names, so the terminal passes the report through and the screen selects and copies it. Read `TERM_PROGRAM` in the shell, compare it with the row the panel draws, and hold that key before the press.
10. A `Copied` line appears where the terminal should have kept the drag: the terminal passed the report through, so the screen selected and copied it, which is the screen's own contract for a drag it receives. Check that the key is the one help names for this terminal, hold it before the press, and use `--no-mouse` where the terminal cannot keep the drag at all.
11. The `Mouse` section still shows under `--no-mouse`: the flag did not reach the binary. Confirm the launch line holds `--no-mouse` and that the function passes its arguments through.
12. The transcript read prints `40` but Activity prints `0`: the screen ran, the runs did not. Read the two run exits and the triage line above them before reading the wheel turns as failures.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/mouse-capture-and-wheel.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | The one match that turns a wheel report into the wheel message, and a drag or a release into its own |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | `on_wheel` holds the whole contract: the capture, too-small, detail and theme-list guards, the help scroll, the menu walk, the transcript's one line and the list's one row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | `scrolled_window`, `chat_scrolled_room` and `scroll_limit`: the rows a scrolled window draws, its by-line cut, the earlier count taken from the facts lines above the cut, the newer count taken from the first lines below it, and the whole-turn window that a window at rest keeps |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs` | Turns capture on and off as a terminal mode, off first on the way out and on again after a stop |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | `--mouse` accepted and no-op, `--no-mouse` off, and the dumb terminal, piped stdout and non-terminal stdin that turn capture off |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/main.rs` | Reads `TERM_PROGRAM` from the environment, which is what names the terminal's own select key |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs` | `MOUSE_LABELS`, `MOUSE_HELP`, the three native-select labels and their one description, and the `Mouse` section's own words |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs` | The earlier and newer markers, their counts and the `Jump to bottom` and `PgUp` words |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/help_panel.rs` | Draws the panel from the state's own help scroll, one row per step |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_panel.rs` | The `Commands` title with the selection's position and the entry count |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs` | The focus mark `❯` and the weight that name the selected row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/group_heading.rs` | The heading that carries the group's own count, as `Done 2` does |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | `tx_26_the_wheel_moves_the_list_and_scrolls_help`, `tx_26_the_wheel_walks_the_menu_and_stops_at_the_confirm_line`, `tx_26_the_wheel_and_the_click_do_nothing_without_the_flag` and `tx_26_help_names_the_mouse_only_under_the_flag` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | `tx_26_a_wheel_step_scrolls_the_transcript_one_step`, which pins a notch to one scroll step and the same step while a draft is typed, and `tx_26_every_wheel_notch_moves_the_transcript_one_line`, which pins a full scrolled window, one line per notch at every turn height, and an earlier count that falls by one or none |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/long-wrapped.json` | The forty-message conversation the block seeds, long enough to overflow the transcript window |
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` | The seven group ids and titles, of which `done` gives the `Done` heading |
| `.skilled/bin/bots.cjs` | `transcriptVerb` prints the stored messages verbatim, which is how Turn 10 counts them |

The one-step rule is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:99], and the native selection that stays without the flag is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:175]. Capture on by default, `--mouse` accepted as a no-op, and `Fn`, `Option` and `Shift` named from `TERM_PROGRAM` are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/decision-record.md:1023].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-071
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/mouse-capture-and-wheel.md`
