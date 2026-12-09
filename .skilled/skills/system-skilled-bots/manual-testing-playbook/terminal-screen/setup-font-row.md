---
title: "BOT-189 -- The setup check names JetBrainsMono Nerd Font and offers its install only after a yes"
description: "This scenario proves that bots setup --check --json carries a font row that passes when a JetBrainsMono Nerd Font file is in the home font folder, reads missing with the brew cask command otherwise, and that a setup without a TTY shows that command and installs nothing."
version: 1.0.1.0
---

# BOT-189 -- The setup check names JetBrainsMono Nerd Font and offers its install only after a yes

This document is the execution contract for `BOT-189`. It names the world, the row the check must print in each home, and it gives one bash block that reads them.

---

## 1. OVERVIEW

A window `bots ui --terminal <name>` opens draws in JetBrainsMono Nerd Font, and `--nerd-font` in the current terminal needs a Nerd Font there, so the setup check has a `font` row. The block makes a throwaway checkout and two throwaway homes: one with an empty file named like the Nerd Font in `Library/Fonts`, one without. It reads the row in each home, then runs `bots setup` with no TTY, which shows the commands a yes would run and stops before any change.

The scenario has one variant. It starts no bot and no executor, so the external executor that runs the block is the only one involved.

### Why This Matters

Without the font the screen's icons draw as boxes, and nothing told the operator why. The row names the font and the one command that installs it, and setup runs that command only after a typed yes.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the font row passes with the font, warns with the brew command without it, and that setup installs nothing without a yes.
- Real user request: `Tell me if the font the bots screen needs is missing, and how to get it.`
- Prompt: `Tell me if the font the bots screen needs is missing, and how to get it.`
- Expected execution process: make the checkout and the two homes, read the row in each, run setup with no TTY, and list the empty home's font folder.
- Expected signals: `without: missing brew install --cask font-jetbrains-mono-nerd-font`, `with: done`, the setup output holding `brew install --cask font-jetbrains-mono-nerd-font` and `setup-needs-tty: nothing changed` with `setup: exit=4`, and `fonts after setup: 0`.
- Desired user-visible outcome: the operator sees whether the font is there and the exact command that adds it.
- Pass/fail: PASS if every expected signal holds. FAIL if the row is absent, reads another state, or setup installs anything without a yes.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Tell me if the font the bots screen needs is missing, and how to get it.`

> **macOS only.** The row reads the macOS font folders. Off macOS it reads `unavailable`, so record the scenario `SKIP` there.

> **The system folder counts too.** The row also reads `/Library/Fonts`. When that folder holds a JetBrainsMono Nerd Font file, the `without` turn reads `done`, so record that turn `SKIP` and name the file.

> **No live state.** The world holds its own checkout, its own state root and the identity `local/bots-playbook`, and setup never reaches a step that writes outside it without a TTY.

### Commands

Run from the repository root in a POSIX shell, inside a detached tmux session started with a clean environment.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/state" "$W/without/Library/Fonts" "$W/with/Library/Fonts"
git -C "$W/checkout" init -q -b main
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$REPO_ROOT" > "$W/checkout/bots/config.json"
: > "$W/with/Library/Fonts/JetBrainsMonoNerdFont-Regular.ttf"
ls /Library/Fonts | grep -i -E 'JetBrains ?Mono.*Nerd' || echo "system folder: no Nerd Font"

# Turn 1: the row in each home.
for home in without with; do
  printf '%s: ' "$home"
  env HOME="$W/$home" SKILLED_BOTS_STATE_ROOT="$W/state" node "$BOTS_CLI" setup --check --json --repo "$W/checkout" \
    | jq -r '.steps[] | select(.id=="font") | [.state, (.detail // "")] | join(" ")'
done

# Turn 2: setup with no TTY shows the command and changes nothing.
env HOME="$W/without" SKILLED_BOTS_STATE_ROOT="$W/state" node "$BOTS_CLI" setup --repo "$W/checkout" < /dev/null > "$W/setup.out" 2>&1
echo "setup: exit=$?"
grep -n -E 'font-jetbrains-mono-nerd-font|setup-needs-tty' "$W/setup.out"
echo "fonts after setup: $(ls -A "$W/without/Library/Fonts" | wc -l | tr -d ' ')"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W"
```

### Turn 1 -- the row with and without the font

- Action: the block reads the `font` row with each home.
- Expected: `without: missing brew install --cask font-jetbrains-mono-nerd-font` and `with: done`.

### Turn 2 -- no install without a yes

- Action: the block runs `bots setup` with stdin from `/dev/null`.
- Expected: `setup: exit=4`, a line holding `brew install --cask font-jetbrains-mono-nerd-font`, the line `bots: setup-needs-tty: nothing changed`, and `fonts after setup: 0`.

### Expected

- The check carries a `font` row on macOS.
- The row passes with a Nerd Font file and warns with the brew command without one.
- Setup shows the install and runs nothing without a typed yes.

### Evidence

Keep every line the block printed and `setup.out`.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: the row is absent, reads another state or detail, setup exits 0, or a file appears in the empty home's font folder.
- **Skip**: off macOS, `jq` missing, or a Nerd Font file in `/Library/Fonts` for the `without` turn, naming the blocker

### Failure Triage

1. No `font` row: `firstRunSteps` in `runtime/lib/first-run-setup.ts` no longer lists `fontStep` after the screen step.
2. `without` reads `done`: a Nerd Font file sits in `/Library/Fonts`; the block printed its name.
3. Setup exits 0 with no TTY: the CLI's no-TTY stop in `runSetupVerb` in `.skilled/bin/bots.cjs` changed.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/setup-font-row.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | `fontStep` finds the font, plans the cask install and runs it after a yes |
| `.skilled/bin/bots.cjs` | `runSetupVerb` prints the plan and stops without a TTY |
| `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts` | The row on a fake folder, the yes, the no and a host without brew |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-189
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/setup-font-row.md`
