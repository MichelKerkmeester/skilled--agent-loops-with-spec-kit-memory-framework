---
title: "Bot Status and Inbox"
description: "How to read installed bots, last runs, deliveries, activity, routines and the needs-you inbox through the bots CLI, and which status flags only the operator runs."
trigger_phrases:
  - "bot status"
  - "bot inbox"
  - "which bots are installed"
importance_tier: normal
contextType: reference
version: 1.0.15.0
---

# Bot Status and Inbox

`bots status`, `bots activity`, `bots inbox` and `bots routines` answer what the bots did, what they are doing and what they need. This reference names all four verbs, their flags and their exit codes.

---

## 1. OVERVIEW

### Purpose

Give the status mode the four read verbs and the flags that change what they show, so a status answer never needs a write.

### When to Use

- Listing installed bots, their last run and its delivery.
- Reading what every bot is doing now, grouped by state.
- Reading each routine bot's start, outcome, switch and failure streak.
- Reading open and expired needs-you items.
- Naming the rebuild step when the status index looks stale.

---

## 2. VERBS

| Command | Shows | Run by the status mode |
|---------|-------|------------------------|
| `bots status` | Every installed bot, its last run and delivery, and open needs-you items, read from the status index, then one `listener` line per configured channel and one `quarantined` line per identity and quarantine reason | Yes |
| `bots status --json` | The same rows as JSON, with a top-level `listeners` array, a top-level `quarantined` array and a closing `checkout` object that names this checkout's identity and bots | Yes |
| `bots inbox` | Open and expired needs-you items | Yes |
| `bots inbox --json` | Open and expired needs-you items as one JSON document | Yes |
| `bots inbox --all` | Also the answered items, with who answered and the scope, and ` grant <grant-id>` after the scope when a standing grant answered the item | Yes, read only |
| `bots status --rebuild` | Rebuilds the index from the run records first | No: it writes, so name it for the operator |
| `bots status --all` | Also shows identities hidden with `--unregister` | Yes, read only |
| `bots activity` | What every bot is doing in seven groups (needs you, working, scheduled, done, stopped, failed and recurring), from the status index brought up to date on read, live leases, queued requests and installed schedules | Yes |
| `bots activity --json` | The same groups as one JSON document | Yes |
| `bots routines` | Every bot with a routine block: its start, what it does, its outcome, the switch it reads as and its failure streak | Yes |
| `bots routines --json` | The same rows as one JSON document | Yes |
| `bots runs` | Every run record under the state root, newest first, one tab-separated line per run: the dispatch instant, identity, bot, run id, exit reason, a `duration <n>m` or `duration -` column and a `cost $<n>` or `cost -` column | No: this mode's Bash grant covers only the status reads, so name it as the operator's command |
| `bots runs --json` | The same runs as one document with `version`, `runs` and `skipped` | No: the same grant, so name it for the operator |
| `bots ui` | The interactive terminal screen, drawn from the four read verbs' payloads | No: the operator runs it in a terminal |

Each verb takes `--repo <path>` for the consumer checkout. A row can also report a missing checkout, a changed runner path that needs a reinstall, or a run folder that vanished. `bots status` and `bots activity` bring the index up to date on every read, so a run that ended after the build shows without `--rebuild`. A read of an existing index applies no retention, but the first read on a state root with no index builds it and applies retention the way `bots status --rebuild` does.

`bots runs` writes nothing and stays open inside a bot run. An unknown cost reads `cost -` and never `$0`, a record that does not read is named on stderr as `bots: <path> did not read and was left out`, and with no run it prints `bots: no runs recorded` and `A run appears here once a bot has run.`

A `bots status` row ends with `branch <name>` when the last run recorded a branch and `worktree <path>` when it ran in a worktree, after every part the row already shows, and it ends with `duration <n>m` after those parts when the last run measured its elapsed minutes, at most one decimal, such as `duration 2.5m`. `bots status --json` carries the same facts as `lastRun.branch`, `lastRun.worktreePath` and `lastRun.durationMinutes`, the first two a string or null and the last a number or null. A run on a detached HEAD records no branch, so its row shows neither part.

