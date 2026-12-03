---
title: "Implementation Summary"
description: "Close of phase 19.3: the approved performance rows, their readings and verdicts."
trigger_phrases:
  - "improvements build implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build"
    last_updated_at: "2026-12-01T14:00:00Z"
    last_updated_by: "019-plan"
    recent_action: "Planned the twelve approved rows"
    next_safe_action: "Build the waves of plan.md section 3"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-003-summary"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 003-improvements-build |
| **Status** | Complete |
| **Completed** | 2026-12-03 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Twelve rows were approved. Seven read better against 002's re-measure past the noise margin: PF-01, PF-03, PF-04, PF-06, PF-08, PF-13 and PF-15. PF-02 and PF-12 are kept and waived on a fall past the margin in a metric beside the scored one (`ADR-007`, `ADR-010`). PF-07 ended by its stop rule with no product change (`ADR-006`). PF-09 and PF-11 showed no gain and are reverted (`ADR-009`, `ADR-008`). The operator handed the four rows that did not read better to the Fable Z2 reviewer, whose ruling binds.

### Probes

| Probe | Result |
|-------|--------|
| Head at the plan | `b4ee6a8b2598e9ea52660d82f7918e3ff171d1f6` |
| 018.009 follow-up merge | `aada42b8ac7`, an ancestor of the head |
| 018.012, 018.013, 018.014 and 018.019 merges | `3e2c50b5f88`, `811950ffaf9`, `ce58a78e8d9` and `64bb8395946`, each an ancestor of the head |
| T000 | Review verdict count 1, approval line count 1, no `Unmet` row in 002 or in the four 018 units |
| Crate per-binary split at the head, load 5 to 8, whole `cargo test` 32 s | `answer_flow` 12.69 s, lib 8.14 s, `chat` 6.34 s, `cli_client` 3.06 s, `pty_smoke` 1.48 s, `end_to_end` 0.18 s, `panes` 0.13 s, `render_keys` 0.07 s |
| Slowest single crate tests alone | `quit_starts_a_queued_answer_detached` 12.56 s, `answer_jumps_queued_reads` 8.17 s, `worker_reads_go_on_while_a_send_is_out` 6.36 s |
| `runner.vitest.ts` alone, load 8 | 129.8 s for 77 tests, the `IO-31` describe 57.8 s and one of its tests 42.5 s |
| `installer.vitest.ts` alone | 39.0 s for 110 tests |
| Worker cap 4 for PF-02, one `npm test` through the lock | wall 287 s, 72 files and 1577 tests passed, 1-minute load 5.18 before and 7.05 after |
| Worker cap 6 for PF-02, one `npm test` through the lock | wall 270 s, 72 files and 1577 tests passed, 1-minute load 7.05 before and 8.03 after |
| Worker cap 8 for PF-02, one `npm test` through the lock | wall 327 s, 72 files and 1577 tests passed, 1-minute load 8.03 before and 4.28 after |
| Cap chosen for PF-02 | 6, the lowest wall, 5.9 percent under the wall of 4, so the 5 percent tie rule does not apply. No run failed or timed out and every load was under 10 |
| Hang-up poll on this macOS, a C program | A closed pty gives `POLLHUP` only when `events` holds it. `isatty` still reads 1 after the hang-up |
| Quiet window | 2026-12-03 02:20:31 to 07:40:52, one case at a time, each run under the lock `measure.mjs` takes. Each reading of a commit ran in a detached worktree of that commit, which was removed when its reading ended |
| `seedcheck-2` on `4cde0025d48`, wall median, spread, load | `cli-status-seed-200` 134, 2.5, 3.56. `cli-status-seed-2000` 135.4, 1.5, 2.21. `cli-status-seed-20000` 198, 6.6, 2.88. The ratio 198 / 134 is 1.48. The first reading's file `seedcheck.md` stays as it was, so the quiet reading has its own name |
| `pf02` on `3b64e81fb53` | `npm-suite` wall 269777.4, 54733.9, 3.07, timeouts 0, failed 0, 1577 tests, `runner.vitest.ts` 0.748 to 0.990 of each run's wall. `chain-file` wall 23264.7, 1329.8, 3.94 |
| `pf11` on `6bdeacf7169` | `npm-suite` wall 315348.4, 37847.4, 3.91, failed 0, 1579 tests. The largest file is `runner-grants.vitest.ts` at 0.465 to 0.523 of each run's wall and `installer.vitest.ts` at 0.327 to 0.390 |
| `pf03` on `ed0de1d90ed` | `cli-status-json` max-rss 130.9, 5.7, 4.43, cpu 300, 10, wall 190, 16.5, stdout the same as 002's with temp paths and times masked. `cli-drain-empty` cpu 470, 10, 4.23, wall 277, 17.4. rss of `soak-intake-idle` 93.9, 0.4, 1.59 with idle-wakeups 0.27, `soak-listener-idle` 103.6, 0.3, 1.58, `soak-listener-slack` 103.6, `soak-listener-whatsapp` 103.9 |
| `pf12` on `05dc9abe0cc` | `ui-idle` idle-wakeups 10.18, 0.05, 2.92, treeCpuMs 7770.2. `ui-redraw` cpu-per-key 0.65, 0.05, 1.25. `ui-dead-tty` exited 1 in 3 of 3, exit-after-close 0.19 s, cpu-after-close 130 |
| `pf13` on `0ff57f753e1` | `ui-idle` idle-wakeups 9.32, 0.01, 1.37 |
| `pf08` on `204dfd5c102` | `cli-drain-empty` cpu 270, 30, 3.34, wall 175.1, 61 |
| `after` on `db4be5a53a3` | Every case in `after.md`. The scored ones: `ui-dead-tty` cpu-after-close 130, 10, 3.06 with exited 1 in 3 of 3. `ui-idle` treeCpuMs 3612.9, 467.7, 3.85 and idle-wakeups 8.41. `soak-listener-idle` rss 99.7, 0.4, 2.19. `soak-intake-idle` rss 88.9 with idle-wakeups 0.28. `cargo-suite` wall 21080.2, 879.3, 5.5. `cli-status-seed-20000` wall 165.2, 3.5, 1.99 |
| Load during the coordinator's work, 06:50 to 07:02 | The 1-minute load reached 9.59 at 06:50:49 and 11.36 at 07:00:49 by the 30 s samples, never above 8 for five minutes. It touched runs 2 and 3 of `after` `npm-suite`, `after` `cargo-suite`, `after` `chain-file` and the first vault pair, so each was taken again by the re-run procedure |
| `rerun-1` and `after-1` | `queue-drain-10-vault` wall 5431.7 and 5544.1, taken inside that window and kept only as a record. `cargo-suite` wall 32552.8, 2272.4, 3.5 on `4cde0025d48` and 21383.1, 1218.9, 3.42 on the head. `chain-file` 23928.3 and 24239.8. `npm-suite` 277242.1, 18580.8, 5.19 on `4cde0025d48` and 332490.3, 33564, 5.63 on the head |
| `rerun-2` and `after-2` | `queue-drain-10-vault` wall 5528, 18.6, 4.36 on `4cde0025d48` and 5502.9, 62.8, 3.96 on the head |
| Crate tests before a cargo pair | `cargo test --no-run` ran under the lock in the detached worktree before its `cargo-suite` runs, so no run counted a cold build |
| Settling `npm-suite` reading, `settle-before` on `51cbcfbe0e0` and `settle-after` on `05610f859e3` | Three runs each, alternated before, after, before, after, before, after from 08:08 to 08:43 on 2026-12-03, each in a detached worktree of its commit. The two heads differ only by the runner test split, 1608 and 1606 tests. Wall median 306099.3, spread 90816.7, load 4.81 before and 383135.5, spread 48769.4, load 5.15 after. Runs before 278133.7, 368950.4, 306099.3 and after 337341.4, 383135.5, 386110.8. cpu 463440, spread 20450 and 458360, spread 13840. max-rss 380.2, spread 92.8 and 410.8, spread 123.2. test-sum 1814.02 and 1975.27. Timeouts and failures 0 in every run |
| Settling reading, the cause by file | `scratch/settle-files.md` holds the whole per-file list of the third pair. After the revert `runner.vitest.ts` takes 248.7, 289.7 and 268.9 s and starts 87.8, 92.9 and 116.5 s into the run, so its end is the end of each run. It starts late because the Vitest results cache is shared: each detached worktree links `node_modules` back to one folder, so every reverted run began with the durations the split head had just written, and Vitest queued the one long file as a short one. Its late start of 88 to 117 s is larger than the 77 s the reading found, so the reading is not a wall verdict on the revert. The Fable Z2 ruling `PF-11 after the settling reading` keeps the row reverted under `ADR-008`. Before the revert the largest file, `runner-grants.vitest.ts`, takes 132.3 to 194.9 s and starts at 2.6 s. `import-closure.vitest.ts` takes 4.0 to 6.1 s on both heads |
| Settling reading, how it was taken | The harness copy in each detached worktree was changed there and not committed: the three-run floor read one, so the driver could alternate one run at a time, and each run's `vitest.json` was copied out. Runs 1 and 2 overlapped focused tests and two worker builds on this machine |
| `z2-reread` on `5add8dcc7e9` | `ui-idle` treeCpuMs 3489.6, runs 3185, 3815.7, 3489.6, spread 630.7, load 5.55, idle-wakeups 8.41. `ui-inbox-large` first-frame 114, max-rss 16.3, spread 2.8, cpu 40, load 6.25 |
| `z2-pair-base` on `db4be5a53a3` and `z2-pair-head` on `5add8dcc7e9` | `ui-inbox-large` taken again back to back, since the `z2-reread` load lay 2.92 from the `after` load. first-frame 116 and 108, max-rss 16.2, spread 4.0 and 13.1, spread 3.8, cpu 40 and 30, treeCpuMs 197.3 and 181.5, loads 6.2 and 5.67 |

