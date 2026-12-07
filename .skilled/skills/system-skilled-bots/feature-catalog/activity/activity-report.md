---
title: "Activity report"
description: "Shows what every bot is doing, grouped into needs you, working, scheduled, done, stopped, failed and recurring, with the actor and the run on every row."
trigger_phrases:
  - "activity report"
  - "bots activity"
  - "what every bot is doing"
  - "activity groups"
version: 1.0.5.0
---

# Activity report (bots activity)

## 1. OVERVIEW

Shows what every bot is doing, grouped into needs you, working, scheduled, done, stopped, failed and recurring, with the actor and the run on every row.

A roster member reads one screen instead of opening a run folder per bot, and the same seven groups in the same order are what the terminal screen draws. `bots activity --json` prints the same read as one document, so a script and a person see one payload.

---

## 2. HOW IT WORKS

### The seven groups

`bots activity` prints its rows under seven group ids in one fixed order: `needs_you`, `working`, `scheduled`, `done`, `stopped`, `failed` and `recurring`. The ids and their titles come from one list, so the text form and the JSON form cannot disagree about what a group holds or where a row belongs. A group with no rows is left out, so an empty read prints `bots: no activity` rather than seven headings with nothing under them.

A retired identity draws nothing at all, because activity has no `--all` flag.

### Where a row comes from

Each group is fed by one source.

| Group | Source |
|---|---|
| `needs_you` | An open needs-you item whose expiry has not passed |
| `working` | A lease side file whose owner process is alive and whose run has no record yet. A lease that records its owner's start token counts only while the process under that pid started at that time |
| `scheduled` | A queued request not yet claimed, and the next fire of each installed, unheld cron schedule |
| `done` | A run record with no refusal and no exit class |
| `stopped` | A run record whose refusal carries no exit class |
| `failed` | A run record that carries an exit class |
| `recurring` | The same next fire a `scheduled` row names |

A parked run draws no row of its own, because its open item draws the `needs_you` row. An answered or expired item draws none. A lease whose owner is gone draws none, and neither does a lease whose run already has a record. A schedule that is held draws neither a `scheduled` nor a `recurring` row. One unheld schedule draws both, at the same instant.

### The row

Every row carries the same ten fields whatever its group: `botId`, `identity`, `state`, `at`, `actor`, `runId`, `schedule`, `reason`, `detail` and `progress`. `state` always equals the id of the group the row sits in. `at` is the instant the row is about, which is the dispatch time of a run, the creation time of an item, the enqueue time of a request or the next fire of a schedule. `schedule` is set only on a schedule row and holds the phrase for its start, such as `every 6h`, `daily 09:00` or `weekdays 09:00`, and is null when the expression cannot be phrased. `reason` says why the row is where it is in the runtime's own words, such as a failed run's refusal cause or `no-update` for a quiet completed run, `detail` adds what the reason alone does not say, and `progress` holds a live run's output size, last output time and last event, read from its log and never its text. Each is null where it does not apply.

Rows inside a group are ordered by `at` first, then by identity, bot id and run id, so the order never depends on the order the sources were gathered in. `scheduled` and `recurring` read oldest first, because the next fire is what a reader acts on. The other five read newest first.

### The actor

`actor` names the person a run belongs to, and it is a name and nothing else, never a path and never a credential. Resolution takes the first source that gives a name: an explicit `--as`, then the operator pinned into a scheduled job's environment, then the OS user. The pinned name counts only on a scheduled fire, so a shell that exports the same variable cannot claim the operator's name. An explicit name that fails the pattern is refused rather than quietly replaced, because a caller who typed a name must learn that it was rejected.

A name is one leading letter or digit, then up to 63 more of letters, digits, dot, underscore and hyphen. Case is significant, so `Ada` and `ada` are two different actors. A run record written before records named anyone reads back as null rather than as a guess, and a `needs_you` row takes the actor of the run that parked on its item.

### The two forms

The text form prints one heading line per group, then one tab-separated line per row. A null actor or run id prints `-`, and `schedule`, `reason` and `detail` print only when they are set. `bots activity --explain <bot>` prints that bot's rows as sentences that say why each is where it is, and `bots: no activity for <bot>` when it has none. `bots activity --json` prints one document with a `version` of `1` and a `groups` array, each group carrying its `id`, its `title` and its `rows`.

The read refreshes the status index on the way, so a run that ended after the last build shows at once and no rebuild is needed. A read deletes nothing of its own; the one exception is the first read on a state root with no index, which builds the index and applies retention the way `bots status --rebuild` does.

`bots activity` takes no id and no `--all`, and either one is refused at exit 2. An index refusal exits 1 and names the rebuild. A repository config refusal exits 4.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/bin/bots.cjs` | Script | The `activity` verb, its `--json` and `--explain <bot>` options and the empty read |
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` | Shared | The seven groups, the row shape, the grouping rules and the text form |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Shared | Gathers the index snapshot, the live leases, the queued requests and the next fires |
| `.skilled/skills/system-skilled-bots/runtime/lib/actor.ts` | Shared | The name pattern and the three sources a name resolves from |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Shared | The run rows and item rows the read groups |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | Shared | The phrase a schedule row prints for its start |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts` | Vitest | The group order, the empty read, the one data set, the refresh on read and every row source |
| `.skilled/skills/system-skilled-bots/runtime/tests/live-run-token.vitest.ts` | Vitest | A lease whose pid is alive under another start time draws no working row, and a tokenless lease keeps the pid rule |
| `.skilled/skills/system-skilled-bots/runtime/tests/actor.vitest.ts` | Vitest | The three sources, the pinned name on an unscheduled run and the refused names |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Vitest | The verb through the CLI, the two refusals and the payload keys |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/activity-groups-seven-ids.md` | Manual playbook | The seven ids in one fixed order and the ten row fields |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/actor-on-answer-and-record.md` | Manual playbook | The actor on the record and on the activity row |

---

## 4. SOURCE METADATA

- Group: Activity
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `activity/activity-report.md`

Related references:
- [../status/status-and-inbox-report.md](../status/status-and-inbox-report.md) - the status report and the inbox the read shares
- [../status/status-index.md](../status/status-index.md) - the index the read groups
- [../runs/run-record-and-result-ledger.md](../runs/run-record-and-result-ledger.md) - the record that carries the actor
