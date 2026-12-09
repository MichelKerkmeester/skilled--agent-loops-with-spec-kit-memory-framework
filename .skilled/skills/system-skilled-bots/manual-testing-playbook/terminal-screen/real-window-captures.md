---
title: "BOT-095 -- The seven main screens captured by hand from a real terminal window"
description: "This scenario proves that the seven main screens of the terminal screen can be shot by hand from a 140 by 40 macOS Terminal window, that each of the seven frames holds the rows its published picture holds, and that the seven pictures land in the skill's capture set under the window- prefix the set's index gives a real-window shot."
version: 1.0.5.0
---

# BOT-095 -- The seven main screens captured by hand from a real terminal window

This document is the execution contract for `BOT-095`. It names the seven screens, the frame each one must hold and the window the operator takes them in, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world with two bots: a chat bot and an asking bot whose prompt carries the decision marker. The block parks one needs-you item with the asking bot and sends `hello` to the chat bot, so the screens it draws hold the rows the published pictures hold: one needs-you group on Activity, one open item on Inbox and a two message chat. The block then draws seven frames headless, each in a private tmux server at 140 columns by 40 rows, and greps each saved frame for the words that make it that screen. Six of the seven run against the world. The first-run frame runs against a second, empty checkout whose bots folder holds nothing, because that page is drawn only while the repository defines no bot.

The operator then takes the same seven screens by hand in a macOS Terminal window at the same size and shoots each window with `screencapture`. These are the pictures the build waived: an unattended run never opens or drives the operator's own terminal windows, so the only way they exist is an operator at the machine. The last turn copies the seven into the skill's capture set, and only if the operator wants them published.

Under the frames the block runs one binary against two worlds. `pui` draws the world's checkout with its own state root pinned inside the world, and `pui_empty` draws the empty checkout with a state root of its own, so the first-run page is never drawn beside a bot that exists.

### Why This Matters

The build's capture set holds 116 desktop frames and 16 phone frames drawn from a fixed payload, and none of them is a real window. A real window is the only place the set's own font, its own line height and its own colour rendering are on show, so a set without one cannot say what the screen looks like on the machine the operator actually uses. The seven window shots were waived for one reason: a run that opens a Terminal window drives the operator's session, and a run that sizes and shoots a window reaches into a desktop no agent should touch. A waiver is not a substitute for the picture. It moves the picture to the one actor allowed to take it.

Taking it by hand costs a second check, because a hand-taken picture can be of the wrong screen, the wrong size or a frame that never settled. So the block draws the same seven frames headless first and greps each for the words that make it that screen. The operator then holds the window picture against a frame whose rows are already known, and the picture stops being a matter of memory.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the seven main screens can be shot by hand at 140 by 40 from a real Terminal window, that each headless frame holds the rows its screen must draw, and that the seven window pictures land in the capture set under the `window-` prefix.
- Real user request: `Take the seven window shots the build skipped, by hand, and show me the seven screens they are pictures of.`
- Prompt: `Take the seven window shots the build skipped, by hand, and show me the seven screens they are pictures of.`
- Expected execution process: build the release binary, make the throwaway world with the chat bot and the asking bot, park one needs-you item and send `hello`, draw the seven frames headless in a private tmux server at 140 by 40 and grep each, then open a 140 by 40 Terminal window and shoot each of the seven by hand, count the seven pictures and hold each against its headless frame, then copy them into the skill's capture set if they are to be published.
- Expected signals: `exit=0` from the build with the world path printed. `run exit=5` with the line that says the run waits on a decision, and `chat exit=0`. A count of 1 or more and `exit=0` from each of the seven greps. `140` and `40` from the two `tput` lines. Seven files named `window-<nn>-<name>.png` under `$SHOTS`, and `7` from the count line. Each picture's rows equal to its text file's rows, and the same seven files in `terminal-screen/desktop/` after the copy.
- Desired user-visible outcome: the operator holds seven pictures of a real terminal window, one per main screen, each held against a frame whose rows are already known.
- Pass/fail: PASS when each of the seven headless greps prints 1 or more and the operator's seven window pictures exist and show the same rows as their text files. FAIL when a grep prints 0, a frame was still loading at capture, a picture is of another screen or another size or a frame that never settled, or a picture is missing. A run with no window records the operator turns SKIP with the blocker `operator window only` and the headless part as its own result.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Take the seven window shots the build skipped, by hand, and show me the seven screens they are pictures of.`

