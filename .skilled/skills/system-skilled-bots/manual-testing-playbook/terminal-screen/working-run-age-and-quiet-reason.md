---
title: "BOT-192 -- A working run says how long it worked, a quiet run says so, and a held bot shows its age"
description: "This scenario proves that a working run's Activity row and bots-column entry state the span it has worked, that a run whose log has been still past five minutes leads its progress line with `quiet <span>`, and that a run that died while its executor child holds the bot reads `Needs a look` with the run's age on its name line."
version: 1.0.0.0
---

# BOT-192 -- A working run says how long it worked, a quiet run says so, and a held bot shows its age

This document is the execution contract for `BOT-192`. It names the world, the keys and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with two bots that each run once, so the status read knows them. The world then seeds the runtime's own live-run record: `pb-work` is a run still at work, dispatched 43 minutes ago, whose stdout log last grew six minutes ago. `pb-held` is a run that died while its executor child still works in a process group of its own. The screen reads both through the same `bots activity --json` a live dispatch feeds. With the screen open at 140 columns by 40 rows, the bots column on Chat stands `◑ Working 43m` under `pb-work`, and `◑ Needs a look` under `pb-held` with `43m` at the right end of its name line. `Alt+1` opens the Activity tab's Working group: `pb-work` carries the age `43m` and the line `quiet 6m · last output · 2.0 KB`, and `pb-held` carries `43m` and a `leftover-child` line the list cuts. The detail pane dates the selected run `working · 43m`. Two `Ctrl+D` presses leave the screen.

### Why This Matters

A working run's age used to read `now`, and a bot at work read `Working` with no span at all. A run whose output had stopped, and a run whose child outlived it, looked like work that had just begun. The row now counts from the dispatch, names the silence in the runtime's own `quiet` word, and the column says `Needs a look` where a dead run's child still holds the bot.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a working run's Activity row and bots-column entry state its worked span, a run quiet past five minutes leads its progress line with `quiet <span>`, and a dead run's leftover child reads `Needs a look` with the run's age.
- Real user request: `Tell me how long each run has worked, whether one has gone quiet, and which one still holds its bot after it died.`
- Prompt: `Tell me how long each run has worked, whether one has gone quiet, and which one still holds its bot after it died.`
- Expected execution process: build the binary, make the world, run both bots once, seed one working run and one dead run whose child still works, open the screen at 140x40, read the bots column on Chat, press `Alt+1` and `Down`, read the working row, the quiet line and the detail pane, press `Up`, read the held run's row and age, then leave with `Ctrl+D` twice.
- Expected signals: the bots column draws `◑ Working 43m` under `pb-work` and `◑ Needs a look` under `pb-held`, whose name line carries `43m`. The Activity title reads `Activity · 2 working`. `pb-work`'s row ends `43m` with `quiet 6m · last output · 2.0 KB` under it, and `pb-held`'s row ends `43m` with a second line starting `leftover-child · child pid <pid> of a run` and cut by `…`. The detail pane reads `<bot> · working` over `working · 43m`. Two `Ctrl+D` presses leave the screen.
- Desired user-visible outcome: the operator reads at a glance how long each run has worked, which run has gone quiet, and which bot a dead run's child still holds.
- Pass/fail: PASS if every line above is drawn in its turn. FAIL if a working row or column entry names no span, the quiet line is missing or names no span, the held run's name line carries no age, or the detail pane dates no working run.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Tell me how long each run has worked, whether one has gone quiet, and which one still holds its bot after it died.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **A seeded record, not a model.** The last step before the screen writes the runtime's own live-run record: one lease side file and stdout log for the working run, and one for a run that died while its child still works. No model is called. `bots activity --json` reads the record exactly as it reads a live dispatch, so the screen draws the same fields it draws from a real run.

> **The spans move with the clock.** The seed stands 43 minutes 5 seconds of work and 6 minutes 5 seconds of silence behind the screen's first read, so the first minute reads `43m` and `6m`. A read a minute later draws the next minute in both places, and the row and the column always state the same span.

