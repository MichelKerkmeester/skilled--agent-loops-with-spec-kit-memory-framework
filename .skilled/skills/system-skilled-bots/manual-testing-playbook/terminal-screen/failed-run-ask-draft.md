---
title: "BOT-194 -- A failed run offers `a ask` and opens Chat with an unsent question, setting a typed draft aside"
description: "This scenario proves that on a failed run of a chat bot the footer draws `a ask`, that `a` opens Chat on that bot with the line `Run <run id> failed: crash (environment). What went wrong?` in typing mode, and that a typed draft is set aside by the same rule `Ctrl+S` uses rather than overwritten, with a second press leaving the composer as it stands."
version: 1.0.0.0
---

# BOT-194 -- A failed run offers `a ask` and opens Chat with an unsent question, setting a typed draft aside

This document is the execution contract for `BOT-194`. It names the world, the keys and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator uses a throwaway world with one chat bot, `pb-fail`, whose one manual run ends failed. The screen opens at 140 columns by 40 rows on the Chat tab with the composer focused. The operator types `half a line`, leaves the composer with `Esc`, and presses `Alt+2`. The Inbox holds one failure notice for `pb-fail` and the first footer line names `a ask`. Pressing `a` opens the Chat tab on `pb-fail` with `Run <run id> failed: crash (environment). What went wrong?` in the composer, the word `stash` on its top edge and the notice `Your draft is set aside; Ctrl+S brings it back`. `Ctrl+S` puts `half a line` back. A second `a` from the Inbox leaves the composer as it stands and says `The composer holds a draft and a set-aside one, so the question was not written`.

The scenario runs once, with the shipped stub executor, because the failed run is forced with `STUB:exit=1` and a real model cannot be asked to fail on demand.

### Why This Matters

A failed run is the moment the operator wants to ask the bot what happened. Retyping the question and losing a half-written line are both costs the key removes, and the one-key path puts the run id and the reason in the line so the bot is asked about the run that failed.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the footer offers `a ask` on a failed run, that `a` opens Chat on the failed bot with the unsent question in typing mode, and that the set-aside rule protects a draft already in the composer.
- Real user request: `A bot run failed. Let me ask it what went wrong without losing the line I was typing.`
- Prompt: `A bot run failed. Let me ask it what went wrong without losing the line I was typing.`
- Expected execution process: make the world, run `pb-fail` once and read its failed line, open the screen, type `half a line`, press `Esc`, read the Chat footer, press `Alt+2`, read the Inbox footer, press `a`, read the composer and the notices, press `Ctrl+S`, read the composer, press `Esc`, `Alt+2` and `a` again, read the composer and the notice, then leave with `Ctrl+D` twice.
- Expected signals: the run prints `bots: pb-fail run <run id> failed: crash (class environment)` and `exit=1`. The first footer line names `a ask` on the Chat tab at rest and on the Inbox tab with the `pb-fail` notice selected. `a` opens the Chat pane titled `pb-fail · 0 messages` with `Run <run id> failed: crash (environment). What went wrong?` in the composer, `stash` on its top edge and `Your draft is set aside; Ctrl+S brings it back` at the status bar's right end. `Ctrl+S` puts `half a line` back. A second `a` leaves it there and says `The composer holds a draft and a set-aside one, so the question was not written`.
- Desired user-visible outcome: the operator gets an editable question about the failed run and keeps the draft they were writing.
- Pass/fail: PASS if every expected line holds. FAIL if the footer misses `a ask`, `a` opens something other than Chat on `pb-fail`, the composer misses the question or its run id or reason, the typed draft is gone or overwritten, or a notice misses its words.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `A bot run failed. Let me ask it what went wrong without losing the line I was typing.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the CLI refuses `run` and `chat` writes from a bot child and the recursion guard refuses a dispatch whose ancestry or environment names an executor.

> **No live state.** The world holds its own bot under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **One executor.** The stub executor is the only variant: the scenario forces a failed run with `STUB:exit=1`, which a real model cannot be asked to produce on demand.

> **The size matters.** Open the terminal at 140 columns by 40 rows. The composer's top edge carries the word `stash` only while the width holds it, and the status bar's right end carries its notice whole.

> **Keys from tmux.** A runner driving the screen through tmux sends `a` as `send-keys a`, `Esc` as `Escape`, `Alt+2` as `M-2`, `Ctrl+S` as `C-s` and `Ctrl+D` as `C-d`, and reads a frame with `capture-pane -p`.

### Commands

Run from the repository root in a POSIX shell. The first block makes the world and opens the screen, the second removes the world.

```bash
# 1. A throwaway world with one chat bot whose one run fails. The release binary is already built; the block checks it is there.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
test -x "$UI" && echo "ui: $UI" || { echo "missing release binary: $UI, build it first" >&2; exit 1; }
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
# bot <id> <stub body>
bot() {
  mkdir -p "$W/checkout/bots/$1"
  printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\n%b\n' "$1" "$2" > "$W/checkout/bots/$1/BOT.md"
}
bot pb-fail "Fail the run.\nSTUB:exit=1"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-fail >/dev/null 2>&1
# The one run fails on purpose. Read the run id and the class from its failed: line, and expect exit=1.
"$W/pbots" run pb-fail; echo "exit=$?"
# 2. Open the screen at 140 columns by 40 rows. Do the turns below, then press Ctrl+D twice.
"$W/pui"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the footer offers `a ask` on a failed run

