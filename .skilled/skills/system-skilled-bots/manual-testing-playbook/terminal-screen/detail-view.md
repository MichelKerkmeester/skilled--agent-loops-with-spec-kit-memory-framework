---
title: "BOT-066 -- The d key draws the row's detail three ways and docks the Chat fields"
description: "This scenario proves that at 90x30 with a row selected `d` covers the whole body with the row's detail and `d` or Esc closes it, that from 100 columns the detail pane already draws beside the list and `d` does nothing, that from 28 text rows the list docks four detail lines under a rule at the pane's bottom, and that on the Chat tab with no draft `d` docks the conversation's fields panel under the transcript and `d` or Esc closes it."
version: 1.0.5.0
---

# BOT-066 -- The d key draws the row's detail three ways and docks the Chat fields

This document is the execution contract for `BOT-066`. It names the frames, the keys and the requirement it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary once, builds a throwaway world holding two bots, and parks one item with the second bot, so the Activity list holds a needs-you row. The operator opens the screen at 90 columns by 30 rows, reaches the Activity tab, selects the pb-ask row and presses `d`: the detail covers the whole body, and `d` and Esc each close it. The operator then resizes to 110 columns by 30 rows, where the detail column already draws beside the list and `d` does nothing, resizes again to 90 columns by 40 rows, where the list docks four detail lines under a rule at the pane's bottom, and on the Chat tab with no draft presses `d` to dock the conversation's fields panel under the transcript. The Evidence section records what each turn showed.

### Why This Matters

