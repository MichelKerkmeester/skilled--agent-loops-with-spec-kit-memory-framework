---
title: "BOT-104 -- The footer leads with the key that acts on the selected row and names one exit key"
description: "This scenario proves that on the Activity tab a selected needs-you row puts `Enter answer` first on the status bar and that `Enter` opens its question, that the Inbox tab leads with `Enter open`, and that the bar is one row whose labels stand apart by spaces, with no second line under it and no `Ctrl+C exit` drawn."
version: 1.0.2.0
---

# BOT-104 -- The footer leads with the key that acts on the selected row and names one exit key

This document is the execution contract for `BOT-104`. It names the world, the keys and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with one asking bot, parks its question and opens the screen at 120 columns by 30 rows. On the Activity tab the needs-you row is selected and the status bar, the one footer row under the body, names `Enter answer` first. `Enter` opens the question. On the Inbox tab the bar names `Enter open` first. The bar names one exit key, `Ctrl+D exit`, and no second line sits under it.

Before parking the question, the operator checks a narrow Chat footer at 60 columns by 30 rows and the empty Inbox footer. Chat must keep `Enter send` and `? every key` before `Esc leave`; empty Inbox must omit `Enter open` and `↑↓ select`.

The scenario runs twice, once per executor variant: the stub variant with the shipped stand-in executor, and the external variant with real `cli-pi` bots on llmgateway `glm-5.3-flash`.

### Why This Matters

The key that answers the selected row was listed in help only, so the bar named tabs and paging but not the one key that acts. Leading with the row action shows the operator what `Enter` will do, and the bar names one exit key, `Ctrl+D exit`, while `Ctrl+C exit` stays in the help panel.

---

## 2. SCENARIO CONTRACT

- Objective: Prove that the status bar names the selected row's action first and names one exit key.
- Additional objective: Prove narrow Chat footer priorities and the empty-Inbox removal of row-action labels.
- Real user request: `Show me in the footer what Enter does on the row I am on.`
- Prompt: `Show me in the footer what Enter does on the row I am on.`
- Expected execution process: build the binary, make the world, park one question, open the screen, press `Alt+1`, select the needs-you row, read the status bar, press `Enter`, press `Esc`, press `Alt+2`, read the bar, leave with `Ctrl+D` twice.
- Expected signals: the park prints `exit=5`; on Activity with the needs-you row selected the status bar names `Enter answer` first, then `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help` and `Ctrl+D exit`, with no `·` between the pairs; `Enter` opens the prompt for `pb-ask`, and the bar names `Esc close` while the panel stands; on Inbox the bar names `Enter open` first, with the same labels after it; the bar is the screen's one bottom row, with no second line under it and no `Ctrl+C exit` drawn.
- Narrow-screen signals: at 60 columns by 30 rows the Chat footer contains `Ctrl+D exit`, `Enter send`, `? every key` and `Esc leave` in priority order, and the empty Inbox footer contains neither `Enter open` nor `↑↓ select`.
- Desired user-visible outcome: the operator reads what `Enter` does first on the footer.
- Additional desired outcome: the operator can still see the Chat send and help keys at narrow widths, and an empty Inbox does not advertise actions on rows that do not exist.
- Pass/fail: PASS if the bar names the row action first on both tabs and `Enter` opens the question. FAIL if `Enter answer` is missing or not first, if a second bar line stands under the first, or if `Ctrl+C exit` is drawn.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me in the footer what Enter does on the row I am on.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A model that words its question or reply differently still passes when the behaviour under test holds, because the turns check what the screen does with it, not the words.

> **Keys from tmux.** A runner driving the screen through tmux sends `Alt+N` as `send-keys M-n`, `Alt+J` as `M-j` and `Alt+K` as `M-k`. A click is sent as the terminal's own mouse bytes with `send-keys -H`, as the turn that needs one spells out.