### Verdicts

The Case cell names the reading each median comes from, Re-measure first. Each margin is the larger max-minus-min spread of the two sets.

| ID | Case | Metric | Re-measure median | After median | Margin | Re-measure load | After load | Verdict |
|----|------|--------|-------------------|--------------|--------|-----------------|------------|---------|
| PF-01 | `ui-dead-tty`, remeasure and after | cpu-after-close | 30010 | 130 | 20 | 4.26 | 3.06 | better |
| PF-02 | `npm-suite`, remeasure and pf02 | wall | 284695.2 | 269777.4 | 54733.9 | 4.64 | 3.07 | waived |
| PF-03 | `cli-status-json`, remeasure and pf03 | max-rss | 141 | 130.9 | 5.7 | 6.33 | 4.43 | better |
| PF-04 | `soak-listener-idle`, pf03 and after | rss | 103.6 | 99.7 | 0.4 | 1.58 | 2.19 | better |
| PF-06 | `ui-idle`, remeasure and after | treeCpuMs | 7828.5 | 3612.9 | 467.7 | 4.26 | 3.85 | better |
| PF-07 | `cli-status-seed-20000`, seedcheck-2 and after | wall | 198 | 165.2 | 6.6 | 2.88 | 1.99 | waived |
| PF-08 | `cli-drain-empty`, pf03 and pf08 | cpu | 470 | 270 | 30 | 4.23 | 3.34 | better |
| PF-09 | `queue-drain-10-vault`, rerun-2 and after-2 | wall | 5528 | 5502.9 | 62.8 | 4.36 | 3.96 | waived |
| PF-11 | `npm-suite`, pf02 and pf11 | wall | 269777.4 | 315348.4 | 54733.9 | 3.07 | 3.91 | waived |
| PF-12 | `ui-idle`, remeasure and pf12 | idle-wakeups | 15 | 10.18 | 0.11 | 4.26 | 2.92 | waived |
| PF-13 | `ui-idle`, pf12 and pf13 | idle-wakeups | 10.18 | 9.32 | 0.05 | 2.92 | 1.37 | better |
| PF-15 | `cargo-suite`, rerun-1 and after-1 | wall | 32552.8 | 21383.1 | 2272.4 | 3.5 | 3.42 | better |

