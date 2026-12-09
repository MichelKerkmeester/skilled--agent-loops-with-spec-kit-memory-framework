---
title: "BOT-120 -- The screen draws three bands, titled panes and a status bar of keys"
description: "This scenario proves that the screen draws a tab strip with the active tab on a chip and the read age at its right end, every pane inside a thin rounded rule with its title on the top edge, and a status bar that names only keys, with the counts on the pane titles and the strip, at 132x30, 80x24 and under mono and ASCII."
version: 1.0.1.0
---

# BOT-120 -- The screen draws three bands, titled panes and a status bar of keys

This document is the execution contract for `BOT-120`. It names the world, the sizes and what each band must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with one asking bot, parks its question and opens the screen at 132 columns by 30 rows. The first row is the tab strip: the brand, the four tabs with the one in use on a solid accent chip, and the read age at the right end. Under it the bots column stands open on the page behind one thin rule, with its caption on its first row. The Activity pane and the detail pane each stand in a thin rounded rule with a title on the top edge, one blank column apart. The last row is the status bar, which names the keys that act now and nothing else: the ask is counted on the strip's `2 Inbox (1)` and on the Activity title, never on the bar. The operator resizes to 80 by 24, opens the selected row's page with `d`, and opens the screen again under `NO_COLOR=1` and under `--ascii`.

The scenario runs twice, once per executor variant: the stub variant with the shipped stand-in executor, and the external variant with real `cli-pi` bots on llmgateway `glm-5.3-flash`.

### Why This Matters

The screen used to draw five bands: a top bar, a rule, the body, a status row with a needs-you notice and two footer lines, so one question was counted in three places and the frame had no edges between its parts. Three bands with titled panes put every count where its pane is, keep the last row for the keys, and give a pane an edge a reader can see without colour.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the three bands, the pane titles and the status bar of keys, at a wide and a common size and under mono and ASCII.
- Real user request: `Show me the screen's frame: where the tabs, the panes and the keys stand, and where the counts went.`
- Prompt: `Show me the screen's frame: where the tabs, the panes and the keys stand, and where the counts went.`
- Expected execution process: build the binary, make the world, park one question, open the screen at 132x30, press `Alt+1`, read the three bands, resize to 80x24, read them again, press `d`, read the page's title, press `Esc`, leave with `Ctrl+D` twice, then open the screen under `NO_COLOR=1` and under `--ascii` and read the first two rows.
- Expected signals: the park prints `exit=5`. Row 0 reads ` bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat` with `read <age> ago` at its right end. Row 1 carries `Bots 1`, `╭─ Activity · 1 needs you ─` and `╭─ pb-ask · 1 needs you ─` at 132x30. The last row starts `Enter answer` and holds no `needs you`. At 80x24 the bots pane and the detail pane are gone and the Activity title stays. After `d` the rule reads `pb-ask · 1 needs you` and the first text row is the question. The first `Ctrl+D` draws `Second Ctrl+D quits` at the bar's right end. Under `--ascii` the pane corners draw `+` and the sides `|`.
- Desired user-visible outcome: the operator finds the tabs on the first row, each pane by its title and the keys on the last row.
- Pass/fail: PASS if every expected signal holds. FAIL if a needs-you notice or a working count draws on the last row, a pane draws without its rule or title, or a band draws in another band's row.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me the screen's frame: where the tabs, the panes and the keys stand, and where the counts went.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A model that words its question differently still passes when the frame holds, because the turns check where the screen draws things, not the words.

> **The sizes matter.** Open the terminal at 132 columns by 30 rows: a terminal window resize, or under tmux `tmux resize-window -x 132 -y 30`. The bots pane draws from 132 columns, and the detail pane from 100.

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
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-ask >/dev/null 2>&1
"$W/pbots" run pb-ask; echo "exit=$?"
# 2. Open the screen at 132 columns by 30 rows. Do turns 1 to 4, then press Ctrl+D twice.
"$W/pui"
# 3. Turn 5: open the screen in mono, read rows 0 and 1, press Ctrl+D twice; then the same under --ascii.
NO_COLOR=1 "$W/pui"
"$W/pui" --ascii
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the tab strip at 132x30

