---
title: "BOT-072 -- Every mouse click target answers where the pointer names it"
description: "This scenario proves that a left click runs the target the pointer names: a status bar key hint runs its key, a menu entry runs as Enter does and a verb opens its confirm line, a theme row walks the cursor and keeps the theme, a picker row picks its bot, each welcome key line runs its key's action, a composer cell focuses at rest and places the caret while typing, a notice key acts as the `Enter` it names, the transcript markers jump to the ends they name, a tab's label selects the tab, an Inbox row selects its item, an answer panel row answers as Enter would and closes the item, and a group heading, a blank row and a row click with a panel open name nothing."
version: 1.0.3.0
---

# BOT-072 -- Every mouse click target answers where the pointer names it

This document is the execution contract for `BOT-072`. It names every target a left click can land on, the three clicks that name nothing, and the capture the clicks need, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world that holds two bots, then parks one item with the asking bot, so the Inbox holds a row to select and the Chat tab holds a conversation to click in. The screen opens on the parked conversation at 90 columns by 30 rows.

The operator then works every click target the screen offers: the bot picker's rows, each line of the welcome block, the composer's own cells at rest and while typing, the help panel and the command menu opened from the welcome, a tab's label, the Inbox list's heading, blank rows and item row, the answer panel's choice row, the command menu's entries and its confirm line, the status bar's `Esc close` hint, the theme list's rows, the two transcript markers at a height where the transcript overflows, and the refused send's notice key. The turn set ends with the two clicks that must do nothing: a group heading and a blank row, and a row click while a panel holds the keys.

The operator leaves with `Ctrl+D` twice and reads the inbox and the transcript the turns left behind.

### Why This Matters

The mouse is the second way to work the screen, and the only one whose targets are invisible: the operator points at a cell and the screen has to decide what that cell means. A click that runs the wrong key, or a panel click that slips through to the list under it, acts on something the operator never aimed at. The three no-op clicks are the same contract from the other side: a heading and a blank row draw words and space that look clickable, so the screen has to prove they are not, and a panel that holds the keys has to hold them against the pointer too.

The notice key and the markers are the cases where a click replaces a key the operator may not know: a refused send leaves a notice whose key sends the kept draft, and a scrolled transcript offers its two ends as buttons. Both have to work the way the key they name works, or the operator who clicks is working a different screen than the operator who types.

---

## 2. SCENARIO CONTRACT

