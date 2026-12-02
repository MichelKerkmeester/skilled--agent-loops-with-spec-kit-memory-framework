---
title: "Implementation Summary"
description: "Built state of phase 14: a polling bot resumes from its cursor, the intake reconciles by poll under one key, and a routine holds several cron starts."
trigger_phrases:
  - "trigger extensions implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions"
    last_updated_at: "2026-12-02T12:00:00Z"
    last_updated_by: "018-014-orchestrator"
    recent_action: "Closed the unit after the round two review"
    next_safe_action: "The reviewer re-checks the three round two fixes, then the coordinator merges"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-014-trigger-extensions"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 014-trigger-extensions |
| **Status** | Complete |
| **Completed** | 2026-12-02 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The build is done and passed its round two review on 2026-12-02. A cron bot with `cursor: true` gets `SKILLED_BOT_CURSOR`, the value of the last `[CURSOR] <value>` line its last completed run printed, and a cursor file that does not read refuses the fire `cursor-unreadable` instead of being replaced. The ClickUp intake polls on each bot's poll start with `bots intake listen clickup --team <id>`, keeps only the status entries entered after its cursor and enqueues them under the key `clickup:status:<task_id>:<entered_ms>` the webhook leg also claims, so one status move runs once. A routine takes several cron starts or one cron start beside one event start. Its cron starts merge into one job, the 15-minute floor is read over the merged slots, and `bots schedule preview`, status, activity and routines all show the merged next fire.

### Phase 14: trigger-extensions

A polling bot resumes from its cursor, the intake reconciles by poll under one key, and a routine holds several cron starts. The phase gives the operator more ways to start a run without a new actor: a poll cursor, a reconcile leg that shares the webhook's key and several cron starts.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts`, `state-root.ts`, `runner.ts` | Modified | The `cursor` key, the bot cursor file with its fail-closed read and the cursor hand-off and store |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts`, `cron-translator.ts`, `slot-accounting.ts`, `installer.ts`, `status.ts` | Modified | Several cron starts, their merged translation and floor, the merged slot accounting, `schedule.expressions` in the install record and the merged next fire |
| `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts`, `event-poll-clickup.ts`, `plist-render.ts` | Modified and created | The shared status-entry key, the poll leg and its floor, the ClickUp poll fetcher, its cursor and schedule, and the intake job's `--team` |
| `.skilled/bin/bots.cjs` | Modified | `--team` on `intake listen` and `schedule install`, the poll loop in the intake and the merged `schedule preview` |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Modified | The caller namespace admits `SKILLED_BOT_CURSOR` by name |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` and one fixture | Modified | The checker accepts several cron starts and reads the floor over them |
| `.skilled/skills/system-skilled-bots/assets/bot-template.txt` | Modified | The `cursor` key and the three start shapes |
| `.skilled/skills/system-skilled-bots/runtime/tests/`, sixteen files | Modified | One named test per row, plus one test per review finding |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `assets/architecture-map.html`, `runtime/lib/README.md`, three feature catalog pages and two mode references | Modified | The surface pages and the map, every `[planned: trigger-extensions]` tag now `[built: trigger-extensions]` |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/`, seven files | Modified | The cursor files, the shared key, the install record's `team` and `schedule.expressions`, the new refusals and re-anchored citations |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Vibe deepseek-flash workers wrote the code, tests and pages in waves of up to four, with `cli-pi` taking a run whose provider failed. The orchestrator briefed, verified, gated and committed each wave, and wrote by hand only the edits the Deviations table names. Two Fable 5.2 medium reviews read the diff: round one returned revise with 2 P1 and 11 P2, every one fixed in its own commit, and round two returned pass with 3 P2, each fixed in its own commit. `evidence/review.md` holds every row.

Base: c794be3a0e7482113102506b3b3e514a98461ed2

T000 ran on 2026-12-01 in the worktree cut from `system-skilled-bots` at that commit. 018.017 merged as `e96dc2fa237` and 018.010 merged as `c794be3a0e7`, and both are ancestors of the base. The Measured Behavior check still shows the gap: `rg -c 'routine-starts-multiple-cron' .skilled/skills/system-skilled-bots/runtime/lib/routine.ts` prints `1`.

Parked at open, by the hold table of the parent `spec.md`:

