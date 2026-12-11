---
title: "BOT-064 -- Every tab key reaches its tab and a drill returns to its row"
description: "This scenario proves that `Alt+1` to `Alt+4` select the four tabs and `[` and `]` cycle them wrapping at both ends, that the Inbox tab label carries the open count, that `Enter` on a needs-you Activity row drills to the item's prompt with the status bar naming `Esc back` once the prompt closes, that the next `Esc` returns to the row the drill left, and that `r`, `Ctrl+L` and an `Alt+2` taken while a Chat draft is typed reread, repaint and keep the draft."
version: 1.0.8.0
---

# BOT-064 -- Every tab key reaches its tab and a drill returns to its row

This document is the execution contract for `BOT-064`. It names the keys, the drawn rows and the navigation state it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world with a chat bot and a second bot whose run parks one open item, then opens the screen at 100 columns by 30 rows. The screen opens on Chat with the composer typing and `Esc` leaves typing. `Alt+1`, `Alt+2`, `Alt+3` and `Alt+4` select Activity, Inbox, Routines and Chat and the Inbox tab label carries `(1)` while the item waits. `[` and `]` cycle the tabs and wrap at both ends. On Activity the needs-you row is the list's only row and `Enter` drills to the item's prompt on Inbox. The first `Esc` closes the prompt and the status bar names `Esc back`. The next returns to Activity with the same row selected. `r` reads the tab again. `Ctrl+L` repaints the whole screen and an `Alt+2` taken while a Chat draft is typed switches the tab and keeps the draft. The command block also runs the header test that proves the read label comes from the shown tab's own successful read. The inbox read at the end proves the walk answered nothing.

### Why This Matters

