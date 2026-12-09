---
title: "BOT-072 -- Every mouse click target answers where the pointer names it"
description: "This scenario proves that a left click runs the target the pointer names: a status bar key hint runs its key, a menu entry runs as Enter does and a verb opens its confirm line, a theme row walks the cursor and keeps the theme, a picker row picks its bot, each welcome key line runs its key's action, a composer cell focuses at rest and places the caret while typing, a send that waits draws its notice with no failed mark and no key, so a click on that row sends nothing, a refused send draws its notice with the failed mark and its key, so a click on that key sends the kept line again, the transcript markers jump to the ends they name, a tab's label selects the tab, an Inbox row selects its item, an answer panel row answers as Enter would and closes the item, and a group heading, a blank row and a row click with a panel open name nothing."
version: 1.0.5.0
---

# BOT-072 -- Every mouse click target answers where the pointer names it

This document is the execution contract for `BOT-072`. It names every target a left click can land on, the three clicks that name nothing, and the capture the clicks need, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world that holds two bots, then parks one item with the asking bot, so the Inbox holds a row to select and the Chat tab holds a conversation to click in. The screen opens on the parked conversation at 90 columns by 30 rows.

The operator then works every click target the screen offers: the bot picker's rows, each line of the welcome block, the composer's own cells at rest and while typing, the help panel and the command menu opened from the welcome, a tab's label, the Inbox list's heading, blank rows and item row, the answer panel's choice row, the command menu's entries and its confirm line, the status bar's `Esc close` hint, the theme list's rows, the two transcript markers at a height where the transcript overflows, the plain notice row a send that waits leaves behind, and the notice row a refused send leaves, which draws the failed mark and the key that sends the kept line again. Among the turns sit the clicks that must do nothing: a group heading and a blank row, and a row click while a panel holds the keys.

The operator leaves with `Ctrl+D` twice and reads the inbox and the transcript the turns left behind.

### Why This Matters

The mouse is the second way to work the screen, and the only one whose targets are invisible: the operator points at a cell and the screen has to decide what that cell means. A click that runs the wrong key, or a panel click that slips through to the list under it, acts on something the operator never aimed at. The three no-op clicks are the same contract from the other side: a heading and a blank row draw words and space that look clickable, so the screen has to prove they are not, and a panel that holds the keys has to hold them against the pointer too.

The notice row and the markers are the cases where a click lands on a row of text rather than on a key or a list entry: a send that waits leaves a notice with no key beside it, so its cells have to act on nothing, a send that is refused leaves a notice with the failed mark and one key, so only that key's cells may act, and a scrolled transcript offers its two ends as buttons. Each has to answer as the row draws it, or the operator who clicks is working a different screen than the operator who types.

---

## 2. SCENARIO CONTRACT

