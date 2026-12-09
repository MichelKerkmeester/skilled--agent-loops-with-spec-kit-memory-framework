---
title: "BOT-130 -- The command menu stops a run, a working row says what it is doing, and waits elsewhere are counted"
description: "This scenario proves that the command menu offers stop with its confirm line and sends bots stop, that a working row draws what its run is doing where the activity read names progress, and that open items in another identity on the same state root draw as one count at the tab strip's right end."
version: 1.2.1.0
---

# BOT-130 -- The command menu stops a run, a working row says what it is doing, and waits elsewhere are counted

This document is the execution contract for `BOT-130`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with a slow bot `pb-slow` in this checkout and a second checkout, identity `local/bots-playbook-other`, on the same state root with a bot that fails. The operator runs the other bot once, so its failure notice waits in the other identity. The operator opens the screen at 100 columns by 30 rows, starts `pb-slow` from a second shell and reads the Activity tab: the working row's second line reads `last <event> <age> ago · <size>` or `no output yet`, and the tab strip's right end reads `1 waiting elsewhere`. The operator opens the command menu on the working row, picks `stop`, confirms with `y`, and the run ends with the reason `stopped-by-operator`.

The scenario runs twice, once per executor variant: the stub variant with a stand-in executor, and the external variant with a real `cli-pi` bot on llmgateway `glm-5.3-flash`.

### Why This Matters

An operator had no way to end a run from the screen, no sign of what a long run was doing, and no hint that a bot in another repository waited on them.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the stop verb, the progress line and the waiting-elsewhere count, each where the runtime provides it.
- Real user request: `Stop my slow bot from the screen and show me what it is doing and what waits in my other repositories.`
- Prompt: `Stop my slow bot from the screen and show me what it is doing and what waits in my other repositories.`
- Expected execution process: build the binary, make two checkouts on one state root, fail the other bot once, open the screen, start the slow bot, read the working row and the tab strip, then stop the run from the command menu.
- Expected signals: the Activity tab's working row for `pb-slow` has a second line reading `no output yet` or starting `last ` and ending in `B`, `KB` or `MB`; the tab strip's right end reads `1 waiting elsewhere`; the command menu lists `stop` right after `run` with `bots stop -- pb-slow`; `Enter` draws `confirm  Send bots stop -- pb-slow?`; after `y` the run leaves Working and lands in Failed with the reason `stopped-by-operator`, the runtime's record of an operator stop (BOT-145).
- Desired user-visible outcome: the operator sees what the run does, ends it from the screen and learns that another repository waits.
- Pass/fail: PASS if every expected signal holds. FAIL if the menu lacks `stop`, the confirm sends something else, the working row draws its progress where `bots activity --json` names it but the screen does not, or the count is missing where `bots status --json` names it.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Stop my slow bot from the screen and show me what it is doing and what waits in my other repositories.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for a stand-in executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access.

> **The sizes matter.** Open at 100 columns by 30 rows.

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
bot pb-slow "Work slowly.\nSTUB:sleep=60" "You are a test bot. Count slowly from one to two hundred, one number per line, before you reply." 240
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
# The second checkout on the same state root, with a bot that fails.
mkdir -p "$W/other/bots/pb-other" && git -C "$W/other" init -q
printf '{"identity": "local/bots-playbook-other", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/other/bots/config.json"
printf -- '---\nid: pb-other\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nFail.\nSTUB:exit=1\n' > "$W/other/bots/pb-other/BOT.md"
git -C "$W/other" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/other" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "other bot"
OTHER="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"
env $OTHER "$NODE" "$BOTS_CLI" enable pb-other --repo "$W/other" >/dev/null 2>&1
env $OTHER "$NODE" "$BOTS_CLI" run pb-other --repo "$W/other"; echo "exit=$?"
"$W/pbots" enable pb-slow >/dev/null 2>&1; echo "exit=$?"
# What the runtime provides: the screen draws progress and the count only where these name them.
"$W/pbots" status --json | tr -d ' \n' | grep -o '"waitingElsewhere":\[[^]]*\]'; echo "exit=$?"
# 2. Open the screen at 100x30 and press Alt+1. In a second shell: "$W/pbots" run pb-slow &
"$W/pui"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the run says what it is doing, and waits elsewhere are counted

- Action: with the screen on the Activity tab, run `"$W/pbots" run pb-slow &` in a second shell, wait ten seconds and read the pane. In the second shell run `"$W/pbots" activity --json | tr -d ' \n' | grep -o '"progress":{[^}]*}'`. Both reads print pretty JSON, so the spaces and line breaks are taken out before the grep.
- Expected: where the grep prints a progress object, the working row's second line reads `no output yet` or starts `last ` and ends in a size. Where the status grep in the block printed a `waitingElsewhere` entry, the tab strip's right end reads `1 waiting elsewhere`.

### Turn 2 -- stop from the command menu

- Action: select the `pb-slow` working row, press `/`, read the menu, select `stop`, press `Enter`, read the confirm line, press `y` and wait up to fifteen seconds.
- Expected: `stop` stands right after `run` with `bots stop -- pb-slow`; the confirm line reads `confirm  Send bots stop -- pb-slow? Nothing is sent before Enter or y.`; after `y` the run leaves Working and lands in Failed with the reason line `stopped-by-operator`, which is how the runtime records an operator stop (BOT-145), or, where the CLI has no `stop` verb, the status bar names the CLI's refusal.

### Expected

- The working row's second line and the waiting count draw wherever the runtime names them.
- `stop` is offered, confirmed and sent.

### Evidence

Copy the working row, the tab strip, the menu rows and the confirm line, and the two grep outputs. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: the menu has no `stop`, the confirm sends another verb, or a field the runtime names draws nothing.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker; for turn 1, a runtime whose `activity --json` names no `progress` and whose `status --json` names no `waitingElsewhere`, naming that the runtime fields have not landed; for the stop landing, a CLI with no `stop` verb, naming that

### Failure Triage

1. No progress line: the activity read names no `progress`. The screen draws the line only from that field.
2. No count: the status read names no `waitingElsewhere`, or the other bot's failure notice was answered.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/run-progress-elsewhere-and-stop.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs` | `progress` draws the working row's second line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs` | `waiting_elsewhere` sums the count for the tab strip |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs` | the menu lists `stop` after `run` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs` | `RunProgress` and `WaitingElsewhere` read the runtime's field names |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-130
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/run-progress-elsewhere-and-stop.md`
