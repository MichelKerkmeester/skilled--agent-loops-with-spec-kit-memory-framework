---
title: "BOT-102 -- A run that ends while you look elsewhere is marked new until you look at its bot"
description: "This scenario proves that a run which ends while the screen shows another bot marks its bot `new` in the Bots pane and counts on the Activity tab as `1 Activity (1)`, and that showing that bot clears both."
version: 1.0.1.0
---

# BOT-102 -- A run that ends while you look elsewhere is marked new until you look at its bot

This document is the execution contract for `BOT-102`. It names the world, the keys and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with two bots, opens the screen at 140 columns by 40 rows on the chat of `pb-chat`, and from a second shell runs `pb-note` by hand. Within one poll the `pb-note` line in the Bots pane ends with `new` and the tab strip reads `1 Activity (1)`. Switching the chat to `pb-note` with `Alt+J` clears the mark and the count.

The scenario runs twice, once per executor variant: the stub variant with the shipped stand-in executor, and the external variant with real `cli-pi` bots on llmgateway `glm-5.3-flash`.

### Why This Matters

A run that finished or failed while the operator was in a chat looked the same as one from last week. The mark says something happened since the operator last looked, and looking clears it, with no clock to compare.

---

## 2. SCENARIO CONTRACT

- Objective: Prove that a run ending while another bot is shown marks its bot and counts on the Activity tab, and that showing the bot clears both.
- Real user request: `Tell me which bots finished something since I last looked at them.`
- Prompt: `Tell me which bots finished something since I last looked at them.`
- Expected execution process: build the binary, make the world, open the screen on `pb-chat`, run `pb-note` from a second shell, read the Bots pane and the tab strip, press `Alt+J` until the caption on the chat pane's first row names `pb-note`, read them again, leave with `Ctrl+D` twice.
- Expected signals: the second shell prints `exit=0`; within one poll the `pb-note` line ends with `new` and the tab strip reads `1 Activity (1)`; once the chat shows `pb-note` the line has no `new` and the tab strip reads `1 Activity` with no count.
- Desired user-visible outcome: the operator sees which bot has news and the news clears once read.
- Pass/fail: PASS if the mark and the count both appear after the run and both clear once `pb-note` is shown. FAIL if either never appears, appears for `pb-chat`, or stays after `pb-note` is shown.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Tell me which bots finished something since I last looked at them.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A model that words its question or reply differently still passes when the behaviour under test holds, because the turns check what the screen does with it, not the words.

> **Keys from tmux.** A runner driving the screen through tmux sends `Alt+N` as `send-keys M-n`, `Alt+J` as `M-j` and `Alt+K` as `M-k`. A click is sent as the terminal's own mouse bytes with `send-keys -H`, as the turn that needs one spells out.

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
bot pb-chat "Answer the chat." "Reply to the chat in one short line. Do not run tools or edit files."
bot pb-note "Write the note." "You are a test bot. Do not run tools or edit files. Reply with the one word: done"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
for b in pb-chat pb-note; do "$W/pbots" enable "$b" >/dev/null 2>&1; done
"$W/pbots" chat pb-chat --message "hello" >/dev/null 2>&1; echo "exit=$?"
# 2. Open the screen at 140 columns by 40 rows. Do the turns below, then press Ctrl+D twice.
#    Turn 2 runs pb-note from a second shell with W set to the world path step 1 printed:
#    "$W/pbots" run pb-note; echo "exit=$?"
"$W/pui"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the screen opens on `pb-chat` with nothing new

- Action: run the block and wait for the first reads to land. If the caption on the chat pane's first row does not name `pb-chat`, press `Alt+J` until it does.
- Expected: the tab strip reads `1 Activity` with no count, and no line of the Bots pane ends with `new`.

### Turn 2 -- a run ends while `pb-chat` is shown

- Action: in a second shell run `"$W/pbots" run pb-note; echo "exit=$?"` with `W` set to the world path, then wait up to fifteen seconds in the screen without pressing anything.
- Expected: the second shell prints `exit=0`. The `pb-note` line in the Bots pane ends with `new` and the tab strip reads `1 Activity (1)`.

### Turn 3 -- showing the bot clears the mark

- Action: press `Alt+J` until the caption on the chat pane's first row names `pb-note`, then press `Ctrl+D` twice.
- Expected: once `pb-note` is shown its line no longer ends with `new` and the tab strip reads `1 Activity` with no count.

### Expected

- No `new` and no Activity count on the first frame.
- `new` on the `pb-note` line and `1 Activity (1)` after the run ends.
- Both gone once `pb-note` is shown.

### Evidence

Copy the frame of each turn with the Bots pane and the tab strip. Copy the second shell output with its exit. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: the mark or the count never shows, shows on the shown bot, or stays after `pb-note` is shown.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never asking, naming the blocker

### Failure Triage

1. Nothing shows after the run: the run has not ended yet. Wait one more poll, up to ten seconds.
2. The count shows on the first frame: a run ended between the first status read and the first draw. Rerun with a fresh world.
3. `pb-note` never becomes the caption on the chat pane's first row: the Bots pane is not drawn. Resize to 140 by 40.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/unseen-run-mark.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs` | `note_seen` counts every last run as seen on the first read and the shown bot's run as seen, and `unseen` compares run ids |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | The bot's first line ends with `new` while its run is unseen |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | The Activity tab counts the bots with an unseen run |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs` | `StatusLastRun.run_id` reads the status payload's run id |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-102
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/unseen-run-mark.md`