| Parked brief | What frees it |
|--------------|---------------|
| T002, the cursor in `definition.ts`, `state-root.ts` and `runner.ts` | 018.011 and 018.013 merged |
| T004, the merged cron entries in `installer.ts` | 018.011 and 018.013 merged |
| T005, `bot-check.cjs`, its fixtures and `bot-template.txt` | 018.011 and 018.013 merged |
| The `records.md` brief of T007, Z1 and Z5 | The surface set |

018.011 and 018.013 merged into the worktree at `0f586d11c8f`, which freed T002, T004 and T005, and the surface set reached this unit with it.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | `bot-definition.md` is `$SK/skilled-bot-creation/references/bot-definition.md` | The plan's bare name sat after `$SK/assets/`, but the file lives in the packet's `references/` folder: `ls $SK/bots-author/references/bot-definition.md` exits 0 at `ba5e43cfd1b` |
| 2 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 3 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |

The build recorded these deviations at the surface stop, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 4 | The orchestrator ran T000 itself rather than through a worker | It is a merge check, one gap check and one `Base:` line |
| 5 | T003 lifts the one-start rule for one cron start beside one event start now, and the lift for cron beside cron waits for T005 | Lifting it now turns the parked checker fixture `routine-starts-multiple-cron/` into a pass, and `bot-check.vitest.ts` maps that fixture to `definition.routine-starts-multiple-cron`. Both files are T005's, parked by the hold table |
| 6 | `slot-lister.ts` and `slot-accounting.ts` are unchanged so far | `listSlots` already lists the slots of every entry of one translation once, and `schedulePeriodSeconds` measures the merged translation `translateCronStarts` returns. `recordScheduledFire` still reads the trigger's one expression, so a fire at a second start's slot reads late until the runner passes every expression, which lands with T004 |
| 7 | The workers changed lines 1 to 416 of `event-intake.ts` only in place and appended the poll leg after them | The contract pages cite those lines by number, and the surface set is not this unit's yet. `git diff -U0 c794be3a0e7 -- <event-intake.ts>` shows three one-line hunks and one append at line 417 |
| 8 | No task builds the concrete ClickUp fetcher or the job that runs the poll on the cron cadence | The poll leg takes the fetch as a seam and the cadence is a parsed start. The wiring needs `installer.ts` and `bots.cjs`, which T004 and the surface turn hold |
| 9 | Real ClickUp poll fetcher and its cron wiring, operator decision (2026-12-01) | The operator answered item 8 with "Build fetcher in 014 now". T008 builds the fetcher module and its tests at once, and T009 wires the cron start into the intake job with T004 and the surface turn. The coordinator records it as Q053 in the parent decision record at the merge |
| 10 | The orchestrator wrote the T009 brief points into `tasks.md` by hand | They were written before the coordinator's Vibe-first rule of 2026-12-01 and are seven lines. Every later doc write in this unit goes to a worker |
| 11 | The deep-loop caller namespace in `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` admits `SKILLED_BOT_CURSOR`, a file outside the Files to Change table | D1 hands the cursor in that variable, and the gate refused every caller-named key outside `UTCP_CONFIG_FILE` and `SKILLED_BOT_SECRET_*`, so the second fire of the WF-15 test failed `runner-error` until the regex took the one key. The orchestrator made the two-line edit by hand, since a brief would take longer |
| 12 | The bot cursor file and the ClickUp poll cursor file both carry `schemaVersion: 1`, and a file of another version reads as no cursor | `contracts/versioning.md` rule 3 asks it of every new state file. The review fix turn made a file of another version or a damaged file fail closed instead, see row 21 |
| 13 | The checker reads the 15-minute floor over a poll start too, the cron start beside an event start | D4 measures the floor over every cron start of a routine. A poll start under 15 minutes now fails `routine-floor-15-minutes` where it passed before |
| 14 | `bots schedule preview` lists the merged slots of several cron starts | The semantic pair 014 with 004 in the parent spec's Review rule. `bots.cjs` is in the surface set this turn held |
| 15 | `bots.cjs`, `plist-render.ts`, `cli-intake.vitest.ts`, `cli-run.vitest.ts`, `state-root.vitest.ts`, `slot-accounting.vitest.ts` and `definition.vitest.ts` changed beside the Files to Change table | T009's brief names the plist argv, the CLI flag and the runner's slot accounting, and each new export got its test in its own module's file |
| 16 | `status.ts` and the activity read still take the next fire from the install record's first cron expression | Closed in the review fix turn. The install record now carries `schedule.expressions` and status, activity and routines translate the whole list, see row 20 |
| 17 | `USER-GUIDE.md` line 223 still quotes the old `routine-starts-multiple-cron` detail `one start is supported` | The guide is outside Z1's page list and belongs to the guide refresh child 016 |
| 18 | The orchestrator wrote a citation map script and a worker applied its 276 rows | Every row was checked to land on its line, and each changed contract line differs only in its line numbers |
| 19 | A Vibe worker's run on the records contract ended `infrastructure_failure` on a provider 520 and was rerun on `cli-pi`, which spent no retry | `d1-records` export.json carries the 520 body. The `cli-pi` rerun finished 0 |
| 20 | `status.ts` and the install record's `schedule` shape changed, outside the Files to Change table | Coordinator decision 2 of the r1 review. This unit added the merged cron starts, so it owns the record field they need. `schedule.expressions` is additive and a record written before it reads as its one `expression`. `contracts/records.md` gains the row |
| 21 | A bot cursor file or a ClickUp poll cursor file that exists but does not read as a version 1 cursor now refuses by name (`cursor-unreadable`, `intake-poll-cursor-unreadable`) and stays byte for byte | Coordinator decision 4 of the r1 review, after `contracts/versioning.md` rule 2. `cursor-unreadable` joins `REFUSAL_CAUSES` with class `operator`, which takes the registry from 37 to 38. A missing file still reads as no cursor |
| 22 | The webhook leg's `provider === 'clickup'` guard has no test that fails without it | It cannot be reached today: `EVENT_SOURCES` lists `clickup` alone and the webhook leg only enqueues for bots whose event start names the provider, so no GitHub or Linear bot exists to receive a status-shaped body. The mutant that drops the guard passes all 43 tests of `event-intake.vitest.ts`. The guard stays as the defence for the day a second source is listed |
| 23 | A cron start beside a GitHub or Linear event start gets no new invariant name | The definition parser already refuses any event source but `clickup` as `routine-event-source-unknown`, so the checker fails that pair by that name today. Two checker tests pin it, and listing GitHub and Linear in `EVENT_SOURCES` fails them |
| 24 | The 15-minute floor on a poll start is read where the intake reads the definition (`reconcilingBots` in `event-intake.ts`), not in the definition parser | The floor needs the cron translator and the slot measure, which the parser does not import. A bot that breaks the floor is left out of the poll, and since the round two fix the poll schedule logs it once as `bots: intake clickup poll leaves out <bot id>: <reason>`. The checker names it too |
| 25 | The orchestrator wrote the bot template wording, its test, the `records.md` and `refusals.md` rows of the fixes, and applied the 123-row citation map by script | Each edit is a line or two, or a mechanical remap that was checked to land every citation on the same source text as before. Two rows the map would have shifted twice were set by hand |
| 26 | The Vibe run for the bot cursor fix ended `infrastructure_failure` on a provider 502 after its edits were written | The orchestrator ran the brief's verify itself: 100 tests passed and the type check exited 0, so no rerun was made and no retry was spent |
| 27 | The Vibe run for the round two floor-log fix ended `infrastructure_failure` on a provider 502 before it wrote anything, and was rerun on `cli-pi`, which spent no retry | The `cli-pi` run finished 0, and its verify and revert proof were rerun by the orchestrator |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| A cron bot with `cursor: true` gets `SKILLED_BOT_CURSOR` | Its last `[CURSOR] <value>` line is stored only on a completed run, and the polling bot queues nothing |
| T001 settles the shared key before any poller | It names which ClickUp field identifies one entry into a status, and whether the poll can rebuild 010's key |
| The poller runs inside the operator-side intake | Never in a precheck and never in a bot |
| The one-start rule lifts for cron beside cron and for one cron beside one event start | Calendar entries merge into one job, and the 15-minute floor is measured over the merged slots |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | All seven goal criteria hold and all eleven acceptance rows read `Met` at the close |
| Shared key row (AC-002) | `rg -c -i '^\| \*\*Shared key\*\* \|' $F/decision-record.md` prints `1` |
| Merged cron floor (AC-005) | `vt routine.vitest.ts IO-37` prints `1` |
| Poll and webhook share one key (AC-003) | `vt event-intake.vitest.ts WF-17` prints `1` |
| Runtime gate at the surface stop | `suite-lock.sh <runtime> npm test` prints 67 files and 1246 tests passed with exit 0, against the base's 66 and 1215. `suite-lock.sh <runtime> npm run typecheck` exits 0 |
| ClickUp poll fetcher (T008) | `vt event-poll-clickup.vitest.ts WF-17` prints `1`, with 12 tests and every answer served by a fake fetch. A docs check of ClickUp's public developer pages, with no API call, confirmed P1, P7 and P8, confirmed P2, P5 and P6 for path and shape, and found P3, P4, `Retry-After` and `last_page` on the team endpoint undocumented. ADR-001 and ADR-002 carry each source |
| Fetcher mutants | Eight of eight caught: the cursor written on a failed pass, no retry on a 429, `Retry-After` ignored, the page limit dropped, the token in a URL, a first pass replaying history, the team id unchecked and a missing time in status skipped |
| ClickUp docs follow-ups | The bulk time-in-status request sends `Content-Type: application/json` (`e81d75646ab`), and a 429 waits until `X-RateLimit-Reset` when it lies ahead, capped at 60 seconds, before `Retry-After` and the 1, 2 and 4 second backoff (`1749c3fc751`) |
| Follow-up mutants | Three of three caught: the Content-Type header dropped from the bulk request, `X-RateLimit-Reset` ignored and the 60 second cap removed |
| Mutants at the surface stop | Eight of eight caught: the webhook marker claim, the poll key, the cron opt-in, the token hand-off, the event-start trigger, the cron beside event lift, the merged floor and the entry de-duplication |
| Runner cursor (AC-001) | `vt runner.vitest.ts WF-15` prints `1` |
| Checker and installer accept two cron starts (AC-004) | `vt bot-check.vitest.ts IO-37` and `vt installer.vitest.ts IO-37` each print `1` |
| Poll wiring (T009) | `vt event-poll-clickup.vitest.ts WF-17` and `vt installer.vitest.ts WF-17` each print `1` |
| Child-write bar (AC-008) | the V-S4 loop prints `2` |
| Architecture tags (Z5) | `rg -c -F '[planned: trigger-extensions]'` on `ARCHITECTURE.md` and `architecture-map.html` prints nothing |
| Review fix turn gates | `suite-lock.sh <runtime> npm test` prints 68 files and 1435 tests passed with exit 0, against 68 and 1416 at the review head. `suite-lock.sh <runtime> npm run typecheck` exits 0. The playbook validator prints `PASS` with `scenarios=58` and `violations=0`. V-S1 prints `1` with no `no test for` line and V-S4 prints `2` |
| Review fix revert proofs | Each fix commit's test fails with its fix reverted and passes with it: the poll entry filter, the merged next fire in status, activity and the install record, the marker release, both cursor readers and the poll floor. Each pin commit's test fails under the mutant it names: the event-name and status-field guards, the disabled branch, the id de-duplication, the bulk chunk, the early-wake guard, the one-day timer cap, the 900-second boundary, the caller namespace widened to the bot prefix, the renderer's team check and the event sources widened to GitHub and Linear |
| Closing gates | `npm test` prints 68 files and 1438 tests passed with exit 0 through suite-lock, the type check exits 0, the playbook validator prints `PASS` with `scenarios=58` and `violations=0`, V-S1 prints `1` with no `no test for` line, V-S4 prints `2` and strict validation prints `RESULT: PASSED` with 0 warnings |
| Round two fixes | Each of the three fixes fails its test when reverted or under the review's mutant: the returned-refusal release, the left-out log line (also when it repeats on every arm) and the `>=` boundary at the cursor |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. This phase's M, L and M rows come to about 1400 lines. The phase diff line count at Z4 would confirm or correct the level.
2. **The W31 bound of 3 Vibe workers at once is the plan's allocation.** The unit ran at most four Vibe workers at once, which the unit brief allows. The wave times were not measured.
<!-- /ANCHOR:limitations -->

---

