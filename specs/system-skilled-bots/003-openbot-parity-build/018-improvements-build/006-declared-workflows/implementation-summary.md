---
title: "Implementation Summary"
description: "What phase 6 built: the workflow file, its check through the one checker, the bots workflow check verb and the event start."
trigger_phrases:
  - "declared workflows implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows"
    last_updated_at: "2026-11-30T21:30:00Z"
    last_updated_by: "018-006-unit-orchestrator"
    recent_action: "Fixed every r1 finding and closed the phase"
    next_safe_action: "Narrow r2 re-review of the r1 fix commits"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-declared-workflows"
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
| **Spec Folder** | 006-declared-workflows |
| **Status** | Complete |
| **Completed** | 2026-11-30 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The phase is built. A repository may now hold `bots/<workflow-id>.workflow.yaml` files beside its bots, the definition checker reads them under seven hard ids and two advisories, `bots workflow check` prints only their lines, and a bot may declare a ClickUp event start. No step starts a run.

### Phase 6: declared-workflows

This phase lets you declare a workflow file, its steps and an event start, and check all three through the one checker, with no step starting a run. Everything that can be declared and checked before any new runtime behaviour lands in this one phase: the workflow file, the step with its precheck, the event start and the `workflow.*` checks.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/workflow.ts`, `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts` | Built | The workflow file reader and its tests |
| `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts`, `routine.ts`, `request-record.ts` | Built | The read verb, the `event` trigger kind and the event start |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `fixtures/workflow-*`, `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts`, `definition.vitest.ts`, `routine.vitest.ts` | Built | The `workflow.*` checks, one fixture per hard id and the row tests |
| `.skilled/skills/system-skilled-bots/assets/bot-template.txt`, `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md` | Built | The step and its precheck |
| `.skilled/commands/doctor/bots.md`, `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | Built | The workflow findings block |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `cli-json.md`, `refusals.md` | Built | The event start fields, the verb's output and its refusal |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Built | The new `workflow.ts` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Workers on cli-devin and cli-pi wrote every code and doc change from one-change briefs, and the orchestrator verified each result before committing it. The build ran in three waves, a Fable medium pre-review fixed eight findings, the surface turn added the verb, the contracts and the page sync, and a Fable medium review round fixed eleven more. `evidence/review.md` holds each finding with its commit and its revert proof.

Base: afe33607c635d14e5f25215c5c313c38866d63d3

T000 confirmed `018.017` (`aa8a3bbb016`), `018.001` (`9cf3ad843fa`) and `018.002` (`ba90ffa9651`) merged into `system-skilled-bots` before W1. On the base, `node .skilled/bin/bots.cjs workflow check` still prints `bots: unknown verb: workflow` and `TRIGGER_KINDS` still holds `cron`, `queue`, `git-hook` and `manual`, so the Measured Behavior gap shows.

