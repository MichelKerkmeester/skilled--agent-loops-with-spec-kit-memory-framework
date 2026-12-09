---
title: "BOT-094 -- The desktop-grade look reads in a real terminal window at the desktop size and both phone grids"
description: "This scenario proves that the desktop-grade look holds in a real terminal window: at 140 columns by 40 rows the active tab's chip and the selection band the shown bot stands on and the one the selected row stands on each read as distinct from the page while the tab strip, the status bar, the composer and the chat turns stand on the page, that a 24-bit background fill draws as a grey block, that the four tabs switched ten times and a chat scroll draw no torn frame and no `?2026` text, that 46x36 still docks the detail and 92x12 still draws the bare composer, and that the same three frames are read headless in a private tmux server with the chat pane's caption `pb-chat · hello · 2 messages` at 140x40 and 46x36 and the composer row `Message pb-chat` at 92x12."
version: 1.0.7.0
---

# BOT-094 -- The desktop-grade look reads in a real terminal window at the desktop size and both phone grids

This document is the execution contract for `BOT-094`. It names the fills the operator grades by eye, the two protocol checks that sit under them and the three frames the block reads without a window, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world holding one chat bot, sends `hello` once so the transcript holds two turns, and opens the screen in a real macOS Terminal window sized to 140 columns by 40 rows. On Chat the composer stands on the page inside its rounded frame, and on Activity the sidebar's shown bot and the list's selected row stand each on the selection band while the detail column stands on the page beside the list, its title on its own top rule. The operator grades those fills against the page on that display, which is the one thing a computed contrast cannot settle.

Two protocol checks sit under the same window. A 24-bit background colour is printed straight to the shell, so the operator sees whether this terminal draws a true colour fill or remaps it, and the terminal's own name is printed beside it. Then the four tabs are switched ten times in a fast rhythm while the transcript scrolls, because the crate draws every frame inside a synchronized output bracket: a terminal that honours the bracket shows each frame whole, and one that does not shows the paint.

The operator then resizes the window to 46 columns by 36 rows and to 92 columns by 12 rows, where the dock and the bare composer have to draw as the phone sizes scenario names them, and writes one line naming the display, the terminal, true colour and mode 2026. The block's third step reads the same three frames with no window at all, in a private tmux server, and greps the pane's caption at 140x40 and 46x36 and the composer row at 92x12, so a runner without a display records the frames and leaves the window turns as an operator step.

### Why This Matters

The build can compute a contrast ratio and it can emulate a screen, and it cannot do the one thing this check asks: look at the frame on the operator's own display, in the window the operator actually uses. Every published frame was drawn under an emulated terminal, so the fills in them are the computed values rather than the observed ones, and whether a 1.10 step between the page and a raised surface reads belongs to an eye in front of the glass. The same holds for the terminal's own protocols. True colour and synchronized output mode 2026 are the terminal's choices and not the crate's, and the crate draws every frame inside that bracket on the assumption that the terminal honours it.

