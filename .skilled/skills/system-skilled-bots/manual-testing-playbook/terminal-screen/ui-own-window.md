---
title: "BOT-188 -- bots ui draws in the current terminal and opens a window only for a named terminal"
description: "This scenario proves that plain bots ui runs the screen in the current terminal at a desktop TTY, that a named terminal runs in place inside tmux, without a TTY, over SSH and inside a window it opened, that --terminal here and --nerd-font reach the screen, that an unknown --terminal is a usage error, and that a named terminal that is not installed exits 2 naming the ones found."
version: 1.1.0.0
---

# BOT-188 -- bots ui draws in the current terminal and opens a window only for a named terminal

This document is the execution contract for `BOT-188`. It names the cases, the exit and the arguments each must show, and it gives one bash block that drives them with a stand-in screen binary, so no window opens.

---

## 1. OVERVIEW

`bots ui` draws the screen in the terminal it was started in, whatever that terminal is, and `--terminal here` does the same. `--nerd-font` turns the icons on there, because the operator's own terminal font decides whether they can draw. A new window opens only when `--terminal` names Ghostty, WezTerm, kitty or Terminal.app, on macOS at a desktop terminal, in JetBrainsMono Nerd Font. Everywhere a window cannot be seen, a named terminal runs the screen in place too. The block puts a stand-in binary in place of the screen through `BOTS_UI_BIN`. The stand-in answers the contract check, writes the arguments it was given to a file and exits 7, so exit 7 means the screen ran in place. A pseudo-terminal from `script` stands in for a desktop TTY where a case needs one.

The scenario has one variant. It starts no bot and no executor, so the external executor that runs the block is the only one involved.

### Why This Matters

An operator who types `bots ui` in iTerm, Orca or any other terminal expects the screen there, not in another app. Scripts, tmux harnesses and remote shells run `bots ui` too. If any of them started opening windows, a harness would lose the screen it reads and a remote shell would open a window nobody sees. The in-place default and the in-place rules for a named terminal keep every one of them where it was started.

---

## 2. SCENARIO CONTRACT

- Objective: Prove plain `bots ui` runs in the current terminal at a desktop TTY, each in-place case for a named terminal runs the screen in place, the flags reach the screen, and the two refusals name what is wrong.
- Real user request: `Open the bots screen in the terminal I am in, and in a new window only when I name a terminal, never in tmux or over SSH.`
- Prompt: `Open the bots screen in the terminal I am in, and in a new window only when I name a terminal, never in tmux or over SSH.`
- Expected execution process: make the stand-in binary, run `bots ui` once per case, and print each exit and the arguments the stand-in recorded.
- Expected signals: `default: exit=7` with `--nerd-font` in its arguments, `no tty: exit=7`, `here+nerd: exit=7` with `--nerd-font` in its arguments, `unknown: exit=2` with `--terminal takes ghostty, wezterm, kitty, terminal, here`, `ssh: exit=7`, `marker: exit=7`, and `missing: exit=2` with `ui-terminal-missing: kitty is not installed; found`.
- Desired user-visible outcome: the screen draws in the terminal the operator is in, and a named terminal that is not there is named rather than skipped.
- Pass/fail: PASS if every expected signal holds. FAIL if any in-place case exits 0, which means a window was opened, or a refusal exits with another code or wording.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Open the bots screen in the terminal I am in, and in a new window only when I name a terminal, never in tmux or over SSH.`

> **No window opens.** Every case either names no terminal, has no TTY, has `--terminal here`, sets SSH or the window marker, or names a terminal that is not installed, so none of them reaches a launch. The `missing` turn needs a Mac without kitty at `/Applications/kitty.app` or `~/Applications/kitty.app`. With kitty installed, record that turn `SKIP`.

> **macOS only.** The pseudo-terminal turns use the BSD `script` that ships with macOS. Off macOS every case runs in place by design, so record those turns `SKIP`.

### Commands

Run from the repository root in a POSIX shell, inside a detached tmux session started with a clean environment.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "bots-ui 0.1.0 contract 1"; exit 0; fi\nprintf "%%s\\n" "$@" > "%s/argv.txt"\nexit 7\n' "$W" > "$W/bots-ui" && chmod +x "$W/bots-ui"
export BOTS_UI_BIN="$W/bots-ui"
# pty <cmd...>: runs a command on a pseudo-terminal with no tmux in its env, as a desktop terminal would.
pty() { env -u TMUX -u STY script -q /dev/null "$@" < /dev/null; }

# Turn 1: no TTY, even with a terminal named.
node "$BOTS_CLI" ui --terminal ghostty < /dev/null > /dev/null 2>&1; echo "no tty: exit=$?"
# Turn 2: --terminal here with --nerd-font passes the flag to the screen.
node "$BOTS_CLI" ui --terminal here --nerd-font < /dev/null > /dev/null 2>&1; echo "here+nerd: exit=$?"
grep -c -x -- '--nerd-font' "$W/argv.txt"
# Turn 3: an unknown terminal is a usage error.
node "$BOTS_CLI" ui --terminal xterm > /dev/null 2> "$W/unknown.err"; echo "unknown: exit=$?"
head -1 "$W/unknown.err"
# Turn 4: over SSH at a TTY, in place.
pty env SSH_CONNECTION="10.0.0.1 22 10.0.0.2 50000" node "$BOTS_CLI" ui --terminal ghostty > /dev/null 2>&1; echo "ssh: exit=$?"
# Turn 5: inside a window bots ui opened, in place.
pty env BOTS_UI_WINDOW=1 node "$BOTS_CLI" ui --terminal ghostty > /dev/null 2>&1; echo "marker: exit=$?"
# Turn 6: a named terminal that is not installed, at a TTY.
pty node "$BOTS_CLI" ui --terminal kitty 2>&1 | tr -d '\r' | grep -F 'ui-terminal-missing'
pty node "$BOTS_CLI" ui --terminal kitty > /dev/null 2>&1; echo "missing: exit=$?"
# Turn 7: no --terminal at a desktop TTY draws in this terminal, with the icons asked for.
pty node "$BOTS_CLI" ui --nerd-font > /dev/null 2>&1; echo "default: exit=$?"
grep -c -x -- '--nerd-font' "$W/argv.txt"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset BOTS_UI_BIN && unset -f pty
```

