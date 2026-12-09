---
title: "BOT-127 -- A compact tile names its bot by the shortest leading part no other bot shares"
description: "This scenario proves that the compact bots column names each bot by its first letter where that is its own, by the first letters of its first two words where those tell two bots apart, and by a first letter and digit where two letters cannot."
version: 1.0.1.0
---

# BOT-127 -- A compact tile names its bot by the shortest leading part no other bot shares

This document is the execution contract for `BOT-127`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with five bots that never ran: `pb-alpha`, `pb-beta`, `archive`, `aria` and `digest`. The operator opens the screen at 120 columns by 30 rows on the Activity tab and reads the compact column at the left of the body. `pb-alpha` and `pb-beta` read `PA` and `PB`, `archive` and `aria` read `A1` and `A2`, and `digest` reads `D`.

The scenario runs twice, once per executor variant: the stub variant with a stand-in executor, and the external variant with a real `cli-pi` bot on llmgateway `glm-5.3-flash`.

### Why This Matters

A column of one-letter tiles named two bots that share a first letter the same, so the operator could not tell from the column which bot a glyph belonged to.

---

## 2. SCENARIO CONTRACT

- Objective: Prove each compact tile is unique among the listed bots and fits the column.
- Real user request: `Show me which bot is which in the narrow bots column.`
- Prompt: `Show me which bot is which in the narrow bots column.`
- Expected execution process: build the binary, make the world with five bots, open the screen at 120x30 on the Activity tab and read the five lines of the compact column.
- Expected signals: the compact column holds five bot lines whose tiles read `PA`, `PB`, `A1`, `A2` and `D`, one per line in some order; every line keeps its state glyph `○` in the column's last inner cell; no two lines read the same tile.
- Desired user-visible outcome: the operator tells every bot apart in the compact column.
- Pass/fail: PASS if every expected signal holds. FAIL if two tiles read the same, a tile reads one letter where another bot shares it, or a tile pushes the glyph out of the column.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me which bot is which in the narrow bots column.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for a stand-in executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access.

> **The sizes matter.** Open at 120 columns by 30 rows, inside the 107 to 131 band where the compact column draws.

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
bot pb-alpha "Answer." "You are a test bot. Reply with the one word: alpha"
bot pb-beta "Answer." "You are a test bot. Reply with the one word: beta"
bot archive "Answer." "You are a test bot. Reply with the one word: archive"
bot aria "Answer." "You are a test bot. Reply with the one word: aria"
bot digest "Answer." "You are a test bot. Reply with the one word: digest"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
for b in pb-alpha pb-beta archive aria digest; do "$W/pbots" enable "$b" >/dev/null 2>&1; done; echo "exit=$?"
# 2. Open the screen at 120x30, press Alt+1 for Activity, read the column, then press Ctrl+D twice.
"$W/pui"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the column names every bot apart

- Action: open the screen at 120 columns by 30 rows, press `Alt+1`, wait for the first read and copy the six columns at the left of the body for the bot lines.
- Expected: five bot lines whose tiles read `PA`, `PB`, `A1`, `A2` and `D`, each followed by `○` in the column's last inner cell.

### Expected

- The five tiles read `PA`, `PB`, `A1`, `A2` and `D`.
- Each line ends on its glyph inside the column.

### Evidence

Copy the column's rows. Name the variant, and for the external variant say that no run was dispatched, since the bots never run.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: two lines read the same tile, a line reads `P` or `A` alone, or a glyph falls outside the column.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. A full column of names draws instead: the window is 132 columns or wider. Resize to 120.
2. No column draws: the window is under 107 columns.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/compact-tile-prefix.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | `tile_labels` picks each label and `compact_lines` draws the column |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/column.rs` | `a_compact_tile_reads_the_shortest_unique_leading_part` |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-127
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/compact-tile-prefix.md`