A `bots status` report also prints one `listener <identity> <channel> up since <instant>` or `listener <identity> <channel> down` line for each channel the identity's `channels/config.json` names, after the bot and item rows. A listener is up while its listen lease names a process that is alive and started since boot, and `since` is the instant that lease took. A listener job is a channel's, not a bot's, so it never shows as a bot row. `bots status --json` carries the same facts in a top-level `listeners` array of `{identity, channel, state, since}`, where `state` is `up` or `down` and `since` is `null` while it is down.

After the listener lines and before the notes, the report prints one line per identity and quarantine reason, tab-separated: `quarantined <identity> <reason> <count> <id,id,...>`. A reason file that does not read groups under `reason-unreadable`. `bots status --json` carries the same facts in a top-level `quarantined` array of `{identity, reason, count, requestIds}`, followed by the `checkout` object.

A `bots inbox` item line carries three columns after the bot id: the grant's kind, its rung and its scope. A scope not yet granted reads `-`, and an item with no grant reads `-` in all three. For example:

```text
open	20261125T211204Z-7c1e9a40	hello	post	kind	-	created 2026-11-25T21:12:04.000Z	expires 2026-11-26T21:12:04.000Z
```

`bots inbox --json` carries the same object as a `grants` key on each item row, or `null` when the item has no grant. `grants.kind` is the kind of action the question asks about, not the item's review `kind`.

`bots inbox --json --with <names>` answers several reads in one process. The names are a comma list of `status`, `activity` and `routines`, each at most once, and the document holds `version` and a `parts` object with `inbox` first and the names as given after it, each part carrying the `code`, `stdout` and `stderr` that verb's own `--json` call would give, so a part that fails keeps its own code and its stderr line. The terminal screen answers one refresh with this call, and a request that is not `--json`, that carries `--all`, that names no part, that names another word or that names one part twice is refused at exit 2 with nothing on stdout.

### The Routines Row

`bots routines` reads each bot's definition under `bots/<id>/BOT.md` and prints one tab-separated line per bot that carries a routine block. The columns are the bot id, the routine's `what`, the start phrase, `does`, the `until` outcome or `-`, the time that outcome was met or `-`, the switch and `streak <n>`.

The start phrase is the first start's summary. A cron start reads `every 6h`, `every 15m`, `daily 09:00` or `weekdays 09:00`. It reads `-` when the table cannot phrase its expression. A git-hook start reads `on commit`, a queue start reads `on queue <name>`, an event start reads `on <source> <events>`, such as `on clickup taskStatusUpdated`, and a manual start reads `by hand`.

The switch is one of five words, the first that applies: `fatigued` when the failure stop switched the bot off, `disabled` when the operator switched it off, `completed` when the `until` outcome was met, `paused` when the operator paused it and `enabled` otherwise.

The failure stop counts the bot's failed runs in a row against `fatigueThreshold` in `bots/config.json`, a positive integer that defaults to 10, and that many failures switch the bot off. Any other value refuses the read `fatigueThreshold-invalid`. The one item it raises asks `This bot failed <n> runs in a row, most often <reason>. Enable it again?`, naming the reason the bot failed most often in the streak. A refusal is not a failure and never counts, and a success or `bots enable` starts a new streak.

`bots routines --json` prints one document with `version` and a `routines` array. Each row carries `botId`, `what`, `starts`, `does`, `until`, `untilMetAt`, `failureStreak`, `nextFireAt`, `lastRun`, `lastFire`, `missed` and `switch`. Each entry in `starts` carries `kind` and `summary`, plus `expression` on a cron start, `name` on a queue start or `source`, `events` and `field` on an event start. `summary` is the phrase the row prints. It is `null` when the table cannot phrase a cron expression.

