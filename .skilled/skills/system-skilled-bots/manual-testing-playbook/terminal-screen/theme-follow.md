---
title: "BOT-129 -- The screen follows a light or dark switch of the terminal while keys pass through whole"
description: "This scenario proves that under the system theme a terminal that answered the start-up background query is asked again, so the frame redraws for a light or dark switch within a few seconds, keys and a paste typed across the switch land whole, a theme named with --theme never changes, and a terminal that never answered keeps its start-up choice."
version: 1.0.1.0
---

# BOT-129 -- The screen follows a light or dark switch of the terminal while keys pass through whole

This document is the execution contract for `BOT-129`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator runs the screen inside tmux, which answers the background query with the pane's own `window-style` background. The operator sets a dark background, opens the screen at 100 columns by 30 rows and types `abc` into the composer. The operator sets a light background, types `def` and pastes `ghi` at once, and reads the pane four seconds later: the fills and inks of the frame changed, and the composer reads `abcdefghi` with no stray `]11;rgb` text. The operator repeats with `--theme dark` and sees no change, and once more with no background set before the start, so the terminal never answered, and sees no change.

The scenario runs twice, once per executor variant: the stub variant with a stand-in executor, and the external variant with a real `cli-pi` bot on llmgateway `glm-5.3-flash`.

### Why This Matters

A terminal that switches with the system light or dark mode left the screen drawing the inks it chose at start, dark text on a dark page or light text on a light one, until a restart.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the frame follows a background switch, input stays whole, and `--theme` and a silent terminal keep their choice.
- Real user request: `Make the bots screen follow my terminal when it switches between light and dark.`
- Prompt: `Make the bots screen follow my terminal when it switches between light and dark.`
- Expected execution process: build the binary, make the world, run the screen in tmux on a dark pane background, type, switch the pane to a light background, type and paste, then read the pane with its colours; repeat under --theme dark and with no background set at start.
- Expected signals: turn 1: the two `capture-pane -e -p` reads taken before and four seconds after the switch differ in their `48;2;` or `38;2;` colour sequences, the composer reads `abcdefghi`, and no row holds `11;rgb`; turn 2 under `--theme dark`: the two reads are identical apart from the `read <age> ago` label; turn 3 with no background set before the start: the two reads are identical apart from that label.
- Desired user-visible outcome: the screen redraws for the terminal's new background and keeps every key the operator typed.
- Pass/fail: PASS if every expected signal holds. FAIL if the frame stays the same after the switch under the system theme, a key or the paste is lost or doubled, `11;rgb` text lands anywhere, or the frame changes under `--theme dark` or for a terminal that never answered.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Make the bots screen follow my terminal when it switches between light and dark.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for a stand-in executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access.

> **The sizes matter.** Open at 100 columns by 30 rows inside tmux, because tmux is the terminal that answers the query with the background the scenario sets.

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
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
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
# 2. One tmux server per turn. dark and light set the pane background tmux reports.
T="tmux -L bots-follow-$$"
dark() { $T set -p -t follow window-style 'bg=#1e1e1e'; }
light() { $T set -p -t follow window-style 'bg=#fafafa'; }
# Turn 1: system theme on a dark pane.
$T new-session -d -s follow -x 100 -y 30; dark; $T send-keys -t follow "$W/pui" Enter
# Turn 2: the same with --theme dark: $T send-keys -t follow "$W/pui --theme dark" Enter
# Turn 3: no background set before the start: start the session, leave out dark, then send-keys "$W/pui" Enter.
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the system theme follows the switch

- Action: wait for the composer to read `Message pb-chat`, press `Enter`, type `abc` with `$T send-keys -t follow abc`, read the pane with `$T capture-pane -e -p -t follow > before.txt`, run `light`, then at once `$T send-keys -t follow def` and `$T set-buffer ghi; $T paste-buffer -p -t follow`, wait four seconds and read it again into `after.txt`. Press `Ctrl+D` twice and kill the server.
- Expected: `before.txt` and `after.txt` differ in their `48;2;` or `38;2;` sequences, the composer row reads `abcdefghi`, and no row holds `11;rgb`.

### Turn 2 -- a named theme ignores the switch

- Action: a new server, `dark`, then `"$W/pui" --theme dark`. Read the pane, run `light`, wait four seconds and read it again.
- Expected: the two reads are identical apart from the `read <age> ago` label, and no `48;2;` or `38;2;` sequence changed.

### Turn 3 -- a terminal that never answered keeps its choice

- Action: a new server with no `dark` before the start, then `"$W/pui"`. Read the pane, run `light`, wait four seconds and read it again.
- Expected: the two reads are identical apart from the `read <age> ago` label, and no `48;2;` or `38;2;` sequence changed.

### Expected

- Under the system theme the frame changes after the switch.
- Every typed key and the paste land once, in order.
- `--theme dark` and a silent start keep the frame as it was.

### Evidence

Copy the composer row and the count of differing lines between each pair of reads. Name the variant, and for the external variant say that no send was needed, since the scenario reads the frame only.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: the frame stays the same under the system theme, a key or the paste is lost or doubled, `11;rgb` text lands, or the frame changes in turn 2 or turn 3.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker; tmux older than 3.3, which does not answer the background query

### Failure Triage

1. No change in turn 1: tmux did not answer, check with `printf '\033]11;?\033\\'` in a pane after `dark` that an `11;rgb:` answer comes back.
2. `]11;rgb` text in the composer: the answer was typed, which is a failure; copy the rows.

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
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` | `probe_ground` asks again every three seconds between frames |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | the key loop arms for the answer and sends `Msg::Background` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/ground.rs` | the frame follows the reported page, and a named theme does not |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-129
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/theme-follow.md`
