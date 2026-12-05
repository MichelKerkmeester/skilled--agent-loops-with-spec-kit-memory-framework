---
title: "BOT-070 -- The status row, the bell and the terminal title"
description: "This scenario proves that the terminal title reads `bots` on launch and `! 1 waiting - bots` once one item waits on an answer, that a chat send that finishes draws `✓ pb-chat done` on the status row for about five seconds, that a double-click copy draws `Copied 4 characters with pbcopy` for about three, that a first `Ctrl+C` draws `Second Ctrl+C quits` for about two, that a parked ask raises `● 1 needs you · Alt+2 → inbox` at the row's right side with `2 Inbox (1)` in the tab bar and one `bots: pb-ask asks: Ship the release notes now or wait for review?` notification under `--bell`, and that exit puts the old title back."
version: 1.0.3.0
---

# BOT-070 -- The status row, the bell and the terminal title

This document is the execution contract for `BOT-070`. It names the transient lines the status row holds, the `--bell` notification and the terminal title, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world with a chat bot and an asking bot, and opens the screen with `--bell` at 80 columns by 24 rows. The launch frame names `bots` in the terminal title. The operator sends `hello` to `pb-chat`, waits for the reply `stub done`, and watches the status row name the finished send as `✓ pb-chat done` for about five seconds before it falls back to the age of the last read. The operator then double-clicks a word of the reply, and the copy's toast leads the row for about three seconds. In a second shell the operator sends one message to `pb-ask`, whose stub executor parks the run as a question, and the send exits 5. Within one poll the status row's right side raises `● 1 needs you · Alt+2 → inbox`, the tab bar counts the item as `2 Inbox (1)`, the title becomes `! 1 waiting - bots`, and `--bell` posts one notification named `bots: pb-ask asks: Ship the release notes now or wait for review?` on a terminal that shows OSC 9, or rings the plain bell on one that does not. The operator presses `Ctrl+C` once and reads `Second Ctrl+C quits` for about two seconds, then leaves with `Ctrl+D` twice and finds the old title back. The block ends by reading the conversation and the inbox the two sends left.

### Why This Matters

The status row is the one line every tab shares, so a signal that never draws there is a signal the operator misses however wide the screen is. The five-second finish line is the difference between knowing a send landed and staring at a transcript wondering whether the working line will ever resolve. The needs-you notice matters because an item that waits in silence is an item that expires unread, and the title and the bell matter because the operator is usually looking at another window when a bot asks, which is exactly who the title count and the notification are for. The exit hint matters because a key that quits on a second press has to say so before the first press does damage, and the restored title matters because a screen that leaves its own name behind mislabels every shell that follows.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the status row draws the finished-send line, the copy toast and the exit hint, each for its own window, that a parked ask raises the needs-you notice, the Inbox count, the waiting title and one `--bell` notification, and that exit restores the title the screen pushed out.
- Real user request: `Show me a run finishing, a copy landing and an item waiting for me, ring when something needs me, and leave my terminal title alone on the way out.`
- Prompt: `Show me a run finishing, a copy landing and an item waiting for me, ring when something needs me, and leave my terminal title alone on the way out.`
- Expected execution process: build the binary, open the screen once with `--bell`, send `hello`, double-click a word of the reply, send the ask from a second shell, press `Ctrl+C` once, leave with `Ctrl+D` twice, then read the conversation and the inbox.
- Expected signals: the title reads `bots` on the launch frame; the status row reads `✓ pb-chat done` for about five seconds after the reply lands, then falls back to the read age; the toast reads `Copied 4 characters with pbcopy` for about three seconds; the ask prints `bots: answer it with: bots answer <item id> <text>` and exits 5; within one poll the notice `● 1 needs you · Alt+2 → inbox` stands at the status row's right side, the tab bar reads `2 Inbox (1)`, the title reads `! 1 waiting - bots` and one notification named `bots: pb-ask asks: Ship the release notes now or wait for review?` posts on iTerm2, WezTerm or Ghostty, or the plain bell rings elsewhere; `Ctrl+C` once reads `Second Ctrl+C quits` for about two seconds; the second `Ctrl+D`, pressed while the hint stands, closes the screen and the old title comes back; the transcript holds the two turns and the inbox holds one open item.
- Desired user-visible outcome: the operator sees what changed named on one row for exactly as long as it is news, hears it outside the terminal when it needs them, and gets the terminal's own title back on leaving.
- Pass/fail: PASS if the title, the finished line, the toast, the notice, the tab count, the waiting title, the notification and the exit hint each draw the words named in their turn and hold them for the window named, the ask exits 5, and the old title is back after exit. FAIL if a line is missing or outlasts its window, the notice reads the plural form for one item, the bell rings again on a second read at the same count, the ask exits other than 5, or the screen's title is still on the terminal after it leaves.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me a run finishing, a copy landing and an item waiting for me, ring when something needs me, and leave my terminal title alone on the way out.`

> **No live state.** The world holds its own bots under a throwaway folder, and `pbots` and `pui` both read that folder's state root, so nothing here touches the operator's own bots.

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. Turn 4 sends a line, so it needs a plain shell.