| Parked task | What freed it |
|-------------|---------------|
| The `bot-definition.md` brief of T003 | `018.005` merged as `84336640200`, brought into this worktree as `d94aef618c7` |
| T006, the `bots.cjs` verb | The surface set reaching this unit with that merge |
| T008, the contracts and `lib/README.md` | The same |
| Z1 and Z5 | The same |

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | `bot-definition.md` is `$SK/skilled-bot-creation/references/bot-definition.md` | The plan's bare name sat after `$SK/assets/`, but the file lives in the packet's `references/` folder: `ls $SK/bots-author/references/bot-definition.md` exits 0 at `ba5e43cfd1b` |
| 2 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 3 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 4 | T000 was run by the orchestrator, not a Vibe worker | It is a merge check and one `Base:` line, and the merge state is the orchestrator's to read |
| 5 | `scripts/fixtures/README.md` gained the `workflow-clean` checkout and the seven defect rows | The README states the folder rule `bot-check.vitest.ts` enforces, so leaving it at three clean checkouts would make it false. The file is outside the surface set |
| 6 | T004 ran as three briefs on `bot-check.cjs`: the workflow scan, the step checks and the two advisories | `workflow.event-source-unknown`, `workflow.needs-unknown` and `workflow.needs-cycle` come from `parseWorkflow`, so they print from the scan brief. The third brief holds the queue advisories |
| 7 | The `WF-03` tests so far prove the file shape through `parseWorkflow` and `readWorkflow` | The exit 0 and exit 1 of `bots workflow check` need the verb, which T006 adds in the surface turn together with its CLI tests in `workflow.vitest.ts` |
| 8 | `runCheck` takes an optional `seenLimit`, and the seen-folder test passes 2 with three markers through a child `node -e` call | The first version wrote 5001 markers. On this machine 5001 empty files take 28.6 s to create and 16.3 s to delete, so the shared cleanup hook timed out at 10 s. The command line takes no such flag, and the default stays `SEEN_FOLDER_ADVISORY_LIMIT`, 5000, which the test asserts. The fix ran on cli-pi as T005's one retry |
| 9 | The `lib/README.md` module count stays `32` | My brief told the worker to raise the count by one, and it wrote `33`. The table already held 48 rows and the folder holds 52 `.ts` files at `d94aef618c7`, so neither number is true. A follow-up brief restored `32`, and the drift is left as a known limitation rather than fixed outside this phase |
| 10 | Four follow-up briefs corrected what the first surface briefs wrote | The verb block landed between `uiVerb`'s comment and `uiVerb`, because my brief said to insert it directly before the function. `bot-definition.md` said `bots schedule install` always refuses an event start, but `installer.ts:645` lets a full-access install record the grant. `records.md` and this summary named a ClickUp key shape no built producer writes. The playbook sentence named the checkout where the advisories read the state root |
| 11 | The orchestrator updated `tasks.md` and this summary | They record the surface turn's evidence, which the orchestrator ran |
| 12 | The `oneLine` class is written with `\u2028\u2029` escapes | The review gave the class with the two raw characters. The escapes match the same characters and keep invisible bytes out of the source |
| 13 | `workflow.vitest.ts` was committed in three steps from staged versions | It held hunks from three findings. Each version was built in the scratchpad and staged with `git hash-object` and `update-index`, so the working tree never changed and the last commit equals the final file |
| 14 | The surface handoff said the install preflight would not refuse a broken workflow file. That was wrong | `installer.ts:610` runs the checker and refuses on any non-zero exit, so a broken workflow file fails `bots schedule install` as `checker-failed` |
| 15 | The orchestrator wrote `evidence/review.md`, the acceptance evidence and this close | Z4 is the orchestrator's task, and the coordinator asked for the review record from the pre-review and round one |

### Pre-review fixes

A Fable medium pre-review of `2058bfa557a` returned revise with 2 P1 and 6 P2 and no D-row broken. Each fix is its own commit, and each code fix was proven by reverting it in place and watching its test fail.

| Finding | Commit | Revert proof |
|---------|--------|--------------|
| P1 event type names allowed control bytes and a trailing space | `6b5f3cb95d7` | Dropping `EVENT_TYPE_PATTERN.test` fails `checks the event types` |
| P1 no test for a step that names no precheck while its bot declares one | `bd86e2ddad8` | `step.precheck !== null &&` in the compare fails `does not declare` |
| P2 six refusals stayed green when removed, and the top-level event trigger was unpinned | `3c4b4a78c48` | Each of the start kind guard, the unknown step key, the step id grammar, the needs shape, the precheck shape and `EVENT_TYPES_MAX` fails its case when removed. Dropping `event` from `TRIGGER_KINDS` fails the top-level pin |
| P2 checked file text could forge a checker line | `860bd197ad7` | `oneLine` as `String(message)` fails `forging a line` |
| P2 a `.workflow.yml` name and a symbolic link were skipped in silence | `4670c95ed20` | Removing the link refusal, the `.yml` suffix or the folder-only filter each fails `reads and lists` |
| P2 the doctor block missed the `workflow` and `workflow-steps` lines, and the request record header overclaimed | `d8d902c59d6` | Prose only, so no test applies. `workflow-steps` appears 0 times at the prior head and 2 times now, and the old header phrase 0 times now |

`oneLine` also wraps the WARN line inside `advise`, beyond the four helpers the review named, because those messages carry the same file and folder text.

Rulings kept: the top-level event trigger stays allowed, the crate's `Start` stays as is, exact precheck equality stays, and the 5000 threshold, `seenLimit` and the fixture README edit are accepted.