> **The operator's window only.** Turns 1 to 4 are the operator's, because a run never opens, sizes or drives a Terminal window. Step 3 needs no window, so an unattended run records it as its own result and marks the four turns SKIP with the blocker `operator window only`.

> **A real terminal for the block.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard fails a run or a chat send whose process ancestry names an executor. A run reports that with exit `3`, and a chat send reports it as a failed run with exit `1`.

> **Executor stand-in.** `EXECUTOR=stub`, the default, puts the shipped test executor first on `PATH`, so `runtime: {kind: cli-codex}` resolves to a stub that never calls a model: the asking bot parks on its decision line and the chat bot answers `stub done`. `EXECUTOR=pi` gives the chat bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` with the budget line the live chat scenario carries, leaves `HOME` exactly as it is so the child authenticates from the operator's own Pi config, and prints the three `pi` preconditions before the park. The asking bot stays on the stub either way, so the parked item is one frame whatever the chat bot's route is. Under `pi` the world's `PATH` also carries the `pi` binary's own folder, because a send inherits that `PATH` and would not find the command otherwise.

> **The size is exact.** Every headless frame and every window shot is 140 columns by 40 rows, which is the grid the published pictures were taken at. A window one column or one row away draws a neighbouring layout and is not the same picture.

> **Two shells.** Turn 2 runs the screen in the 140 by 40 window and the `screencapture` line in a second terminal, because the window is busy drawing the frame. The second shell sets `SHOTS` to the path step 3 prints, since it inherits nothing from the first.

> **Two macOS permissions.** `screencapture` needs Screen Recording permission for the terminal that runs it, and the `osascript` line that finds the window id needs Automation permission for Terminal. Both are one-time prompts, and a refused Apple event answers `-1743`.

### Commands

Run from the repository root in a POSIX shell. One block, three steps: the block builds the binary and the world once, parks the item and sends the line, then draws, saves and greps the seven frames and prints the run sheet the four turns use. The second block removes the world once the pictures are safe.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot and one asking bot, a second
#    empty world for the first-run page, and the shots folder both use.
EXECUTOR="${EXECUTOR:-stub}"
case "$EXECUTOR" in
  stub|pi) ;;
  *) printf 'unknown EXECUTOR: %s\n' "$EXECUTOR"; exit 2 ;;
esac
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-chat" "$W/checkout/bots/pb-ask" "$W/empty/bots" "$W/acct" "$W/state" "$W/empty-state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q && git -C "$W/empty" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/empty-state" "$W/skilled" > "$W/empty/bots/config.json"
# The chat bot answers from the stub under stub and from a real model under pi. The asking bot stays
# on the stub, and its prompt carries one decision line and no options, so the parked item's panel
# offers the approval row the overlay shot is named after.
PI_DIR=""
if [ "$EXECUTOR" = pi ]; then
  PENV_HOME=""; CAP_HOME="$HOME"; PI_DIR="$(dirname "$(command -v pi)"):"
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 180}\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
else
  PENV_HOME="HOME=$W/acct"; CAP_HOME="$W/acct"
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
fi
printf -- '---\nid: pb-ask\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAsk a question.\nSTUB:decide=Ship the release notes now or wait for review?\n' > "$W/checkout/bots/pb-ask/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
PATH_WORLD="$W/bin:$STUB_DIR:${PI_DIR}$(dirname "$NODE"):/usr/bin:/bin"
penv() { env $PENV_HOME SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$PATH_WORLD" "$@"; }
penv_empty() { env $PENV_HOME SKILLED_BOTS_STATE_ROOT="$W/empty-state" PATH="$PATH_WORLD" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pui_empty() { penv_empty TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/empty" --skilled-tree "$REPO_ROOT" "$@"; }
if [ "$EXECUTOR" = pi ]; then
  command -v pi; echo "exit=$?"
  pi auth check --provider llmgateway; echo "exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "exit=$?"
fi
# 2. Park one item with the asking bot, then send hello to the chat bot, so the screen opens on the
#    chat bot with the item waiting and the transcript already holding both turns.
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
pbots enable pb-ask >/dev/null 2>&1; echo "exit=$?"
pbots run pb-ask; echo "exit=$?"
pbots chat pb-chat --message "hello"; echo "exit=$?"
# 3. The seven screens headless: one private tmux server, one frame per screen, then its grep.
SHOTS="$W/shots" && mkdir -p "$SHOTS" && echo "shots: $SHOTS"
command -v tmux; echo "exit=$?"
cap_open() { # cap_open <repo> <state-root>: a fresh screen at 140 columns by 40 rows, drawn once.
  tmux -L pb-cap -f /dev/null new-session -d -s cap -x 140 -y 40 \
    "env HOME=$CAP_HOME SKILLED_BOTS_STATE_ROOT=$2 PATH=$PATH_WORLD TERM=xterm-256color $UI --repo $1 --skilled-tree $REPO_ROOT"
  tmux -L pb-cap set-option -t cap status off
  tmux -L pb-cap set-option -t cap default-terminal xterm-256color
  tmux -L pb-cap set-option -t cap window-size manual
  tmux -L pb-cap set-option -t cap remain-on-exit on
  tmux -L pb-cap resize-window -t cap -x 140 -y 40
  cap_wait "1 Activity"
}
cap_wait() { # cap_wait <text>: poll the pane until its text shows, so no frame is caught mid-read.
  n=0
  while [ "$n" -lt 75 ]; do
    tmux -L pb-cap capture-pane -p -t cap 2>/dev/null | grep -qF "$1" && return 0
    sleep 0.2
    n=$((n + 1))
  done
  return 1
}
cap_send() { tmux -L pb-cap send-keys -t cap "$@"; }
cap_spell() { # cap_spell <text>: one character per step, because a fast burst counts as a paste.
  rest="$1"
  while [ -n "$rest" ]; do
    tmux -L pb-cap send-keys -t cap -l "${rest%"${rest#?}"}"
    sleep 0.1
    rest="${rest#?}"
  done
}
cap_save() { tmux -L pb-cap capture-pane -p -t cap > "$SHOTS/$1.txt"; }
cap_close() { tmux -L pb-cap kill-server; }
cap_open "$W/checkout" "$W/state"
cap_send M-1; cap_wait "Needs you"; cap_save 05-activity-rows; cap_close
cap_open "$W/checkout" "$W/state"
cap_send M-2; cap_wait "Ship the release notes now or wait for review?"; cap_save 10-inbox-rows; cap_close
cap_open "$W/checkout" "$W/state"
cap_send M-3; cap_wait "No routine yet"; cap_save 15-routines-rows; cap_close
cap_open "$W/empty" "$W/empty-state"
cap_send M-1; cap_wait "No bot in this repository yet."; cap_save 16-first-run; cap_close
cap_open "$W/checkout" "$W/state"
cap_wait "pb-chat · 2 messages"; cap_save 27-chat-rows; cap_close
cap_open "$W/checkout" "$W/state"
cap_send M-2; cap_wait "Ship the release notes now or wait for review?"
cap_send Enter; cap_wait "Approve once"; cap_save 40-overlay-approval; cap_close
cap_open "$W/checkout" "$W/state"
cap_send M-2; cap_wait "Ship the release notes now or wait for review?"
cap_send Enter; cap_wait "Approve once"; cap_send t
cap_wait "typing · single-key shortcuts paused"; cap_spell "ship it"; cap_wait "ship it"
cap_save 42-overlay-typing; cap_close
# Each screen's expected text, its count and its exit. The Routines frame is checked on the pane's
# own empty title, No routine yet, because the tab word Routines is on every screen's tab bar.
grep -cF "Needs you" "$SHOTS/05-activity-rows.txt"; echo "exit=$?"
grep -cF "Ship the release notes now or wait for review?" "$SHOTS/10-inbox-rows.txt"; echo "exit=$?"
grep -cF "No routine yet" "$SHOTS/15-routines-rows.txt"; echo "exit=$?"
grep -cF "No bot in this repository yet." "$SHOTS/16-first-run.txt"; echo "exit=$?"
grep -cF "pb-chat · 2 messages" "$SHOTS/27-chat-rows.txt"; echo "exit=$?"
grep -cF "Approve once" "$SHOTS/40-overlay-approval.txt"; echo "exit=$?"
grep -cF "ship it" "$SHOTS/42-overlay-typing.txt"; echo "exit=$?"
# The run sheet the window turns follow: the file, the screen's own command and the keys it takes.
printf '%s\n' \
  '05-activity-rows     pui        Alt+1' \
  '10-inbox-rows        pui        Alt+2' \
  '15-routines-rows     pui        Alt+3' \
  '16-first-run         pui_empty  Alt+1' \
  '27-chat-rows         pui        no key, the screen opens on the chat' \
  '40-overlay-approval   pui        Alt+2, Enter' \
  '42-overlay-typing     pui        Alt+2, Enter, t then type ship it'
```