> **The sizes matter.** Open at 140 columns by 40 rows. The Activity list is narrower than the pane, so it cuts the held run's `leftover-child` detail at `…`. The visible prefix is what the turn checks.

### Commands

Run from the repository root in a POSIX shell. The first block builds the binary, makes the world and opens the screen, the second removes the world.

```bash
# 1. Build the binary once, then a throwaway world.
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
# bot <id>: one quick run so the status read knows the bot; the record the screen reads is seeded below.
bot() {
  mkdir -p "$W/checkout/bots/$1"
  printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nWrite the seeded note.\nSTUB:say=seeded\n' "$1" > "$W/checkout/bots/$1/BOT.md"
}
bot pb-work
bot pb-held
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
for b in pb-work pb-held; do "$W/pbots" enable "$b" >/dev/null 2>&1; "$W/pbots" run "$b"; echo "exit=$?"; done
# Seed the runtime's own live-run record: one run at work for 43 minutes with a log still for 6,
# and one run that died while its executor child still holds the bot.
"$NODE" - "$W" <<'NODE'
const fs = require('node:fs');
const path = require('node:path');
const { spawn } = require('node:child_process');

const world = process.argv[2];
const identity = 'local/bots-playbook';
const key = encodeURIComponent(identity);
const leases = path.join(world, 'state', key, 'leases');
const runs = path.join(world, 'skilled', '.skilled', 'skills', '.state', 'system-skilled-bots', key, 'runs');
fs.mkdirSync(leases, { recursive: true });

const now = Date.now();
const dispatchedAt = new Date(now - 43 * 60_000 - 5_000).toISOString();
const quiet = new Date(now - 6 * 60_000 - 5_000);

function log(run, bytes) {
  const folder = path.join(runs, run);
  fs.mkdirSync(folder, { recursive: true });
  const file = path.join(folder, 'stdout.log');
  fs.writeFileSync(file, 'x'.repeat(bytes));
  fs.utimesSync(file, quiet, quiet);
  return folder;
}

function side(bot, run, record) {
  fs.writeFileSync(path.join(leases, `${bot}.${run}.lock.run.json`), `${JSON.stringify(record, null, 2)}\n`);
  fs.writeFileSync(path.join(leases, `${bot}.${run}.lock`), `${JSON.stringify({ owner_pid: record.ownerPid })}\n`);
}

const owner = spawn('sleep', ['3600'], { detached: true, stdio: 'ignore' });
owner.unref();
side('pb-work', 'r-work', {
  ownerPid: owner.pid,
  acquireNonce: 'playbook',
  seed: { identity, botId: 'pb-work', runId: 'r-work', dispatchedAt, evidence: { runFolder: log('r-work', 2048) } },
});

const child = spawn('sleep', ['3600'], { detached: true, stdio: 'ignore' });
child.unref();
side('pb-held', 'r-held', {
  ownerPid: 2147483646,
  acquireNonce: 'playbook',
  seed: { identity, botId: 'pb-held', runId: 'r-held', dispatchedAt, evidence: { runFolder: log('r-held', 1024) } },
  child: { pid: child.pid, pgid: child.pid, startToken: null, deadline: new Date(now + 3_600_000).toISOString() },
});

fs.writeFileSync(path.join(world, 'pids'), `${owner.pid}\n${child.pid}\n`);
console.log(`seeded: working owner ${owner.pid}, leftover child ${child.pid}`);
NODE
"$W/pbots" activity --json > "$W/activity.json"; echo "exit=$?"
"$NODE" -e '
const a = JSON.parse(require("node:fs").readFileSync(process.argv[1], "utf8"));
const now = Date.now();
for (const group of a.groups) for (const row of group.rows) if (group.id === "working") {
  const worked = Math.floor((now - Date.parse(row.at)) / 60000);
  const idle = row.progress && row.progress.lastOutputAt ? Math.floor((now - Date.parse(row.progress.lastOutputAt)) / 60000) : null;
  console.log(`working ${row.botId} ${worked}m reason=${row.reason ?? "-"} idle=${idle === null ? "-" : `${idle}m`}`);
}' "$W/activity.json"; echo "exit=$?"
# 2. Open the screen at 140 columns by 40 rows. Do the turns below, then press Ctrl+D twice.
"$W/pui"
```