Carried forward:
- T008 adds `source`, `events` and `field` on a start to `cli-json.md`, because `bots routines --json` now prints them.
- `answer` stays out of `EVENT_SOURCES`.
- T006 has to make the doctor block's promise true, that `bots workflow check` checks the workflow files alone.
- A broken workflow file now fails the installer's whole-checkout preflight as `checker-failed`, with the `workflow.*` id in the detail.
- For 010: no prune exists yet, so under `--strict` a seen folder over 5000 fails with no remedy, and ClickUp markers never shrink under a prune limited to sources that sign a timestamp.

### Surface turn

The merged head `d94aef618c7` passed before any surface brief: the locked runtime suite 60 files and 942 tests, typecheck exit 0, and every crate `test result: ok` with 0 failed.

| Task | Executor | Evidence |
|------|----------|----------|
| T003 `bot-definition.md` | cli-devin, then a cli-pi correction | `rg -c -i workflow` prints `3`, one per matching line. The stale advisory sentence is gone and the line format names `WARN` |
| T006 verb | cli-devin, then a cli-pi move | `workflow-clean` exits 0 with two `PASS` lines, `workflow-file-invalid` and `workflow-step-precheck-mismatch` exit 1, no `bots/` folder exits 2 with the error object, and `SKILLED_BOT_RUN_ID=x` is not refused |
| T006 tests | cli-devin | `workflow.vitest.ts` 14 passed. The row filters `WF-03`, `WF-05` and `WF-05 precheck gate` each print `1` |
| T008 `refusals.md` and `records.md` | cli-pi, then a cli-devin correction | Section 3.13 lists the three definition refusals and the nine checker ids. `records.md` names the event start under `routine.starts` |
| T008 `cli-json.md` | cli-pi | `rg -c 'workflow check'` prints `4`. The routines row names `source`, `events` and `field` |
| T008 `lib/README.md` | cli-pi | The `workflow.ts` row and the event start in three rows |
| Z1 | cli-devin and cli-pi, six briefs | Feature catalog, scripts README, creation router checklist, hub README, `SKILL.md`, commands README, the checker playbook scenario and the status reference. Playbook validator `scenarios=58 violations=0`. No keyword, trigger phrase or routing word was added |
| Z5 | cli-devin for `ARCHITECTURE.md`, cli-pi for the map | `[planned: declared-workflows]` prints nothing in either file. The map's workflow file box, its arrow, its key item and its table row read built |

### Review round one fixes

Round one read `afe33607c63..0e6b7ba20e0` and returned revise with 1 P1 and 10 P2. Every finding is its own commit. Each code fix was proven by reverting it in place and running its test, then restoring the file.

| Finding | Commit | Executor | Revert proof |
|---------|--------|----------|--------------|
| P1 a line separator hid a FAIL line | `ce7b5c32588` | cli-pi for the checker, cli-devin for the verb patterns and test | The old `oneLine` class fails `forging a line`. The old class with the two old patterns fails `fails a file whose message carries a line separator`. The patterns alone survive, a second layer behind `oneLine` |
| P2 a FIFO hung the read | `ee791645e26` | cli-devin | Without the regular-file check the `mkfifo` test never finishes, and a 90 second alarm ends it with exit 142 |
| P2 rule 3 of `cli-json.md` | `6e5de13e655` | cli-devin | Prose |
| P2 the catalog overview trigger list | `4dade9f3e5d` | cli-pi | Prose |
| P2 the routine page event phrase | `d0dc6a604e2` | cli-pi | Prose |
| P2 the checker page sources | `c0cd0122e67` | cli-pi | Prose |
| P2 the test README rows | `983349533a7` | cli-devin | Prose |
| P2 the architecture verb count and two statements | `014db974da6` | cli-pi | Prose |
| P2 the doctor bots command ids | `e65b7aa548f` | cli-devin | Prose |
| P2 the three event start limits | `26ef2e5d32f` | cli-pi | Dropping the type length check, dropping the `equals` length check and widening the path pattern each fail `checks the event types and the one field` |
| P2 the mapping check, the subverb check and the non-strict run | `7573ad2ebd2` | cli-devin | Dropping the mapping check, dropping the subverb check and passing `--strict` each fail their test |

### Review round two

