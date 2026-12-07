---
title: "Implementation Summary"
description: "Records the 58-scenario run and the three deep-loop verdicts, the scenario fixes the run needed and the one product defect it filed."
trigger_phrases:
  - "manual testing scenarios implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios"
    last_updated_at: "2026-11-28T21:30:00Z"
    last_updated_by: "unit-013-orchestrator"
    recent_action: "Recorded the run and its verdicts"
    next_safe_action: "Hand the filed product defect to the deep-review phase"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-012-manual-testing-scenarios"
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
| **Spec Folder** | 013-manual-testing-scenarios |
| **Completed** | 2026-11-28 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

An operator can run all 58 scenarios from a plain terminal, and the run is recorded in one folder the recorder wrote. Every row in that folder is a `PASS` or a `FAIL` about behavior the run observed, and the two `FAIL` rows stand as one product defect filed against phase 002.

### Phase 13: manual-testing-scenarios

The corpus holds 58 scenarios in 17 categories. The 33 new files sit in ten category folders, the nine conversation scenarios first, and each one builds a throwaway world under `mktemp -d`, drives `.skilled/bin/bots.cjs` in it and removes the world in its last turn. No scenario reads a terminal, so the screen's refusal, its lib-level key handling and the `bots answer` write are each proved by a command an automated run can repeat.