The waiver that left this check to the operator is why this is a scenario and not a test. Two things follow from it. The gradable part has to grade without a window, so a runner with no display can still record the three frames and say what it read. And the window part has to name what the operator looks for, because a check that asks whether the frame looks right returns a measurement no next run can compare: a fill that reads, a fill that is missing, a band nobody can see, a torn frame and a stray escape are each either there or not.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the desktop-grade look holds in a real terminal window: the fills the screen carries read on the operator's display at 140x40, a true colour fill draws, the frame redraws whole under synchronized output mode 2026, the dock and the bare composer still draw at the two phone sizes, and the same three frames can be read by a run with no window.
- Real user request: `Show me the look in my own terminal window, so I can see the raised panels and the colours for myself, and prove the phone sizes still draw right without opening a window at all.`
- Prompt: `Show me the look in my own terminal window, so I can see the raised panels and the colours for myself, and prove the phone sizes still draw right without opening a window at all.`
- Expected execution process: build the release binary, make the throwaway world with one chat bot, send `hello` once, open the screen in a real Terminal window at 140x40 and grade those fills against the published frames, print the 24-bit probe and the terminal's two variables, switch the four tabs ten times and scroll the chat, resize to 46x36 and then to 92x12 to read the dock and the bare composer, write the one line record, and read the same three frames from a private tmux server with the block's step 3.
- Expected signals: `140` and `40` from `tput`. The composer's frame standing on the page, its top edge opening `╭─ pb-chat ─` and its row reading `❯   Message pb-chat`. The selection band the sidebar's shown bot stands on and the one the list's selected row stands on, with the detail column beside the list standing on the page. A grey block from the 24-bit probe with `TERM_PROGRAM` and `COLORTERM` printed beside it. Ten tab switches and a chat scroll with no torn frame and no `?2026`. The dock under its rule at 46x36 and the bare composer row at 92x12. Three headless greps that each print a count of 1 or more with `exit=0`, for the pane's caption at 140x40 and at 46x36 and for the composer row at 92x12. The operator's one line naming the display, the terminal and its version, `TERM_PROGRAM`, true colour, mode 2026 and the date.
- Desired user-visible outcome: the operator sees the desktop look on their own display rather than in a mockup, and the same three frames are recorded by a run that never opens a window.
- Pass/fail: PASS if the three headless greps each print a count of 1 or more with `exit=0` and the operator's line records true colour and mode 2026 as fine. FAIL if a headless grep finds nothing or exits non-zero, if the window does not take its size, if a fill cannot be told from the page, if a fill is dropped or remapped, if a frame tears or prints `?2026`, or if a phone size draws another size's frame.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me the look in my own terminal window, so I can see the raised panels and the colours for myself, and prove the phone sizes still draw right without opening a window at all.`

> **A real terminal only for the window turns.** Run the window turns from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. The send of step 1 is a CLI send, so the guard covers it. The block's step 3 needs no window and no ancestry, so it runs anywhere a terminal and `tmux` are.

> **Executor stand-in.** `EXECUTOR=stub` is the default: `pb-chat` declares `runtime: {kind: cli-codex}` and the shipped stub executor folder goes first on `PATH`, so the send never calls a model and answers `stub done` inside one frame. `EXECUTOR=pi` is the live form: the bot declares `runtime: {kind: cli-pi, model: glm-5.3-flash}`, `HOME` and `PATH` are left exactly as the operator has them so the child authenticates from the operator's own Pi config directory, and one short model call is made per send. Any other value prints `unknown EXECUTOR` and stops before the world is made.

> **The three preconditions for the live form.** Run these in the shell that will run the block, and record each: `command -v pi` prints a path, `pi auth check --provider llmgateway` prints `ready`, and `pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'` prints `1`, so that provider's catalog carries the model the bot names. The block prints all three inside its live branch. Judge the live send by its output text and never by an exit code alone, because a send that prints `No API key found for the selected model` never reached a model.

> **Two parts, one block.** Steps 1 and 3 make the world and read the three frames headless, and step 2 opens the screen for turns 1 to 5, which are the operator's alone. A run without a window records the five turns as `SKIP` with the blocker `operator window only` and reports the headless part as its own result.

> **The sizes are exact.** Turn 1 sizes the window to 140 columns by 40 rows, the size the published desktop frames are drawn at. Turn 4 resizes to 46 by 36 and then to 92 by 12. A window one column or one row away draws the neighbouring frame, because each breakpoint sits on a constant, so read `tput cols` and `tput lines` and not the window's own idea of its size.

### Commands

Run from the repository root in a POSIX shell. One block, three steps: the block builds the binary once, makes the world and sends the line, opens the screen for the operator's turns, then reads the three frames in a private tmux server. The second block removes the world. The headless step waits for the pane's caption to name the conversation rather than sleeping a fixed beat, because that title comes from the conversation list read the pane makes on its own, so a slow read costs a wait and never a false fail.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot. EXECUTOR picks the bot's
# runtime: `stub` answers from the shipped stand-in and `pi` calls a real model.
EXECUTOR="${EXECUTOR:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
NODE_DIR="$(dirname "$NODE")"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
# The executor decides the bot's runtime and the environment every CLI call runs in. The stub
# folder goes first on PATH, so cli-codex resolves to the shipped stand-in. The live form sets no
# HOME and no PATH at all, so the child authenticates from the operator's own Pi config directory.
case "$EXECUTOR" in
  stub)
    RUNTIME='runtime: {kind: cli-codex}'
    WORLD_ENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$NODE_DIR:/usr/bin:/bin"
    ;;
  pi)
    RUNTIME='runtime: {kind: cli-pi, model: glm-5.3-flash}'
    WORLD_ENV="SKILLED_BOTS_STATE_ROOT=$W/state"
    command -v pi; echo "exit=$?"
    pi auth check --provider llmgateway; echo "exit=$?"
    pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "exit=$?"
    ;;
  *)
    printf 'unknown EXECUTOR: %s (stub or pi)\n' "$EXECUTOR"
    exit 2
    ;;