- Objective: Prove every row of the click-target table on the live screen: the status bar key hint, the command menu entry and its confirm line, the theme list row, the bot picker row, the welcome key lines, the composer cell at rest and while typing, the waiting notice row that carries no key, the refused notice row and the key it carries, the two transcript markers, the tab's label, the Inbox row, the answer panel's choice row, and the group heading, the blank row and the panel-open row click that name nothing.
- Real user request: `Show me every thing a mouse click does on the bot screen, and the clicks that do nothing.`
- Prompt: `Show me every thing a mouse click does on the bot screen, and the clicks that do nothing.`
- Expected execution process: build the release binary, build the throwaway world with two bots, park one item, open the screen at 90x30, work the picker, the welcome lines, the composer cells, the help and the menu, the tab word and label, the Inbox row and its negatives, the answer panel's choice row, the menu entry and the status bar hint, the theme row, the transcript markers at 90x11, the waiting notice's row and the refused notice's key, leave with `Ctrl+D` twice, then read the inbox and the transcript.
- Expected signals: the picker click picks its bot and closes the picker. The `type + Enter`, `?` and `Esc /` clicks focus the composer, open help and open the menu. The tab word and the tab label select their tabs. The composer cell focuses at rest and places the caret while typing, so `hi` with a click and an `X` reads `hXi`. The heading and the blank row select nothing and a menu-open row click changes nothing. The answer click lands `wait for review` and closes the item, so the pane draws the answered row with the word `answered` at its end under the heading `Closed 1`, the Inbox tab drops its count, and the item leaves the pane on the next inbox read, which the block's `--all` read names answered. The menu entry click opens `confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.`. The `Esc close` click closes the menu. The theme click keeps `Dark`. The marker clicks jump to the top of the transcript, where nothing stands above the window, so its top two rows are blank and the jump marker counts the one reply still below it, and back to the newest turn. The waiting notice draws with no failed mark and no key, so a click on its row sends nothing. The refused notice reads `✗ bots: bot-unknown: pb-gone · Enter sends it again`, whose key click sends the kept line into the same refusal with no turn appended and the draft kept, while at rest the key reads `Enter type` and its click focuses the composer.
- Desired user-visible outcome: the operator sees the pointer act on every target the screen draws, and knows the three cells that only look clickable.
- Pass/fail: PASS if every named click does what its turn expects and the three no-op clicks change nothing. FAIL if a click acts on the wrong target, a no-op click selects a row or closes a panel, the theme click keeps nothing, a marker jumps to the wrong end or counts a message the window draws, or the top of the transcript draws an earlier count of zero, the waiting notice carries a failed mark or a key, a click on it sends the draft, the refused notice carries no failed mark or no key, its key click appends a turn or sends nothing, the answered row draws without `answered` at its end, or the item reads open after the answer.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me every thing a mouse click does on the bot screen, and the clicks that do nothing.`

> **A real terminal.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **The mouse is captured.** A click acts only while the screen holds the mouse, which it does by default; a launch with `--no-mouse`, `TERM=dumb` or a piped stdout leaves every click here dead.

> **The sizes matter.** Open the terminal at 90 columns by 30 rows before the first turn: at 90 columns neither the bots sidebar nor a detail pane draws, so the pane keeps one column, and 30 rows leave 26 text rows in the pane for the welcome block, the panels and the composer's frame. Turn 17 resizes to 90 columns by 11 rows, where the transcript outgrows its window, and turn 18 resizes back, because the notice row stands above the composer's frame only on a tall pane.

### Commands

Run from the repository root in a POSIX shell. One block, twenty turns: the block builds the binary once, writes the throwaway world, parks one item, opens the screen, and reads the world once the screen has exited. The second block removes the world.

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
# The answered row stands only until the next inbox read, so one helper sends the click and reads the pane.
cat > "$W/clickcap" <<'CLICKCAP'
#!/bin/bash
# clickcap <socket> <target> <column> <row>: left-click one cell of the pane the target names, print the pane
# the click drew, then print the first pane that draws `answered`, so no wait stands between the click and the
# read. An empty socket names tmux's default server, so a screen started without -L passes "" there.
set -u
socket="${1-}"
target="$2"
column="$3"
row="$4"
tm() { if [ -n "$socket" ]; then tmux -L "$socket" "$@"; else tmux "$@"; fi; }
press="$(printf '\033[<0;%s;%sM' "$column" "$row")"
release="$(printf '\033[<0;%s;%sm' "$column" "$row")"
tm send-keys -t "$target" -l "$press" "$release"
sleep 0.2
tm capture-pane -p -t "$target"
for _ in $(seq 1 20); do
  pane="$(tm capture-pane -p -t "$target")"
  case "$pane" in
    *answered*) printf '%s\n' "$pane"; exit 0 ;;
  esac
  sleep 0.2
done
exit 1
CLICKCAP
chmod +x "$W/clickcap"; echo "exit=$?"
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
pbots enable pb-ask >/dev/null 2>&1; echo "exit=$?"
# Park one item, so the Inbox holds a row to select and the answer panel a choice to click.
pbots chat pb-ask --message "Ask a question."; echo "exit=$?"
# 2. Open the screen. Do turns 1 to 20 in it, then press Ctrl+D twice to leave.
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
- Expected: the park printed `exit=5`. The screen opens on the Chat tab with `pb-ask` chosen, because the park was the last chat this checkout recorded: the caption on the pane's first row reads `pb-ask · Ask a question. · 2 messages`, with the conversation's own title between the bot and the count, the tab strip reads `1 Activity`, `2 Inbox (1)`, `3 Routines`, `4 Chat` with `4 Chat` active and its right end reads the age of the read as `read 0s ago`, and the composer's row reads `❯   Message pb-ask`, because the composer takes the keys at start-up.
- Expected: the transcript draws the operator's turn `▎ Ask a question.` with its facts line under it, then the park's reply turn `● needs you: Ship the release notes now or wait for review? (item <item id>)`, wrapped to the pane's width, with its own facts line under it.

### Turn 2 -- a picker row picks the bot it names

- Action: press `Esc` (the composer gives up the keys and its row reads `❯ Enter to type`), then press `b`.
- Expected: the pane draws `choose a bot`, the bot rows `❯ pb-ask` and `  pb-chat`, and the note `The bot you pick is the default bot of its own conversation.` stands under them.
- Action: click the `pb-chat` row.
- Expected: the picker closes and pb-chat is chosen, because the click picks the row as `Enter` does: once the transcript read has landed, the caption on the pane's first row reads `pb-chat · 0 messages`, the welcome block names `pb-chat · 2 bots ready` with `No run yet` under it, and the composer's row reads `❯ Enter to type`.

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
- Action: click the `wait for review` row and read the pane in one command line, because the answered row stands only until the next inbox read. The block writes `"$W/clickcap"`, which sends the click at one cell of the pane its target names, prints the pane the click drew, then prints the first pane that draws `answered`, so the click and the read come in one line with no wait a person or an agent could stretch. Run it in a second shell with the socket of the tmux server the screen runs in, the target that server's `-t` takes for the screen, and any cell on the `  2. wait for review` row, counted from 1 on the last capture: `bash "$W/clickcap" <socket> <target> <column> <row>`. A screen on tmux's default socket passes `""` for `<socket>`, because an empty socket sends no `-L` and the helper reaches that default server. A person at a plain terminal clicks the row and reads the pane at once.
- Expected: the click puts the cursor on the row and picks it, as `Enter` would, so while the answer is out the panel's status line reads `sending…  keys locked`. The pane read the moment the answer lands, and before the next inbox read clears the row, draws the answered row: the pane's rule reads `Inbox · 1 closed`, the heading `Closed 1` stands over it, the row reads `❯   Ship the release notes now or wait for review?` with the word `answered` at its end and no `●` at its start, `    pb-ask` stands under it, and the tab strip marks `2 Inbox` with no count beside it.
- Action: wait six seconds, so the next inbox read has landed, then read the pane again.
- Expected: the row is gone and the pane draws `Nothing needs you` with `A bot that needs an answer appears here.` under it, while the tab strip keeps `2 Inbox` with no count beside it. The block's step 3 read is what names the answer: the item reads `answered` with the answer `wait for review` and the scope `once`. The answer queued one resume request, and nothing in this world drains it, so the transcript keeps the two messages the park wrote.

### Turn 13 -- a tab's label selects its tab

- Action: click the `4 Chat` label in the tab strip.
- Expected: the tab strip marks `4 Chat` active, as its `Alt+4` key does, and the Chat pane returns with pb-chat chosen: the welcome block, the caption on the pane's first row reading `pb-chat · 0 messages`, and the composer at rest reading `❯ Enter to type`.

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
- Expected: the click returns the screen to the parked conversation at 30 rows, with the caption on the pane's first row reading `pb-ask · Ask a question. · 2 messages` and the two messages drawn. The resize to 11 rows leaves 7 text rows inside the pane: five for the transcript, the blank row that sets it off from the composer, and the seventh for the composer, so the transcript's lines outgrow the window that is left. The window holds the newest turn's lines with `↑ 3 lines above · PgUp · Ask a question.` at its top, the marker counting the operator's turn, its facts line and the blank row under them, and naming the newest operator line it hides, and the composer draws no frame, because 7 text rows leave it one bare row.
- Action: click the `↑ 3 lines above · PgUp · Ask a question.` marker.
- Expected: the window jumps to the top of the transcript, where nothing stands above it. Its top two rows are blank and `▎ Ask a question.` draws on the third with its facts line under it. `↓ 1 newer message · Jump to bottom · End` holds the last of the five rows, the count naming the reply whose first line still sits below the window.
- Action: click the `↓ 1 newer message · Jump to bottom · End` marker.
- Expected: the window returns to the newest turn, `↑ 3 lines above · PgUp · Ask a question.` draws at the top again, and no jump marker stands under the newest turn's three lines, because the whole of it is in the window.

### Turn 18 -- a waiting send empties the draft and draws a plain notice

- Action: resize the terminal back to 90 columns by 30 rows, press `Enter` to focus the composer (the held draft draws again, reading `❯ hXi`), then press `Enter`.
- Expected: the send waits instead of running, because the item turn 12 answered left a resume request that waits for a drain, so `bots chat` saves the line, queues it, defers it and prints `bots: pb-ask is finishing an answered question first; your message waits and runs after it`. The transcript gains the operator's turn `▎ hXi` with the facts line `<account> → pb-ask · now · no reply yet` under it, and no reply turn, because the message waits in the queue. The title counts `pb-ask · Ask a question. · 3 messages`, the draft empties so the composer's row reads `❯   Message pb-ask`, and the notice row directly above the composer's top rule draws the CLI's own sentence with no failed mark and no key, reading `bots: pb-ask is finishing an answered question first; your message waits and runs a…`.
- Action: click the notice row.
- Expected: the row names no key, so the click sends nothing: no turn is added, the title keeps `pb-ask · Ask a question. · 3 messages`, the draft stays empty, and the composer's row still reads `❯   Message pb-ask`.
- Action: type `again`.
- Expected: the composer's row draws `❯ again`, and the notice row keeps its sentence with no failed mark and no key, still reading `bots: pb-ask is finishing an answered question first; your message waits and runs a…`.
- Action: press `Enter`.
- Expected: `again` is saved and queued the same way: the title counts `pb-ask · Ask a question. · 4 messages`, the transcript gains `▎ again` with the facts line `<account> → pb-ask · now · no reply yet` under it, the draft empties so the composer's row reads `❯   Message pb-ask`, and the notice row keeps its sentence with no failed mark and no key.
- Action: press `Esc`.
- Expected: the composer is at rest and its row reads `❯ Enter to type`, and the notice row keeps its sentence with no failed mark and no key, reading `bots: pb-ask is finishing an answered question first; your message waits and runs a…`.

### Turn 19 -- a refused send's notice key sends the kept line again

- Action: press `Enter` to focus the composer, type `@pb-gone hi`, then press `Enter`.
- Expected: the `@` opens the file list above the composer and the space after the address closes it, so the composer's row reads `❯ @pb-gone hi` before the send, while the notice row still draws the waiting sentence with no failed mark and no key.
- Expected: the runtime refuses the send as `bot-unknown`, because no bot named `pb-gone` is in this repository, and it writes nothing: the transcript gains no turn, the title keeps `pb-ask · Ask a question. · 4 messages`, and the draft keeps the line, so the composer's row still reads `❯ @pb-gone hi`.
- Expected: the notice row directly above the composer's top rule draws the refusal in place of the waiting sentence, reading `✗ bots: bot-unknown: pb-gone · Enter sends it again`, with the failed mark at its start and the key at its end.
- Action: click the `Enter sends it again` words on the notice row.
- Expected: the click runs the key the label names, so the kept line is sent again and refused the same way: the notice row draws the same sentence with the same failed mark and the same `Enter sends it again` key, the title keeps `pb-ask · Ask a question. · 4 messages`, and the composer's row still reads `❯ @pb-gone hi`.
- Action: press `Esc`.
- Expected: the composer is at rest and its row reads `❯ Enter to type`, and the notice row keeps its sentence and its key, reading `✗ bots: bot-unknown: pb-gone · Enter type`.
- Action: click the `Enter type` words on the notice row.
- Expected: the click runs `Enter` at rest, so the composer takes the keys and the kept line draws again in its row as `❯ @pb-gone hi`. The notice row keeps its sentence and its failed mark, and its key follows the mode the composer is in, so it now reads `✗ bots: bot-unknown: pb-gone · Enter sends it again`.

### Turn 20 -- the screen leaves and the reads name what the clicks changed

- Action: press `Ctrl+D`, read the hint, then press `Ctrl+D` again inside its two second window.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits and drops the unsent draft to pb-ask` at the status bar's right end, because the composer still holds the line turn 19's send could not land, and the screen stays. The second leaves the screen with `screen exit=0`.
- Action: read the block's step 3.
- Expected: the JSON inbox holds one item whose `state` reads `answered` and whose `answer` names `wait for review` with the scope `once`, because `--all` is the flag that lists an answered item, and the transcript read holds four messages in order: `Ask a question.`, the reply starting `needs you: `, `hXi` and `again`, with no entry for `@pb-gone hi`, because both of its sends were refused before anything was written, and no bot message after `hXi` or `again`, because both wait in the queue.