- Action: press `Alt+1`, then `Up` or `Down` until the `pb-ask` row under `Needs you 1` is selected, and read row 0.
- Expected: row 0 reads ` bots`, then `1 Activity`, `2 Inbox (1)`, `3 Routines` and `4 Chat`, with `1 Activity` on a solid accent chip, and its right end reads `read <age> ago`, where the age is a few seconds.
- Expected: no rule row draws under the strip: row 1 already holds the bots column's caption and the panes' top rules.

### Turn 2 -- three titled panes and a bar of keys

- Action: read row 1 and the last row.
- Expected: row 1 carries the bots column's caption `Bots 1` and two top rules, `╭─ Activity · 1 needs you ─` and `╭─ pb-ask · 1 needs you ─`, each closed with `╮`. The column's thin `│` rule stands one blank column before the Activity rule, and one blank column stands between the two panes.
- Expected: the detail pane's first text row is the question `Ship the pane notes?` (on the external variant the model's question), because the bot and what it does now stand on the rule.
- Expected: the last row starts `Enter answer` and names `Alt+1..4 tabs`, `/ commands`, `? help` and `Ctrl+D exit`; it holds no `needs you`, no `Alt+2 → inbox` and no `working`.

### Turn 3 -- 80x24 keeps the Activity pane alone

- Action: resize to 80 columns by 24 rows and read rows 0, 1 and the last row.
- Expected: row 0 still holds the four tabs and the read age; row 1 is `╭─ Activity · 1 needs you ─` across the width, with no bots pane and no detail pane; the last row still starts `Enter answer`.

### Turn 4 -- the page names its bot on its rule

- Action: press `d`, read row 1 and row 2, press `Esc`, then press `Ctrl+D`.
- Expected: row 1 reads `╭─ pb-ask · 1 needs you ─`, row 2 holds the question, and the last row reads `d/Esc close` and `Ctrl+D exit`.
- Expected: after `Esc` and the first `Ctrl+D`, `Second Ctrl+D quits` stands at the right end of the last row; the second `Ctrl+D` leaves.

### Turn 5 -- mono and ASCII keep the edges

- Action: from step 3, open the screen under `NO_COLOR=1`, read rows 0 and 1, leave with `Ctrl+D` twice; open it under `--ascii`, read rows 0 and 1, leave the same way.
- Expected: under `NO_COLOR=1` no cell carries a colour, the active tab's label is bold, and every pane keeps its rule and title.
- Expected: under `--ascii` the panes' corners draw `+`, their sides `|` and their rules `-`, and no byte at or above 0x80 draws.

### Expected

- `exit=5` for the park.
- Row 0 holds the brand, the tabs with `2 Inbox (1)` and the read age.
- The pane titles carry the counts, and the last row holds only keys, a toast or the exit hint.
- At 80x24 one Activity pane, after `d` the page titled with its bot.
- Mono keeps the rules and a bold active tab; ASCII draws `+`, `|` and `-`.

### Evidence

Copy rows 0, 1 and the last row at 132x30 and at 80x24, rows 1 and 2 of the page, the last row with `Second Ctrl+D quits`, and rows 0 and 1 of each of the two step 3 launches. Copy the park line with its exit. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: a count or notice draws on the last row, a pane draws without its rule or title, the strip draws a rule under it, or the ASCII frame draws a box glyph.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never asking, naming the blocker

### Failure Triage

1. Row 1 is a line of `─` under the tabs and the last three rows carry a notice and two footer lines: the binary is older than this change. Rebuild with step 1.
2. The Activity title reads `Activity · 1 row` with no `needs you`: the inbox read has not landed or the question was answered. Press `r` and wait.
3. No bots pane at 132 columns: the window is narrower than it looks. Read `tput cols`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/crisp-panes.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/frame.rs` | The three bands: tab strip, body and status bar |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | The strip, the accent chip and the read age at its right end |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/rule.rs` | The rounded rule with the title on its top edge |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | Panes on the page, the detail pane and the page lifting their first line onto the rule |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | The status bar: keys at the left, a toast, failure or exit hint at the right |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes.rs` | `vr_04_the_activity_title_holds_the_counts_the_bar_drops` and the frame tests |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-120
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/crisp-panes.md`
