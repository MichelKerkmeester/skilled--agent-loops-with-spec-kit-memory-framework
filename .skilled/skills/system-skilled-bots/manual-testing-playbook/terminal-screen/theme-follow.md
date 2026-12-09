---
title: "BOT-129 -- The screen follows a light or dark switch of the terminal while keys pass through whole"
description: "This scenario proves that under the system theme the screen reads its keys through a pseudo-terminal interposer, turns on mode-2031 colour-scheme reports, redraws for a light or dark report at once, keeps every key and paste typed around a report whole, a report split across writes included, turns the reports off on exit, ignores reports under --theme and never asks the terminal again when it sends none."
version: 1.2.1.0
---

# BOT-129 -- The screen follows a light or dark switch of the terminal while keys pass through whole

This document is the execution contract for `BOT-129`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator runs the screen inside tmux at 100 columns by 30 rows, with the pane's output logged to a file, and types `abc` into the composer. tmux sends the bytes a terminal sends when it switches its colour scheme, `CSI ? 997 ; 2 n` for light, together with `def` in one write, and pastes `ghi`. The frame redraws at once in light fills and inks, and the composer reads `abcdefghi`. tmux then sends the dark report `CSI ? 997 ; 1 n` cut across two writes and types `jkl`: the frame is dark again and the composer reads `abcdefghijkl`, with no byte of either report typed. The screen's descriptor 0 names a pseudo-terminal other than the tmux pane it runs on, and a resize of the pane to 120 columns redraws the frame 20 columns wider. The log shows the screen turned the reports on at start and off at exit. The operator repeats with `--theme dark` and sees no change and no reports turned on, and once more sends no report at all and sees the frame unchanged, with the start-up background query written once and never again.

The scenario runs twice, once per executor variant: the stub variant with a stand-in executor, and the external variant with a real `cli-pi` bot on llmgateway `glm-5.3-flash`.

### Why This Matters

A terminal that switches with the system light or dark mode left the screen drawing the inks it chose at start, dark text on a dark page or light text on a light one, until a restart. The terminal's report of the switch must also never cost a key: the terminal library the screen draws with loses every key typed after such a report, so the screen puts a small pseudo-terminal in front of that library's own reader and takes the reports out there, passing every other byte on unchanged.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the screen reads its keys through the interposer while it follows, the frame follows a colour-scheme report at once, input stays whole around a report, a resize still reaches the frame, the reports are turned off at exit, and `--theme` and a terminal that sends no report keep their choice.
- Real user request: `Make the bots screen follow my terminal when it switches between light and dark.`
- Prompt: `Make the bots screen follow my terminal when it switches between light and dark.`
- Expected execution process: build the binary, make the world, run the screen in tmux with its output logged, record its stdin and controlling terminal, type, send a light report with keys, paste, read the pane with its colours, send a dark report split in two with keys, read again, resize the pane and read it, quit and read the log; repeat under --theme dark and with no report sent.
- Expected signals: turn 1: `stdin.txt` names a terminal other than `ctty.txt`, `light.txt` differs from `before.txt` in its colour sequences one second after the light report, `dark.txt` holds the colour sequences of `before.txt` again, the composer reads `abcdefghi` after the light report and `abcdefghijkl` after the dark one, no row holds `997` or `[?`, the widest row of `wide.txt` is 119 cells after the resize, the pane less the frame's one blank page column, and the log holds `ESC[?2031h` and a later `ESC[?2031l`; turn 2 under `--theme dark`: the two reads are identical apart from the `read <age> ago` label, the log holds no `ESC[?2031h`, `stdin.txt` names a terminal other than `ctty.txt` too and the screen quits on `Ctrl+D`; turn 3 with no report sent: two reads taken five seconds apart are identical apart from that label, and the log holds `ESC]11;?` exactly once.
- Desired user-visible outcome: the screen redraws for the terminal's new scheme the moment it is reported and keeps every key the operator typed.
- Pass/fail: PASS if every expected signal holds. FAIL if descriptor 0 is the pane itself while the screen follows, the frame keeps 100 columns after the resize, the frame stays the same after a report under the system theme, a key or the paste is lost or doubled, a report's bytes land anywhere on the screen, the reports stay on after exit, the frame changes under `--theme dark`, or the background query is written again.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Make the bots screen follow my terminal when it switches between light and dark.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for a stand-in executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access.

> **The sizes matter.** Open at 100 columns by 30 rows inside tmux. `send-keys -H` writes a report's bytes to the screen exactly as a terminal sends them, and `pipe-pane -O` logs every byte the screen writes, so the scenario needs no terminal that switches by itself.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and opens the screen, the second removes the world.

