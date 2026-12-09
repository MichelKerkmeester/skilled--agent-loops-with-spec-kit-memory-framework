---
title: "BOT-193 -- The command menu offers each waiting question as an answer entry and finds a key by its first letters"
description: "This scenario proves that a waiting item draws in the command menu as `answer` beside `<bot>: <question>`, after the commands and before the keys, that choosing the entry lands on the Inbox prompt `Alt+N` opens with nothing sent, and that typing `nw` lists an answer whose question holds the letters in a run above `Alt+N next waiting`, whose matched letters draw bold, with `Enter` armed only once an arrow picks the row."
version: 1.0.0.0
---

# BOT-193 -- The command menu offers each waiting question as an answer entry and finds a key by its first letters

This document is the execution contract for `BOT-193`. It names the world, the keys and what the screen must show, and it gives one bash block that drives the screen and reads every frame from a private tmux server.

---

## 1. OVERVIEW

The operator builds a throwaway world with one bot, `pb-digest`, and its shipped stand-in executor, which parks the decision `Can you unwrap it?`. They open the screen at 140 columns by 40 rows in a private tmux server and press `Esc` then `/`, and the command menu lists the waiting item as the `answer` entry `pb-digest: Can you unwrap it?`, standing after the command rows and before the keys. Typing `answer` narrows the menu to that entry and `Enter` lands where `Alt+N` lands: the Inbox tab, its row selected and its prompt open, with nothing sent. Typing `nw` lists the same answer because its question holds the letters inside `unwrap`, above `Alt+N next waiting`, whose `n` and `w` draw bold. `Enter` alone runs nothing until an arrow picks a row.

The scenario runs once, with the shipped stand-in executor: the bot parks its question, so no model is called.

### Why This Matters

`Alt+N` walks the waiting questions in age order, so reaching a named one takes as many presses as it stands deep, and typing a bot's name can put a verb first. The menu's `answer` entries put each question one word away and land on the prompt the walking key opens. The three ranking tiers then keep a loose first-letters guess from running a command the operator did not mean, which is why it waits for an arrow.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the menu lists each waiting question as an `answer <bot>: <question>` entry between the commands and the keys, that choosing it lands where `Alt+N` would and sends nothing, and that first letters list an entry after every run of letters, bold its matched letters and arm no row.
- Real user request: `Show me which question my bot is waiting on, and let me pick it from the command menu instead of pressing Alt+N until I reach it.`
- Prompt: `Show me which question my bot is waiting on, and let me pick it from the command menu instead of pressing Alt+N until I reach it.`
- Expected execution process: build the world with one bot whose stand-in parks `Can you unwrap it?`, park it, open the screen at 140x40 in a private tmux server, press `Esc` and `/`, read the menu, type `answer` and press `Enter`, read the prompt, press `Esc` and `Alt+N` and compare the two, read the inbox, press `Esc`, `/` and `nw`, read the list plain and with escapes, press `Enter`, press `Down` twice and `Enter`, then `Esc` and `Ctrl+D` twice.
- Expected signals: the `answer` row reads `pb-digest: Can you unwrap it?` directly under `bot` with `go to pb-digest on the Chat tab` and directly over `? help` with `Open this list of keys for the tab you are on`. `/answer` leaves `1 of 1` and an armed `❯ answer`. `Enter` lands on `2 Inbox (1)` with the prompt `Permission needed  pb-digest · <age>` and `Can you unwrap it?`. `Alt+N` opens the same prompt and the inbox line still starts `open`. `/nw` lists `answer` above `Alt+N next waiting` with `1 of 2`, the `n` of `next` and the `w` of `waiting` opening `\x1b[1m`, and `Enter` changes nothing. Two `Down` presses mark `Alt+N next waiting` under `2 of 2`, and `Enter` opens the same prompt.
- Desired user-visible outcome: the operator picks a waiting question by name from the menu, sees the same prompt the walking key opens, and sees why a first-letters guess is listed without being run by `Enter`.
- Pass/fail: PASS if every expected line holds in both the plain and the styled capture. FAIL if the `answer` entry is missing or draws among the keys, choosing it answers or lands anywhere `Alt+N` would not, `/nw` misses the answer row or ranks it below the key, a matched letter draws plain, `Enter` runs a row, or an arrow cannot arm the entry.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me which question my bot is waiting on, and let me pick it from the command menu instead of pressing Alt+N until I reach it.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bot under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **The stub parks, it never calls a model.** `STUB:decide=Can you unwrap it?` makes the shipped stand-in print the decision marker, so the park ends with `exit=5` and an open item. A park that prints `exit=0` answered instead.

> **tmux, no window.** Every key is sent and every frame read on a private tmux server whose socket and session are named `bot-193`, so the run needs no display and never touches another session. A key that follows typed text at once reads as part of a paste, so each `Enter` waits a moment after its text.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and drives every turn, the second removes the world and removes the two helpers.