The run is `.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity`, written by `record-playbook-run.cjs` with a tally of 56 PASS and 2 FAIL. The three deep-loop scenarios are recorded in their own folder, `.skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit`, at 2 PASS and 1 FAIL.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/{conversations,routines,activity,terminal-screen,working-place,memory,apps,vault,skills,channels}/` | Modified | The 33 new scenario files, re-checked against the contracts and fixed where a turn asserted a line the product does not print |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-run/answer-resumes-parked-run.md` | Modified | BOT-015, whose parked run record was expected to read `blockedStop` rather than `awaiting-decision` |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/schedule-lifecycle/schedule-install-held-and-removed.md` | Modified | BOT-021, which needed the checkout's `bots.cjs` link and the world's own run tree |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-stale-and-rebuild.md` | Modified | BOT-022, whose stale trigger never fired because the refresh always completed |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-json-open-item.md` | Modified | BOT-023, whose status row reads `needs-you` where the file expected `open` |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | Modified | The root index synced to the run: the counts, the wave plan and the 58-row scenario table |
| `.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/` | Created | The recorded run, written by the recorder |
| `.skilled/skills/system-skilled-bots/benchmark/reports/README.md` | Modified | The run's row in the benchmark index, replacing the dry-run row |
| `.skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/` | Created | The three deep-loop verdicts, written by the recorder |
| `.skilled/skills/system-deep-loop/benchmark/reports/README.md` | Modified | The deep-loop run's row in its benchmark index |
| `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/dry-run-2026-11-26/` | Moved | The 2026-11-26 dry run, moved out of the benchmark index so the recorder could write the real run |
| `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/contract-recheck.md` | Created | 33 rows, one per new file, plus a 25-line path sweep of BOT-001 to BOT-025 |
| `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md` | Created | The one product defect, the DLR-023 test gap and the ten scenario defects the run found |
| `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-*.csv` | Created | Six verdict files, one per execution batch |
| `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/transcripts/` | Created | 61 transcripts, one per executed scenario |
| `design/` | Created | Six design notes: the scenario contract, the state machines, the sequences, the refusal catalogue, the fixtures and the mockups |
| `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json` | Modified | Refreshed: the moved dry-run folder dropped, the new `.skilled/crates` directories added and the derived count moved from 884 to 890 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Wave 6 re-checked the 33 new files against `contracts/cli-json.md`, `contracts/refusals.md` and `design/refusal-catalogue.md` with 10 Vibe workers, one path-sweep worker and one move worker, then one merge worker and one root-index sync worker. The re-check fixed many mismatches before the run, the largest being a missing definition approval in every chat world.

Wave 7 executed the 58 scenarios and the three deep-loop scenarios with six parallel Vibe workers and one serial worker for the 12 launchd and secret-store scenarios. The first pass recorded 13 `FAIL` among the 58 and one among the three. Ten were scenario defects, fixed and re-run to `PASS`. They are BOT-015, BOT-021, BOT-022, BOT-023, BOT-039, BOT-054, BOT-055 and BOT-057, plus the world and cleanup halves of BOT-036 and BOT-038.

Wave 8 sent nine fix workers, a fold worker and a merge worker. Wave 9 re-ran the 10 fixed scenarios in four re-run workers, with one more cleanup fix. Every worker ran on `cli-mistral-vibe` at `deepseek-flash`, every run finished and no `cli-pi` fallback was used. The recorder runs and the gates were run by the orchestrator.

Every bots command in a scenario ran under `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY`, because a Vibe worker carries the bot-child marker. No child-write-refused line and no recursion-guard line appeared in any transcript.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Every bots command ran with the bot-child marker unset | A Vibe worker carries `AI_SESSION_CHILD`, and the product refuses a write inside a bot run, so each block ran under `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY` and no refusal line appeared |
| Every chat world carries a definition approval | The product refuses a chat turn whose bot definition is unapproved, so the largest re-check fix was adding that approval to every chat world |
| The schedule scenarios name the world's own run tree and put the stub executor first on PATH | The corpus runs from a linked worktree, which the product refuses as a scheduled run tree on purpose, and a fired job runs the executor pinned at install |
| The floor refusal is read strictly | The install prints `bots: checker-failed: FAIL: routine-floor-15-minutes: ...` where the contract names `bots: routine-floor-15-minutes`, so BOT-036 and BOT-038 record `FAIL` and the defect is filed rather than the scenario loosened |
| DLR-023 is filed outside the build | The suite passes 112 of 112 and holds no case for the expanded-label collision check at `lib/deep-loop/executor-config.ts:1346`, and no commit since 79519553b62 touched that file or its test, so it is not a defect against 007 or 008 |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Gate | Command | Observed result |
|------|---------|-----------------|
| Package validator | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` | `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58 categories=17 operator=52 routing_gold_excluded=6 violations=0 warnings=0` |
| Coverage | the same command with `--coverage` | `COVERAGE recorded=58/58 result_files=1 runs_without_results_csv=0` |
| One recorded run | `ls .skilled/skills/system-skilled-bots/benchmark/reports/*/results.csv` | one path, `.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/results.csv` |
| Row count | `rg -c '^BOT-0' RUN/results.csv` and `rg -c ',(PASS\|FAIL\|SKIP),' RUN/results.csv` | `58` and `58` |
| Recorder provenance | `rg -c '^# recorded by record-playbook-run.cjs' RUN/results.csv` | `1` |
| No `SKIP` row | `rg -c ',SKIP,' RUN/results.csv` | prints nothing and exits 1 |
| Regression rows | `rg -c '^BOT-0(0[1-9]\|1[0-9]\|2[0-5]),' RUN/results.csv` | `25`, and the search for a `FAIL` among them exits 1 |
| Filed `FAIL` rows | `rg -c ',FAIL,' RUN/results.csv` | `2`, BOT-036 and BOT-038, both in `scratch/failures.md` under Product defects with phase 002 and requirement 002 REQ-005 |
| Benchmark index row | `rg -n '^\| Executed \| Folder \|' .skilled/skills/system-skilled-bots/benchmark/reports/README.md` and `rg -c 'manual-testing-playbook--openbot-parity'` on that file | line 24 and `1` |
| Deep-loop rows | `rg -c '^DLR-0(02\|23\|64),'` on the deep-loop `results.csv` and the provenance count on that file | `3` and `1`, at 2 PASS and 1 FAIL |
| Contract re-check | `rg -c '^\| BOT-0' scratch/contract-recheck.md` and the 25-line path sweep | `33` and `25` |
| No stale verb | `rg -c 'pbots check'` over the playbook | exits 1 |
| Packet validator | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios --strict` | `RESULT: PASSED` with `Errors: 0  Warnings: 0`, after `repair-derived.cjs --apply` re-derived this folder's `graph-metadata.json` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The install refuses a sub-floor cron under the wrong name.** BOT-036 and BOT-038 record `FAIL` because `bots schedule install` prints `bots: checker-failed: FAIL: routine-floor-15-minutes: ...` where `contracts/refusals.md` section 3 names `bots: routine-floor-15-minutes`. The installer runs the checker in its preflight and surfaces the checker's line under `checker-failed`, so an operator never sees the floor refusal by its own name. Filed against 002 REQ-005 in `scratch/failures.md` for the deep-review phase.
2. **DLR-023 has no test for the expanded-label collision.** The suite passes 112 of 112 and holds no case for the check at `lib/deep-loop/executor-config.ts:1346`. No commit since 79519553b62 touched that file or its test, so the gap predates this build and is filed under Outside this build rather than against 007 or 008.
3. **Three launchd override entries outlive their jobs.** `launchctl print-disabled` holds `=> enabled` entries for `com.skilled.bots.local_2fbots-playbook.pb-weekday.0`, `pb-slot.0` and `pb-fifteen.0`, and none of the three holds a job. macOS keeps the entry after `launchctl enable` and only root can remove it. `launchctl list` and `~/Library/LaunchAgents` hold only `com.skilled.deem-update` and `com.skilled.orphan-sweep`, no `skilled-bots` keychain item exists and no `~/stub-receipts` folder exists.
4. **The transcripts quote the operator's own user name and temp paths.** The 61 files under `scratch/transcripts/` carry the absolute paths the run used, including the operator's home directory and `/var/folders` temp roots. They are evidence of one machine's run, so a reader on another machine sees paths that do not exist there.
<!-- /ANCHOR:limitations -->

---
