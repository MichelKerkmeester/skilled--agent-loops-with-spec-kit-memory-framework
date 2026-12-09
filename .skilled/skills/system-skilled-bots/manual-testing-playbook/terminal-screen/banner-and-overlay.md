---
title: "BOT-045 -- Every bound key is drawn in the frame that binds it"
description: "This scenario proves that the status bar names `Alt+1..4`, `↑↓ select`, `/ commands` and `Ctrl+D`, that the Inbox status bar names `Enter open` first, that the answer panel names `↑↓ move`, `1-9 pick`, `t type`, `n deny`, `y approve once` and `Esc close` and the command menu names `Enter select` and `Esc close`, with `n deny` drawn before any approve key, and that the tab strip holds the four tabs."
version: 1.0.9.0
---

# BOT-045 -- Every bound key is drawn in the frame that binds it

This document is the execution contract for `BOT-045`. It names the verbs, the records and the requirement it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator runs the crate's render-keys test, which draws each frame into a test backend and asserts that every bound key appears in it. The test draws every row of the key table at 80x24, draws the too-small row at 30x7 and asserts each chat status bar fits inside the 80 columns it draws into. The operator runs the panes test, which asserts the four tabs. The operator then searches the source for the status bar strings the tests assert.

### Why This Matters

A key the operator cannot see is a key they will not press, and a key they find by accident is one they press without knowing what it does. Drawing `n deny` before any approve key is the difference between a refusal the operator can find and one they discover after approving something. The width bound matters because the status bar drops a label by priority when the line does not fit, and it drops it exactly when the operator has the least room to read it.

---

## 2. SCENARIO CONTRACT