```bash
# 1. A throwaway world with one bot whose stand-in parks a decision.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-digest" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nPrepare the notes.\nSTUB:decide=Can you unwrap it?\n' > "$W/checkout/bots/pb-digest/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bot"
# Two launchers: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-digest >/dev/null 2>&1; echo "exit=$?"
# The park names its item and exits 5, the code for a run waiting on a decision.
"$W/pbots" run pb-digest; echo "exit=$?"

# 2. Every tmux call names this run's own server and session, which start on no user config.
T="tmux -L bot-193 -f /dev/null"
# wait_for <text> <seconds>: polls the pane until the text shows, and prints found or missing.
wait_for() { i=0; while [ $i -lt $(( $2 * 5 )) ]; do $T capture-pane -p -t bot-193 | grep -qF -- "$1" && { echo "found: $1"; return 0; }; sleep 0.2; i=$((i+1)); done; echo "missing: $1"; return 1; }
# shot <name>: saves the pane as text and with its escapes.
shot() { $T capture-pane -p -t bot-193 > "$W/$1.txt"; $T capture-pane -p -e -t bot-193 > "$W/$1.ans"; echo "saved: $W/$1.txt"; }

# Turn 1: 140x40, the menu read with an empty filter.
$T new-session -d -s bot-193 -x 140 -y 40 "$W/pui"
wait_for "Can you unwrap it?" 20
$T send-keys -t bot-193 Escape; sleep 0.5
$T send-keys -t bot-193 -l '/'; sleep 1; shot turn1

# Turn 2: the filter names the entry, Enter lands on its prompt.
$T send-keys -t bot-193 -l 'answer'; sleep 0.6; shot turn2typed
$T send-keys -t bot-193 Enter; sleep 1; shot turn2

# Turn 3: Esc leaves the prompt, Alt+N opens the same one, and the inbox still reads open.
$T send-keys -t bot-193 Escape; sleep 0.5
$T send-keys -t bot-193 M-n; sleep 1; shot turn3
"$W/pbots" inbox; echo "exit=$?"

# Turn 4: Esc, /, nw lists the answer above the key and Enter runs nothing.
$T send-keys -t bot-193 Escape; sleep 0.5
$T send-keys -t bot-193 -l '/'; sleep 0.5
$T send-keys -t bot-193 -l 'nw'; sleep 1; shot turn4
$T send-keys -t bot-193 Enter; sleep 0.6; shot turn4enter

# Turn 5: the first Down arms the first row, the second marks the key, Enter opens the prompt.
$T send-keys -t bot-193 Down; sleep 0.4; shot turn5first
$T send-keys -t bot-193 Down; sleep 0.5; shot turn5
$T send-keys -t bot-193 Enter; sleep 1; shot turn5landed
$T send-keys -t bot-193 Escape; sleep 0.5
$T send-keys -t bot-193 C-d; sleep 0.5; shot turn5exit
$T send-keys -t bot-193 C-d; sleep 1
# The screen leaves on the second press, so its server is already gone; this ends a leftover alone.
$T kill-session -t bot-193 2>/dev/null || true
```

```bash
# Last. Remove the throwaway world and the two helpers.
rm -rf "$W" && unset -f wait_for shot
```

### Turn 1 -- the menu offers the waiting question as an answer entry

- Action: press `Esc`, then `/`.
- Expected: the menu docks at the bottom of the pane under one rule, its title line reading `Commands` at the panel's first column. The `answer` row reads `pb-digest: Can you unwrap it?`, directly under the `bot` row with `go to pb-digest on the Chat tab` and directly over the `? help` row with `Open this list of keys for the tab you are on`. The empty filter arms the menu's first row, so `run` is the only menu entry that carries the mark.

### Turn 2 -- choosing the entry lands where Alt+N would and sends nothing

- Action: type `answer`, then press `Enter`.
- Expected: while typing, the filter line reads `/answer`, the title line's right end reads `1 of 1`, and the row reads `❯ answer` beside `pb-digest: Can you unwrap it?`, armed because the filter starts the entry's own name.
- Expected: after `Enter` the menu is gone, the tab strip reads `2 Inbox (1)`, the Inbox pane's title reads `Inbox · 1 needs you`, and the answer prompt docks at the bottom: `Permission needed  pb-digest · <age>`, a blank row, `Can you unwrap it?`, then `1. Approve once`, `2. Deny` and `3. Type an answer…`, with the footer naming `Enter pick` and `Esc close`. Nothing is sent.

### Turn 3 -- Alt+N opens the same prompt, and the item still waits

- Action: press `Esc`, then `Alt+N`, then in a second shell run `"$W/pbots" inbox; echo "exit=$?"` with `W` set to the world path.
- Expected: `Esc` closes the prompt and the Inbox list draws whole again. `Alt+N` opens the same prompt the menu entry opened: `Permission needed  pb-digest · <age>` over `Can you unwrap it?`, with the same `1. Approve once`, `2. Deny` and `3. Type an answer…` choices, and the footer naming `Enter pick`.
- Expected: the second shell prints one line that starts `open`, names the item id and `pb-digest`, and carries `Can you unwrap it?` on the tab-indented line below it, then `exit=0`. Nothing has been answered.

### Turn 4 -- first letters list the entry last, bold its letters and arm nothing