The detail is one fact set with three places to draw, and each place serves a different frame: a narrow list has no room beside the rows, so `d` lifts the page over the body; a wide list keeps the facts beside the rows, where no key is needed; a tall narrow list keeps the selected row's facts on screen under a rule, where a keyboard hides the top of the frame. A `d` that opened a second copy of facts the column already draws would draw the same thing twice, so the key stands down there. The Chat pane never splits, so its conversation's fields dock under the transcript at every width, and the same two keys close every one of these views.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the detail page over the whole body and its two closers, the standing down of `d` once the detail column draws, the four-line dock in a tall narrow list, and the Chat fields panel with its two closers.
- Real user request: `Show me d opens the selected row's detail over the body, that it does nothing once the detail column draws, that a tall narrow list docks four of its lines, and that on Chat it docks the conversation's fields.`
- Prompt: `Show me d opens the selected row's detail over the body, that it does nothing once the detail column draws, that a tall narrow list docks four of its lines, and that on Chat it docks the conversation's fields.`
- Expected execution process: build the release binary, build the throwaway world with two bots, park one item with the second bot, open the screen at 90x30, do the eight turns in it, leave with Ctrl+D twice, then read the inbox and the transcript the park wrote.
- Expected signals: the Activity pane titled `Activity · 1 needs you` on its rule, the heading `Needs you 1` and the pb-ask row with the parked question under its name; the page over the whole body after `d`, titled `pb-ask · 1 needs you` on its rule, the question and `Waiting for your answer · Alt+2 → inbox`, with `d/Esc close` on the status bar; the list back after Esc and after a second `d`; the detail pane beside the list at 110 columns with `d` changing nothing; the dock's rule and its four lines at 90x40, the third reading `Waiting for your answer · Alt+2 → inbox`; the fields panel under the transcript on Chat with its `Detail` line, `conversation` and `default bot` naming `pb-ask`, a `messages` field reading `2` and `answer in` reading `Inbox, Alt+2`; `screen exit=0`; and the inbox read holding one item whose `state` reads `open`.
- Desired user-visible outcome: the operator sees the selected row's detail in the form the frame has room for at every size, the conversation's fields on demand on Chat, and the same two keys closing each view.
- Pass/fail: PASS if every named string appears in the turn named for it, the page covers the body at 90x30 and Esc and `d` each close it, the column stands beside the list at 110 columns and `d` changes nothing there, the dock draws its rule and four lines at 90x40, the fields panel docks under the transcript on Chat and Esc and `d` each close it, and the inbox read holds the parked item open. FAIL if the page draws beside the list instead of over it, a closer leaves the page or the panel open, `d` opens the page at 110 columns, the dock is missing at 90x40 or does not hold four lines, the fields panel opens with a draft typed or names the wrong conversation, or the item reads answered.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me d opens the selected row's detail over the body, that it does nothing once the detail column draws, that a tall narrow list docks four of its lines, and that on Chat it docks the conversation's fields.`

Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **The sizes matter.** Open the terminal at 90 columns by 30 rows before the first turn: a terminal window resize, or under tmux `tmux resize-window -x 90 -y 30`. At 90 columns the body draws no detail column, and the 26 text rows a 30-row terminal leaves are under the 28 a dock needs, so the list stands alone and `d` is bound.

> **No live state.** The world holds two bots, `pb-chat` and `pb-ask`, in a throwaway checkout, and the stub executor parks the ask, so no read here touches a real bot.

### Commands

Run from the repository root in a POSIX shell. One block, eight turns: the block builds the binary once, builds the world, parks one item, opens the screen, and reads the world once the screen has exited. The second block removes the world.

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
mkdir -p "$W/checkout/bots/pb-ask"
printf -- '---\nid: pb-ask\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAsk a question.\nSTUB:decide=Ship the release notes now or wait for review?\nSTUB:option=ship now\nSTUB:option=wait for review\n' > "$W/checkout/bots/pb-ask/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
pbots enable pb-ask >/dev/null 2>&1; echo "exit=$?"
# Park one item, so the Activity list holds a needs-you row and the Inbox an open item.
pbots chat pb-ask --message "Ask a question."; echo "exit=$?"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
echo "screen exit=$?"
# 3. Read what the park changed: one open item, and the exchange its reply parked on.
pbots inbox --json; echo "exit=$?"
pbots chat pb-ask --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens on Chat and the Activity list holds the parked row

- Action: with the terminal at 90 columns by 30 rows, run the block. When the first reads have landed, press `Alt+1`, then press `Down` once.
- Expected: the park printed `exit=5`, the screen opens on the Chat tab with pb-ask chosen, because the park was the last chat this checkout recorded, and `Alt+1` marks `1 Activity` active in the tab row `1 Activity`, `2 Inbox`, `3 Routines`, `4 Chat`.
- Expected: the Activity pane's rule carries the title `Activity · 1 needs you`, the group heading on the first text row reads `Needs you 1`, and the row's name line names `pb-ask` with the row's age at its right end.
- Expected: under the name line the row draws the parked question `Ship the release notes now or wait for review?`.

### Turn 2 -- `d` covers the whole body with the row's detail

- Action: press `d`.
- Expected: the heading and the rows are gone: the pane draws the row's detail page alone, from its first text row to its last, and the tab strip and the status bar around it stay.
- Expected: the pane's rule carries the title `pb-ask · 1 needs you`, the bot and what it does now.
- Expected: the page shows the parked question `Ship the release notes now or wait for review?` and, under it, the line `Waiting for your answer · Alt+2 → inbox`.
- Expected: the facts line carries `asked` with the row's age and its date, and the line under it names the run's actor.
- Expected: the status bar reads `d/Esc close` and then `Ctrl+D exit`.

### Turn 3 -- `d` and Esc each close the page

- Action: press Esc, then press `d`, then press `d`.
- Expected: Esc closes the page and the list returns with `pb-ask` still selected, the title `Activity · 1 needs you` and the row's question under its name.
- Expected: the first `d` opens the page again and the second closes it the same way, so both closers land on the same list with the same row.

### Turn 4 -- from 100 columns the detail column draws and `d` does nothing

- Action: resize the terminal window to 110 columns by 30 rows; under tmux, run `tmux resize-window -x 110 -y 30`.
- Expected: the list keeps its title, heading and rows, and the selected row's detail draws beside it in a pane of its own, titled `pb-ask · 1 needs you` on its rule, one blank column past the list's rule.
- Expected: pressing `d` now changes nothing: no page opens and the frame keeps the column.
- Expected: the source agrees with the frame. The list's `d` row carries the `NoDetailColumn` condition, and the column draws from 100 columns, `DETAIL_FROM` in `metrics.rs`, so at 110 columns the condition fails and `d` matches no row.

### Turn 5 -- at 28 body rows or more the list docks four detail lines under a rule

- Action: resize the terminal window to 90 columns by 40 rows; under tmux, run `tmux resize-window -x 90 -y 40`.
- Expected: the pane now holds 36 text rows, 40 less the tab strip, the status bar and the pane's two rules, so the list keeps its rows and the pane's bottom draws a rule row with four detail lines of the selected row under it and a blank row under those.
- Expected: the dock's first line names `pb-ask` and carries `needs you` with the row's age after a `·`.
- Expected: the dock's second line carries the parked question `Ship the release notes now or wait for review?` behind the needs-you mark `●`.
- Expected: the dock's third line reads `Waiting for your answer · Alt+2 → inbox`.
- Expected: the dock's fourth line names the run's actor with the row's date, and draws blank when the run names none.

### Turn 6 -- on the Chat tab with no draft, `d` docks the conversation's fields

- Action: press `Alt+4`, press Esc to leave typing with the draft still empty, then press `d`.
- Expected: Esc leaves typing and the composer reads `❯ Enter to type`, because while a message is typed `d` is a letter of the draft and opens nothing.
- Expected: `d` docks the fields panel at the pane's bottom under one rule, and the transcript and the composer keep the rows above it.
- Expected: the panel's first line reads `Detail`, and the fields under it read `conversation` and `default bot` with `pb-ask`, a `messages` field reading `2`, a `last reply` field naming `pb-ask` and `needs you` with the reply's clock, `run` and `item` fields carrying the parked run's ids, and `answer in` reading `Inbox, Alt+2`.
- Expected: the status bar reads `d/Esc close` and then `Ctrl+D exit`.

### Turn 7 -- `d` and Esc each close the fields panel

- Action: press Esc, then press `d`, then press `d`.
- Expected: Esc closes the panel and the Chat pane takes its rows back, with the composer still at rest reading `❯ Enter to type`.
- Expected: the first `d` opens the panel again and the second closes it the same way, so both closers land on the same pane.

### Turn 8 -- the screen exits and the parked item is still open

- Action: press `Ctrl+D`, read the hint, then press `Ctrl+D` again inside its two second window.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` at the status bar's right end and the screen stays, because the draft is empty.
- Expected: the second `Ctrl+D` leaves the screen with `screen exit=0`, and the read steps print a JSON inbox whose `items` array holds one row with `state` reading `open`, and a transcript whose newest message starts `needs you: `.