> **The size matters.** Resize the terminal to 80 columns by 24 rows before the first turn. The bots sidebar draws from 132 columns and the status row keeps no needs-you notice beside it, so the notice turn misses on a width the sidebar draws.

> **The bell depends on the terminal.** Under `--bell` a new waiting item posts one OSC 9 notification on iTerm2, WezTerm and Ghostty and rings the plain bell on any other terminal. Both are the documented behaviour, so Turn 4 passes either way and names which one the operator's terminal took.

### Commands

Run from the repository root in a POSIX shell. One block, six turns: the block builds the binary and the world once, opens the screen, and reads the conversation and the inbox once the screen has exited. The second block removes the world.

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
printf -- '---\nid: pb-ask\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nPrepare the release notes.\nSTUB:decide=Ship the release notes now or wait for review?\nSTUB:option=ship now\nSTUB:option=wait for review\n' > "$W/checkout/bots/pb-ask/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. Turn 1: open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui --bell
# 3. Turn 4: while the screen is open, paste these two lines into a second shell, with W set to
#    the world path step 1 printed. The screen needs one poll, up to ten seconds, to show what
#    the ask parks.
#    REPO_ROOT="<repository root>"; NODE="$(command -v node)"; W="<world path from step 1>"
#    pbots() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$REPO_ROOT/.skilled/bin/bots.cjs" "$@" --repo "$W/checkout"; }; pbots chat pb-ask --message "Ask a question."; echo "exit=$?"
# 4. Read what the scenario changed: the chat turn and the open item.
pbots chat pb-chat --transcript --json; echo "exit=$?"
pbots inbox; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the launch frame names the title `bots`

- Action: launch with `pui --bell` at 80 columns by 24 rows and look at the terminal title before and after the first read lands.
- Expected: the title reads `bots` from the first frame, written before the first read lands, and it stays `bots` while nothing waits on an answer.
- Expected: the screen opens on the Chat tab, and once the first status read has landed the composer's one row reads `❯   Message pb-chat`, so `pb-chat` is the bot the send of Turn 2 talks to.

### Turn 2 -- a finished send names the bot and done for five seconds

- Action: type `hello`, press `Enter`, and watch the status row from the moment the reply lands.
- Expected: the reply `stub done` lands under the sent line, and the status row reads `✓ pb-chat done`, drawn from the mark for a done run, the bot's name and the outcome word.
- Expected: the line stands for about five seconds, then gives way to the age of the last read, so the row reads `Activity read <age>` where the finish line was. A second look minutes later still finds the age, never the finish line.

### Turn 3 -- a copy's toast leads the row for three seconds

- Action: double-click the word `done` in the reply, so the double-click selects the word and the release copies it, then look at the status row at once.
- Expected: the toast takes the whole row and reads `Copied 4 characters with pbcopy`, where the count is the selected word's four characters and the tool is the one that took the copy. The words are `Copied <n> characters with <tool>`, so a copy another tool took names that tool in the tool's place.
- Expected: the toast stands for about three seconds, then the row goes back to the age of the last read. The composer, the transcript and the checkout are unchanged, so a copy is screen news alone.

### Turn 4 -- the ask raises the notice, the count, the title and one bell

- Action: keep the screen open on the Chat tab, and paste the two lines of step 3 into a second shell with `W` set to the world path step 1 printed. Read the second shell's output, then wait one poll, up to ten seconds, and look at the screen.
- Expected: the second shell's last stderr line reads `bots: answer it with: bots answer <item id> <text>`, naming the parked item's own id, and the block prints `exit=5`, the code for a run parked on a decision.
- Expected: the status row's right side reads `● 1 needs you · Alt+2 → inbox`, the singular verb drawn for one open item, with the key that reaches the inbox named after the separator. The row's left side keeps the age of the last read.
- Expected: the tab bar's inbox tab reads `2 Inbox (1)`, the count of open items in brackets after the label.
- Expected: the terminal title reads `! 1 waiting - bots`, the waiting count and the brand the title carries while anything waits.
- Expected: `--bell` posts exactly one notification, named `bots: pb-ask asks: Ship the release notes now or wait for review?`, on iTerm2, WezTerm or Ghostty, and rings nothing more on later polls at the same count. On any other terminal the plain bell rings once instead, and a screen piped or never notified gets the bell alone. A second poll at one open item rings nothing, because the bell answers an item no earlier notice named, not a count.

### Turn 5 -- Ctrl+C once draws the exit hint

- Action: with the composer empty, press `Ctrl+C` once and look at the status row.
- Expected: the status row reads `Second Ctrl+C quits` alone, the hint that names the second press before the first one does anything, and the screen stays open.
- Expected: the hint stands for about two seconds, then the row goes back to the age of the last read. A `Ctrl+C` pressed after the hint has gone arms it again rather than leaving.

### Turn 6 -- exit puts the old title back

