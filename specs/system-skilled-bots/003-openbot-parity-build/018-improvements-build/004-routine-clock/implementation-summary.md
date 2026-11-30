---
title: "Implementation Summary"
description: "Planned state of phase 4: nothing is built yet."
trigger_phrases:
  - "routine clock implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock"
    last_updated_at: "2026-11-29T18:40:59Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-routine-clock"
      parent_session_id: null
    completion_pct: 0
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
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |

Base: afe33607c635d14e5f25215c5c313c38866d63d3
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

T000 to T010, Z1 and Z5 are built. The review tail Z2 to Z4 has not run. The 018 plan unit wrote this folder's docs on 2026-11-29.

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

Not delivered yet. Z4 fills this section after the build.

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
| Goal criteria and acceptance rows | Built to the review tail. T000 to T010, Z1 and Z5 are verified on the merged 018.006 head. Z2 to Z4 have not run. |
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
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W23 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---


