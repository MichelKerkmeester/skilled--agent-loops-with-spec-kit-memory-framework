---
title: "BOT-124 -- A failed row names its reason and class, and a fresh done run draws heavier"
description: "This scenario proves that a failed row draws the reason and class its run recorded on one quiet line under its name, and that a done run the operator has not looked at draws its glyph and bot name bold until the bot is shown."
version: 1.0.3.0
---

# BOT-124 -- A failed row names its reason and class, and a fresh done run draws heavier

This document is the execution contract for `BOT-124`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with a bot that fails, `pb-fail`, and a bot that finishes, `pb-note`. After one run of each the operator opens the screen at 100 columns by 30 rows on the Activity tab. The Failed group holds one `✗ pb-fail` line with `crash · class environment` under it, the reason and the class that run's own `failed: crash (class environment)` line printed. From a second shell the operator runs `pb-note` again while the screen stays open. On the next read the new Done row draws its `✓` and `pb-note` bold. Showing `pb-note` with `Alt+J` drops the glyph's weight.

The scenario runs twice, once per executor variant: the stub variant with a stand-in executor, and the external variant with a real `cli-pi` bot on llmgateway `glm-5.3-flash`.

### Why This Matters

A result from a minute ago used to recede as far as one from last week, and the row that most needed a reason drew the least. The weight marks what is new without colour, and the reason line carries the record's own reason and class under the name.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a failed row names its reason and class on one quiet line, and a fresh done run draws heavier until shown.
- Real user request: `Show me which finished runs are new, and why a run failed.`
- Prompt: `Show me which finished runs are new, and why a run failed.`
- Expected execution process: build the binary, make the world, run both bots once, open the screen at 100x30, read the Failed row and the line under it, read the Done group, run pb-note again from a second shell, wait for the next read, read the Done row with its styles, press Alt+J until pb-note is shown, read the row again, move the selection off it and read it once more, then leave with Ctrl+D twice.
- Expected signals: the first runs print a non-zero exit for pb-fail and `exit=0` for pb-note; the Failed group holds `✗ pb-fail` with the one line `crash · class environment` under it, the reason and class that run's own `failed:` line printed, and no third line; after the second pb-note run the newest `✓ pb-note` row carries the bold sequence on its glyph and name in `capture-pane -e`; after `Alt+J` shows pb-note its glyph drops that bold while its name keeps only the weight the selection band gives every selected row.
- Desired user-visible outcome: the operator sees which finished runs are new and reads why a run failed.
- Pass/fail: PASS if every expected signal holds. FAIL if the failed row draws an empty second line or one naming a reason its run line did not print, the fresh done row is not bold, or its glyph stays bold after the bot is shown.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me which finished runs are new, and why a run failed.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for a stand-in executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access.

> **The sizes matter.** Open the terminal at 100 columns by 30 rows: a terminal window resize, or under tmux `tmux resize-window -x 100 -y 30`. Bold reads only from the escape sequences, so read the screen with `tmux capture-pane -e -p`.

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
bot pb-fail "Fail the run.\nSTUB:exit=1" "You are a test bot. Think through the numbers from one to one thousand one at a time before you reply." 4
bot pb-note "Write the note." "You are a test bot. Do not run tools or edit files. Reply with the one word: done"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
for b in pb-fail pb-note; do "$W/pbots" enable "$b" >/dev/null 2>&1; "$W/pbots" run "$b"; echo "exit=$?"; done
# 2. Open the screen at 100 columns by 30 rows. Do turns 1 to 3, then press Ctrl+D twice.
"$W/pui"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- a failed row names its reason on one quiet line

- Action: press `Alt+1`, read the Activity pane, then compare the line under `✗ pb-fail` with the `failed: crash (class environment)` line the first run printed, and read that line again with `capture-pane -e -p`.
- Expected: the Failed group holds `✗ pb-fail` with its age, and the one line under it reads `crash · class environment`, the reason and the class its own run line printed.
- Expected: that second line draws in the same dim ink as the age at the row's right end, with no bold sequence before `crash` or before `class environment`.
- Expected: the row takes exactly those two lines, so the line after the reason is blank or the next group's heading, never a third indented line.
- Expected: on the external variant, the line under `✗ pb-fail` reads `<reason> · <detail>` when the run recorded a detail and `<reason> · class <class>` otherwise, both as its own `failed:` line printed, `timeout · class environment` when the model does not answer inside the bot's 4-second budget. A model that completed instead of failing leaves no Failed group, and the turn is recorded SKIP with that note.

### Turn 2 -- a new done run draws heavier

- Action: press `Up` or `Down` until the detail pane's title names `pb-fail`, because the bot the selection shows counts as looked at. Then in a second shell run `"$W/pbots" run pb-note; echo "exit=$?"`, wait up to 15 seconds and read the pane with `capture-pane -e -p`.
- Expected: the run prints `exit=0`; the Done group holds the new `✓ pb-note` row on top, and the escape sequences before its `✓` and before `pb-note` carry bold (`1m` or `;1;`), where the older Done row's do not.

### Turn 3 -- showing the bot drops the weight

- Action: press `Alt+J` until the detail pane's title names `pb-note`, read the pane with `capture-pane -e -p`, then press `Up` or `Down` until the detail pane's title names `pb-fail` again and read the `✓ pb-note` row once more.
- Expected: while `pb-note` is shown the `✓ pb-note` glyph draws without bold, and its name carries only the weight the selection band gives every selected row.
- Expected: with the selection moved off that row, the `✓ pb-note` row draws with no bold sequence before its glyph or before its name.


### Expected

- A non-zero exit for pb-fail and `exit=0` for pb-note on the first runs.
- The failed row holds its name line and the one quiet reason line under it, with no third line.
- The fresh done row is bold until `pb-note` is shown.

### Evidence

Copy the Activity pane at each turn, the styled `capture-pane -e -p` of the line under `✗ pb-fail` and of the Done rows before and after `Alt+J`, and the run lines with their exits. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: the failed row draws a second line with no text or one naming a reason its own run line did not print, the new done row is not bold, or its glyph stays bold after the bot is shown.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. No bold on the new row: the selection still showed `pb-note`, which counts as looking at it, or the first status read had not landed before the run. Move the selection to `pb-fail` and leave the screen open a few seconds before the run.
2. The new row is missing: the read had not landed. Press `r` and wait.
3. No line under `✗ pb-fail`: the read landed before the run's record did. Press `r` and read again.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/failed-reason-and-fresh-done.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs` | `reason`, the second line of a failed or stopped row, and `done_unseen`, the weight |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs` | The `mark_done_unseen` role |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs` | The optional `reason` and `detail` on an activity row |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-124
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/failed-reason-and-fresh-done.md`
