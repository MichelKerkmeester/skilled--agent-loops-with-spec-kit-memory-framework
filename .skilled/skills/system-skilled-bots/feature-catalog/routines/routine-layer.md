---
title: "Routine layer"
description: "Lets one block in a BOT.md say what the bot is for, when it starts, whether it acts or only tells and when it is done, with a fifteen-minute cron floor, an until check that decides completion and a stop at the repository's fatigue threshold, ten failed runs by default."
trigger_phrases:
  - "routine layer"
  - "bots routines"
  - "routine block"
  - "until outcome"
version: 1.0.6.0
---

# Routine layer

## 1. OVERVIEW

Lets one block in a BOT.md say what the bot is for, when it starts, whether it acts or only tells and when it is done, with a fifteen-minute cron floor, an until check that decides completion and a stop at the repository's fatigue threshold, ten failed runs by default.

An author writes the schedule and the definition of done in one place instead of two, and the operator reads every routine in the checkout from one verb. A routine that fires too often is refused before a job is written, and a bot that fails every run stops itself and asks one question instead of filling the state root with records nobody reads.

---

## 2. HOW IT WORKS

### The block

A `routine` block carries six keys: `what`, `starts`, `does`, `until`, `until_check` and `continue`, the number of runs, from 1 to 10, queued in a row while the `until_check` still fails. `what` is one non-empty sentence naming the job. `starts` holds one start, several cron starts or one cron start beside one event start, each parsed by the same trigger parser a `trigger` key uses. Several cron starts merge into the one job the installer writes, the first one is the trigger, and the 15-minute floor is read over their merged slots, while two or more cron starts beside any other start are refused `routine-starts-multiple-cron`. A cron start beside an event start is the poll start: the event start stays the trigger and the cron start is when the ClickUp intake polls for a status move it missed, with `bots intake listen clickup --team <id>`, and it never runs the bot by itself. `does` is `act` or `tell`. `until` is the outcome in the author's words and `until_check` is the one command that measures it.

One source decides when a bot runs, so a routine beside a `trigger` key is refused `routine-trigger-conflict`. Every other defect comes back as a named refusal rather than a throw, so the checker reports every bad file instead of stopping at the first: an unknown key, an empty `starts` list, a second start that is neither one more cron start nor the one event start beside a single cron start, a cron that is not the first start and a `does` value outside the two allowed ones.

### Act or tell

`does: act` keeps the delivery the file declares. `does: tell` sends nothing anywhere, so it maps to local-only delivery, and a `delivery` key beside it has nothing to name and is refused `routine-tell-with-targets`.

### The outcome

`until` is prose. It is printed and never reaches a shell, so a shell metacharacter in it is refused `routine-until-shell-metacharacters` rather than escaped. `until_check` needs the `until` it measures, so a check with no outcome is refused `routine-until-check-without-outcome`.

After a completed run the runner runs `until_check` in the bound checkout, or in the identity's state folder when the checkout is gone, with the precheck's own environment and timeout. Exit 0 is the outcome reached: the run record carries `until.met` true, `untilMetAt` is stamped in the bot's routine state file and the `completed` switch is set. A check that exits non-zero, times out or cannot spawn records `met` false and writes nothing, so a failed check never stops a bot and never clears an outcome already recorded. A later run of a completed bot is refused `routine-completed` with exit 4. A run with a terminal record also writes its `lastRunId`, `lastRunAt` and `lastRunOutcome` to the routine state file, and a refusal with no failure class never becomes the last run.

### The fifteen-minute floor

A cron start may not fire more often than every 900 seconds. The checker refuses a shorter period as `routine-floor-15-minutes` and names the expression, and the installer runs the same checker in its preflight, so a sub-floor cron is refused before a job is written. The floor binds every cron trigger, with or without a routine block.

### Fatigue at the threshold

The repository's `fatigueThreshold` in `bots/config.json` failed runs in a row switch a bot off, ten by default. The setting must be a positive integer and any other value is refused `fatigueThreshold-invalid`. The streak is derived from the run records newest first on every read and never stored, because a stored count would be a second truth beside the records. A parked run and a run refused before dispatch are not failures, and a refusal that carries no failure class is skipped so a stop between two failures leaves both counted. A run dispatched at or before the instant the operator last enabled the bot does not count.

