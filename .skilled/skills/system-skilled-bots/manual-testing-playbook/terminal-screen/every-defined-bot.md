---
title: "BOT-123 -- The bots column lists every defined bot and a bot that never ran stands last"
description: "This scenario proves that the bots column lists every bot the checkout defines, including one that has never run and was never enabled, and that such a bot stands last with the idle mark after its name and No run yet under it."
version: 1.0.2.0
---

# BOT-123 -- The bots column lists every defined bot and a bot that never ran stands last

This document is the execution contract for `BOT-123`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with three bots: `pb-ask`, which asks, `pb-note`, which finishes, and `pb-zeta`, which is defined in the checkout but never enabled or run. After running the first two, the operator opens the screen at 132 columns by 30 rows. The full bots column titles itself `Bots 3`, lists `pb-ask` first, then `pb-note`, and last `pb-zeta` with `○` after its name and `No run yet` under it. Under `--ascii` the idle mark reads `.`.

The scenario runs twice, once per executor variant: the stub variant with the shipped stand-in executor, and the external variant with real `cli-pi` bots on llmgateway `glm-5.3-flash`.

### Why This Matters

The column used to list only the bots the status read had a row for, so a bot the operator had just written did not appear until it ran once. Listing every defined bot, the never-run ones last and marked idle, shows what the repository holds and what has not started.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the column lists every defined bot with a never-run bot last and marked idle.
- Real user request: `Show me every bot in this repository, even the ones that have not run yet.`
- Prompt: `Show me every bot in this repository, even the ones that have not run yet.`
- Expected execution process: build the binary, make the world with three bots, park one question, run the finishing bot, leave the third untouched, open the screen at 132x30, read the column, leave with `Ctrl+D` twice, then open the screen under `--ascii` and read the column.
- Expected signals: the park prints `exit=5` and the run `exit=0`. Row 1 carries `Bots 3`. The column lists `pb-ask` first, `pb-note` second and `pb-zeta ○` last with `No run yet` on the line under it. Under `--ascii` the last bot reads `pb-zeta .`.
- Desired user-visible outcome: the operator sees every bot the repository defines, the ones that never ran last and marked idle.
- Pass/fail: PASS if every expected signal holds. FAIL if `pb-zeta` is missing, stands above a bot that ran, or has no idle mark.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me every bot in this repository, even the ones that have not run yet.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A model that words its question differently still passes when the frame holds, because the turns check where the screen draws things, not the words.

> **The sizes matter.** Open the terminal at 132 columns by 30 rows: a terminal window resize, or under tmux `tmux resize-window -x 132 -y 30`. The full column with names draws from 132 columns.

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
bot pb-ask "Prepare the notes.\nSTUB:decide=Ship the pane notes?" "You are a test bot. Do not run tools or edit files. Reply with exactly this one line and nothing else:\n[NEEDS-DECISION] Ship the pane notes?"
bot pb-note "Write the note." "You are a test bot. Do not run tools or edit files. Reply with the one word: done"
bot pb-zeta "Write the note." "You are a test bot. Do not run tools or edit files. Reply with the one word: done"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-ask >/dev/null 2>&1
"$W/pbots" run pb-ask; echo "exit=$?"
"$W/pbots" enable pb-note >/dev/null 2>&1
"$W/pbots" run pb-note; echo "exit=$?"
# pb-zeta stays defined but never enabled or run.
# 2. Open the screen at 132 columns by 30 rows. Do turns 1 and 2.
"$W/pui"
# 3. Turn 3: the same under --ascii.
"$W/pui" --ascii
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- every defined bot is listed

- Action: press `Alt+1` and read the bots column.
- Expected: its caption on its first row reads `Bots 3`, with no box around the column.
- Expected: `pb-ask` stands first, with `●` and its question under it, then `pb-note` with `Run ended <age> ago`, then `pb-zeta ○` with `No run yet` under it.

### Turn 2 -- the walk passes the never-run bot on a list and reaches it on Chat

- Action: on the Activity tab press `Alt+J` three times, reading the detail pane's title after each press.
- Expected: the titles name `pb-note`, then `pb-ask`, then `pb-note`: the Activity list holds no row for `pb-zeta`, so the walk passes it instead of stalling.
- Action: press `Alt+4`, then `Alt+J` until the chat pane's title names `pb-zeta`, then press `Ctrl+D` twice, quickly.
- Expected: on Chat the walk reaches `pb-zeta` after `pb-note`, and the chat pane's title names `pb-zeta`.

### Turn 3 -- ASCII marks

- Action: open the screen under `--ascii` from step 3, read the column, then press `Ctrl+D` twice.
- Expected: the last bot reads `pb-zeta .` with `No run yet` under it.


### Expected

- `exit=5` for the park, `exit=0` for the run.
- The column titles `Bots 3` and lists `pb-zeta` last with `○` and `No run yet`.
- `Alt+J` passes `pb-zeta` on Activity and reaches it last on Chat.
- ASCII draws `.` as the idle mark.

### Evidence

Copy the bots column rows at 132x30 and under `--ascii`, and the rows after each `Alt+J`. Copy the run lines with their exits. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: `pb-zeta` is missing, stands above a bot that ran, or draws without its idle mark.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never asking, naming the blocker

### Failure Triage

1. The column reads `Bots 2`: the binary is older than this change, or the CLI is older and its status read has no `checkout` field. Rebuild with step 1 and read `"$W/pbots" status --json` for `checkout.bots`.
2. No column draws: the window is narrower than 132 columns. Read `tput cols`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/every-defined-bot.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs` | `add_defined_bots`, a row for every defined bot the status read lists no row for |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs` | `rank`, a bot with no run last |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | The idle mark after a never-run bot's name |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | The status read's `checkout.bots`, the bots the checkout defines |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/column.rs` | `every_defined_bot_is_listed_and_a_new_one_stands_last` |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-123
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/every-defined-bot.md`