- Action: press `Esc`, `/`, then type `nw`.
- Expected: the filter line reads `/nw` and the title line's right end reads `1 of 2`. The first row reads `answer` beside `pb-digest: Can you unwrap it?` and carries no mark: its question holds `nw` inside `unwrap`, so it draws in the inside-a-word tier, ahead of the key. The second row reads `Alt+N next waiting` beside `Open the next question waiting on you` and carries no mark either, because no name holds `nw` in a run and the row is listed by its first letters alone.
- Expected: read with `capture-pane -e`, the `n` of `next` and the `w` of `waiting` each open `\x1b[1m` and close it at once, while `Alt+N ` and the `ext ` between them and the `aiting` after them stay plain: every matched letter draws bold and no other letter of the entry does.
- Expected: `Enter` changes nothing. The menu stays open with the same `/nw` and `1 of 2`, no prompt opens and no row runs, because a filter that matches inside a word or by first letters arms no row.

### Turn 5 -- the arrow arms the entry, and Enter opens the prompt it names

- Action: press `Down`, `Down`, `Enter`, then `Esc`, then `Ctrl+D` twice.
- Expected: the first `Down` arms the list at its first row, so the mark draws on `answer`. The second `Down` moves it to the second row, which reads `❯ Alt+N next waiting`, and the title line's right end reads `2 of 2`.
- Expected: `Enter` closes the menu and opens the same `Permission needed  pb-digest · <age>` prompt with `Can you unwrap it?`, the landing `Alt+N` gives. `Esc` closes it, the first `Ctrl+D` draws `Second Ctrl+D quits` at the right end of the key row, and the second leaves the screen.

### Expected

- `answer` beside `pb-digest: Can you unwrap it?`, directly under `bot` with `go to pb-digest on the Chat tab` and directly over `? help` with `Open this list of keys for the tab you are on`.
- `/answer` with `1 of 1` and `❯ answer`, and `Enter` opening `Permission needed  pb-digest` / `Can you unwrap it?` on `2 Inbox (1)` with nothing sent.
- `Alt+N` opening the same prompt, and the inbox line still starting `open` with `exit=0`.
- `/nw` listing `answer` above `Alt+N next waiting`, the `n` of `next` and the `w` of `waiting` inside `\x1b[1m`, and `Enter` running nothing.
- Two `Down` presses marking `❯ Alt+N next waiting` under `2 of 2`, and `Enter` opening the same prompt.

### Evidence

Copy the menu frame of turn 1, the `/answer` frame and the prompt after its `Enter`, the prompt after `Alt+N`, the plain and escaped frames of `/nw` before and after `Enter`, the frame after the second `Down`, and the second shell's inbox line with its exit. The item id in the inbox line must be the one the park named.

### Pass / Fail

- **Pass**: every expected line above holds in the plain and the escaped capture.
- **Fail**: the `answer` entry is missing or draws among the keys, choosing it answers or lands anywhere `Alt+N` would not, `/nw` misses the answer row or ranks it below the key, a matched letter draws plain, `Enter` runs a row, or an arrow cannot arm the entry.
- **Skip**: no interactive terminal or tmux, the release binary missing at its path, or the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, naming the blocker.

### Failure Triage

1. The menu lists no `answer` row: the inbox read has not landed. Close the menu, wait one more poll, up to ten seconds, and open it again.
2. The `answer` row is listed but `Enter` runs a verb: the filter was empty, so the first command row was armed. Type the entry's own name, `answer`, before `Enter`, or press `Down` to move the mark onto it.
3. `/nw` lists `Alt+N next waiting` but not the answer row: the item's question holds no `nw` in a run. The world's question is `Can you unwrap it?`, whose `unwrap` holds it, so read `"$W/pbots" inbox` and check the question it prints.
4. `Enter` after `/nw` runs a row: a word-start match armed it. The answer's question word never counts, so the bot's name must not open with `nw`. The world's bot is `pb-digest`.
5. The matched letters draw plain: the frame was read without `-e`, which drops the bold with the rest of the escapes.
6. The second `Ctrl+D` does not leave: the first press draws `Second Ctrl+D quits` for one to two seconds, so press again while it stands.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/menu-answer-entries-and-initials.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs` | `Command::Answer`, the `answer` entries with their `<bot>: <question>` detail in oldest-first order, `initials_at` and the third ranking tier, `palette_armed` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_panel.rs` | `matched_letters` returns every matched position and the entry line bolds each one |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs` | `waiting_items` orders the entries oldest first and skips answered and pending items |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/shell.rs` | Choosing an `answer` entry closes the menu and calls `open_waiting`. The first arrow with no row armed arms the first row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs` | `open_waiting` clears the filters and selection, shows the Inbox tab and opens the item's prompt |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs` | The `bot`, `? help`, `Alt+N next waiting` and other labels and descriptions the menu lists |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | `the_menu_ranks_an_initials_hit_after_every_run_of_letters` and `an_initials_hit_waits_for_an_arrow_before_enter_runs_it` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs` | `the_menu_lists_each_waiting_item_oldest_first` and `a_menu_answer_lands_where_alt_n_would` |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-193
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/menu-answer-entries-and-initials.md`
