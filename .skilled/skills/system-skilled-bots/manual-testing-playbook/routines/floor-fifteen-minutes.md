---
title: "BOT-038 -- A cron under fifteen minutes is refused by the checker and by the install"
description: "This scenario proves that a cron start whose shortest period is under 900 seconds is refused by the checker with `routine-floor-15-minutes` and by the schedule installer's preflight, that a fifteen-minute cron is accepted and that a fourteen-minute cron is refused."
version: 1.0.5.0
---

# BOT-038 -- A cron under fifteen minutes is refused by the checker and by the install

This document is the execution contract for `BOT-038`. It names the verbs, the records and the requirement it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator writes three bots whose cron starts fire every five, fourteen and fifteen minutes. The checker refuses the five-minute and fourteen-minute bots and passes the fifteen-minute bot. The installer refuses the same two. The operator clears them, the installer accepts the fifteen-minute bot and the routines list holds only that bot.

### Why This Matters

A bot on a five-minute cron spends the operator's quota faster than they can read its output, and the refusal has to arrive before the job is written rather than after the first hundred runs. The boundary matters in both directions: a floor that refuses fifteen minutes is a floor nobody can meet, and a floor that accepts fourteen is not the floor the docs name.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the 900-second floor refuses five and fourteen minutes in the checker and in the install, and accepts fifteen.
- Real user request: `Show me the shortest schedule my bot is allowed to have, and that anything faster is rejected before it is installed.`
- Prompt: `Show me the shortest schedule my bot is allowed to have, and that anything faster is rejected before it is installed.`
- Expected execution process: build the world with three cron bots, run the checker, install each fast bot, clear them, install the fifteen-minute bot, then read the routines list.
- Expected signals: the checker prints `FAIL: routine-floor-15-minutes` for the five-minute and fourteen-minute bots and exits 1, the installer exits 4 with `bots: routine-floor-15-minutes: bots/<bot>/BOT.md:` followed by the floor detail for both, the fifteen-minute bot installs with exit 0 and the list holds one row.
- Desired user-visible outcome: the operator sees the floor enforced at the same boundary by the checker and by the install.
- Pass/fail: PASS if both fast bots are refused by the checker and by the install and the fifteen-minute bot is accepted by both. FAIL if a fast bot is accepted, the fifteen-minute bot is refused or the checker and the install disagree.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me the shortest schedule my bot is allowed to have, and that anything faster is rejected before it is installed.`

> **Recursion guard.** The command line of `bots run` and `bots drain` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Keep those words out of bot ids, temp paths and arguments, and start the commands from a plain terminal, not from inside an AI runtime session.

> **Executor stand-in.** `pbots` and `sbots` put the shipped test executor first on PATH, so `runtime: {kind: cli-codex}` resolves to a stub that never calls a model. Every bot here is refused or installed before a run is dispatched, so no executor starts.

> **Real schedule, real cleanup.** The install verbs use the logged-in account's launchd. The job's `--skilled-tree` names the world's own run tree, because the schedule verbs default the run tree to the repository the CLI lives in and refuse a linked worktree. Only the fifteen-minute bot installs, and the uninstall is mandatory even when a step above failed.

### Commands

Run from the repository root in a POSIX shell on macOS. One block, six turns.

```bash
# 1. Build a throwaway world with three cron bots and the runner link the install preflight resolves.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
CHECKER="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/checkout/.skilled/bin" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
ln -s "$REPO_ROOT/.skilled/bin/bots.cjs" "$W/checkout/.skilled/bin/bots.cjs"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
for pair in pb-five:*/5 pb-fourteen:*/14 pb-fifteen:*/15; do
  id="${pair%%:*}"; expr="${pair#*:}"
  mkdir -p "$W/checkout/bots/$id"
  printf -- '---\nid: %s\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\nroutine:\n  what: Run on a %s minute cron.\n  starts:\n    - kind: cron\n      expression: "%s * * * *"\n  does: act\n---\nRun on a %s minute cron.\n' "$id" "$expr" "$expr" "$expr" > "$W/checkout/bots/$id/BOT.md"
