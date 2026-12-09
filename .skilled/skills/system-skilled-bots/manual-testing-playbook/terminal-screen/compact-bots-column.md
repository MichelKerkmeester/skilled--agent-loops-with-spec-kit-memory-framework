---
title: "BOT-122 -- From 107 columns the bots column draws one line per bot beside the detail pane"
description: "This scenario proves that from 107 to 131 columns the bots column draws in a compact form six columns wide, one line per bot with its tile and the glyph of what it asks, in attention order, while the list and its detail pane stay beside it, that 106 columns draw no column, that 132 columns draw the full column, and that a click on a compact tile shows that bot."
version: 1.0.2.0
---

# BOT-122 -- From 107 columns the bots column draws one line per bot beside the detail pane

This document is the execution contract for `BOT-122`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with one asking bot `asker` and one bot that finishes, `noter`, runs both and opens the screen at 107 columns by 30 rows. At the body's left edge a narrow pane six columns wide lists the two bots, one line each: the asking bot first with its tile on the selection band and the `●` glyph, then the finished bot. The Activity list and the detail pane still stand beside it. At 106 columns the column is gone and the list and detail keep their places; at 132 columns the full column with names returns. With the mouse on, a click on the second tile shows `noter`.

The scenario runs twice, once per executor variant: the stub variant with the shipped stand-in executor, and the external variant with real `cli-pi` bots on llmgateway `glm-5.3-flash`.

### Why This Matters

Between 107 and 131 columns the screen used to draw no bots column at all, so the operator lost the at-a-glance view of every bot on the common laptop widths. The compact column keeps one glyph per bot there without taking the detail pane away.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the compact column draws from 107 columns, keeps the detail pane, orders the bots by attention and takes a click.
- Real user request: `Show me all my bots at a glance on a laptop-width terminal.`
- Prompt: `Show me all my bots at a glance on a laptop-width terminal.`
- Expected execution process: build the binary, make the world, park one question, run the finishing bot, open the screen with `--mouse` at 107x30, read the left columns and row 1, resize to 120x30, 106x30 and 132x30 reading the same rows, resize back to 120x30, click the second tile, read the detail pane title, then leave with `Ctrl+D` twice.
- Expected signals: the park prints `exit=5` and the run `exit=0`. At 107x30 row 1 starts `      │ ╭─ Activity` and carries `╭─ asker · 1 needs you ─`. Row 2 starts `   A ●│` with the `A` on the selection band (`[A]` under mono) and row 3 `   N  │`. At 120x30 the same. At 106x30 row 1 starts ` ╭─ Activity` with no six-column pane. At 132x30 row 1 starts `   Bots 2`. After a click on the `N` tile the detail pane's rule names `noter`.
- Desired user-visible outcome: the operator sees every bot as one tile and glyph on a laptop-width terminal and still reads the selected row's details.
- Pass/fail: PASS if every expected signal holds. FAIL if no column draws at 107 to 131 columns, the detail pane disappears while the compact column draws, a column draws at 106, or a click on a tile shows another bot.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me all my bots at a glance on a laptop-width terminal.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A model that words its question differently still passes when the frame holds, because the turns check where the screen draws things, not the words.

> **The sizes matter.** Open the terminal at 107 columns by 30 rows: a terminal window resize, or under tmux `tmux resize-window -x 107 -y 30`. The compact column draws from 107 columns to 131, the full column from 132.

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
bot asker "Prepare the notes.\nSTUB:decide=Ship the pane notes?" "You are a test bot. Do not run tools or edit files. Reply with exactly this one line and nothing else:\n[NEEDS-DECISION] Ship the pane notes?"
bot noter "Write the note." "You are a test bot. Do not run tools or edit files. Reply with the one word: done"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable asker >/dev/null 2>&1
"$W/pbots" run asker; echo "exit=$?"
"$W/pbots" enable noter >/dev/null 2>&1
"$W/pbots" run noter; echo "exit=$?"
# 2. Open the screen at 107 columns by 30 rows with the mouse on. Do turns 1 to 5.
"$W/pui" --mouse
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the compact column at 107x30

- Action: press `Alt+1` and read rows 1 to 4.
- Expected: row 1 starts `      │`, a six-column pane with no title and no box, only its thin rule at its right edge, then one blank column and `╭─ Activity`, and its right part carries `╭─ asker · 1 needs you ─`.
- Expected: row 2 starts `   A ●│`, the `A` on the selection band because the main pane shows `asker`, and row 3 starts `   N  │`, the bot at rest with no glyph.

### Turn 2 -- 120 columns keep the compact column

- Action: resize to 120x30 and read rows 1 to 3.
- Expected: the same six-column pane and the same two lines; the detail pane is still drawn.

### Turn 3 -- 106 columns draw no column

- Action: resize to 106x30 and read row 1.
- Expected: row 1 starts ` ╭─ Activity` and still carries the `asker` detail pane; no six-column pane draws.

### Turn 4 -- 132 columns draw the full column

- Action: resize to 132x30 and read rows 1 to 3.
- Expected: row 1 starts `   Bots 2`, the column's caption with no box around it, and the column names `asker` and `noter` beside their tiles.

### Turn 5 -- a click on a tile

- Action: resize to 120x30, click the `N` on row 3 of the compact column, read row 1, then press `Ctrl+D` twice.
- Expected: the detail pane's rule names `noter`, and the `N` tile now stands on the selection band.


### Expected

- `exit=5` for the park, `exit=0` for the run.
- At 107 and 120 columns the six-column compact pane lists `A ●` then `N`, beside the list and the detail pane.
- At 106 no column, at 132 the full `Bots 2` column.
- A click on the `N` tile shows `noter`.

### Evidence

Copy rows 1 to 4 at 107x30, 120x30, 106x30 and 132x30, and row 1 after the click. Copy the run lines with their exits. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: no column draws at 107 or 120 columns, the detail pane is gone while the compact column draws, a column draws at 106, or the click shows another bot.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never asking, naming the blocker

### Failure Triage

1. No column at 120 columns: the binary is older than this change, or the status read has not landed. Rebuild with step 1, or press `r` and wait.
2. The click does nothing: the screen was opened with `--no-mouse`, `TERM=dumb`, or a stdout that is not a terminal, or the terminal does not report clicks.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/compact-bots-column.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs` | `compact_column` and `column_width`, the widths the column takes |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | `compact_lines` and `compact_bot_at` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/frame.rs` | `split_body`, the body split by the column's width |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | The click on a column line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/column.rs` | `from_107_columns_the_compact_column_draws`, `below_107_columns_no_column_draws`, `a_click_on_a_compact_tile_shows_its_bot` |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-122
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/compact-bots-column.md`