- Objective: Prove every row of the click-target table on the live screen: the status bar key hint, the command menu entry and its confirm line, the theme list row, the bot picker row, the welcome key lines, the composer cell at rest and while typing, the chat notice key, the two transcript markers, the tab's label, the Inbox row, the answer panel's choice row, and the group heading, the blank row and the panel-open row click that name nothing.
- Real user request: `Show me every thing a mouse click does on the bot screen, and the clicks that do nothing.`
- Prompt: `Show me every thing a mouse click does on the bot screen, and the clicks that do nothing.`
- Expected execution process: build the release binary, build the throwaway world with two bots, park one item, open the screen at 90x30, work the picker, the welcome lines, the composer cells, the help and the menu, the tab word and label, the Inbox row and its negatives, the answer panel's choice row, the menu entry and the status bar hint, the theme row, the transcript markers at 90x11 and the notice key, leave with `Ctrl+D` twice, then read the inbox and the transcript.
- Expected signals: the picker click picks its bot and closes the picker; the `type + Enter`, `?` and `Esc /` clicks focus the composer, open help and open the menu; the tab word and the tab label select their tabs; the composer cell focuses at rest and places the caret while typing, so `hi` with a click and an `X` reads `hXi`; the heading and the blank row select nothing and a menu-open row click changes nothing; the answer click lands `wait for review` and closes the item, leaving the group heading `Closed 1` and the row's end word `answered`; the menu entry click opens `confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.`; the `Esc close` click closes the menu; the theme click keeps `Dark`; the marker clicks jump to the top of the transcript and back; the notice click sends the typed draft as `Enter` would.
- Desired user-visible outcome: the operator sees the pointer act on every target the screen draws, and knows the three cells that only look clickable.
- Pass/fail: PASS if every named click does what its turn expects and the three no-op clicks change nothing. FAIL if a click acts on the wrong target, a no-op click selects a row or closes a panel, the theme click keeps nothing, a marker jumps to the wrong end, the notice key sends nothing, or the item reads open after the answer.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me every thing a mouse click does on the bot screen, and the clicks that do nothing.`

> **A real terminal.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **The mouse is captured.** A click acts only while the screen holds the mouse, which it does by default; a launch with `--no-mouse`, `TERM=dumb` or a piped stdout leaves every click here dead.

> **The sizes matter.** Open the terminal at 90 columns by 30 rows before the first turn: at 90 columns neither the bots sidebar nor a detail pane draws, so the pane keeps one column, and 30 rows leave 26 text rows in the pane for the welcome block, the panels and the composer's rules. Turn 17 resizes to 90 columns by 11 rows, where the transcript outgrows its window, and turn 18 resizes back, because the notice row stands above the composer's top rule only on a tall pane.

### Commands

Run from the repository root in a POSIX shell. One block, nineteen turns: the block builds the binary once, writes the throwaway world, parks one item, opens the screen, and reads the world once the screen has exited. The second block removes the world.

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
mkdir -p "$W/checkout/bots/pb-ask"
printf -- '---\nid: pb-ask\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAsk a question.\nSTUB:decide=Ship the release notes now or wait for review?\nSTUB:option=ship now\nSTUB:option=wait for review\n' > "$W/checkout/bots/pb-ask/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
pbots enable pb-ask >/dev/null 2>&1; echo "exit=$?"
# Park one item, so the Inbox holds a row to select and the answer panel a choice to click.
pbots chat pb-ask --message "Ask a question."; echo "exit=$?"
# 2. Open the screen. Do turns 1 to 19 in it, then press Ctrl+D twice to leave.
pui
echo "screen exit=$?"
# 3. Read what the turns changed: one answered item, which only --all lists, and the exchange the park wrote.
pbots inbox --json --all; echo "exit=$?"
pbots chat pb-ask --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens on the parked conversation

- Action: with the terminal at 90 columns by 30 rows, run the block. When the first reads have landed, read the Chat pane.
- Expected: the park printed `exit=5`. The screen opens on the Chat tab with `pb-ask` chosen, because the park was the last chat this checkout recorded: the title on the pane's rule reads `pb-ask · Ask a question. · 2 messages`, with the conversation's own title between the bot and the count, the tab strip reads `1 Activity`, `2 Inbox (1)`, `3 Routines`, `4 Chat` with `4 Chat` active and its right end reads the age of the read as `read 0s ago`, and the composer's row reads `❯   Message pb-ask`, because the composer takes the keys at start-up.
- Expected: the transcript draws the operator's turn `❯ Ask a question.` with its facts line under it, then the park's reply turn `• needs you: Ship the release notes now or wait for review? (item <item id>)`, wrapped to the pane's width, with its own facts line under it.

### Turn 2 -- a picker row picks the bot it names

- Action: press `Esc` (the composer gives up the keys and its row reads `❯ Enter to type`), then press `b`.
- Expected: the pane draws `choose a bot`, the bot rows `❯ pb-ask` and `  pb-chat`, and the note `The bot you pick is the default bot of its own conversation.` stands under them.
- Action: click the `pb-chat` row.
- Expected: the picker closes and pb-chat is chosen, because the click picks the row as `Enter` does: once the transcript read has landed, the title on the pane's rule reads `pb-chat · 0 messages`, the welcome block names `pb-chat · 2 bots ready` with `No run yet` under it, and the composer's row reads `❯ Enter to type`.

### Turn 3 -- the welcome's `type + Enter` line focuses the composer

- Action: click the `type + Enter` words on the welcome's first key line.
- Expected: the composer takes the keys the way `Enter` at rest gives them: its row reads `❯   Message pb-chat`.
- Action: press `Esc`.
- Expected: the composer is at rest again and its row reads `❯ Enter to type`.

### Turn 4 -- a composer cell at rest focuses the composer

- Action: click a cell on the composer's own row, the one that draws `❯ Enter to type`.
- Expected: the composer takes the keys, the same focus `Enter` at rest gives: its row reads `❯   Message pb-chat`.

### Turn 5 -- a composer cell while typing places the caret on the clicked character

- Action: type `hi`, so the draft row draws `❯ hi`, then click the cell of the `i`.
- Expected: the caret moves onto the clicked character, so the next character typed lands there.
- Action: type `X`.
- Expected: the draft reads `hXi`, the `X` standing where the click put the caret.
- Action: press `Esc`.
- Expected: the composer is at rest and its row reads `❯ Enter to type`; the draft stays held for turn 18 to send.

### Turn 6 -- the welcome's `?` line opens help

- Action: click the `?` on the welcome's key line that names `every key`.
- Expected: the help panel opens over the body, because `?` opens help as its key does, and the status bar names `Esc/? close`.
- Action: press `Esc`.
- Expected: the help panel closes and the welcome draws again.

### Turn 7 -- the welcome's `Esc /` line opens the command menu

- Action: click the `Esc /` on the welcome's key line that names `command menu`.
- Expected: the command menu opens at the pane's bottom, as `/` at rest opens it: the title line `Commands` with the position of its selection at its end, the filter line `/`, and the verb entries of the Chat tab's bot, each detail naming `pb-chat`.
- Action: press `Esc`.
- Expected: the menu closes.

### Turn 8 -- a word of the welcome's tab line picks its tab

- Action: click the word `Inbox` in the `Alt+1 2 3` line's words `Activity Inbox Routines`.
- Expected: the tab strip marks `2 Inbox (1)` active, as the word's own `Alt+2` key does, and the Inbox pane draws: the title on the pane's rule reads `Inbox · 1 needs you`, the group heading `Waiting for you 1`, and the parked item's two lines, the question `Ship the release notes now or wait for review?` with the needs-you mark `●` and the row's age at its end, and the bot line `    pb-ask` under it. The item's row carries the focus mark, because a tab the keys or a click select selects its first row.

### Turn 9 -- a group heading and a blank row select nothing

- Action: click the group heading `Waiting for you 1`.
- Expected: nothing changes: the heading names no row, so no row gains the focus mark and the item's row keeps it.
- Action: click a blank row under the item's bot line.
- Expected: nothing changes the same way: the blank rows between and under the groups name no row either.

### Turn 10 -- with the command menu open a row click does nothing

- Action: press `/`.
- Expected: the command menu opens with the verb entries of the selected item's bot, each detail naming `pb-ask`, and the list tab's own entries under them.
- Action: click the item's question line while the menu is open.
- Expected: nothing happens: the menu keeps the keys, so the click selects no row, the mark stays where it was and the menu stays open.
- Action: press `Esc`.
- Expected: the menu closes and the list returns with the item's row still marked.

### Turn 11 -- an Inbox row click selects the item

- Action: click the item's question line.
- Expected: the click names the item's row and the focus mark sits on the line the pointer named.

### Turn 12 -- an answer panel choice row answers as `Enter` would

- Action: press `Enter`.
- Expected: the answer panel opens over the body: the title `Question` with the item's facts beside it, the parked question `Ship the release notes now or wait for review?` under it, and the reply rows `  1. ship now`, `  2. wait for review`, `  3. Deny` and `  4. Type an answer…`.
- Action: click the `wait for review` row.
- Expected: the click puts the cursor on the row and picks it, as `Enter` would: while the answer is out the panel's status line reads `sending…  keys locked`, and when the answer lands the panel closes. The item's row draws `answered` at its end under the heading `Closed 1`. The answer queued one resume request, and nothing in this world drains it, so the transcript keeps the two messages the park wrote.

### Turn 13 -- a tab's label selects its tab

- Action: click the `4 Chat` label in the tab strip.
- Expected: the tab strip marks `4 Chat` active, as its `Alt+4` key does, and the Chat pane returns with pb-chat chosen: the welcome block, the title on the pane's rule reading `pb-chat · 0 messages`, and the composer at rest reading `❯ Enter to type`.

### Turn 14 -- a menu entry runs as `Enter` and a verb opens its confirm line

- Action: press `/`.
- Expected: the command menu opens with the Chat tab's bot as its subject, each verb detail naming `pb-chat`.
- Action: click the `pause` entry.
- Expected: the click selects the entry and runs it as `Enter` does: the confirm line draws under the entries, reading `confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.`, and nothing is sent.
- Action: press `Esc`, then press `Esc`.
- Expected: the first `Esc` closes the confirm line and returns to the list; the second closes the menu.

### Turn 15 -- a status bar key hint runs its key

- Action: press `/`, then click the `Esc close` hint on the status bar.
- Expected: the click runs the key the hint names: the menu closes, as `Esc` would, and the welcome draws again.

### Turn 16 -- a theme list row walks the cursor and keeps the theme

- Action: press `Alt+T`.
- Expected: the theme list opens at the pane's bottom: the title `Theme` and the rows `❯ System`, `  Dark`, `  Light` and `  Mono`, the mark on the theme the screen launched with.
- Action: click the `Dark` row.
- Expected: the click walks the cursor to the row the way the arrows do, previewing each theme it passes, and keeps it: the list closes and the screen stays drawn in the theme the row named.
- Action: press `Alt+T`, then press `Esc`.
- Expected: the list opens with the mark on `Dark`, which is the proof the click kept it, and `Esc` closes the list.

### Turn 17 -- the transcript markers jump to the ends they name

- Action: press `b`, click the `pb-ask` row, then resize the terminal window to 90 columns by 11 rows; under tmux, run `tmux resize-window -x 90 -y 11`.
- Expected: the click returns the screen to the parked conversation at 30 rows, with the title on the pane's rule reading `pb-ask · Ask a question. · 2 messages` and the two messages drawn. The resize to 11 rows leaves 7 text rows inside the pane, six for the transcript and the seventh for the composer, so the transcript's lines outgrow the window that is left. The window holds the newest turn's lines with `↑ 1 earlier message · PgUp · Ask a question.` at its top, the marker naming the newest operator line it hides, and the composer draws no rule, because 7 text rows leave it one bare row.
- Action: click the `↑ 1 earlier message · PgUp · Ask a question.` marker.
- Expected: the window jumps to the top of the transcript: `❯ Ask a question.` draws at the top with its facts line under it, and `↓ Jump to bottom · End` stands at the bottom, naming no count because the newest turn starts inside the window and no message sits wholly below it.
- Action: click the `↓ Jump to bottom · End` marker.
- Expected: the window returns to the newest turn and `↑ 1 earlier message · PgUp · Ask a question.` draws at the top again.

### Turn 18 -- a chat notice key acts as the key it names

- Action: resize the terminal back to 90 columns by 30 rows, press `Enter` to focus the composer (the held draft draws again, reading `❯ hXi`), then press `Enter`.
- Expected: the send waits instead of running, because the item turn 12 answered left a resume request that waits for a drain, so `bots chat` defers it and prints `bots: pb-ask is finishing an answered question first; your message waits and runs after it`. The transcript gains the operator's turn `❯ hXi` with the facts line `<account> → pb-ask · now · no reply yet` under it, and no reply turn, because the message waits in the queue. The title counts `pb-ask · Ask a question. · 3 messages`, the draft keeps the line and still reads `❯ hXi`, and the notice row directly above the composer's top rule reads `✗ bots: pb-ask is finishing an answered question first; your me… · Enter send again`.
- Action: press `Ctrl+U` to clear the kept draft, then type `again`.
- Expected: the composer's row empties to `❯   Message pb-ask` and then draws `❯ again`, and the notice row keeps its sentence and its key, reading `✗ bots: pb-ask is finishing an answered question first; your me… · Enter send again`.
- Action: click the `Enter send again` words.
- Expected: the click acts as `Enter` does, so `again` is sent and waits the same way: the title counts `pb-ask · Ask a question. · 4 messages`, the transcript gains `❯ again` with the facts line `<account> → pb-ask · now · no reply yet`, the draft keeps `❯ again`, and the notice row stays as it was.
- Action: press `Ctrl+U` again, then click the notice row where the key label stood.
- Expected: with an empty draft the row keeps its sentence and drops both the failed mark and the key, reading `bots: pb-ask is finishing an answered question first; your message waits and runs a…`, so the click sends nothing: no turn is added, the title keeps `pb-ask · Ask a question. · 4 messages`, and the draft stays empty.
- Action: press `Esc`.
- Expected: the composer is at rest and its row reads `❯ Enter to type`, and the notice row keeps its sentence with the rest label, reading `✗ bots: pb-ask is finishing an answered question first; your message … · Enter type`.

### Turn 19 -- the screen leaves and the reads name what the clicks changed

- Action: press `Ctrl+D`, read the hint, then press `Ctrl+D` again inside its two second window.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` on the status bar and the screen stays; the second leaves the screen with `screen exit=0`.
- Action: read the block's step 3.
- Expected: the JSON inbox holds one item whose `state` reads `answered` and whose `answer` names `wait for review` with the scope `once`, because `--all` is the flag that lists an answered item, and the transcript read holds four messages in order: `Ask a question.`, the reply starting `needs you: `, `hXi` and `again`, with the `hXi` and `again` turns each followed by a `<account> → pb-ask · now · no reply yet` facts line.