### Expected

- The park printed `exit=5`, and the Activity pane is titled `Activity · 1 needs you`, the heading `Needs you 1` and the pb-ask row with `Ship the release notes now or wait for review?` under its name.
- `d` at 90x30 covers the whole body with the page titled `pb-ask · 1 needs you` on its rule, the question and `Waiting for your answer · Alt+2 → inbox`, and Esc and `d` each close it.
- From 100 columns the detail pane draws beside the list and `d` does nothing.
- At 36 text rows the list docks a rule row and four detail lines, the third reading `Waiting for your answer · Alt+2 → inbox`.
- On the Chat tab with no draft `d` docks the fields panel with its `Detail` line and its fields, and Esc and `d` each close it.
- The screen leaves on the second Ctrl+D with `screen exit=0`, and the inbox read holds one item whose `state` reads `open`.

### Evidence

Each turn's screen text as it appeared: the Activity list with the parked row in turn 1, the page over the whole body with its footer in turn 2, the list after each close in turn 3, the pane beside the list and the unchanged frame after `d` in turn 4, the dock's rule and its four lines in turn 5, the fields panel with its `Detail` line and its fields in turn 6, the pane after each close in turn 7, and the status bar after the first Ctrl+D in turn 8. The whole terminal transcript of the command block, with the park's `exit=5`, the screen's `screen exit=0` and every other `exit=` line, is the record of the run.