### Turn 1 -- no TTY

- Action: `bots ui --terminal ghostty` with stdin from `/dev/null`.
- Expected: `no tty: exit=7`.

### Turn 2 -- in place with the icons

- Action: `bots ui --terminal here --nerd-font`.
- Expected: `here+nerd: exit=7` and the count `1`, so the screen got `--nerd-font`.

### Turn 3 -- an unknown terminal

- Action: `bots ui --terminal xterm`.
- Expected: `bots: --terminal takes ghostty, wezterm, kitty, terminal, here` and `unknown: exit=2`.

### Turn 4 -- over SSH

- Action: `bots ui --terminal ghostty` at a pseudo-terminal with `SSH_CONNECTION` set.
- Expected: `ssh: exit=7`.

### Turn 5 -- inside its own window

- Action: `bots ui --terminal ghostty` at a pseudo-terminal with `BOTS_UI_WINDOW=1`.
- Expected: `marker: exit=7`.

### Turn 6 -- a terminal that is not installed

- Action: `bots ui --terminal kitty` at a pseudo-terminal with no tmux.
- Expected: `bots: ui-terminal-missing: kitty is not installed; found ` followed by the terminals this Mac has, and `missing: exit=2`.

### Turn 7 -- the current terminal by default

- Action: `bots ui --nerd-font` at a pseudo-terminal with no tmux and no `--terminal`.
- Expected: `default: exit=7` and the count `1`, so the screen ran in this terminal with `--nerd-font`.

### Expected

- Every in-place case exits with the stand-in's 7, so none of them opened a window, and plain `bots ui` at a desktop TTY is one of them.
- `--nerd-font` reaches the screen with `--terminal here` and with no `--terminal`.
- Both refusals exit 2 and name what is wrong.

### Evidence

Keep every line the block printed, and name the terminals the `missing` turn found.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: an in-place case exits 0, `--nerd-font` is missing from the arguments, or a refusal reads another code or wording.
- **Skip**: off macOS for the pseudo-terminal turns, kitty installed for turn 6, or `script` missing, naming the blocker

### Failure Triage

1. An in-place case exits 0: a window was opened. Read `inPlaceReason` in `runtime/lib/ui-window.ts` for the rule that case should have hit.
2. `here+nerd` or `default` counts 0: `uiVerb` in `.skilled/bin/bots.cjs` did not pass `--nerd-font` on.
3. `default` exits 0: plain `bots ui` opened a window. `inPlaceReason` must return `the current terminal` when `--terminal` has no value.
4. `ui-contract-mismatch`: the stand-in answers contract 1, so the CLI now speaks another. Change the number in the stand-in to the one `PAYLOAD_CONTRACT` names.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/ui-own-window.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` | `planWindow` runs in place with no `--terminal` value, and for a named terminal decides in place or a window and builds its argv |
| `.skilled/bin/bots.cjs` | `uiVerb` parses `--terminal` and `--nerd-font`, `uiOpenWindow` spawns the window detached with no shell |
| `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts` | The in-place default, each named terminal's argv, the not-installed result and every in-place case |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-188
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/ui-own-window.md`