### Expected

- The park printed `exit=5`, and the screen opens on the parked conversation with `pb-ask` chosen and both its messages drawn.
- The picker clicks pick their bots and close the picker; the welcome's `type + Enter`, `?` and `Esc /` lines focus the composer, open help and open the menu; the tab word and the tab label select their tabs.
- The composer cell focuses at rest and places the caret while typing, so `hi` with a click and an `X` reads `hXi`.
- The heading and the blank row select nothing, and a row click with the menu open changes nothing.
- The answer panel's click lands `wait for review`: the panel closes, the row's end word reads `answered` under the heading `Closed 1`, and the JSON inbox reads the item `answered` with the scope `once`.
- The menu entry click opens `confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.` and sends nothing; the `Esc close` click closes the menu; the theme click keeps `Dark`.
- The marker clicks jump to the transcript's top and back, and the notice click sends the typed draft as `Enter` would.

### Evidence

Every turn's screen text as it appeared: the parked conversation of turn 1, the picker and the welcome in turn 2, the composer's rows in turns 3 to 5, the help panel and the menu of turns 6 and 7, the Inbox pane with its marked row in turn 8, the unchanged pane after the heading and the blank row in turn 9 and after the menu-open click in turn 10, the marked row of turn 11, the answer panel with its rows and the closed pane with its `Closed 1` heading in turn 12, the tab strip of turn 13, the confirm line of turn 14, the status bar hint of turn 15, the theme list and its mark in turn 16, the two markers of turn 17, the notice row of turn 18 and the status bar of turn 19. The whole terminal transcript of the command block, with the park's `exit=5`, the screen's `screen exit=0` and every other `exit=` line, is the record of the run. Every quoted line is checked in the files the anchors table names.