- Action: press `Ctrl+D` twice, the second press inside the two seconds the hint stands, then look at the terminal title the shell hands back, and run the two reads of step 4 in the first shell.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` on the status row, and the second closes the screen with the shell prompt back.
- Expected: the title is the one the terminal held before the screen pushed `bots` on, because the guard saved the title on entry and pops it back on leaving, however the screen leaves.
- Expected: `pbots chat pb-chat --transcript --json` holds the sent `hello`, its `stub done` reply and `exit=0`, and `pbots inbox` lists one open item for `pb-ask` carrying the question `Ship the release notes now or wait for review?` with `exit=0`.

### Expected

- The title reads `bots` on the launch frame and `! 1 waiting - bots` once one item waits.
- `✓ pb-chat done` on the status row for about five seconds after the reply lands.
- `Copied 4 characters with pbcopy` on the status row for about three seconds after the release.
- The ask exits 5 with `bots: answer it with: bots answer <item id> <text>` on stderr.
- `● 1 needs you · Alt+2 → inbox` at the status row's right side, `2 Inbox (1)` in the tab bar and the title `! 1 waiting - bots`, all within one poll of the ask.
- One `bots: pb-ask asks: Ship the release notes now or wait for review?` notification under `--bell` on iTerm2, WezTerm or Ghostty, or one plain bell on any other terminal, and nothing on a second read at the same count.
- `Second Ctrl+C quits` alone on the row for about two seconds after the first press.
- The second `Ctrl+D` closes the screen, the old title is back, and the transcript and inbox reads hold the two turns and the open item.

### Evidence

Copy the launch frame with its title reading `bots`. Copy the status row with `✓ pb-chat done` and again after the five seconds with the age in its place. Copy the row with the toast and note the copied count against the word selected. Keep the second shell's full output with `exit=5`. Copy the frame that holds the notice at the row's right side, the tab bar with `2 Inbox (1)` and the title `! 1 waiting - bots`, and name the notification or bell the terminal took. Copy the row with `Second Ctrl+C quits`, the shell prompt after the two `Ctrl+D` presses with the restored title, and both closing reads with their exits.

### Pass / Fail

- **Pass**: every named line draws in its turn, holds its own window and then gives way, the ask exits 5, the bell answers the new item once and never again for it, and the old title is back after exit.
- **Fail**: a line is missing, draws the wrong words, or outlasts its window; the notice reads the plural form for one item; the bell rings again at the same count; the ask exits other than 5; or the screen's title survives its own exit.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the 020 terminal UX build spec before running any turn.
2. The finish line never draws: the send's run never reached a done read. Read the transcript read first; if the reply is there, read `finished_parts` in `status_line.rs` and the five-second window `FINISHED_MS` in `state/status.rs`.
3. The notice never draws: it hides on the Inbox tab, behind an open panel and beside the bots sidebar from 132 columns. Move back to the Chat tab at 80 columns and read the hide rules at the top of `banner.rs`.
4. The notice reads `2 need you`: two items are open, so the plural form is the correct draw. Answer or expire one item and read the singular branch for a count of one in `banner.rs`.
5. The title stays `bots` after the ask: the title is rewritten only when the open count changed, so the inbox read may not have landed yet. Wait one more poll, then read `retitle` in `app.rs`.
6. No bell and no notification: `--bell` was not on the launch line, or the count never rose through a read while the screen watched. Launch with `pui --bell` and send the ask while the screen is open, not before it.
7. The plain bell rings instead of a notification: the terminal is not on the OSC 9 allow-list, so the bell is the documented fallback. Read the `TERM_PROGRAM` allow-list in `notify_osc.rs` and the `--bell` row of the crate README.
8. The screen opens on `Too small · Ctrl+D exit`: the terminal is under 24 columns or 8 rows. Resize and relaunch.
9. The ask exits 4 with `bot-unknown`: the `pb-ask` bot was not written or not committed. Rerun step 1 and check the two `BOT.md` files before the commit line runs.
10. The second `Ctrl+D` leaves the screen open: the two presses were more than two seconds apart, so the hint had gone and the press armed it again. Press again inside the window.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/status-signals-and-bell.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | The row's priority: the exit hint, the toast, the failure, the flag, then the finished line or the working count beside the notice |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/banner.rs` | The needs-you notice, its singular verb for one item and the widths it drops the key and itself at |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs` | The five-second and three-second windows and the open count |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs` | The two-second window and the exit hint's words |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` | `title_text`, the title writes on launch and on a count change, and `ring_on_new`, the new-item rule the bell answers |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/notify_osc.rs` | The `TERM_PROGRAM` allow-list, the tmux wrap and the plain-bell fallback |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs` | The `Title` mode saved on entry and popped on exit |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | The `(N)` the inbox tab carries while items wait |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/clipboard.rs` | The copy toast's words and the tool list they name |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` | The title sentence, the `--bell` flag row and the status row's own section |
| `.skilled/bin/bots.cjs` | The chat send that drains a queued run and exits 5 on a parked decision |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts` | The exit code table with 5 for `awaiting-decision` |

The five-second finish line and the bell that answers a rise and writes one sequence per rise are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/spec.md:93] and [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/spec.md:91]. The status row's priority and the notice that stands at its right are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:128]. The title saved on entry, set to `bots` or `! <n> waiting - bots` and restored on exit is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/spec.md:120].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-070
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/status-signals-and-bell.md`