### Pass / Fail

- **Pass**: every turn draws what its Expected lines name: the page covers the body at 90x30 and Esc and `d` each return the list, the column stands beside the list at 110 columns and `d` changes nothing there, the dock holds its rule and four lines at 90x40, the fields panel docks under the transcript on Chat and Esc and `d` each return the pane, and the inbox read holds the parked item open.
- **Fail**: the page draws beside the list instead of over it, a closer leaves the page or the panel open, `d` opens the page at 110 columns, the dock is missing at 90x40 or does not hold four lines, the fields panel opens with a draft typed or names the wrong conversation, or the item reads answered.
- **Skip**: only when no interactive terminal is available, when `cargo` is missing, or when the release binary fails to build, naming which of the three is the blocker.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is absent. Read the crate list in the phase 003 spec before running any turn.
2. The park prints an exit other than 5: the stub did not park the ask. Read the `STUB:decide` and `STUB:option` lines in the bot's body and the decision marker the drain reads.
3. The Activity list reads `Loading activity…`: the first read has not landed. Wait for the next frame.
4. `d` opens nothing at 90x30: the list holds no selected row, and a list with no selected row has no detail to show. Press `Down` once and read `selected_row` in `src/state/context.rs`.
5. The page draws beside the list instead of over it: the pane is 100 columns wide or the bots sidebar is drawn, so the column stands and the page never opens. Read the terminal's width and `detail_column` in `src/state/mod.rs`.
6. The dock is missing at 90x40: the body is under 28 rows. Read `DOCK_FROM_ROWS` in `metrics.rs` and resize taller.
7. The dock holds fewer than four lines and pulls the ones under it up: a line the row has nothing for stayed blank in the source but not on screen. Read `docked` in `detail_block.rs`.
8. `d` opens the page at 110 columns: the row lost its `NoDetailColumn` condition or the width test reads the wrong constant. Read the list's `d` row in `keys.rs` and `DETAIL_FROM` in `metrics.rs`.
9. The fields panel does not open on Chat: the draft holds text, so `d` typed a letter into it. Leave typing with Esc and read the Chat tab's `d` row in `keys.rs`.
10. The fields panel names another bot: the start-up choice picked the other bot of the checkout. Read `start_bot` in `src/update/chat.rs` and the last chat the checkout records.
11. Esc leaves the screen instead of closing the page or the panel: the context stack resolved to the main context, so the Detail rows never matched. Read `detail_open` in `src/state/context.rs`.
12. The frame draws `>` in place of `❯` and `-` in place of `─`: the screen is in mono or ASCII form, so the glyph falls back. Run at a colour terminal without `--ascii`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/detail-view.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/` | The list's `d` row with its `NoDetailColumn` condition, the Chat tab's `d` row and the Detail context's `d` and Esc rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/` | The open and close of the detail and the fields panel, plus the start-up bot choice |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/` | The detail column test |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/activity.rs` | The page over the whole body and the dock of four lines beside the list window |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs` | The page's header, ask and facts, the dock's four lines and the Chat fields' lines |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | The paint that puts the page over the body and the rule above the dock's lines |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/mod.rs` | The Chat fields panel docked at the pane's bottom under one rule |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs` | `DETAIL_FROM`, `DOCK_FROM_ROWS`, `DOCK_ROWS` and `DOCK_LINES` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` | The KEYS table rows for `d` and the size breakpoints the turns resize across |

The list's `d` row is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md:48], the Chat fields row is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md:49], and the close row is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md:50]. The four-line dock and its 28 body row threshold are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs:49] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:379].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-066
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/detail-view.md`