```bash
# Last. Remove the throwaway world, once the seven pictures you keep are copied out of it.
rm -rf "$W" && unset -f penv penv_empty pbots pui pui_empty
```

### Turn 1 -- a 140 by 40 window reports its own size

- Action: open a new macOS Terminal window, set its profile to 140 columns by 40 rows, and run `tput cols` and then `tput lines`.
- Expected: the two lines read `140` and `40`, so the window draws at the grid the published pictures were taken at.
- Expected: `echo "$TERM"` names a colour terminal such as `xterm-256color`, because a `dumb` terminal draws the mono frame and the picture would then not be the frame beside it.

### Turn 2 -- each of the seven screens is drawn in the window and shot

- Action: for each line of the run sheet step 3 prints, run the command it names (`pui` for the world or `pui_empty` for the empty checkout), press the keys it names, and then in the second terminal run `screencapture -l "$(osascript -e 'tell application "Terminal" to id of front window')" -o -x "$SHOTS/window-<nn>-<name>.png"`, with the file's own name in place of `<nn>-<name>`.
- Expected: the window draws the frame the headless text file of that name holds, row for row, because both run the same binary against the same world at the same size.
- Expected: the `screencapture` line prints nothing and writes one PNG of the window alone, with no drop shadow and no shutter sound, because `-o` drops the shadow and `-x` the sound.
- Expected: the picture needs no crop, because the window draws the frame and the shot is the window.
- Action: for the two overlay screens, press `Alt+2`, then `Enter`, then the further keys the sheet names, and shoot only once the panel stands.
- Expected: the approval panel draws under one rule at the bottom of the main pane, and the typing panel adds the typed line `> ship it` under its own rules.

