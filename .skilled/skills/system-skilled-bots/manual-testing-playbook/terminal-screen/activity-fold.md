---
title: "BOT-121 -- The Activity list folds its quiet groups when it outgrows the pane"
description: "This scenario proves that the Activity list folds Scheduled, Done, Stopped and Recurring to one heading line each when the whole list is taller than its pane, that a folded heading opens while it or one of its rows is selected, that a list that fits draws every group open, and that ASCII draws the fold marks as plus and minus."
version: 1.0.2.0
---

# BOT-121 -- The Activity list folds its quiet groups when it outgrows the pane

This document is the execution contract for `BOT-121`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with one asking bot and four bots that finish, runs them all and opens the screen at 80 columns by 12 rows. The list, the question with its two lines and the four finished runs, is taller than the eight text rows the pane holds, so the Done group draws folded on one line, `▸ Done 4`, under the open `Needs you 1`. Moving the selection down onto the heading opens it, and moving back up folds it again. At 120 by 40 the whole list fits, so every group draws open with no fold mark. Under `--ascii` the folded heading reads `+ Done 4`.

The scenario runs twice, once per executor variant: the stub variant with the shipped stand-in executor, and the external variant with real `cli-pi` bots on llmgateway `glm-5.3-flash`.

### Why This Matters

On a small terminal the finished and scheduled runs pushed the rows that need the operator, the questions and the failures, off the screen. Folding the quiet groups keeps what needs a person on one screen, and the fold opens only where the operator looks.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the quiet groups fold when the list outgrows the pane, open while selected and draw open when the list fits.
- Real user request: `Keep what needs me on one screen when the activity list gets long.`
- Prompt: `Keep what needs me on one screen when the activity list gets long.`
- Expected execution process: build the binary, make the world, park one question, run four finishing bots, open the screen at 80x12, read the list, move down onto the Done heading and back up, resize to 120x40, read the list, leave with `Ctrl+D` twice, then open the screen under `--ascii` at 80x12 and read the heading.
- Expected signals: the park prints `exit=5` and each finishing run `exit=0`; at 80x12 the list shows `Needs you 1` open and `▸ Done 4` on one line with no `✓` row under it; with the selection on the heading the line reads `❯ Done 4` and the four `✓` rows draw under it; back on the question the heading reads `▸ Done 4` again; at 120x40 `Done 4` draws with no fold mark and its four rows; under `--ascii` the folded heading reads `+ Done 4`.
- Desired user-visible outcome: the operator sees the question and the folded quiet groups on a small screen, and opens a group by moving onto it.
- Pass/fail: PASS if every expected signal holds. FAIL if a quiet group draws its rows while neither its heading nor a row of it is selected and the list outgrows the pane, if the heading never opens, or if a list that fits draws folded.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Keep what needs me on one screen when the activity list gets long.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A model that words its question differently still passes when the frame holds, because the turns check where the screen draws things, not the words.

> **The sizes matter.** Open the terminal at 80 columns by 12 rows: a terminal window resize, or under tmux `tmux resize-window -x 80 -y 12`. Twelve rows leave eight text rows inside the pane, fewer than the eleven lines the open list needs.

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
bot pb-note-1 "Write the note." "You are a test bot. Do not run tools or edit files. Reply with the one word: done"
bot pb-note-2 "Write the note." "You are a test bot. Do not run tools or edit files. Reply with the one word: done"
bot pb-note-3 "Write the note." "You are a test bot. Do not run tools or edit files. Reply with the one word: done"
bot pb-note-4 "Write the note." "You are a test bot. Do not run tools or edit files. Reply with the one word: done"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-ask >/dev/null 2>&1
"$W/pbots" run pb-ask; echo "exit=$?"
for i in 1 2 3 4; do "$W/pbots" enable "pb-note-$i" >/dev/null 2>&1; "$W/pbots" run "pb-note-$i"; echo "exit=$?"; done
# 2. Open the screen at 80 columns by 12 rows. Do turns 1 to 4, then press Ctrl+D twice.
"$W/pui"
# 3. Turn 5: the same at 80x12 under --ascii.
"$W/pui" --ascii
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the quiet group folds at 80x12

- Action: press `Alt+1` and read the Activity pane.
- Expected: `Needs you 1` draws open with the `pb-ask` row and its question, then a blank row, then `▸ Done 4` on one line.
- Expected: no `✓ pb-note` row draws while the selection is on the question.

### Turn 2 -- a selected heading opens its group

- Action: press `Down` until the selection reaches the Done heading, and read the pane.
- Expected: the heading reads `❯ Done 4` on the selection band, and the `✓ pb-note-N` rows draw under it, as many as the eight text rows hold; the rest come into view as the selection moves down.
- Action: press `Down` once more, then read the heading.
- Expected: the selection is on the first `✓` row and the heading reads `▾ Done 4`.

### Turn 3 -- leaving the group folds it

- Action: press `Up` until the selection is back on the question.
- Expected: the heading reads `▸ Done 4` again and its rows are gone.

### Turn 4 -- a list that fits draws open

- Action: resize to 120 columns by 40 rows and read the pane, then press `Ctrl+D` twice.
- Expected: `Done 4` draws with no `▸` or `▾` before it, and its four rows draw under it while the selection stays on the question.

### Turn 5 -- ASCII marks

- Action: resize back to 80x12, open the screen under `--ascii` from step 3, read the pane, then press `Ctrl+D` twice.
- Expected: the folded heading reads `+ Done 4`, and on the heading's selection it reads `> Done 4` with its rows open.


### Expected

- `exit=5` for the park and `exit=0` for each of the four runs.
- At 80x12 the Done group folds to `▸ Done 4` while the question is selected.
- A selected heading opens its group; leaving it folds it again.
- At 120x40 every group draws open with no fold mark.
- ASCII draws `+` before a folded heading.

### Evidence

Copy the Activity pane rows at 80x12 with the selection on the question, on the heading and on the first `✓` row, the pane at 120x40, and the ASCII pane. Copy the run lines with their exits. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: a quiet group draws its rows at 80x12 while the selection is outside it, the heading never opens, or the 120x40 list draws a fold mark.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never asking, naming the blocker

### Failure Triage

1. Every group draws open at 80x12: the terminal is taller than it looks, or the binary is older than this change. Read `tput lines` and rebuild with step 1.
2. The Done group lists fewer than four rows: a run is still at work or failed. Press `r` and wait, then read the run lines.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/activity-fold.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/rows.rs` | `activity_folding` measures the list against the pane, `group_open` opens a group while it is selected |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/activity.rs` | Draws a folded group as its heading line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/group_heading.rs` | `fold_line`, the heading with its fold mark |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/fold.rs` | `the_quiet_groups_draw_folded`, `a_selected_heading_opens_its_group`, `a_list_that_fits_draws_every_group_open` |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-121
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/activity-fold.md`