The failure that reaches the threshold writes one needs-you item asking `This bot failed <n> runs in a row, most often <reason>. Enable it again?`, records `fatiguedAt` and the item id in the routine state file and sets the `disabled` switch. The notice lands first, so a stop between the writes leaves something the operator can see. A later run is refused `routine-fatigued` rather than `disabled`, because the disabled check reads the record to tell the two apart. `bots enable` answers the item with the fixed text `enabled`, writes `enabledAt`, clears the fatigue record and the switch, and only runs dispatched after that instant count toward the next streak.

### The routines verb

`bots routines` lists every bot in the checkout that carries a routine block, one tab-separated row each: the bot id, the routine's `what`, the first start phrased for a person, `does`, the outcome, when the outcome was reached, the switch it reads as and `streak <n>`. `bots routines --json` prints the same rows as one document carrying `botId`, `what`, `starts` with their summaries, `does`, `until`, `untilMetAt`, `failureStreak`, `nextFireAt`, `lastRun`, `lastFire`, `missed` and `switch`, and the payload contract stays 1. Each of the four clock keys may be null. `nextFireAt` is the ISO instant of the next fire of the installed, unheld schedule, and null for a start that is not cron, an `event` start among them, or a schedule that is not installed or held. `lastRun` is `{runId, at, outcome}` with an outcome of `completed`, `failed`, `refused` or `awaiting-decision`. `lastFire` is `{scheduledAt, firedAt, latenessSeconds, latenessClass}`. `missed` is `{count, first, last}`, the slots the last fire stood in for and never ran.

A start is phrased as `by hand`, `on commit`, `on queue <name>`, `on <source> <events>` for an event start, such as `on clickup taskStatusUpdated`, `every 6h`, `every 15m`, `daily 09:00` or `weekdays 09:00`, and a cron the table cannot phrase prints a dash rather than a guess. The switch reads `fatigued`, `disabled`, `completed`, `paused` or `enabled`, the first that applies. A bot with no routine block is not a row, and an empty checkout prints `bots: no routines` with one teaching line under it and exits 0. A routine state file that does not read prints `bots: read failed: routine state <id>` on stderr while its row still prints, with `unknown` where the time the outcome was met would be. When a read failed and no row prints, no empty line prints.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/bin/bots.cjs` | Script | The `routines` verb and the `enable` path that answers the fatigue notice and restarts the streak |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | Shared | The six keys, the parse refusals, the trigger render, the start phrase, the delivery mapping and the 900-second floor |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts` | Shared | The routine state file, the last run, the until outcome, the derived failure streak, the fatigue stop and the local-only failure notice |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Shared | Refuses a routine beside a trigger and derives the trigger from the first start |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Shared | Runs the until check after a completed run, refuses a completed or fatigued bot and evaluates fatigue after a failure |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Shared | Runs the checker in its preflight, so a sub-floor cron is refused before the job is written |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Script | The checker invariant that refuses a sub-floor cron and passes a fifteen-minute one |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/routine.vitest.ts` | Vitest | The trigger render, the floor, the tell mapping and every parse refusal by name |
| `.skilled/skills/system-skilled-bots/runtime/tests/routine-state.vitest.ts` | Vitest | The state file at 0600, the last run, the until outcome, the streak, the fatigue item, the failure notice and the enable |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts` | Vitest | The until check after a completed run, the completed and fatigued refusals and the fatigue evaluation |
| `.skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts` | Vitest | The routine block carried on the definition and the trigger conflict |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Vitest | The routines verb in both forms, the damaged state file and the usage refusal |
| `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts` | Vitest | The floor invariant through the checker |
| `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | Vitest | The install refused `routine-floor-15-minutes` before a job is written |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/routine-block-renders.md` | Manual playbook | The block rendered on the verb and the two conflicts refused by name |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/cron-start-fires-at-computed-slot.md` | Manual playbook | A computed cron slot that parses, installs, fires and writes a record |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/until-outcome-completes.md` | Manual playbook | The until check that decides the completed switch |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/floor-fifteen-minutes.md` | Manual playbook | The floor enforced at the same boundary by the checker and the install |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/fatigue-after-ten-failures.md` | Manual playbook | Ten failures, the notice, the refusal and the enable that clears all three |

---

## 4. SOURCE METADATA

- Group: Routines
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `routines/routine-layer.md`

Related references:
- [../scheduling/cron-translation.md](../scheduling/cron-translation.md) - the cron expression a start carries
- [../operator-loop/stop-switches.md](../operator-loop/stop-switches.md) - the switches a routine reads as
- [../operator-loop/needs-you-items.md](../operator-loop/needs-you-items.md) - the fatigue notice the operator answers