### Expected

- The park printed `exit=5`, and the screen opens on the parked conversation with `pb-ask` chosen and both its messages drawn.
- The picker clicks pick their bots and close the picker; the welcome's `type + Enter`, `?` and `Esc /` lines focus the composer, open help and open the menu; the tab word and the tab label select their tabs.
- The composer cell focuses at rest and places the caret while typing, so `hi` with a click and an `X` reads `hXi`.
- The heading and the blank row select nothing, and a row click with the menu open changes nothing.
- The answer panel's click lands `wait for review`: the panel closes, the answered row draws `❯   Ship the release notes now or wait for review?` with the word `answered` at its end under the heading `Closed 1`, the Inbox tab drops its count, the item leaves the pane on the next inbox read, and the JSON inbox reads the item `answered` with the scope `once`.
- The menu entry click opens `confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.` and sends nothing; the `Esc close` click closes the menu; the theme click keeps `Dark`.
- The marker clicks jump to the transcript's top, where nothing stands above the window, so its top two rows are blank and the jump marker counts the one reply still below it, and back to the newest turn, and the waiting notice draws with no failed mark and no key, so a click on its row sends nothing.
- The refused send's notice reads `✗ bots: bot-unknown: pb-gone · Enter sends it again`, and its key's click sends the kept line into the same refusal with no turn appended and the draft kept, while at rest the key reads `Enter type` and its click focuses the composer.