- Objective: Prove every bound key is drawn in its frame at 80x24 and at the too-small size, and the tab strip holds four tabs.
- Real user request: `Show me every key the screen binds is on the screen, and that the four tabs are there.`
- Prompt: `Show me every key the screen binds is on the screen, and that the four tabs are there.`
- Expected execution process: run the render-keys test, run the panes test, then search the source for the status bar and overlay strings.
- Expected signals: both tests pass, the source search finds the four status bar labels, the `Enter open` label, the seven overlay labels with `n deny` before `y approve once`.
- Desired user-visible outcome: the operator sees a screen whose every key is written where they will look for it.
- Pass/fail: PASS if both tests pass and every named label is present in the source. FAIL if a test fails, a label is missing or `n deny` is drawn after an approve key.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me every key the screen binds is on the screen, and that the four tabs are there.`

> **No tty.** The render-keys test draws into a test backend rather than a terminal, so every assertion here runs from a pipe with no terminal.

> **No live state.** The fake CLI at `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/bots` prints the payloads under `tests/fixtures/payloads/`, so no test reads a live state root.

### Commands

Run from the repository root in a POSIX shell. One block, five turns.

```bash
# 1. Turn 1: run the render-keys test.
REPO_ROOT="$(git rev-parse --show-toplevel)"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
cargo test --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml" --test render_keys; echo "exit=$?"
# 2. Turn 2: run the panes test, which asserts the four tabs.
cargo test --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml" --test panes; echo "exit=$?"
# 3. Turn 3: compare the status bar labels against the fixed list.
printf '%s\n' 'Alt+1..4' '↑↓ select' '/ commands' 'Ctrl+D' | sort > "$W/bar.txt"
rg -o 'Alt\+1\.\.4|↑↓ select|/ commands|Ctrl\+D' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/src" | cut -d: -f2- | sort -u > "$W/bar-seen.txt"
diff "$W/bar.txt" "$W/bar-seen.txt"; echo "exit=$?"
# 4. Turn 4: compare the Inbox status bar and the two overlays against the fixed list, then read the order the overlay draws its keys in.
printf '%s\n' 'Enter open' '↑↓ move' '1-9 pick' 't type' 'n deny' 'y approve once' 'Esc close' 'Enter select' | sort > "$W/overlay.txt"
rg -o 'Enter open|↑↓ move|1-9 pick|t type|n deny|y approve once|Esc close|Enter select' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/src" | cut -d: -f2- | sort -u > "$W/overlay-seen.txt"
diff "$W/overlay.txt" "$W/overlay-seen.txt"; echo "exit=$?"
rg -n 'label: "n deny"|label: "y approve once"' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/overlay.rs"; echo "exit=$?"
# 5. Turn 5: read the tab labels in the tab strip.
rg -n '\(Tab::(Activity|Inbox|Routines|Chat), "' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs"; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W"
```

### Turn 1 -- every bound key is drawn

- Expected: `test result: ok` for `render_keys` and `exit=0`, with every row of the key table drawn at 80x24, the too-small row drawn at 30x7 and each chat status bar inside the 80 columns it draws into.

### Turn 2 -- the four tabs are drawn

- Expected: `test result: ok` for `panes` and `exit=0`, with the shell frames carrying the tab strip at both sizes.

### Turn 3 -- the status bar names the four navigation labels

- Expected: `diff` prints nothing and `exit=0`, so the source holds exactly `Alt+1..4`, `↑↓ select`, `/ commands` and `Ctrl+D` and no other label in that shape.

### Turn 4 -- the Inbox status bar and both overlays name their keys

- Expected: `diff` prints nothing and `exit=0`, so the source holds exactly `Enter open`, `↑↓ move`, `1-9 pick`, `t type`, `n deny`, `y approve once`, `Esc close` and `Enter select`.
- Expected: the `n deny` row sits above the `y approve once` row in the key table, so the refusal is drawn first.

### Turn 5 -- the tab strip names the four tabs

- Expected: four matches, one per tab, in the order activity, inbox, routines, chat.

### Expected

- `test result: ok` on both tests.
- Both `diff` runs printing nothing with `exit=0`.
- `Enter open`, `↑↓ move`, `1-9 pick`, `t type`, `n deny`, `y approve once`, `Esc close` and `Enter select` each present, with `n deny` listed above `y approve once`.
- Four tab labels in the documented order.

### Evidence

Both `cargo test` outputs with their exits, both `diff` exits with their empty output, the two overlay rows in table order and the four tab matches.

### Pass / Fail

- **Pass**: both tests pass and every named label is present in the source with `n deny` drawn first.
- **Fail**: a test fails, a label is missing, `n deny` is drawn after an approve key or the tab order differs.
- **Skip**: only when `cargo` is unavailable, when `.skilled/skills/system-skilled-bots/runtime/bots-tui` is missing because phase 003 has not landed, or when the `render_keys` test file is absent, naming the missing piece and phase 003 as the blocker.

### Failure Triage

1. `error: manifest path ... does not exist`: phase 003 has not landed. Read the crate list in the phase 003 spec.
2. `no test target named render_keys`: the test file is missing. Read the phase 003 file table.
3. The test fails at 80x24: a key-table row's label is not drawn in its frame. Read the view that draws that row's context and add the label.
4. The test fails at 30x7: the too-small frame draws more than the resize line. Read the too-small branch and draw the resize line alone.
5. A chat status bar is wider than 80 columns: the status bar draws a label it cannot hold. Read the chat status bar labels and shorten the line.
6. `n deny` is absent: the overlay draws the approve keys only. Read the overlay builder and draw the refusal first.
7. The tab order differs: the tab list is built from a map. Read the tab constant and make it a fixed list.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/banner-and-overlay.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` | Draws one frame per message |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/` | Holds the tab and overlay state the frame reads |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | The test-backend assertions that every bound key is drawn |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes.rs` | One buffer snapshot per pane per state at both sizes |

The four tabs and the palette keys are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/spec.md:205]. The drawn-key rule is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/spec.md:207].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-045
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/banner-and-overlay.md`