### Pass / Fail

- **Pass**: every click acts on the target its turn names, the answer panel's click lands `wait for review` and the item reads answered, and the heading, the blank row and the menu-open row click change nothing.
- **Fail**: a click acts on the wrong target, a no-op click selects a row or closes a panel, the theme click keeps nothing, a marker jumps to the wrong end, the notice key sends nothing, or the item reads open after the answer.
- **Skip**: only when no interactive terminal is available to run the live screen, when `cargo` is missing, or when the release binary fails to build, naming which of the three is the blocker.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is absent. Read the crate list in the phase 003 spec before running any turn.
2. The park prints an exit other than 5: the stub did not park the ask. Read the `STUB:decide` and `STUB:option` lines in the bot's body and the decision marker the runner reads.
3. A click lands nowhere: the screen never captured the mouse, because the launch carried `--no-mouse`, `TERM=dumb` or a piped stdout. Read the capture rule and relaunch without it.
4. The welcome draws only `? help`: the pane was too short for the key lines, so the block folded. Read `welcome_rows` and the folded form, and resize taller.
5. The picker click closes on the wrong bot: the pointer named a row the picker had moved. Read `picker_row_at` and the picker's row order.
6. The theme click kept no theme: the click named the title or the rule, which name no theme. Read `theme_row_at`.
7. Turn 17 draws no marker: the terminal is not at 11 rows, so the transcript still fits its window. Resize and read `chat_window_rows`.
8. Turn 18's send runs instead of waiting with `awaiting-resume-hold`: the resume request was drained, so no hold stood. Read `pbots status --json` for the bot's open request.
9. The answer panel stays open after the click: the answer CLI failed, so the panel kept its own words. Read the panel's status line and `bots answer`'s exit.
10. The frame draws `>` in place of `❯` and `-` in place of `─`: the screen is in mono or ASCII form, so the glyph falls back. Run at a colour terminal without `--ascii`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/mouse-click-targets.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | `on_click` and its gates, `click_panel`, `click_chat` and `click_row` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | The notice key, `notice_key_label` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs` | The answer's send, the effect a clicked choice row returns |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | The left click's mapping to `Msg::Click` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` | `key_at`, the key a status bar hint runs |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | `picker_row_at`, `welcome_at`, `composer_index_at`, `notice_at` and `marker_at` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs` | `list_row_at`, the answer panel's clickable rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/palette.rs` | `menu_entry_at` and `theme_row_at` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/inbox.rs` | `inbox_row_at`, the two lines of an item and the lines that name none |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs` | The two transcript markers |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | `tab_at` and the tab labels |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | The key lines and the targets their cells carry |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/` | The status bar labels the turns click, among them `Esc close` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` | The flags table row for `--no-mouse`, the capture the clicks need |

The click targets and the rows that name none are [SOURCE: specs/system-skilled-bots/004-continuous-improvement/001-terminal-uiux-scenarios/scratch/uiux-inventory.md:321]. The capture the clicks need is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:132]. The gate that keeps a panel's keys against a row click is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:421].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-072
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/mouse-click-targets.md`