### Evidence

Every turn's screen text as it appeared: the parked conversation of turn 1, the picker and the welcome in turn 2, the composer's rows in turns 3 to 5, the help panel and the menu of turns 6 and 7, the Inbox pane with its marked row in turn 8, the unchanged pane after the heading and the blank row in turn 9 and after the menu-open click in turn 10, the marked row of turn 11, the answer panel with its rows, the pane the click drew with its `sending…  keys locked` status line, the answered row with the word `answered` at its end and the settled `Nothing needs you` pane in turn 12, the tab strip of turn 13, the confirm line of turn 14, the status bar hint of turn 15, the theme list and its mark in turn 16, the two frames of turn 17, the scrolled one whose earlier marker names the message it hides and the top one whose first two rows are blank above the first message, the waiting notice row of turn 18, the refused notice row in its three forms in turn 19, before the key click, after it and at rest, and the status bar of turn 20. The whole terminal transcript of the command block, with the park's `exit=5`, the screen's `screen exit=0` and every other `exit=` line, is the record of the run. Every quoted line is checked in the files the anchors table names.

### Pass / Fail

- **Pass**: every click acts on the target its turn names, the answer panel's click lands `wait for review`, the answered row draws `answered` at its end and the item reads answered, the refused notice's key sends the kept line again into the same refusal, the marker clicks reach the transcript's top with two blank rows above the first message and no earlier count and one reply counted below and return to the newest turn, and the heading, the blank row and the menu-open row click change nothing.
- **Fail**: a click acts on the wrong target, a no-op click selects a row or closes a panel, the theme click keeps nothing, a marker jumps to the wrong end or counts a message the window draws, or the top of the transcript draws an earlier count of zero, the waiting notice carries a failed mark or a key, a click on it sends the draft, the refused notice carries no failed mark or no key, its key click appends a turn or sends nothing, the answered row draws without `answered` at its end, or the item reads open after the answer.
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
11. Turn 19's send appends a turn instead of being refused: the draft's address resolved to a bot the checkout holds, so the line was written and a run started. Read `parseAddress` in `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts`, then confirm the address names a bot the world has not got.
12. Turn 19's notice row carries no failed mark and no key: the draft was not put back, or the line was not a send failure. Read the arm of `chat_notice` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` that drops the key while the draft is empty, and `restore_failed_text` in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs`.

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
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | `chat_notice`, the notice row's mark and key |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | `on_chat_sent` and `restore_failed_text`, the line a refused send puts back |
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
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | `parseAddress`, the `bot-unknown` refusal a draft's address earns |
| `.skilled/bin/bots.cjs` | `sendMessage`, the exit a refused send returns and the append it never reaches |

The click targets and the rows that name none are [SOURCE: specs/system-skilled-bots/004-continuous-improvement/001-terminal-uiux-scenarios/scratch/uiux-inventory.md:321]. The capture the clicks need is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:132]. The gate that keeps a panel's keys against a row click is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:421].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-072
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/mouse-click-targets.md`
