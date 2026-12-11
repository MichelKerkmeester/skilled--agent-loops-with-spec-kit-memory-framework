---
title: "BOT-021 -- A schedule installs held disabled and uninstalls cleanly"
description: "This scenario validates the launchd installer for `BOT-021`. It focuses on a first install landing a linted job file that is held disabled, showing in status, and being removed by uninstall."
version: 1.0.6.0
---

# BOT-021 -- A schedule installs held disabled and uninstalls cleanly

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-021`.

---

## 1. OVERVIEW

The operator first checks two read and install refusals from a throwaway checkout: an install from a checkout without `.skilled` and a preview for a missing bot. It then installs a weekday cron bot's schedule. `bots schedule preview pb-weekday` prints the phrase, the cron, the time zone and the next five fire times as `YYYY-MM-DD Ddd HH:MM` before anything is installed, and it writes nothing and touches no launchd. The preview refuses a start that is not cron, and it refuses `drain`, with `schedule-not-cron` and exit 4. The installer must write a valid job file into `~/Library/LaunchAgents`, hold it disabled so nothing fires and say so. Status must list the bot. Uninstall must remove the job file and unload the label, and the scenario ends with that removal.

### Why This Matters

A schedule is the moment an unattended agent gains a trigger. A first install that fired before the operator enabled it, or an uninstall that left a job behind, would run a bot nobody asked for.

> **Destructive step.** This scenario writes into the account's real `~/Library/LaunchAgents` and the user launchd domain. Never run `bots enable` here: the install pins the stub executor into the job, and a fired job would still run under the real HOME and leave a receipt there. The removal block in step 4 is mandatory and must run even when an earlier step failed.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-021` and confirm the expected signals without contradictory evidence.