### Turn 3 -- the seven pictures are counted and held against their frames

- Action: run `ls "$SHOTS"/window-*.png | wc -l`, then open each picture beside the text file of the same name.
- Expected: the count line prints `7`.
- Expected: each picture holds the same rows as its text file: the tab strip on the top row, the body under it, where each list pane stands inside a rounded rule with its title on the top rule, the bots column stands behind one thin rule and the chat pane stands open with its caption on its first row, and the status bar on the bottom row, with the same words in the same places. The status bar names the keys that act now, with `Enter answer` first on the Activity frame, `Enter open` on Inbox, `Enter send` on the chat frame and `↑↓ move` on the approval panel, and `Ctrl+D exit` last on all seven.
- Expected: a picture that holds `Loading …` or a frame that moved is the one failure this turn exists to catch, and its screen is taken again.

### Turn 4 -- the seven are copied into the capture set only if they are to be published

- Action: only if the operator wants them in the set, run `cp "$SHOTS"/window-*.png "$REPO_ROOT/.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/"`.
- Expected: the copy exits `0` and that folder lists the seven beside the emulated frames, each name keeping the `window-` prefix the set's index gives a real-window shot.
- Expected: nothing else in the set changes, and the operator decides whether the set's index is to name the seven, because the copy alone does not.

### Expected

- The build prints `exit=0`, then `world: ` and `shots: ` with the two paths, and `command -v tmux` prints a path with `exit=0`.
- The park prints one line that says the run waits on a decision with `exit=5`, and the send prints its reply with `exit=0`, which is `pb-chat › stub done` under stub and a model sentence under pi.
- The seven greps print a count of 1 or more each with `exit=0`, in the order the sheet lists the screens.
- `$SHOTS` holds the seven text files `05-activity-rows.txt`, `10-inbox-rows.txt`, `15-routines-rows.txt`, `16-first-run.txt`, `27-chat-rows.txt`, `40-overlay-approval.txt` and `42-overlay-typing.txt`.
- The Activity frame holds the heading `Needs you 1` and the row of the bot that parked, and the Inbox frame holds the question whole in its detail column.
- The first-run frame holds `Your AI teammate` and `No bot in this repository yet.`, with a done mark on both checks that passed and the scheduled mark on the bot that is missing.
- The Routines frame holds `No routine yet`, the pane's empty title, because the throwaway world defines no routine. A frame saved on any other tab prints `0` with `exit=1` there.
- The chat frame holds the pane's caption `pb-chat · 2 messages` on the pane's first row, over the two turns `▎ hello` and the bot's reply, which reads `● stub done` under stub and is a non-empty model reply under pi.
- The approval frame holds `Permission needed`, the question and `1. Approve once`, and the typing frame holds the same panel with `> ship it` under `typing · single-key shortcuts paused`.
- Turn 1 prints `140` and `40`, turn 3 prints `7`, and each picture holds the rows of its text file.
- The copy prints `exit=0` and the seven files stand in `terminal-screen/desktop/` with their `window-` prefix.