```bash
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
# bot <id> <stub body> <external body> [timeout seconds]
bot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: %s}\n---\n%b\n' "$1" "${4:-180}" "$3" > "$W/checkout/bots/$1/BOT.md"
  else
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\n%b\n' "$1" "$2" > "$W/checkout/bots/$1/BOT.md"
  fi
}
bot pb-chat "Answer the chat." "You are a test bot. Reply with the one word: ok"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. One tmux server per turn, its pane output logged. light and dark send the reports a terminal sends.
T="tmux -L bots-follow-$$"
light() { $T send-keys -t follow -H 1b 5b 3f 39 39 37 3b 32 6e "$@"; }
dark_head() { $T send-keys -t follow -H 1b 5b 3f 39 39; }
dark_tail() { $T send-keys -t follow -H 37 3b 31 6e "$@"; }
# fds records the screen's stdin and its controlling terminal, read with lsof and ps once it runs.
fds() { P="$(pgrep -n -f "$W/checkout --skilled-tree")"; lsof -a -p "$P" -d 0 -Fn | sed -n 's/^n//p' > "$W/stdin-$1.txt"; echo "/dev/$(ps -o tty= -p "$P" | tr -d ' ')" > "$W/ctty-$1.txt"; }
# start pins a dark pane background, which tmux names in its answer to the start-up query, so the start reads dark.
start() { $T new-session -d -s follow -x 100 -y 30; $T set -p -t follow window-style 'bg=#1e1e1e'; $T pipe-pane -O -t follow "cat >> $W/out-$1.bin"; }
# Turn 1: system theme.
start 1; $T send-keys -t follow "$W/pui" Enter
# Turn 2: a new server, start 2, then: $T send-keys -t follow "$W/pui --theme dark" Enter
# Turn 3: a new server, start 3, then: $T send-keys -t follow "$W/pui" Enter, and send no report.
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the system theme follows each report at once

- Action: wait for the composer to read `Message pb-chat`, run `fds 1`, press `Enter`, type `abc` with `$T send-keys -t follow abc`, read the pane with `$T capture-pane -e -p -t follow > before.txt`, run `light 64 65 66`, which sends the light report and `def` in one write, then `$T set-buffer ghi; $T paste-buffer -p -t follow`. Wait one second and read the pane into `light.txt`. Run `dark_head`, wait a tenth of a second, run `dark_tail 6a 6b 6c`, which ends the dark report and types `jkl`, wait one second and read the pane into `dark.txt`. Run `$T resize-window -t follow -x 120 -y 30`, wait one second and read the pane into `wide.txt`. Press `Ctrl+D` twice, kill the server and read the log with `LC_ALL=C grep -c $'\x1b\\[?2031h' "$W/out-1.bin"` and the same for `2031l`.
- Expected: `$W/stdin-1.txt` names a terminal other than `$W/ctty-1.txt`, `light.txt` and `before.txt` differ in their colour sequences, the composer row of `light.txt` reads `abcdefghi`, `dark.txt` holds the same colour sequences as `before.txt` and its composer row reads `abcdefghijkl`, no row of either read holds `997` or `[?`, the longest row of `wide.txt` is 119 cells wide, the 120-column pane less the frame's blank page column (99 at 100 columns), and the log holds at least one `ESC[?2031h` with an `ESC[?2031l` after the last of them.

### Turn 2 -- a named theme ignores a report

- Action: a new server with `start 2`, then `"$W/pui" --theme dark`. Run `fds 2`, read the pane, run `light`, wait one second and read it again. Quit and read `"$W/out-2.bin"`.
- Expected: the two reads are identical apart from the `read <age> ago` label, no colour sequence changed, the log holds no `ESC[?2031h`, `$W/stdin-2.txt` names a terminal other than `$W/ctty-2.txt` too, and two `Ctrl+D` presses quit the screen after the report.

### Turn 3 -- a terminal that sends no report keeps its choice

- Action: a new server with `start 3`, then `"$W/pui"`. Read the pane, send nothing, wait five seconds and read it again. Quit and count `ESC]11;?` in `"$W/out-3.bin"` with `LC_ALL=C grep -o $'\x1b\\]11;?' "$W/out-3.bin" | wc -l`.
- Expected: the two reads are identical apart from the `read <age> ago` label, and the count is `1`: the start-up query alone, never asked again.

### Expected

- The screen's stdin is the interposer's pseudo-terminal in every turn, and a report sent to a screen under `--theme dark` costs no key.
- Under the system theme the frame changes at once after each report, and a resize redraws it at the new width.
- Every typed key and the paste land once, in order, and no report byte lands on the screen.
- The reports are turned on at start and off at exit.
- `--theme dark` and a terminal that sends no report keep the frame as it was, and the background query goes out once.

### Evidence

Copy the composer rows, the count of differing lines between each pair of reads, the two terminal names of turns 1 and 2, the widest row of `wide.txt` and the counts from each log. Name the variant, and for the external variant say that no send was needed, since the scenario reads the frame only.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: the screen under `--theme dark` does not quit on `Ctrl+D` after the report, the frame stays the same after a report under the system theme, a key or the paste is lost or doubled, report bytes land on the screen, the log lacks `ESC[?2031l` after the last `ESC[?2031h`, the frame changes in turn 2 or turn 3, or the background query is written more than once.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker; tmux older than 3.3, whose `send-keys -H` and `pipe-pane -O` differ

### Failure Triage

1. No change in turn 1: check the log holds `ESC[?2031h`; without it the screen did not follow, so check `TERM` names a 256-colour terminal and `BOTS_NO_BG_QUERY` is unset.
2. `997` or `[?` text in the composer, or a key missing: the report was typed or held keys, which is a failure; copy the rows.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/theme-follow.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/input/mod.rs` | the pseudo-terminal interposer in front of crossterm's own reader, its copy thread, pause and restore |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/input/filter.rs` | the filter that takes the two reports out and passes every other byte unchanged |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs` | the guard turns mode 2031 on at start and off on every way out |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | the key loop sends `Msg::ColorScheme` for each report |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/ground.rs` | the frame follows a report, and a named theme does not |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs` | `scheme_reports_retheme_the_frame_and_lose_no_key` and the `interposer_` cases on a real pseudo-terminal |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/interposer.rs` | the restore after a panic and a clean return |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-129
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/theme-follow.md`
