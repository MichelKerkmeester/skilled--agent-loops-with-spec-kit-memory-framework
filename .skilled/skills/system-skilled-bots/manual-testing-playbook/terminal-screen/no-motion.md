---
title: "BOT-125 -- The no-motion switch holds the working mark still"
description: "This scenario proves that a chat send under --no-motion or BOTS_NO_MOTION=1 draws the working glyph still instead of stepping the spinner, and that without the switch the spinner steps."
version: 1.0.1.0
---

# BOT-125 -- The no-motion switch holds the working mark still

This document is the execution contract for `BOT-125`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with one chat bot whose stand-in answers after eight seconds. The operator opens the screen with `--no-motion`, sends `slow one` and reads the working line twice half a second apart: both reads show `◑ pb-chat · working…`. The operator opens it again with `BOTS_NO_MOTION=1` and sees the same, then once more with neither and sees the spinner frame change between the two reads.

The scenario runs twice, once per executor variant: the stub variant with a stand-in executor, and the external variant with a real `cli-pi` bot on llmgateway `glm-5.3-flash`.

### Why This Matters

Over a slow link or under a screen reader each spinner step is a redraw of the row. One switch holds the mark still and keeps the loop on its one-second clock.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the flag and the environment switch each hold the working mark still, and that motion is the default.
- Real user request: `Stop the working spinner from animating.`
- Prompt: `Stop the working spinner from animating.`
- Expected execution process: build the binary, make the world, open the screen with --no-motion, send a slow message, read the working line twice, leave, repeat under BOTS_NO_MOTION=1, then repeat with neither and compare.
- Expected signals: under `--no-motion` both reads of the working line start `◑ pb-chat · working…`. Under `BOTS_NO_MOTION=1` the same. With neither the two reads show different spinner frames from `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`.
- Desired user-visible outcome: the operator gets a still working mark when asked and the moving one by default.
- Pass/fail: PASS if every expected signal holds. FAIL if a spinner frame draws under either switch, or the default draws the still mark.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Stop the working spinner from animating.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for a stand-in executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access.

> **The sizes matter.** Any size from 80 by 24 works; open at 80 columns by 24 rows.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and opens the screen, the second removes the world.

```bash
# 1. Build the binary once, then a throwaway world. VARIANT=stub uses a stand-in executor and VARIANT=external a cli-pi bot on llmgateway glm-5.3-flash.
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
bot pb-chat "Answer the chat." "You are a test bot. Before you reply, run the shell command sleep 8. Then reply with the one line: done after a pause" 120
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# The stub variant answers through a stand-in that waits eight seconds.
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\nsleep 8\necho "done after a pause"\n' > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 2. Turn 1: open the screen still. Send the message, read, then press Ctrl+D twice.
"$W/pui" --no-motion
# 3. Turn 2: the environment switch.
BOTS_NO_MOTION=1 "$W/pui"
# 4. Turn 3: motion on.
"$W/pui"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the flag holds the mark still

- Action: wait for the composer to read `Message pb-chat`, type `slow one`, wait one second, press `Enter`, read the working line, wait half a second, read it again, wait for the reply, then press `Ctrl+D` twice.
- Expected: both reads start `◑ pb-chat · working…`.

### Turn 2 -- the environment switch does the same

- Action: the same steps under `BOTS_NO_MOTION=1`.
- Expected: both reads start `◑ pb-chat · working…`.

### Turn 3 -- motion is the default

- Action: the same steps with neither switch.
- Expected: the two reads start with spinner frames from `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, and they differ.


### Expected

- Under either switch the working line starts `◑` on both reads.
- With neither the frame steps.

### Evidence

Copy both reads of the working line for each turn. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: a spinner frame draws under either switch, or the default draws the still mark on both reads.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. The reply lands before the second read: the stand-in did not wait. Check `$W/bin/codex` holds `sleep 8`.
2. `unknown option: --no-motion`: the binary is older than this change. Rebuild with step 1.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/no-motion.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | `--no-motion` and `BOTS_NO_MOTION` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/look.rs` | `Look::spinner` returns the working glyph on a still look |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` | The working flag stays off under no motion, so the tick stays at one second |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-125
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/no-motion.md`