done
# 2. Commit the world and define two helpers.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "cron bots"
pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
# The schedule verbs default their run tree to the repository the CLI lives in, which is a linked worktree here and refused, so the helper names the world's own run tree and puts the stub executor first for the pin.
sbots() { PATH="$STUB_DIR:$PATH" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
# A fired job runs under the real HOME, so record whether the stub's receipt folder was already there.
RECEIPTS_BEFORE="$(test -d "$HOME/stub-receipts" && echo yes || echo no)"
# 3. Turn 1: the checker refuses both fast bots and passes the fifteen-minute bot.
"$NODE" "$CHECKER" "$W/checkout"; echo "exit=$?"
# 4. Turn 2: the installer refuses the five-minute bot.
sbots schedule install pb-five; echo "exit=$?"
# 5. Turn 3: the installer refuses the fourteen-minute bot.
sbots schedule install pb-fourteen; echo "exit=$?"
# 6. Turn 4: the operator clears the two refused bots, then the installer accepts the third.
rm -rf "$W/checkout/bots/pb-five" "$W/checkout/bots/pb-fourteen"
OUT="$(sbots schedule install pb-fifteen)"; RC=$?; echo "$OUT"; echo "exit=$RC"
LABEL="$(printf '%s\n' "$OUT" | sed -n 's/^bots: installed \([^ ,]*\) at .*/\1/p')" && echo "label: $LABEL"
# 7. Turn 5: the list holds only the accepted bot.
pbots routines --json; echo "exit=$?"
# 8. Turn 6: remove the schedule, which is mandatory even when a step above failed.
sbots schedule uninstall pb-fifteen; echo "exit=$?"
ls "$HOME/Library/LaunchAgents/$LABEL.plist" 2>&1
[ -n "$LABEL" ] && [ ! -e "$HOME/Library/LaunchAgents/$LABEL.plist" ] && launchctl enable "gui/$(id -u)/$LABEL"
[ -n "$LABEL" ] && launchctl print-disabled "gui/$(id -u)" | grep "$LABEL" | grep -c '=> disabled'
# Last. Remove the stub's receipts when this block created the folder, then the throwaway world.
[ "$RECEIPTS_BEFORE" = no ] && rm -rf "$HOME/stub-receipts"
rm -rf "$W" && unset -f pbots sbots
```

### Turn 1 -- the checker refuses both fast bots

- Expected: `FAIL: routine-floor-15-minutes: bots/pb-five/BOT.md: "*/5 * * * *" is under the 900-second floor` and the same line for `pb-fourteen` with `"*/14 * * * *"`.
- Expected: `PASS: routine-floor-15-minutes: bots/pb-fifteen/BOT.md: "*/15 * * * *" fires at most every 15 minutes` and `exit=1`.

### Turn 2 -- the installer refuses the five-minute bot

- Expected: `bots: routine-floor-15-minutes: bots/pb-five/BOT.md:` followed by the floor detail and `exit=4`, with no plist written for `pb-five`.

### Turn 3 -- the installer refuses the fourteen-minute bot

- Expected: `bots: routine-floor-15-minutes: bots/pb-fourteen/BOT.md:` followed by the floor detail and `exit=4`, with no plist written for `pb-fourteen`.

### Turn 4 -- the installer accepts the fifteen-minute bot

- Expected: `bots: installed com.skilled.bots.<...> at <plist path>`, `bots: held disabled (first-install); nothing fires until: bots enable pb-fifteen`, `bots: next fire: UNKNOWN`, `bots: check: ...` and `exit=0`.

### Turn 5 -- the list holds one row

- Expected: one row for `pb-fifteen` and no row for either refused bot.

### Turn 6 -- the schedule is gone

- Expected: `bots: removed <label>` and `exit=0`, then `ls` reporting no such file and a `grep -c` of `0` counting the label's `=> disabled` entries. An `=> enabled` entry may remain in the disabled list.

### Expected

- `FAIL: routine-floor-15-minutes: ...` for `pb-five` and for `pb-fourteen`, and `exit=1` from the checker.
- `bots: routine-floor-15-minutes: bots/<bot>/BOT.md:` with the floor detail and `exit=4` on the installs of `pb-five` and `pb-fourteen`.
- `exit=0` on the fifteen-minute install.
- One row in the routines list.
- No plist and no disabled override left behind.

### Evidence

The checker's two `FAIL:` lines and its `PASS:` line with the exit, both install refusals with their exits, the whole install output for the accepted bot, the routines JSON and the two cleanup checks.

### Pass / Fail

- **Pass**: both fast bots are refused by the checker and by the install, and the fifteen-minute bot is accepted by both.
- **Fail**: a fast bot is accepted, the fifteen-minute bot is refused, the checker and the install disagree or the job is left behind.
- **Skip**: only when `node` or `git` is unavailable, when `launchctl` is missing because the host is not macOS, or when the `schedule` verb is missing from the CLI's verb table, naming the missing piece and phase 002 as the blocker.

### Failure Triage

1. The checker passes `pb-five`: the floor check is missing from the checker. Read the cron branch in `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`.
2. The checker passes `pb-fourteen`: the period is computed as fifteen for a fourteen-minute cron. Read the period calculation and confirm it uses the gap between consecutive slots.
3. The checker refuses `pb-fifteen`: the comparison is strict where it should be inclusive. Read the 900-second comparison.
4. The installer accepts a fast bot: the installer's checker call is skipped or its exit code ignored. Read the preflight in `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`.
5. The checker and the install disagree: both call the same floor function over the same expression, so a disagreement means the two read different files. Confirm the checkout holds the same bots for both commands.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `routines/floor-fifteen-minutes.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | Owns the routines and schedule verbs |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Refuses the sub-floor cron as a checker invariant |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | Computes the shortest period |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Runs the checker in its preflight and refuses before it writes the job |

The floor and the skipped slot are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md:175].

---

## 5. SOURCE METADATA

- Group: Routines
- Playbook ID: BOT-038
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `routines/floor-fifteen-minutes.md`