The tab bar is the screen's map, so a tab key that lands on the wrong pane strands the operator one press from where they meant to be, and a cycle that stops at an end instead of wrapping hides half the screen behind one key. The count on the Inbox label is the only sign, from another tab, that a bot is waiting, so a missing `(1)` is a missed question. The drill is the one path from a needs-you row to its prompt, and `Esc` carries two meanings in a row: close the prompt, then go back. A screen that spends the way back on the first press, or returns to the wrong row, turns a one-key answer into a hunt through lists. `[` and `]` are the pair that still reaches every tab where `Alt` never arrives, so they have to wrap the way the direct keys do.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the four tab keys, the wrapping cycle pair, the open count on the Inbox label, the drill from a needs-you row to its prompt, the two-step `Esc` back, the refresh and repaint keys, and the draft that survives a tab switch while typing.
- Real user request: `Show me that every tab key lands on its tab, that the bar counts what waits, and that a drill into an item brings me back to the row I left.`
- Prompt: `Show me that every tab key lands on its tab, that the bar counts what waits, and that a drill into an item brings me back to the row I left.`
- Expected execution process: build the binary, park one item with the stub executor, open the screen at 100x30, do the ten turns in it, leave with `Ctrl+D` twice, run the focused header test with the throwaway state root and read the inbox as JSON.
- Expected signals: the park prints `pb-ask › needs you: Ship the release notes now or wait for review? (item <item id>)` with `exit=5`. The tab bar draws `1 Activity`, `2 Inbox (1)`, `3 Routines` and `4 Chat` as each key lands. `]` and `[` wrap at both ends. The prompt lists `1. ship now`, `2. wait for review`, `3. Deny` and `4. Type an answer…`. The status bar names `↑↓ move` first, then `1-9 pick`, `t type`, `n deny`, `Esc close` and `Ctrl+D exit`. After the prompt closes, the tab bar carries `from Activity` and the status bar holds `Esc back`. The return lands on the same row. The tab bar's right end reads `read 0s ago` again after `r`. `Ctrl+L` redraws the same frame and the draft survives `Alt+2`. `the_label_reads_the_shown_tabs_own_read` passes with exit 0. The inbox read holds one open item with a null answer.
- Desired user-visible outcome: the operator walks every tab with both key pairs, answers nothing by accident on the way, and comes back to the row they drilled from.
- Pass/fail: PASS if every turn draws what it names below and the final inbox read holds the item open with no answer. FAIL if a tab key lands elsewhere, the cycle does not wrap, the count is missing, the drill opens the wrong item or none, the first `Esc` spends the way back, the return lands on another row, or the draft is lost.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me that every tab key lands on its tab, that the bar counts what waits, and that a drill into an item brings me back to the row I left.`

> **A real terminal.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **One stub executor.** `pbots` puts the shipped test executor first on PATH, so `runtime: {kind: cli-codex}` resolves to a stub that never calls a model. `STUB:decide=` makes it print the decision marker, and each `STUB:option=` adds one choice, so the parked item is the same every run.

> **The size matters.** Resize the terminal to 100 columns by 30 rows before the first turn, so the status bar holds every label named below and the composer keeps its rounded frame.

> **If Alt does not reach the terminal.** A terminal that swallows `Alt`, such as macOS Terminal without Option as Meta, never delivers the tab keys. `[` and `]` are the fallback pair for that case: the same cycle, one tab per press, wrapping the same way. Use them wherever a turn below presses an `Alt` digit.

### Commands

Run from the repository root in a POSIX shell. One block, ten turns: the block builds the binary once, parks the item, opens the screen, and reads the inbox once the screen has exited. The park line prints `pb-ask › needs you: Ship the release notes now or wait for review? (item <item id>)` with `exit=5`. The second block removes the world.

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
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. Add the bot that asks, then park one open item so the tab bar counts it.
mkdir -p "$W/checkout/bots/pb-ask"
printf -- '---\nid: pb-ask\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAsk a question.\nSTUB:decide=Ship the release notes now or wait for review?\nSTUB:option=ship now\nSTUB:option=wait for review\n' > "$W/checkout/bots/pb-ask/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "asking bot"
pbots enable pb-ask >/dev/null 2>&1; echo "exit=$?"
pbots chat pb-ask --message "Ask a question."; echo "exit=$?"
# 3. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 4. Read the inbox to confirm the walk answered nothing.
pbots inbox --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const o=JSON.parse(s);for(const i of o.items)console.log([i.id,i.state,JSON.stringify(i.answer)].join(" | "))})'; echo "exit=$?"
SKILLED_BOTS_STATE_ROOT="$W/state" cargo test --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml" the_label_reads_the_shown_tabs_own_read
echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- Esc leaves typing

- Action: read the Chat tab the screen opens on, then press `Esc`.
- Expected: while typing, the composer's one row reads `❯   Message pb-ask` and the status bar holds `Esc leave`; after `Esc` the row reads `❯ Enter to type`, because a composer at rest names what `Enter` does instead of drawing the draft.

### Turn 2 -- Alt+1 selects Activity

- Action: press `Alt+1`.
- Expected: the tab bar's first tab reads `1 Activity` and stands on the accent chip, with no rule row under the bar. Once the reads land, the Activity pane's title on its top rule reads `Activity · 1 needs you`, the group heading reads `Needs you 1`, and the selected row reads `❯ ● pb-ask` with its age at the right end and the ask `Ship the release notes now or wait for review?` under it. The tab bar's right end reads `read 0s ago`. The status bar names `Enter answer` first, then `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help` and `Ctrl+D exit`, and draws no cycle label, because `[` and `]` still cycle the tabs and their label stands in the help panel.

### Turn 3 -- Alt+2, Alt+3 and Alt+4 walk the rest

- Action: press `Alt+2`, then `Alt+3`, then `Alt+4`.
- Expected: `Alt+2` draws the Inbox tab, and once the inbox read lands the tab bar counts the item: `2 Inbox (1)`. The pane's title on its top rule reads `Inbox · 1 needs you`, the group heading reads `Waiting for you 1`, and the selected item reads `❯ ● Ship the release notes now or wait for review?` with `pb-ask` under it. `Alt+3` draws the Routines tab, whose empty pane reads `No routine yet`. `Alt+4` returns to Chat with the composer still at rest on `❯ Enter to type`, and the status bar names `Alt+1..4 tabs`, `↑↓ scroll`, `Enter type`, `/ commands`, `? help`, `b bot`, `t title` and `Ctrl+D exit`.

### Turn 4 -- [ and ] cycle and wrap

- Action: press `]`, then `[`, then `]`.
- Expected: `]` from Chat lands on Activity, wrapping past the end of the tab list; `[` returns to Chat, wrapping past its start; the second `]` lands on Activity again. The accent chip follows the active label on every press, so the bar always names the tab the keys landed on.

### Turn 5 -- Enter on the needs-you row drills to the prompt

- Action: the needs-you row is the list's only row, so the focus mark `❯` already sits on it; wait for the ask to draw under the row, then press `Enter`.
- Expected: the Inbox tab draws with the prompt open on the item. The panel's first line reads `Question` with `pb-ask · <age>` beside it, the ask reads `Ship the release notes now or wait for review?`, and the numbered choices read `1. ship now`, `2. wait for review`, `3. Deny` and `4. Type an answer…`. The status bar names `↑↓ move`, `1-9 pick`, `t type`, `n deny`, `Esc close` and `Ctrl+D exit`. No `y approve once` draws, because the item offers options, and the bar draws no second line.

### Turn 6 -- the first Esc closes the prompt and keeps the way back

- Action: press `Esc`.
- Expected: the prompt closes and the Inbox list holds the item selected under `Waiting for you 1`. The tab bar carries the crumb `from Activity`, naming the tab the drill left. The status bar holds the Inbox labels `Enter open`, `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help` and `Ctrl+D exit`, and adds `Esc back` while the drill waits.

### Turn 7 -- the next Esc returns to Activity on the same row

- Action: press `Esc`.
- Expected: the tab bar reads `1 Activity` again and holds no `from` crumb. The Activity pane draws the needs-you row still selected, `❯ ● pb-ask` with the ask under it. The status bar no longer holds `Esc back`, because no drill is pending.

### Turn 8 -- r reads the tab again

- Action: press `r`.
- Expected: the Activity pane reads again at once. The tab bar's right end goes back to `read 0s ago` once the read lands, and the needs-you row keeps the focus mark.

### Turn 9 -- Ctrl+L repaints

- Action: press `Ctrl+L`.
- Expected: the screen clears and redraws the same frame: the same tab bar, the same needs-you row with the ask under it, and the same status bar, with nothing lost and no key needed twice.

### Turn 10 -- Alt+2 from a Chat draft switches tab and keeps the draft

- Action: press `Alt+4`, press `Enter`, type `Answer after the review`, press `Alt+2`, then press `Alt+4`.
- Expected: after `Enter` the composer's one row reads `❯   Message pb-ask`, and typing draws the draft as `❯ Answer after the review`. `Alt+2` draws the Inbox tab at once, with the tab bar still counting `2 Inbox (1)`. The second `Alt+4` returns to Chat with the same draft on the same row, still typing, and the status bar still holds `Esc leave`.

### Expected

- The park line names the item with `exit=5` before the screen opens.
- `Alt+1`, `Alt+2`, `Alt+3` and `Alt+4` each land on their own tab, and the Inbox label reads `2 Inbox (1)` while the item waits.
- `]` and `[` cycle the tabs and wrap at both ends.
- `Enter` on the needs-you row opens the item's prompt with the two options numbered first, then `Deny`, then `Type an answer…`, and the status bar naming `↑↓ move`, `1-9 pick`, `t type`, `n deny`, `Esc close` and `Ctrl+D exit`.
- The first `Esc` closes the prompt, leaves the item selected, draws the crumb `from Activity` and puts `Esc back` on the status bar; the next returns to Activity on the same row and takes both away.
- `r` resets the tab bar's right end to `read 0s ago`; `Ctrl+L` repaints the same frame; the draft `Answer after the review` survives `Alt+2`.
- The focused header test prints `test components::header::tests::the_label_reads_the_shown_tabs_own_read ... ok`, one passed test and `exit=0`.
- The final inbox read prints one row with `state` reading `open` and `answer` reading `null`, with `exit=0`.

### Evidence

Copy the frame at five decisive moments: the composer at rest after Turn 1, the Activity pane with its title, heading and needs-you row after Turn 2, the prompt after Turn 5, the crumb and the `Esc back` status bar after Turn 6, and the draft held across `Alt+2` in Turn 10. Keep the park line with its `exit=5`, both enable lines with their exits, and the whole inbox read with its `open` and `null` row and its `exit=0`. Every quoted line is checked in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` and the other files the anchors table names.

### Pass / Fail

- **Pass**: every turn draws the tab, count, crumb, status bar labels, prompt rows and draft named above, the header test passes, the return lands on the same row and the inbox read holds the item open with a null answer.
- **Fail**: a tab key lands elsewhere, the cycle refuses to wrap, the `(1)` count is missing, the drill opens nothing or the wrong item, the first `Esc` spends the way back, the return lands on another row, the repaint loses the frame, the read label test fails, the draft is lost or the item reads answered.
- **Skip**: only when there is no interactive terminal to run the live screen, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate list in the phase 003 spec before running any turn.
2. The park line never prints or the chat exits 0: the stub executor is not on PATH, so no decision marker reached the runner. Read the `penv` PATH line and check the stub folder holds the `codex` stand-in.
3. `Alt+2` arrives but the tab bar never counts `(1)`: the inbox read has not landed, and the count draws only from the read payload. Wait one poll, or press `r` on the Inbox tab and read again.
4. `Enter` on the needs-you row does nothing: the inbox read has not landed either, because the drill names the item out of it. Wait for the ask to draw under the row, then press `Enter` again.
5. The drill opens the wrong item or a prompt for another bot: more than one item is open in the world. Rebuild the world fresh; the drill opens the oldest open item of the row's bot.
6. The first `Esc` returns to Activity with the prompt still open: the close and the return collapsed into one step. Read the `Esc` rows in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/`: the overlay's close row must resolve before the shell's drill row.
7. The return lands on Inbox or on another row: the drill origin was dropped or never set. A tab key pressed between the two `Esc` presses drops the way back; redo the drill without touching a tab key in between.
8. The crumb `from Activity` never draws: the tab bar's form dropped it for room. Widen the terminal past 100 columns and compare the drawn bar with the crumb rule in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs`.
9. `Esc back` is missing from the status bar: the terminal is narrower than named, so a whole label was dropped. Resize to 100 columns by 30 rows and read the status bar again.
10. `Ctrl+L` leaves the frame broken until the next key: the repaint cleared the buffer but the next draw never came. Read the redraw effect in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` and compare the drawn frame with the reducer's effect.
11. The draft is empty after `Alt+2`: a tab switch cleared the composer. Read the tab action in `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/shell.rs` and confirm nothing on that path clears `chat_view.draft`.
12. The final inbox read prints an answer: a key on the walk sent one. Read the prompt's choice keys in the key table and find the turn that answered, then rerun the block in a fresh world.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/tabs-and-navigation.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/` | The tab, cycle, drill, refresh, redraw and leave rows, the line each label lands on, the status bar or the help panel, and the conditions each one holds under |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/ids.rs` | The tab order and its wrap |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs` | The drill origin and the return to the same row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/shell.rs` | The draft that survives a tab switch |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | The four labels, the `(N)` count, the `from <tab>` crumb and the `read <age>` at the strip's right end |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` | The status bar's labels, in their order, kept by priority and drawn whole |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The hints `Enter to type` and `Message <bot>` and the drawn draft rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs` | `inbox_key`, the `Alt+2` key the detail and chat lines name when they point at the inbox, read from the key table |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | The status bar's right end: the exit hint, a toast, a failure line, the strip's flag and a finished run |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs` | The prompt's title, facts line and numbered choices the drill opens |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/activity.rs` | The `Activity · 1 needs you` title on the pane's rule and the `Needs you` group the parked row draws under |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/inbox.rs` | The `Inbox · 1 needs you` title, the `Waiting for you` group and the two-line item row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | The `tx_24` and `io_25` cases that drive the same drill, crumb, status bar labels and return |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` | The KEYS table rows for the tab keys, the cycle pair and the drill |

The four tabs with the `[` `]` fallback pair are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/spec.md:205]. The drill return with the origin crumb is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:174]. The wrap at either end is [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md:32].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-064
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/tabs-and-navigation.md`