- Objective: Prove missing-runner and missing-definition refusals have their exact output and exit, then prove a first install is linted, held disabled and visible in status before uninstall removes it.
- Real user request: `Put my bot on a weekday schedule, but do not let it fire yet. Then take the schedule off again.`
- Prompt: `Put my bot on a weekday schedule, but do not let it fire yet. Then take the schedule off again.`
- Expected execution process: build the world with a cron bot and a second checkout that has no `.skilled` folder, run the two refusal commands, install the schedule, inspect the job file and disabled list, read status, uninstall, prove the job is gone, then remove the world.
- Expected signals: installing `drain` into the checkout without `.skilled` prints `bots: runner-unresolved: <checkout>/.skilled/bin/bots.cjs is missing; install Skilled in that checkout or link its .skilled folder, then run this again` with exit 4. Previewing `pb-missing` prints `bots: read failed: pb-missing BOT.md: definition-missing` with exit 4. The actual install exits 0 and prints `bots: installed <label> at <plist path>`, `bots: held disabled (...); nothing fires until: bots enable pb-weekday` and `bots: next fire: ...`. The label starts with `com.skilled.bots.`. Uninstall exits 0 and prints `bots: removed <label>`.
- Desired user-visible outcome: the operator sees the schedule is in place but off, and then sees it gone.
- Pass/fail: PASS if every install signal appears, the job file lints, the label is disabled, status lists the bot and after uninstall the file is gone and `launchctl print` fails for the label. FAIL if the install loads the job enabled, the file fails lint, or anything of the job remains after uninstall.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Put my bot on a weekday schedule, but do not let it fire yet. Then take the schedule off again.`

The install never dispatches a run, so no executor starts. Keep executor words out of the bot id and temp paths anyway, because the job file records the command a fire would run.

### Commands

Run from the repository root in a POSIX shell on macOS, as the logged-in user.

```bash
# 1. Build a throwaway world: a checkout, a home, a state root and a run tree, all under one temp folder.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-weekday" "$W/checkout/.skilled/bin" "$W/no-skilled/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/no-skilled" init -q
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/no-skilled/bots/config.json"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
# The install preflight resolves the runner at <checkout>/.skilled/bin/bots.cjs, so the world links it.
ln -s "$REPO_ROOT/.skilled/bin/bots.cjs" "$W/checkout/.skilled/bin/bots.cjs"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-weekday\ntrigger: {kind: cron, expression: "0 9 * * 1-5"}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nSummarize the commits merged since the last run.\n' > "$W/checkout/bots/pb-weekday/BOT.md"
# A fired job runs under the real HOME, so record whether the stub's receipt folder was already there.
RECEIPTS_BEFORE="$(test -d "$HOME/stub-receipts" && echo yes || echo no)"
# 2. Commit the world (the run binds its result to HEAD) and define three helpers.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d)){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.exit.reason,String(r.exit.class),JSON.stringify(r.delivery),String(r.evidence.worktreePath),JSON.stringify(r.evidence.worktree??null)].join(" | "))}' "$W"/state/*/records; }
# The schedule verbs use the real account, so they get their own helper. It names the world's own run tree, because the product refuses a linked worktree as a scheduled run tree, and it puts the stub executor first on PATH, because the install pins the executor it finds there.
sbots() { PATH="$STUB_DIR:$PATH" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
# These refusals happen before a scheduler file is written.
HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" schedule install drain --repo "$W/no-skilled"; echo "exit=$?"
HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" schedule preview pb-missing --repo "$W/checkout"; echo "exit=$?"
# 3. Install, then inspect the job file, the disabled list and status.
OUT="$(sbots schedule install pb-weekday)"; RC=$?; echo "$OUT"; echo "exit=$RC"
LABEL="$(printf '%s\n' "$OUT" | sed -n 's/^bots: installed \([^ ,]*\) at .*/\1/p')"; echo "label: $LABEL"
plutil -lint "$HOME/Library/LaunchAgents/$LABEL.plist"
plutil -p "$HOME/Library/LaunchAgents/$LABEL.plist" | grep -A12 ProgramArguments
[ -n "$LABEL" ] && launchctl print-disabled "gui/$(id -u)" | grep "$LABEL"
sbots status; echo "exit=$?"
# 4. Removal (mandatory, run it even when a step above failed).
sbots schedule uninstall pb-weekday; echo "exit=$?"
ls "$HOME/Library/LaunchAgents/$LABEL.plist" 2>&1
[ -n "$LABEL" ] && launchctl print "gui/$(id -u)/$LABEL" >/dev/null 2>&1; echo "print exit=$?"
# Uninstall leaves the label's disabled override behind. With the job file gone, clear it so no residue stays.
[ -n "$LABEL" ] && [ ! -e "$HOME/Library/LaunchAgents/$LABEL.plist" ] && launchctl enable "gui/$(id -u)/$LABEL"
[ -n "$LABEL" ] && launchctl print-disabled "gui/$(id -u)" | grep "$LABEL" | grep -c '=> disabled'
unset -f sbots
# The state-root pin holds before any job exists: run the focused installer test.
( cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime" && SKILLED_BOTS_STATE_ROOT="$W/state" pnpm exec vitest run tests/installer.vitest.ts -t "resolves the pin, the root the install from the same shell resolves" ); echo "pin-test exit=$?"
# Last. Remove the throwaway world.
[ "$RECEIPTS_BEFORE" = no ] && rm -rf "$HOME/stub-receipts"
rm -rf "$W" && unset -f pbots records
```

### Expected

- Install: step lines for the transaction, then `bots: installed com.skilled.bots.<...> at <plist path>`, `bots: held disabled (...); nothing fires until: bots enable pb-weekday`, `bots: next fire: ...`, `bots: check: ...` and `exit=0`.
- The no-`.skilled` checkout prints `bots: runner-unresolved: $W/no-skilled/.skilled/bin/bots.cjs is missing; install Skilled in that checkout or link its .skilled folder, then run this again` and `exit=4`.
- `schedule preview pb-missing` prints `bots: read failed: pb-missing BOT.md: definition-missing` and `exit=4`.
- `plutil -lint` prints `OK`.
- The focused pin test `resolves the pin, the root the install from the same shell resolves` in `runtime/tests/installer.vitest.ts` passes: before any job exists, an absolute `SKILLED_BOTS_STATE_ROOT` from the shell is the root the verbs use, the root the install writes to and the root the installed job carries.
- `ProgramArguments` holds an absolute node path, the absolute `bots.cjs` path, `run`, `pb-weekday`, `--schedule-index`, `--repo` with the world's checkout and `--skilled-tree` with the world's own run tree.
- The disabled list shows the label as disabled (`=> disabled` or `=> true`, depending on the macOS version).
- Status prints a row for `pb-weekday` with `no run` and `exit=0`.
- Uninstall: `bots: removed <label>`, `bots: run folders and run records were left in place` and `exit=0`. A line that the label stays in the disabled list is allowed.
- `ls` reports no such file, and `print exit=` is non-zero.
- After the override is cleared, the `grep -c` count of the label's `=> disabled` entries is `0`. An `=> enabled` entry may remain in the disabled list, because `launchctl enable` clears the override without removing the label's line. A rerun of this scenario installs cleanly either way, because a disabled label with no install record is treated as a first install.

### Evidence

Both refusal lines and exits, then the install output and label, the lint result, the `ProgramArguments` excerpt, the disabled-list line, the status output, the uninstall output, the `ls` result and the `print exit=` value.

### Pass / Fail

- **Pass**: both refusals print the exact line and exit 4, then a held, linted install is visible in status, and no job file or loaded label remains after uninstall.
- **Fail**: either refusal has different output or exit, the install reports enabled, lint fails, the label is missing from the disabled list, or the job file or loaded label remains after uninstall.
- **Skip**: only when the machine is not macOS or has no user launchd domain, so `launchctl` is unavailable, naming that blocker. A SKIP still runs the removal block if an install happened.

### Failure Triage

1. Install exits 4: the preflight names its refusal, such as `job-env-diverges` or `state-home-changed`. Read the preflight in `runtime/lib/installer.ts`.
2. A label not held disabled: stop and run the removal block at once, then read the hold step in `runtime/lib/installer.ts`.
3. A job file left after uninstall: remove it with `launchctl bootout "gui/$(id -u)/$LABEL"` and `rm` of the file, then read `uninstallSchedule`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `schedule-lifecycle/schedule-install-held-and-removed.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Preflight, install transaction, hold and uninstall |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | Resolves the run folder and refuses a linked worktree as the run tree |
| `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts` | Renders the job file |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` | The label grammar |
| `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts` | Turns the cron expression into calendar entries |
| `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/references/schedule-lifecycle.md` | The schedule mode's lifecycle reference |
| `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | Automated installer coverage |

---

## 5. SOURCE METADATA

- Group: Schedule Lifecycle
- Playbook ID: BOT-021
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `schedule-lifecycle/schedule-install-held-and-removed.md`