Each row also carries four keys between `failureStreak` and `switch`, and each may be null. `nextFireAt` is the ISO instant of the next fire of the installed, unheld schedule, and it is null for a start that is not cron, an `event` start among them or a schedule that is not installed or is held. `lastRun` carries `runId`, `at` and `outcome`, where the outcome is `completed`, `failed`, `refused` or `awaiting-decision`. `lastFire` carries `scheduledAt`, `firedAt`, `latenessSeconds` and `latenessClass`. `missed` carries `count`, `first` and `last`, the slots the last fire stood in for and never ran, and it is null when the fire record holds no summary.

The verb reads the state root and never creates one, so a bot with no state yet is a bot whose routine has not run, which is a row and not an error. The routine state file holds `untilMetAt`, `fatiguedAt`, `fatigueItemId`, `enabledAt`, `lastRunId`, `lastRunAt` and `lastRunOutcome`, and the last three are written after every run. A refusal that carries no failure class never becomes the last run, because it never ran. A routine state file that does not read prints `bots: read failed: routine state <id>` on stderr, and that row prints `unknown` in the column for the time the outcome was met, with its switch taken from the switches alone, so it never claims an outcome was reached. A `BOT.md` that does not read prints `bots: read failed: <id> BOT.md: <reason>` and gives no row. When a read failed and no row prints, the verb prints no empty line.

### Exit Codes

Every read verb exits 0 when it printed its rows and 2 when the argv is wrong. Beyond those two:

| Verb | 1 | 4 |
|------|---|---|
| `bots status` | A status module did not load, or the index could not be read or built | The repository config or identity was refused |
| `bots activity` | A status module did not load, or the activity report failed | The repository config or identity was refused |
| `bots inbox` | The needs-you folder could not be listed | The repository config or identity was refused |
| `bots routines` | A routine module did not load | The repository config or identity was refused |

Under `--json`, every exit 4 in this table and a status index or activity report failure at exit 1 write one JSON object on stderr with `version`, `reason`, `class` and `detail`, and no prose line. The test `runtime/tests/cli-json-error.vitest.ts` pins that shape.

An inbox that cannot be listed is not an empty inbox, so that read exits 1 with `bots: read failed: the needs-you folder (<error>); open items may be hidden` rather than printing the empty line. An item file that does not read prints `bots: read failed: item <id>`, and the inbox then prints no empty line. The empty lines are `no bots and no open needs-you items` for `bots status`, `bots: no activity` for `bots activity`, `bots: no open or expired needs-you items` for `bots inbox` and `bots: no routines` for `bots routines`, each at exit 0. Under each empty line but the activity one sits one teaching line: `A bot appears here once it has run or its schedule is installed.` for status, `A bot that needs an answer appears here.` for the inbox and `A routine is the four-part block in a BOT.md: what it does, when it starts, whether it acts or tells, and when it is done.` for routines.

### The Terminal Screen

`bots ui` opens the interactive screen. It is the operator's verb and never the status mode's, because it takes over the terminal and answers items from the Inbox tab. It exits 4 when the crate is absent, the binary is not built or the binary speaks another payload contract, 1 when the binary does not start, and otherwise the screen's own exit code. At a terminal and outside a bot run, a missing binary first offers `cargo build --release --locked`, and only a typed `yes` runs it. It passes `--mono` when `NO_COLOR` is set and `--ascii` when `--ascii` is given. [`terminal-screen.md`](./terminal-screen.md) carries its keys, glyphs, panes, payloads and size floor.

---

## 3. BOUNDARY

The four read verbs read the consumer checkout and the state root, and none of them writes. `--rebuild` rewrites the status index under the user-level state root and applies retention, which deletes run folders and closed needs-you items past their bounds, and `--unregister <owner/name>` hides an identity's rows and deletes nothing. `--unregister` prints `bots: <owner/name> unregistered: <n> row(s) hidden from status; nothing was deleted`, and the count comes from the same rows a status read draws, so an installed bot that never ran counts too. With no status index yet it prints `bots: <owner/name> unregistered: its rows are hidden from status; no status index exists yet, so none were counted; nothing was deleted`. Neither flag is run from the status mode. Answering an inbox item is a run action: use `bots answer` through the run mode.
