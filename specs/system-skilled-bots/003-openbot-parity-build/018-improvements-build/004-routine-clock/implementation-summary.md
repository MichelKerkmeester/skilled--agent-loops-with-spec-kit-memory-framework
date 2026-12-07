---
title: "Implementation Summary"
description: "Phase 4 is built and closed: the routine clock, the schedule preview, one failure notice per streak and the fatigue threshold, with every review finding fixed."
trigger_phrases:
  - "routine clock implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock"
    last_updated_at: "2026-11-30T22:10:00Z"
    last_updated_by: "018-004-unit-orchestrator"
    recent_action: "Fixed every round one finding and closed the unit"
    next_safe_action: "Merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-routine-clock"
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
| **Spec Folder** | 004-routine-clock |
| **Status** | Complete |
| **Completed** | 2026-11-30 |
| **Level** | 3 |

Base: afe33607c635d14e5f25215c5c313c38866d63d3
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

T000 to T010, Z1 to Z5 are done. A Fable medium pre-review and an Opus high round one, run under Q049, read the build, and every finding of both is fixed. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 4: routine-clock

Each routine shows its next fire, last run and missed slots, sends one failure notice per streak and can be previewed before it is live. The operator sees when a routine fires and what happened, and a failure is announced once and then quiet, with a schedule checkable before it is live.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/` | Modified | Routine state, slot accounting, cron translation, delivery and config |
| `.skilled/bin/bots.cjs` | Modified | The `schedule preview` verb, the routines text row and the routines row and payload `routinesVerb` builds |
| `.skilled/crates/bots-tui/src/model.rs` and `src/view/panes.rs` | Modified | The routines row fields and the Routines tab |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modified | The Routines tab test |
| `.skilled/crates/bots-tui/tests/fixtures/payloads/routines.json` and `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/routines.json` | Modified | The fixture and its packet copy, changed in one commit |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` and `contracts/records.md` section 6 | Modified | The new fields and the state file record |
| `contracts/refusals.md`, `contracts/fixtures/routine-state.json` and the screen contract section 7 | Modified | `schedule-not-cron`, `fatigueThreshold-invalid`, the state sample and the routines keys the screen draws |
| The hub, mode and command docs, the feature catalog, the playbook, `runtime/lib/README.md`, `runtime/tests/README.md`, the crate README, `ARCHITECTURE.md`, `assets/architecture-map.html` and `command-metadata.json` | Modified | The Z1 surface sync and the Z5 map, with `[built: routine-clock]` in place of `[planned: routine-clock]` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Workers on Vibe, cli-devin and cli-pi wrote every code and doc change from one-change briefs, and the orchestrator verified each result before committing it. Vibe ran the first wave until it answered `402 Vibe budget exhausted`, and every later brief ran on cli-devin or cli-pi in turn. The open-time tasks ran first, the parked tasks ran as 018.003 and 018.006 merged and the surface set reached this unit, and a Fable medium pre-review fixed eight findings in `f3a70cc5728`. Round one ran on Opus 5.5 high under Q049 and returned 1 P1 and 9 P2. Z3 fixed the ten in eleven briefs over three waves of at most four live workers, one commit per finding. A narrow round two on Opus high passed with 1 P2, which `14e291702ae` fixed on cli-devin before the merge. `evidence/review.md` holds each finding with its commit and its revert proof.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 3 | T005 ran in W1 beside T001 and T002, and T004 ran as two briefs: `delivery.ts` in W1 and `runner.ts` in W2 | Neither reads a W1 output except the `runner.ts` brief, which waited for T001, T005 and the `delivery.ts` brief to verify |
| 4 | T001 also changed one assertion in `runtime/tests/runner.vitest.ts`, a file no task names | The fatigue question now names the dominant reason, so the runner's fatigue test expects `fatigueQuestion(10, 'crash')`. This unit is an owner of that file in the shared-file table |
| 5 | The local-only inbox notice of D1 was held, then built under Q047 | A needs-you decision holds its bot through `holdForBot`, so the notice could not be one. The operator chose a new kind in Q047: `failure-notice` joins `ITEM_KINDS` in `needs-you.ts`, holds no bot, names the bot and the failure reason, and `answer.ts` takes `dismiss` with no run queued. This unit's scope gained `needs-you.ts`, `answer.ts` and their tests. The `needs-you.ts` edit only adds to the list, so 018.008 takes it after this unit merges |
| 6 | T008 also changed both `mockups.md` copies and one assertion in `tests/panes/routines.rs` | The frame tests compare the drawn Routines rows with `design/mockups.md`, and the state line now carries the next fire and the last run. CI diffs the two `mockups.md` copies, so both changed together |
| 7 | Workers after the first wave ran on cli-devin and cli-pi only | Vibe answered `402 Vibe budget exhausted`. The 402 spent no retry, and the coordinator then set cli-devin and cli-pi, taken in turn |
| 8 | The eight pre-review findings were fixed in the same pass as T008 and Q047 | Each fix has a test that fails when it is reverted, listed under Verification |
| 9 | `routine.ts` needed no change in T003 | 018.006 already phrases an `event` start in `describeStart`, so the routines row and the preview read it as they are. T003 built `routineNextFire` in `status.ts` and `readLastFire` in `slot-accounting.ts` |
| 10 | T009 also changed `contracts/refusals.md`, `contracts/fixtures/routine-state.json` and section 7 of the screen contract | The preview adds `schedule-not-cron` and the config adds `fatigueThreshold-invalid`, the state sample would lack the three last-run keys and the screen contract lists the routines keys the crate draws |
| 11 | Z1 also changed `command-metadata.json` | The `/bots:schedule` frontmatter gained `preview`, and the command catalog mirror check reported its description and argument hint as diverged until the hub copy matched. The routing phrase added there is bot-specific: `preview a bot schedule` |
| 12 | `missed` reads null when the fire's run record holds no skipped-slot summary | A count of zero would claim no slot was missed when the record cannot say, so the row reports the unknown as null rather than guess |
| 13 | Round one ran on Opus 5.5 high, not Fable 5.2 medium | Operator decision Q049: Fable is out until 2026-12-05 12:00 Europe/Amsterdam. Its rows read `opus \| high`, and goal.md, tasks.md S6 and AC-014 accept either form. AC-014 reads it through the V-S6 fence, because a table cell cannot hold the alternation group |
| 14 | The 018 map row in the parent `spec.md` was left `Pending` | The parent folder is outside this unit's write scope. The top orchestrator set 018.006's row when it merged that unit, so this row follows the same path |
| 15 | The screen contract's `kind` row reads `values packet 005, 009 and 018.004` | The review asked to append `and 018.004` to the producer cell. Joining it to the list keeps the cell one plain sentence and leaves the SOURCE bracket at the end |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| One failure message per streak | It goes out only when the failure streak is one, and a local-only bot gets one inbox notice |
| The state file records the last run | It holds the run id, instant and outcome, and a skipped slot is reported as missed and never fired |
| Four fields join each routines row | `nextFireAt`, `lastRun`, `lastFire` and `missed` are additive on each routines row |
| `bots schedule preview <id>` is a pure read | `schedule` stays in `CHILD_REFUSED_VERBS` |
| `fatigueThreshold` defaults to 10 | The fatigue question names the most frequent failure reason |
| The text row prints `what` | The streak is computed from one records read per call |
| The routines row carries four nullable keys | `nextFireAt` is an ISO instant, `lastRun` is `{runId, at, outcome}`, `lastFire` is `{scheduledAt, firedAt, latenessSeconds, latenessClass}` and `missed` is `{count, first, last}`, the skipped-slot summary of the last fire. The crate reads these now, and T006 and T009 write and document the same shape |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Every goal criterion holds and every acceptance row reads `Met` with its evidence. `validate.sh --strict` prints `RESULT: PASSED` with 0 errors and 0 warnings |
| Row tests of the open-time tasks | `vt` prints `1` for `routine-state.vitest.ts IO-11`, `IO-21` and `IO-24`, `cron-translator.vitest.ts IO-18`, `repo-config.vitest.ts IO-21` and `delivery.vitest.ts IO-03` |
| Runtime suite | `suite-lock.sh $RT npm test` prints `Test Files 58 passed (58)` and `Tests 919 passed (919)`, exit 0, against 902 on the merged 018.003 head and 884 on the first base |
| Crate | `cargo fmt --check` and `cargo clippy --all-targets -D warnings` exit 0, and `suite-lock.sh` `cargo test --locked` exits 0 with 10 `test result: ok` lines. `ct io_11_` prints `1` and both `routines.json` copies and both `mockups.md` copies match |
| Type check | `cd $RT && npm run typecheck` exits 0 |
| Child-write bar | V-S4 prints `2` today. `bots schedule preview` is refused by the argument parser before the child bar, and the preview verb is T006, parked on the surface set |
| Playbook | The validator prints `PASS` with `scenarios=58` and `violations=0` |
| Revert proof of the pre-review fixes | Each fix reverted alone makes its named test fail with exit 1: P1-1 zero listings for a completed run, P1-2 the completed run kept after a later classless refusal, P1-3 the second failure told after a failed first send, P1-4 the bot switched off at `fatigueThreshold: 2`, P2-5 a classed refusal never quiet, P2-6 most often `timeout` over `timeout, timeout, error`, P2-7 the window crossing and the start instant, P2-8 the open notice found by its reason form |
| Revert proof of the Q047 notice | `holdForBot` counting the kind, `answer.ts` without the dismiss review, the runner raising on every failure and the item written without its kind each make their named test fail with exit 1 |
| Surface set gate on the merged 018.006 head | `suite-lock.sh $RT npm test` prints `Test Files 60 passed (60)` and `Tests 995 passed (995)`, exit 0, against 983 on the merge before T003. `npm run typecheck` exits 0. `suite-lock.sh` `cargo test --locked` exits 0 with 10 `test result: ok` lines and no failure. `cargo fmt --check` and `cargo clippy --all-targets -D warnings` exit 0 |
| Row tests of the surface set | `vt` prints `1` for `cli-run.vitest.ts` IO-11, IO-08, IO-18 and IO-21, `routine-state.vitest.ts IO-11` and `status.vitest.ts IO-11`, `ct io_11_` reports 2 passed, `rows_tested IO-03 IO-11 IO-08 IO-18 IO-21 IO-24` prints nothing and the combined row run prints `1` |
| Child-write bar after T006 | V-S4 prints `3`, and `schedule` stays in `CHILD_REFUSED_VERBS` |
| Fixture copies | The CI step's `diff` of both `mockups.md` pairs and the four payload pairs prints nothing |
| Playbook and command catalog after Z1 | The playbook validator prints `PASS` with `scenarios=58` and `violations=0`. The command catalog mirror check shows no divergence under `system-skilled-bots/command-metadata.json` |
| Revert proof of the surface set | Each change reverted alone makes its named test fail with exit 1: `routineNextFire` reading a held install, an uninstalled cron start given a next fire, `missed` read as zero without a summary, `routinesVerb` without the repository threshold, `nextFireAt` forced null, the text row without `what`, the preview without its fewer-than-five note and the preview without its cron refusal |
| Revert proof of the round one fixes | Each fix reverted in place makes its named test fail: the old `streakWasTold` predicate fails the queued chat notice and the uncertain send tests (2 failed under `-t "^IO-03 "`), the old `lastRun` guard fails the partial last run test, the old dominant-reason loop names `timeout` where `error` is expected, a `schedule preview` carve-out past `CHILD_REFUSED_VERBS` fails the child bar test with `expected 4 to be 2`, dropping the `drain` branch fails the IO-18 refusal test and the cron guard replaced by `true` fails the pair test. Each tree was restored and `git diff` printed nothing |
| Close gates after Z3 | `suite-lock.sh $RT npm test` prints `Test Files 60 passed (60)` and `Tests 999 passed (999)`, exit 0, against 995 at `4650d9c4d6b`, the four new tests the whole delta. `npm run typecheck`, `cargo fmt --check` and `cargo clippy --all-targets -D warnings` exit 0. `suite-lock.sh` `cargo test --locked` exits 0 with 10 `test result: ok` lines and no failure. The playbook validator prints `PASS` with `scenarios=58` and `violations=0` |
| Row checks and bars after Z3 | V-S1 prints `1` with no `no test for` line, 50 passed and 949 skipped. V-S4 prints `3`. `ct io_11_` prints `1` with 2 passed. Each `vt` cell of AC-001 to AC-008 prints `1` |
| Routing after Z3 | `generate-router-intent-signals.cjs --check --hub system-skilled-bots` prints `RESULT: PASSED` with missing 0 and orphans 0. `compiled-route-sync.cjs --check` prints `all 69 served copies match their authored files`. Both exit 0 |
| Round two fix | `14e291702ae` counts a queued entry with no notice key as untold. Without its clause the pin 'reads a queued entry the channel queue never took as untold' fails with `expected true to be false`. After it, `suite-lock.sh $RT npm test` prints `Test Files 60 passed (60)` and `Tests 1000 passed (1000)`, exit 0, one test above the 999 after Z3, and `suite-lock.sh $RT npm run typecheck` exits 0. V-S1 reports 51 passed and 949 skipped of 1000. V-S4 prints `3` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W23 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---