The other bars of each First check:

- PF-01: exited 1 in each of three runs, exit-after-close 0.19 s and cpu-after-close 130 ms, all under their bars.
- PF-02: the fall of 14917.8 ms lies inside the 54733.9 ms spread of its own reading, so the row is not better. Timeouts and failures read 0 and 1577 tests ran. `ADR-007` keeps the row and waives it on its CPU fall of 21.6 percent.
- PF-03: cpu 300 ms is under 350, and stdout is the same with temp paths and times masked.
- PF-04: it also beats 002's 102.8 by more than 0.3. `soak-intake-idle` stays level, rss 93.9 to 88.9 and idle-wakeups 0.27 to 0.28 inside a spread of 0.01 each side.
- PF-06: the crate test that counts one child per refresh is the build's. After the refresh fallback and the poll fix, `z2-reread` reads treeCpuMs 3489.6 against the `after` set's 3612.9 inside a margin of 630.7 at loads 5.55 and 3.85, level, so the row stays better than 002's 7828.5. `ui-inbox-large` is level too in the back-to-back pair `z2-pair-base` and `z2-pair-head`.
- PF-07: the quiet ratio is 1.48, at most 2, so `ADR-006` stands and no product change follows.
- PF-08: it also beats 002's 490 by more than 60, cpu 270 is under 400, and wall falls 277 to 175.1 against a spread of 61.
- PF-09: the fall of 25.1 ms lies inside the 62.8 ms spread. The first pair, inside the window of raised load, read 5431.7 and 5544.1. `ADR-009` reverts the row.
- PF-11: no file is above 0.9 of the wall, which passes, but the wall rose 45571 ms over `pf02`. In the back-to-back pair the head's suite took 332490.3 ms against 277242.1 ms on `4cde0025d48`. `ADR-008` reverts the row. The settling reading puts the suite at 306099.3 before the revert and 383135.5 after it, a rise of 77036.2 inside the margin of 90816.7, with `runner.vitest.ts` back as the last file to end in every run after the revert.
- PF-12: idle-wakeups fall past the spread, but 10.18 is not under 10 and `ui-redraw` cpu-per-key reads 0.65, above 0.6, so the First check is missed. `ui-dead-tty` passes PF-01's check. `ADR-010` keeps the row and waives it on its 32 percent fall in wake-ups.
- PF-13: it also beats 002's 15 by more than 0.11.
- PF-15: the `after` reading's load of 5.5 lay 2.19 from 002's 3.31, so the pair replaces both columns.