esac
mkdir -p "$W/checkout/bots/pb-chat" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\n%s\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 180}\n---\nAnswer the chat.\n' "$RUNTIME" > "$W/checkout/bots/pb-chat/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
# The words are split on purpose: WORLD_ENV holds key=value words and no world path carries a space.
penv() { set -- $WORLD_ENV "$@"; env "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# Send one line, so the transcript holds two turns before any screen opens.
pbots chat pb-chat --message hello; echo "exit=$?"
# 2. Open the screen in a real window. Do turns 1 to 5 in it, then press Ctrl+D twice to leave.
pui
# 3. The same three frames with no window, in a private tmux server on no user config.
plook() { tmux -L pb-look -f /dev/null "$@"; }
LOOK_CMD="env $WORLD_ENV TERM=xterm-256color '$UI' --repo '$W/checkout' --skilled-tree '$REPO_ROOT'"
# The caption names the conversation only once the list read the pane makes on its own has landed, so
# each title grep waits for it, up to twenty seconds, and prints the count and grep's own exit.
plook_title() {
  COUNT=0; CODE=1
  for _ in $(seq 1 40); do
    COUNT=$(plook capture-pane -p -t look | grep -c 'pb-chat · hello · 2 messages'); CODE=$?
    [ "$CODE" -eq 0 ] && break
    sleep 0.5
  done
  printf '%s\nexit=%s\n' "$COUNT" "$CODE"
}
plook new-session -d -s look -x 140 -y 40 "$LOOK_CMD"; echo "exit=$?"
plook_title
plook resize-window -t look -x 46 -y 36; sleep 2
plook_title
plook resize-window -t look -x 92 -y 12; sleep 2
plook capture-pane -p -t look | grep -c 'Message pb-chat'; echo "exit=$?"
plook send-keys -t look C-d; sleep 1; plook send-keys -t look C-d; sleep 2
plook kill-server 2>/dev/null; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui plook plook_title
```

### Turn 1 -- 140 columns by 40 rows draw the raised surfaces

- Action: open a new Terminal window, size it to 140 columns by 40 rows, run `tput cols` and `tput lines` in it, then run `pui`.
- Expected: `140` and then `40`. A window one column or one row away draws the neighbouring frame, so the size is read from the shell and not from the window.
- Expected: the screen opens on the Chat tab with the caption `pb-chat · hello · 2 messages` on the chat pane's first row, and no rule draws around the chat pane: the bot, then the conversation's own title `hello` taken from its first human line, then the count of the two turns. The two turns sit at the bottom of the transcript just above the composer, because the screen puts a short transcript's empty rows above its first turn at every size: the blank text rows stand under the caption, then `▎ hello`, the operator's line behind the accent bar, with its muted facts line under it, then the bot's reply, which reads `● stub done` under `EXECUTOR=stub` and is a non-empty model reply after the `●` under `EXECUTOR=pi`, with its own facts line under it as the newest row above the composer. The composer stands on the page inside one rounded frame: its top edge opens `╭─ pb-chat ─`, the row inside reads `❯   Message pb-chat` and nothing fills the row behind it. The status line under the frame names the checkout's branch, `2 messages` and, at 140 columns, the keys the input takes.
- Action: press `Alt+1`.
- Expected: the bot the panes show stands on the selection band in the sidebar, its tile filled and reading `P  pb-chat`, with no state mark after the name because a bot at rest carries none, and its second line under it reads `Run ended` and the age of that run; a tier that holds no band behind the tile, such as the 16-colour one or mono, reads the same row as `[P] pb-chat`. The list's selected row stands on the selection band too, with the `❯` mark at its left. The detail column stands beside the list on the page rather than as a sheet, and its own top rule names the bot alone, `pb-chat`, because nothing of that bot waits on an answer and no run of it is at work, while the state the row carries stands on the first text rows under the rule as the facts `done · <age> · <time>` and then `by <account>`. Because 140 columns is over the 132 the sidebar starts at and over the 100 the detail column needs, all three panes are on screen at once.
- Expected: judge every fill against the page on this display, beside the published desktop frame D13 and the published chat frame D04. Those frames were drawn under an emulated terminal and their fills are the computed values, so this turn is the only place the observed fill is graded. The fills here are the active tab's solid chip and the selection band the shown bot stands on and the one the list's selected row stands on. The composer, both chat turns and the detail column carry no fill and stand on the page. Record for each whether it reads as distinct from the page or disappears into it.

### Turn 2 -- a 24-bit fill draws, and the terminal names itself

- Action: press `Ctrl+D` twice to leave the screen, then run these two lines in the same window.
- Action: `printf '\033[48;2;38;38;38m  raised  \033[0m\n'` and `echo "TERM_PROGRAM=$TERM_PROGRAM COLORTERM=$COLORTERM"`.
- Expected: the first line prints `  raised  ` on a plain grey block, the same 24-bit value `#262626` the published desktop frames draw their raised surface with, so the probe and the frame ask one value of one display. A grey block is the pass. A coloured block means the terminal mapped the 24-bit colour onto its own palette, and no block at all means the fill was dropped.
- Expected: the second line prints the terminal's identity, for example `TERM_PROGRAM=Apple_Terminal COLORTERM=` on macOS Terminal. An empty `COLORTERM` settles nothing about whether the terminal draws 24-bit colour, which is why the probe is the check and the variables are only the record: they are what a `TERM_PROGRAM` exclusion would key on.
- Action: run `pui` again and wait for `pb-chat · hello · 2 messages` before the next turn.

### Turn 3 -- ten tab switches and a scroll draw no torn frame

- Action: press `Alt+1`, `Alt+2`, `Alt+3` and `Alt+4` ten times in a fast rhythm, then go to Chat and scroll the transcript with the wheel or with `↑↓` through both turns.
- Expected: every tab key lands on its tab and every frame arrives whole: no torn row, no half painted band, no flicker between the old frame and the new one.
- Expected: no `?2026` text appears anywhere in the frame. The crate opens a synchronized output bracket before each frame and closes it after, so a terminal that honours the mode draws nothing of it and shows the frame whole, while a terminal that mishandles the mode shows the paint or the tail of the escape as text.
- Expected: record what you saw as fine, or as torn, flickering or showing `?2026`, and name the tab it happened on.

### Turn 4 -- the two phone sizes still draw in a real window

- Action: resize the window to 46 columns by 36 rows, press `Alt+1`, read the bottom of the pane, then press `Alt+4` and read the composer.
- Expected: at 46x36 the pane's last six rows are the dock under one rule: the selected row's four detail lines and the blank row that keeps the status bar off the last of them, so the selected row's facts stay inside the bottom of the frame. The Chat pane keeps the caption `pb-chat · hello · 2 messages` on its first row above a framed composer whose row reads `❯   Message pb-chat`, and its two turns stand at the foot of the transcript directly above the frame's top edge, because the screen seats a short transcript's newest turn on the composer at every size.
- Action: resize the window to 92 columns by 12 rows and stay on the Chat tab.
- Expected: at 92x12 the pane holds eight text rows, its caption `pb-chat · hello · 2 messages` still stands on the pane's first row, and the composer is one bare row with no frame around it, reading `❯   Message pb-chat`, with the bot's reply still in view above it (`● stub done` under stub, the model's reply under pi) and no dock anywhere.
- Expected: both frames are the frames the phone sizes scenario names for those sizes. This turn is the same constants read in a window of the operator's own terminal rather than under an emulator, so a frame that differs here is a finding about this terminal and one more place the constants have to hold.

### Turn 5 -- the one line the run is read back from

- Action: leave the screen with `Ctrl+D` twice and write one line in the shell it gives back.
- Expected: the line carries, in this order: the display, the terminal and the version its own About box prints, `TERM_PROGRAM`, true colour yes or no, mode 2026 fine or not, and the date. One line, so the next run can be compared against it without reading the frame again.
- Expected: the line is the evidence the waiver saved for the operator, so it names what was seen on a display rather than what a capture computed.

### Expected

- The block prints `exit=0` for the build, for the enable, for the send and for the session step 3 opens. The send's reply is `pb-chat › stub done` under `EXECUTOR=stub` and a non-empty model reply under `EXECUTOR=pi`, judged by its text and not by the exit alone.
- Step 3 then prints three counts, each followed by `exit=0`: the caption `pb-chat · hello · 2 messages` on the chat pane's first row at 140x40, the same title after the resize to 46x36 and the composer row `Message pb-chat` after the resize to 92x12. Each title count is read after a wait of up to twenty seconds, so it grades the caption and never how fast the conversation list read landed. A count of `0` with `exit=1` is the one shape a fail takes there, and after the twenty seconds it means the caption never named the conversation at all.
- The kill line prints `exit=1` when the screen had already quit and its server ended with it, and `exit=0` when the server was still up and the kill ended it. The screen quits on the second `Ctrl+D`, so `1` is the expected end of step 3.
- In the window at 140x40 every fill reads as distinct from the page: the active tab's chip and the selection band the shown bot stands on and the one the selected row stands on, while the tab strip, the status bar, the composer, the chat turns and the detail column stand on the page.
- The 24-bit probe draws a grey block and the terminal's two variables print beside it.
- Ten tab switches and a chat scroll draw no torn frame, no flicker and no `?2026`.
- At 46x36 the dock draws under its rule with the selected row's four lines and the Chat composer stays framed under the pane's caption. At 92x12 the composer is one bare row reading `❯   Message pb-chat`, with the caption still on the pane's first row and no dock anywhere.
- The operator's one line names the display, the terminal and its version, `TERM_PROGRAM`, true colour, mode 2026 and the date.

### Evidence

Copy the three panes step 3 captured, each under the count and the `exit=` its grep printed, so the frame and the grade sit together. Copy the operator's one line, the probe's block in words beside it and the two variables it printed, because a text copy keeps the cells and drops the fills, so the fills are recorded as an eye saw them and a screenshot of the window is the only copy that keeps them. Keep the build's `exit=0`, the enable's `exit=0`, the send's `exit=0` and its reply (`stub done` or the model's text, by executor), and the kill line's exit with the sentence above it that says which of the two ends it records.

### Pass / Fail

- **Pass**: the three headless greps each print a count of 1 or more with `exit=0` (the pane's caption at 140x40 and at 46x36, the composer row at 92x12), and the operator's line records true colour and mode 2026 as fine.
- **Fail**: a headless grep finds nothing or exits non-zero, the window does not take its size, a fill cannot be told from the page, a fill is dropped or remapped to the terminal's palette, a frame tears or flickers or prints `?2026`, or a phone size draws another size's frame.
- **Skip**: a run without a window, such as an agent runner, records the five operator turns as `SKIP` with the blocker `operator window only` and the headless part as its own result. The scenario skips whole only when there is no interactive terminal, when `tmux` is missing, when `cargo` is missing or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Confirm it sits at `.skilled/skills/system-skilled-bots/runtime/bots-tui` before the first turn.
2. `exit=134` with a dyld line naming a library the `node` binary wants: the `node` that `command -v node` found cannot start, so the enable and the send die before the CLI answers. Point the shell at a working `node` and run the block again, because every line the world reads goes through it.
3. `tput` prints another size than 140 by 40: the window did not take the size. macOS Terminal sets columns and rows in its own window inspector, and a font or zoom change moves them, so set the size again and read `tput` before `pui`.
4. `unknown EXECUTOR` and `exit=2`: the value is neither `stub` nor `pi`, and the block stops before the world is made. Rerun it with `EXECUTOR=stub` or `EXECUTOR=pi` ahead of the block, because the value is read once at the start. Remove the empty world with `rm -rf "$W"` if `W` still holds one.
5. The screen opens on the no-bot welcome: the first status read failed. Run `pbots status --json` and read its exit before resizing anything.
6. The transcript holds one turn and no reply: the stub executor did not run. Confirm the fixture folder is first on `PATH` as the world block sets it, and that `EXECUTOR` is `stub`.
7. The live send exits with `No API key found for the selected model`: the child reached `pi` with no credential for `llmgateway`. Judge the send by its output text rather than its exit code, then run `pi auth check --provider llmgateway` and log in again before the next send.
8. A fill cannot be told from the page: read turn 2's probe first, because a remapped or dropped fill is a terminal fact and not a frame fact. If the probe draws its block, run the screen once with `pui --theme dark` to pin the polarity against a light host theme, and record what changed.
9. A stray `?2026h` or `?2026l` shows, or a frame tears on a tab switch: the terminal does not honour synchronized output mode 2026. Read the `TERM_PROGRAM` turn 2 printed and add that terminal to an exclusion in the crate's terminal guard at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs`, so the bracket is written only where the terminal honours it. That is the mitigation the waiver names, and it is a code change with its own review rather than a repair inside this run.
10. The dock draws at 92x12, or the composer keeps its frame there: the window is on another size or the pane is on another tab. Read `tput cols` and `tput lines` again and read the phone sizes scenario's two frames.
11. A headless grep prints `0`: the pane never drew its caption or the composer row. Run step 3 again with the kill line taken out, read the pane by hand with `tmux -L pb-look capture-pane -p -t look`, and look at the right end of the tab strip: a `status failed` or `stale <age>` flag there means the world's CLI never answered, which points at `node` on the path the block pins. A caption that reads `pb-chat · 2 messages` with the turns drawn is the caption before its conversation list read lands, or after that read failed, and the pane asks for the list once per new message: read `pbots chat pb-chat --list --json` and its exit, because the title comes from that read and never from the transcript.
12. `duplicate session: look`: a private server from an earlier run is still up. Run `tmux -L pb-look kill-server` and run step 3 again.
13. The kill line prints `exit=0` after two `Ctrl+D` presses: the screen was still up, so the two presses did not land inside the two second window or the second one never arrived. Send them again with a pause between, and read the frame before killing the server, because a screen that never left also never wrote its last frame.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/phone-grid.md` | The two phone sizes, the dock and the bare composer this scenario reads in a real window |
| `conversations/live-bot-first-conversation.md` | The live `cli-pi` bot, its budget line and its three preconditions |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs` | `MIN_COLS` 24 at 12, `MIN_ROWS` 8 at 15, `CHROME_ROWS` 2 at 19, `SIDEBAR_FROM` 132 at 27, `DETAIL_FROM` 98 at 49, `DOCK_FROM_ROWS` 28 at 63, `DOCK_ROWS` 6 at 67, `DOCK_LINES` 4 at 71 and `COMPOSER_FRAMED_ROWS` 9 at 95, the constants the three headless sizes sit on |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs` | The synchronized output mode at 88, `write_sync_bracket` at 151, crossterm's `BeginSynchronizedUpdate` at 161, the bracket's begin and end at 435 and 441, and the test that pins `\x1b[?2026h` at 996 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | The pane frame's title, list and detail rows, the open pane's caption at 321, the dock's rule at 397 and the composer's frame edges and the status line under them at 430 to 451 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/body.rs` | The Chat tab drawn open on the page through `paint_open` at 61 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The composer's rounded frame, `frame_edge` at 188 |
| `terminal-screen/phone-grid.md` | The sizes, the dock rows, the bare composer row and the status bar this scenario re-reads in a window |
| `conversations/live-bot-first-conversation.md` | The live bot file, its budget line, its preconditions and the reason `HOME` is left alone |

The real-window check and the waiver that saved it for the operator are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/decision-record.md:633] and [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/decision-record.md:662]. The operator's confirmation under Q136 is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:172] and [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:2385]. What only a real window shows, the 1.10 step and the untested true colour and mode 2026, is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/visual-spec.md:290]. The raised, chrome and selection steps every fill is derived at are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/visual-spec.md:100]. The 140x40 desktop window the published frames are drawn at is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/visual-spec.md:312].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-094
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/real-window-look.md`