Resize the terminal to 60 columns by 30 rows for the first screen session and to 120 columns by 30 rows for the second.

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
bot pb-ask "Prepare the notes.\nSTUB:decide=Ship the footer notes?" "You are a test bot. Do not run tools or edit files. Reply with exactly this one line and nothing else:\n[NEEDS-DECISION] Ship the footer notes?"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-ask >/dev/null 2>&1
# 2. Open at 60 columns by 30 rows before a question exists. Press Alt+4 for Chat, then Alt+2 for the empty Inbox, read both footer bars and press Ctrl+D twice to leave.
"$W/pui"; echo "empty ui exit=$?"
"$W/pbots" run pb-ask; echo "exit=$?"
# 2. Open the screen at 120 columns by 30 rows. Do the turns below, then press Ctrl+D twice.
"$W/pui"; echo "parked ui exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 0 -- narrow Chat and empty Inbox

- Action: resize the first screen session to 60 columns by 30 rows, press `Alt+4` to open Chat and read the footer, then press `Alt+2` to open the empty Inbox.
- Expected: Chat shows `Ctrl+D exit`, `Enter send`, `? every key` and `Esc leave` in that priority order. The empty Inbox footer omits `Enter open` and `↑↓ select`. Press `Ctrl+D` twice to leave; the UI exits 0.

### Turn 1 -- the Activity footer leads with `Enter answer`

- Action: press `Alt+1`, then `Up` or `Down` until the `pb-ask` row under the needs-you heading is selected.
- Expected: the status bar names `Enter answer` first, then `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help` and `Ctrl+D exit`, with no `·` between the pairs and no second line under the bar.

### Turn 2 -- `Enter` answers the row

- Action: press `Enter`, read the frame, then press `Esc`.
- Expected: the prompt for `pb-ask` opens with its question, and the status bar names `Esc close` while the panel stands.

### Turn 3 -- the Inbox footer leads with `Enter open`

- Action: press `Alt+2`, then `Ctrl+D` twice within two seconds. The drill of Turn 2 may already have selected the Inbox tab, so `Alt+2` can change nothing here.
- Expected: the status bar names `Enter open` first, then `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help` and `Ctrl+D exit`, with no `·` between the pairs.

### Expected

- The empty-screen UI exits 0. At 60 columns Chat keeps `Enter send` and `? every key` before `Esc leave`, and Inbox omits `Enter open` and `↑↓ select`.
- `exit=5` for the park.
- `Enter answer` first on the Activity bar and `Enter open` first on Inbox.
- `Enter` on the Activity row opens the `pb-ask` prompt.
- No second bar line, and no `Ctrl+C exit` drawn on the bar.

### Evidence

The empty Chat and Inbox footer lines with the first UI exit, the parked Activity, open-question and non-empty Inbox footer lines, the park line with its exit, and the variant.

Copy the status bar on each tab, the bar the answer panel draws while it stands, and the prompt frame. Copy the park line with its exit. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: the first label is anything but the row action, `Enter` opens nothing, a second bar line is drawn under the status bar, or `Ctrl+C exit` is drawn.
- **Narrow footer pass**: `Enter send` and `? every key` appear before `Esc leave`, and the empty Inbox does not offer `Enter open` or `↑↓ select`.
- **Narrow footer fail**: either Chat priority label disappears before `Esc leave`, or an empty Inbox displays either row-action label.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never asking, naming the blocker

### Failure Triage

1. The first label is `Alt+1..4 tabs`: the selected Activity row is not the needs-you row. Move the selection onto it.
2. `Ctrl+C exit` is drawn: the binary is older than this change. Rebuild with step 1.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/footer-row-action.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/lists.rs` | The `Enter answer` row on a needs-you Activity row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs` | `leads` marks the selected row's action, which the bar draws first |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | Chat footer labels for send, help and leave |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` | Priority fitting and empty-Inbox removal of row-action labels |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs` | `Ctrl+C exit` is listed in help only |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-104
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/footer-row-action.md`