```bash
# Last. End the two seeded sleepers and remove the throwaway world.
kill "$(sed -n 1p "$W/pids")" "$(sed -n 2p "$W/pids")" 2>/dev/null
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the bots column says a working run's span once

- Action: wait for the first reads to land, with the screen on Chat and no key pressed.
- Expected: the `pb-work` entry draws its name line with no age at its right edge and, under it, `◑ Working 43m`. The `pb-held` entry draws `43m` at the right end of its name line and, under it, `◑ Needs a look`.
- Expected: the column's title reads `Bots 2`.

### Turn 2 -- the Activity row counts the span and names the silence

- Action: press `Alt+1`, then `Down` until the detail pane's title names `pb-work`.
- Expected: the pane title reads `Activity · 2 working`. The `pb-work` row ends `43m`, and under it draws the one line `quiet 6m · last output · 2.0 KB`.
- Expected: the detail pane's title reads `pb-work · working` and the line under it reads `working · 43m`.

### Turn 3 -- a dead run's child needs a look, with the run's age

- Action: press `Up` so the detail pane's title names `pb-held`, then read the `pb-held` row and the bots column.
- Expected: the `pb-held` row ends `43m`, and its second line starts `leftover-child · child pid <pid> of a run`, where `<pid>` is the child the seed printed, and runs to the list's `…`.
- Expected: the detail pane reads `pb-held · working` over `working · 43m`, and the bots column keeps `43m` on the `pb-held` name line over `◑ Needs a look`.

### Turn 4 -- leave the screen

- Action: press `Ctrl+D` twice.
- Expected: the first press leaves the screen open and puts `Second Ctrl+D quits` at the status bar's right end. The second press closes the screen and the shell comes back.

### Expected

- `◑ Working 43m` under `pb-work` and `◑ Needs a look` under `pb-held`, whose name line carries `43m`.
- `Activity · 2 working`, `pb-work` with `43m` and `quiet 6m · last output · 2.0 KB`, and `pb-held` with `43m` and `leftover-child · child pid <pid> of a run` cut by `…`.
- `pb-work · working` and `pb-held · working`, each over `working · 43m`.

### Evidence

Copy the bots column at Turn 1, the whole frame at Turns 2 and 3 with the row, its second line and the detail pane, and the shell after the second `Ctrl+D`. Keep the two `run` lines and their `exit=0`, and the seed line with the owner and child pids.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: a working row or column entry names no span, the quiet line is missing or names no span, the held run's name line carries no age, the detail pane dates no working run, or the screen stays open after the second `Ctrl+D`.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, or the CLI refusing with `child-write-refused` or exit 3 because the world was built inside an AI session, naming the blocker

### Failure Triage

1. No working row: the seeded lease's owner is no longer alive, so the runtime drops the run. Rerun the seed block and open the screen again.
2. The span reads `?` or `0s`: the seeded `dispatchedAt` did not parse or stands ahead of the screen's clock. Rerun the seed block.
3. No `quiet` word: the log's last growth is not older than five minutes. The seed stands it six minutes back, but a clock that has moved on gives the next minute, never a missing word.
4. No `Needs a look` line: the leftover child's group has ended, so the runtime no longer lists the run. Rerun the seed block and read the screen again.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/working-run-age-and-quiet-reason.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs` | `working_age` and `activity_time` date a working row, `quiet` draws the `quiet <span>` word, and `progress` leaves the age out of a quiet line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | `news` chooses `Working <span>` or `Needs a look`, and `first_line` puts the held run's age on its name line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs` | `QUIET_MS`, `quiet_for` and `working_row` judge the silence and the fresh live run |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs` | Dates a working row through `activity_time` |
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` | The live row's `dispatchedAt`, `progress.lastOutputAt` and `leftover-child` reason and detail |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | `liveRunsFor` reads the lease side file's seed and progress |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | `readRunProgress` dates the log's last growth and `leftoverChildOf` finds the child of a dead run |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/activity.rs` | Pins the working row's `24s` cell |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-192
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/working-run-age-and-quiet-reason.md`