- Action: wait for the composer to read `Message pb-fail`, type `half a line`, press `Esc`, and read the first footer line.
- Expected: the composer at rest reads `Enter to type`, and the first footer line on the Chat tab names `a ask`.
- Action: press `Alt+2` and read the Inbox pane and the first footer line.
- Expected: the Inbox lists one failure notice for `pb-fail` and its row is selected, and the first footer line names `a ask`.

### Turn 2 -- `a` opens Chat with the unsent question and sets the draft aside

- Action: press `a` and read the frame.
- Expected: the Chat pane is titled `pb-fail · 0 messages` and the composer holds `Run <run id> failed: crash (environment). What went wrong?`, with the run id and the class the `failed:` line printed.
- Expected: the composer's top edge carries the word `stash`, the first footer line names `Enter send`, and the status bar's right end reads `Your draft is set aside; Ctrl+S brings it back`.

### Turn 3 -- Ctrl+S brings the typed draft back

- Action: press `Ctrl+S` and read the composer.
- Expected: the composer holds `half a line`, the top edge still carries `stash`, and the first footer line still names `Enter send`.

### Turn 4 -- a second `a` leaves both drafts as they stand

- Action: press `Esc`, press `Alt+2`, press `a`, and read the frame.
- Expected: the Chat pane titled `pb-fail · 0 messages` is shown again, the composer still holds `half a line`, and the top edge still carries `stash`.
- Expected: the status bar's right end reads `The composer holds a draft and a set-aside one, so the question was not written`.

### Turn 5 -- leave the screen

- Action: press `Ctrl+D` twice.
- Expected: the first press draws `Second Ctrl+D quits and drops the unsent draft to pb-fail`, and the second leaves the screen.

### Expected

- The first footer line names `a ask` on the Chat tab at rest and on the Inbox tab with the `pb-fail` failure notice selected.
- `a` opens Chat on `pb-fail` with `Run <run id> failed: crash (environment). What went wrong?` in the composer, the word `stash` on its top edge and `Your draft is set aside; Ctrl+S brings it back` at the status bar's right end.
- `Ctrl+S` puts `half a line` back, and a second `a` leaves it there and says `The composer holds a draft and a set-aside one, so the question was not written`.

### Evidence

Copy the Inbox frame with `a ask` and the selected `pb-fail` notice. Copy the Chat frame with the composer line, the `stash` edge and the set-aside notice. Copy the frame after `Ctrl+S` with `half a line`, and the frame after the second `a` with its notice. Name the run id from the `failed:` line the run printed.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: the footer misses `a ask`, `a` does not open Chat with the question, the question misses the run id or the reason, the typed draft is gone or overwritten, or a notice misses its words.
- **Skip**: no tmux or interactive terminal, the release binary missing, or the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, naming the blocker.

### Failure Triage

1. `a` types into the composer instead of asking: the composer still has the keys. Press `Esc` first. The first footer line must name `a ask`.
2. The Inbox footer misses `a ask`: the selected row is not the `pb-fail` failure notice, or the status read has not landed. Wait one poll, reselect the notice and read again.
3. The composer misses `stash`: the terminal is narrower than 140 columns, so the top edge drops the word. Resize to 140 columns by 40 rows.
4. The notice is gone before it is read: it lasts a few seconds. Press `a` again and read the status bar at once.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/failed-run-ask-draft.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs` | `failed_draft` picks the failed run, and `failed_line` builds `Run <id> failed: <reason> (<detail>). What went wrong?` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | `draft_failed_run` opens Chat, writes the line, sets a typed draft aside and draws the two notices |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs` | The two `a ask` rows, in the Main and Inbox contexts, under `When::FailedRun` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs` | `failed_run` sets that condition from `failed_draft`, so the footer draws the key only when a run is in reach |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The composer's top edge carries the word `stash` while a draft is set aside |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | The status bar's right end draws the set-aside notice |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs` | The draft, shown-bot and set-aside tests |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | The footer, help and menu test for `a ask` |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-194
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/failed-run-ask-draft.md`