A narrow round two read the round one fixes and returned VERDICT pass with 3 P2. It ruled that the second layer of the P1 fix is adequately proven, because every line the verb's pattern can see has already passed through `oneLine`. The three P2 were fixed: the checker test now loops over U+2028, U+2029, U+0085 and U+009B, the acceptance page header reads Complete, and the goal's seven criteria are ticked. Dropping U+2028 and U+2029 from the `oneLine` class fails the loop, and dropping the C1 range fails it too.

### Shapes the briefs fixed

| Item | Shape |
|------|-------|
| Workflow file | `bots/<workflow-id>.workflow.yaml`. The id is the file name without the suffix. Keys `what` (required prose), `start` (optional, one event start) and `steps` (a non-empty list) |
| Step | `id` and `bot` in the bot id grammar, `precheck` compared for equality with the bot's `BOT.md` precheck, `needs` a list of step ids |
| Event start | `{kind: event, source, events, field}`. `source` is one of `EVENT_SOURCES`, today `clickup`. `events` holds 1 to 20 names. `field` is optional, `{path, equals}`, with a path of one to eight dotted segments |
| Filter and enqueue path | `eventMatchesStart` and `readEventPath` in `request-record.ts`. A matched event becomes a request through `buildRequest` with the start's source, so the key reads `<source>:<event id>` |
| Advisories | `workflow.quarantined-events` counts quarantined requests whose source is listed. `workflow.seen-folder-large` fires past `SEEN_FOLDER_ADVISORY_LIMIT`, 5000 markers. Both only read |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| This child owns the whole workflow file shape, `needs` included | `needs` is parsed and checked here and has no runtime effect until 011 |
| `bots workflow check` is a pure read through the existing checker | There is no second checker |
| No step starts a run | A step names a bot and the precheck that bot's `BOT.md` declares |
| `TRIGGER_KINDS` gains `event` | An event start is the routine's one start, renders no launchd job and is fed by the queue, and an unknown source is refused `routine-event-source-unknown` |
| Seven hard ids and two advisory ids | The hard ids are `workflow.file-invalid`, `workflow.duplicate-id`, `workflow.step-bot-unknown`, `workflow.step-precheck-mismatch`, `workflow.needs-unknown`, `workflow.needs-cycle` and `workflow.event-source-unknown`, and the advisory ids are `workflow.quarantined-events` and `workflow.seen-folder-large` |
| Each hard id has a defect fixture | Seven hard ids, so seven fixtures, and REQ-006 counts them |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Runtime suite, locked: `bash suite-lock.sh $RT npm test` | 60 files, 949 tests passed, exit 0, on the tree committed as `7573ad2ebd2` |
| Type check: `npm run typecheck` in `$RT` | exit 0 |
| Row filters: `vt workflow.vitest.ts WF-03`, `WF-05`, `"WF-05 precheck gate"` | each prints `1` |
| REQ-008: `SKILLED_BOT_RUN_ID=x node $B workflow check 2>&1 \| rg -c 'child-write-refused'` | prints nothing |
| Playbook: `validate-playbook-package.cjs --package $SK/manual-testing-playbook` | `PASS` with `scenarios=58` and `violations=0` |
| Z5: `rg -c -F '[planned: declared-workflows]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` | prints nothing |
| Crate suite | Not rerun after the merge, because no crate file changed. On the merged head every `test result` line read `ok` with 0 failed |
| Intent signals: `generate-router-intent-signals.cjs --check --hub system-skilled-bots` | `RESULT: PASSED`, missing 0 and orphans 0 |
| Compiled routes: `compiled-route-sync.cjs --check` | all 9 hubs resolve and all 69 served copies match |
| Mirrors: the seven sync checks and the two doctor mirror checks | each exits 0 |
| Goal criteria and acceptance rows | Every completion criterion holds and all 14 acceptance rows read `Met` with the evidence in their Verification cells |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The line estimate.** The Level 3 rating rests on an inferred estimate of about 1080 lines with tests, not a measurement. The phase diff line count at Z4 confirms or corrects it.
2. **The W22 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
3. **The `lib/README.md` module count.** It reads 32 modules while the folder holds 52 `.ts` files and the table 49 rows. The drift predates this phase, which added one row and left the number alone.
<!-- /ANCHOR:limitations -->

---