### Phase 19.3: improvements-build

The PF rows the operator approves are built, each with its own test, and each is shown better than 002's re-measure past the noise margin by the same harness case, with 001's baseline kept beside it.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/bots.cjs` | Modified | Light loads for the read verbs, the drain and the listeners, the empty drain's early return and `inbox --with` |
| `runtime/lib/run-context.ts` | Created | The run context and exit codes, so a read verb loads no runner |
| `runtime/lib/runner.ts`, `installer.ts`, `event-intake.ts`, `answer.ts`, `channel-whatsapp.ts`, `plist-render.ts` | Modified | The import edges that pulled in the runner, and the scheduled drain's empty return |
| `runtime/vitest.config.ts` | Modified | Two projects with their own worker caps |
| `runtime/tests/import-closure.vitest.ts`, `suite-shape.vitest.ts` and the module log fixtures | Created | The closure walks, the CLI module log and the suite shape |
| `runtime/tests/cli-run.vitest.ts`, `installer.vitest.ts`, `status-index.vitest.ts` | Modified | The named tests of PF-06, PF-07 and PF-08 |
| `crates/bots-tui/src/cli.rs`, `state.rs`, `data.rs`, `event.rs`, `app.rs`, `terminal.rs` | Modified | Hang-up exit, one timer, backed-off child wait, one child per refresh with its inbox fallback and the quiet poll |
| `crates/bots-tui/tests/` and its `fixtures/bots` | Modified | The named crate tests and the marker waits that replace fixed sleeps |
| `ARCHITECTURE.md`, `assets/architecture-map.html`, the parent `contracts/` pages, the feature catalog and the READMEs | Modified | The changed connections and every citation the rows moved |
| `scratch/harness/` and the reading files in `scratch/` | Created | The harness copy and every reading |
| `evidence/review.md` | Created | The review rows |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

DeepSeek V4.1 Flash workers wrote the rows, the fixes and the docs, one change per brief, through Vibe and then cli-pi. Each row is its own commit, and the readings ran one case at a time through the lock in detached worktrees of each named commit. The Fable Z2 review returned revise with 2 P1 and 6 P2. Each finding was closed by a fix, with its test seen failing where it has one, or by a revert, and a narrow Opus medium re-check passed with 2 P2, one fixed by moving five citations and one ruled with no change. The close ran on cli-pi only, since the Vibe launcher reads the keychain.

### Deviations

The plan unit wrote these docs from the 019 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Phase 2 held no task line at plan time | Its rows depended on the operator's approval in 002, so T002 added them on 2026-12-02 |
| 2 | Seeds corrected on this head | The table `Seeds corrected on this head` in `plan.md` |
| 3 | Every reading uses the harness copy and not 001's own file | `ADR-001`, `ADR-002` |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Opens after every 018 code unit | No shared file with a unit in flight. The coordinator's reading of Q054 |
| Same harness case before and after | Phase goal D4: each row's gain is shown better than 002's re-measure past the noise margin, with 001's baseline kept beside it |
| Vibe workers, at most 4 at once | The unit brief's executor and cap |
| `cargo test --frozen` in the crate gates | `--frozen` is `--locked` plus `--offline`, so the gate still fails on a stale `Cargo.lock` and also never reaches the network, which this child's goal D4 bars, and it matches the `--frozen` of 001's harness |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| npm test through the lock | 73 files and 1614 tests passed, exit 0, load 4.79 at the start. The plan's head ran 72 files and 1577 tests |
| typecheck | exit 0 |
| cargo test through the lock | every binary ok, 483 passed and 1 ignored, exit 0 |
| Child-write bar | prints 5 |
| Playbook | PASS, scenarios=58, violations=0 |
| Criterion 2 and AC-003 with the reverted-row alternative | print nothing, exit 0 |
| T004 counts | 12 and 12 in spec.md, 74 and 74 in after.md, the verdict check prints true |
| Review rows | 8 fable medium pass rows, no fail row |
| Strict validation and check-goal | RESULT: PASSED for both |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The settling reading is not a wall verdict.** The shared Vitest results cache started `runner.vitest.ts` late in every reverted run. Giving each side its own cache would close the wall question, and the ruling does not need it.
2. **PF-09's gain on a keychain store is unmeasured.** Goal D4 keeps the keychain out of every measurement, so the row was read on the file store only.
3. **The PF-12 and PF-13 tests pin the loop and wait functions.** A rewrite of their one-line callers could bypass them.
<!-- /ANCHOR:limitations -->

---