### Evidence

Copy the seven text files and the count and exit each grep printed. Copy the seven window pictures, and note for each one which text file it was held against and whether its rows matched. Record `tput cols` and `tput lines` from the window, the build's exit, the park's exit, the send's exit, the `world:` and `shots:` paths, and the run sheet step 3 printed.

### Pass / Fail

- **Pass**: each of the seven headless greps prints 1 or more, the window reports 140 by 40, the seven `window-` pictures exist and each holds the rows of its text file, and the copy lands them in the set when the operator publishes them.
- **Fail**: a grep prints 0, a frame was still loading at capture, a picture holds another screen or another size or a frame that never settled, a picture is missing, or a picture differs from the frame its grep proved.
- **Skip**: a run with no window (an agent runner) records step 3 as its own result and marks turns 1 to 4 SKIP with the blocker `operator window only`, because a runner never drives the operator's windows.
- **Skip**: only when `cargo` is missing, when the release binary fails to build, when `tmux` is not on `PATH`, or when the screen refuses to start, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the terminal UX build spec before running any turn.
2. `run exit=3`: the recursion guard refused the park, because the block ran inside an AI runtime session. Run it from a plain terminal and read the park's own line again.
3. The park's exit is not `5`: the decision line was not read. Read `$W/checkout/bots/pb-ask/BOT.md` and confirm the `STUB:decide=` line stands in the body.
4. A grep prints 0 and its text file holds `Loading …`: the frame was saved before its read landed. Run that one screen again and raise the text its `cap_wait` names.
5. The Activity frame holds no `Needs you` heading: the park wrote no run record. Read `pbots inbox --json` and the park's exit before the frame.
6. The chat frame counts one message or draws no turn: the send was refused or failed. Read the `exit=` of the send line, then `pbots chat pb-chat --transcript --json`.
7. `Alt+1` types a character instead of switching the tab: the terminal is not sending Option as Meta. Tick `Use Option as Meta key` in the profile the window runs, or press `]` to cycle to the next tab.
8. `screencapture` writes a one-colour picture: Screen Recording permission is missing for the terminal that runs it. Grant it in System Settings and take the shot again.
9. The `osascript` line answers `-1743` or an empty id: Automation permission for Terminal is refused. Grant it, then run the line again from the same shell.
10. `tput cols` or `tput lines` prints another number: the window is not 140 by 40. Resize it and take the shot again, because another size draws another layout.
11. `unknown EXECUTOR`: the variable holds a value other than `stub` or `pi`. Run the block again with one of the two.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/phone-grid.md` | The throwaway world, the parked item and the chat send this block builds on |
| `conversations/live-bot-first-conversation.md` | The `cli-pi` bot, its budget line and the three `pi` preconditions the `pi` branch takes |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/activity.rs` | `activity_pane` at 143 and the group heading drawn at 365, which is where the `Needs you 1` line the frame holds comes from |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | `chat_pane` at 577, where the pane's title, the transcript, the notice row and the composer are assembled |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs` | `TITLE` at 30, `NO_BOT` at 33, `TAB_ROWS` at 58 and `first_run_body` at 119, the page the empty world draws |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs` | `dock` at 179, `content` at 232, the numbered list at 357 and `title` at 425, where `Permission needed` and `Approve once` come from |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` | The seven shot names, the 140x40 grid they were taken at and the `window-` prefix a real-window shot takes |

The seven real-window shots these turns close are waived by [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/decision-record.md:133] under [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:173], which leaves the pictures to the operator's own hands. The `window-` prefix and the folder a real-window shot sits in are [SOURCE: .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md:21]. The 140x40 grid of the published set is [SOURCE: .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md:37].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-095
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/real-window-captures.md`
