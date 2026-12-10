---
title: "BOT-103 -- A notice names the bot and the question that waits, and a failed run posts its own under --bell-failed"
description: "This scenario proves that under `--bell-failed` the screen posts one OSC 9 notification per new waiting item naming its bot and the first words of its question, never the old count wording, and one per failed run naming the bot, by counting the bytes the screen wrote."
version: 1.0.2.0
---

# BOT-103 -- A notice names the bot and the question that waits, and a failed run posts its own under --bell-failed

This document is the execution contract for `BOT-103`. It names the world, the keys and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with an asking bot and a failing bot, opens the screen under `script` at 120 columns by 30 rows with `TERM_PROGRAM=iTerm.app` and `--bell-failed`, and from a second shell parks a question and runs the failing bot. After one poll the operator leaves, and a short `perl` count over the recorded bytes says which notices went out.

The scenario runs twice, once per executor variant: the stub variant with the shipped stand-in executor, and the external variant with real `cli-pi` bots on llmgateway `glm-5.3-flash`.

### Why This Matters

The notice used to fire only when the open count rose, so an item answered and another raised between two polls rang nothing, and its text `bots: <n> waiting` named nothing. A failed run raised nothing at all. Counting by item id names the new item and never misses a swap.

---

## 2. SCENARIO CONTRACT

- Objective: Prove that each new waiting item posts one notice naming its bot and question, and that a failed run posts one notice under `--bell-failed`.
- Real user request: `Tell me which bot needs me and what it asks when a notification comes in, and tell me when a run fails.`
- Prompt: `Tell me which bot needs me and what it asks when a notification comes in, and tell me when a run fails.`
- Expected execution process: build the binary, make the world, open the screen under `script` with `TERM_PROGRAM=iTerm.app` and `--bell-failed`, park a question from `pb-ask` and run `pb-fail` from a second shell, wait one poll, leave with `Ctrl+D` twice, then count the notices in the recorded bytes.
- Expected signals: the park prints `exit=5` and the failing run a non-zero exit; the count prints `asks=1 failed=1 count=0`, where `asks` counts notices that start `bots: pb-ask asks: `, `failed` counts `bots: pb-fail run failed` and `count` counts the old `waiting` wording.
- Desired user-visible outcome: the operator gets a notification that names the bot and its question, and one when a run fails.
- Pass/fail: PASS if the count prints `asks=1 failed=1 count=0`. FAIL if `asks` or `failed` is not 1 or `count` is above 0.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Tell me which bot needs me and what it asks when a notification comes in, and tell me when a run fails.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A model that words its question or reply differently still passes when the behaviour under test holds, because the turns check what the screen does with it, not the words.

> **Keys from tmux.** A runner driving the screen through tmux sends `Alt+N` as `send-keys M-n`, `Alt+J` as `M-j` and `Alt+K` as `M-k`. A click is sent as the terminal's own mouse bytes with `send-keys -H`, as the turn that needs one spells out.

> **The bell waits for the screen to lose focus.** The screen asks its terminal to report focus. A terminal that reports it gets the notification or the bell only while the screen's window or pane is not the focused one, so run the second shell in another window or pane and keep it in front until the notice shows. A terminal that never reports focus, such as tmux with `focus-events off`, rings as before whatever has focus.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and opens the screen, the second removes the world.

```bash
# 1. Build the binary once, then a throwaway world. VARIANT=stub uses the shipped stand-in executor and VARIANT=external a cli-pi bot on llmgateway glm-5.3-flash.
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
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
bot pb-ask "Prepare the notes.\nSTUB:decide=Ship the release notes now?" "You are a test bot. Do not run tools or edit files. Reply with exactly this one line and nothing else:\n[NEEDS-DECISION] Ship the release notes now?"
bot pb-fail "Fail on purpose.\nSTUB:exit=1" "You are a test bot. Do not run tools or edit files. Write a numbered list of four thousand words about tides." 3
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
for b in pb-ask pb-fail; do "$W/pbots" enable "$b" >/dev/null 2>&1; done
# 2. Open the screen under script, which records every byte it writes. Turn 2 runs the two bots
#    from a second shell with W set to the world path step 1 printed:
#    "$W/pbots" run pb-ask; echo "exit=$?"; "$W/pbots" run pb-fail; echo "exit=$?"
TERM_PROGRAM=iTerm.app script -q "$W/screen.bytes" "$W/pui" --bell-failed
# 3. Count the notices the screen sent.
perl -0777 -ne '$a = () = /\e\]9;bots: pb-ask asks: /g; $f = () = /\e\]9;bots: pb-fail run failed/g; $c = () = /\e\]9;bots: \d+ waiting/g; printf "asks=%d failed=%d count=%d\n", $a, $f, $c' "$W/screen.bytes"; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the screen opens with nothing waiting

- Action: run the block and wait for the first reads to land.
- Expected: the hint row reads `type + Enter   send to pb-ask` or `type + Enter   send to pb-fail`. No notification has posted.

### Turn 2 -- a question parks and a run fails

- Action: in a second shell in another window or pane run `"$W/pbots" run pb-ask; echo "exit=$?"; "$W/pbots" run pb-fail; echo "exit=$?"` with `W` set to the world path. Keep that shell in front and wait up to fifteen seconds.
- Expected: the second shell prints `exit=5` for the park and a non-zero exit for the failing run. On iTerm2 two notifications show, one `bots: pb-ask asks: Ship the release notes now?` and one `bots: pb-fail run failed`. Another terminal shows nothing, because the bytes are what is checked.

### Turn 3 -- the bytes are counted

- Action: press `Ctrl+D` twice, then let step 3 run.
- Expected: one line `asks=1 failed=1 count=0` and `exit=0`.

### Expected

- `exit=5` for the park and a non-zero exit for `pb-fail`.
- `asks=1 failed=1 count=0`.

### Evidence

Copy the second shell output with its exits and the count line with its exit. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: the count line prints `asks=1 failed=1 count=0`.
- **Fail**: `asks` or `failed` differs from 1, or `count` is above 0, which means the old count wording went out.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never asking, naming the blocker, or for the external variant the failing bot finishing inside its 3 second budget

### Failure Triage

1. `asks=0 failed=0`: `TERM_PROGRAM=iTerm.app` did not reach the screen, or the screen ran inside tmux, which wraps the sequence. Run it outside tmux or count the wrapped form.
2. `failed=0` only: the screen ran without `--bell-failed`, or the failing run ended with an operator class.
3. `asks=2`: the same item posted twice. Read `ring_on_new` in `app.rs`, which keeps the ids it named.
4. `asks=0 failed=0` with `TERM_PROGRAM=iTerm.app` set and no tmux: the screen's window had the focus when the reads landed, and a terminal that reports focus is not rung while the operator looks at the screen. Run the second shell in another window kept in front, or read `ring` in `app.rs`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/notices-by-item.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` | `ring_on_new` posts one notice per waiting item no notice named and one per failed run under the failed kind |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/notify_osc.rs` | Writes OSC 9, the tmux wrap and Kitty's OSC 99 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | `--bell-failed` turns the bell and the failed kind on |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-103
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/notices-by-item.md`
