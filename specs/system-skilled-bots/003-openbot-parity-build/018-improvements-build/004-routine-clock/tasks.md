---
title: "Tasks: Phase 4: routine-clock"
description: "Fifteen tasks across seven waves: W1 to W4 build the routine clock, the schedule preview and the failure notice, and W5 to W7 review, fix and close the unit."
trigger_phrases:
  - "routine clock tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: routine-clock

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output`

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/004-routine-clock
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1`, and `rows_tested` prints nothing when every row has a test.
<!-- /ANCHOR:notation -->

---

## AI Execution Protocol

### Pre-Task Checklist
Before starting any task, verify:
1. [ ] spec.md scope unchanged
2. [ ] The task's wave is the current wave in the Waves table
3. [ ] Every task the wave depends on is marked `[x]` with its verify output read
4. [ ] No other live worker writes any file this task names
5. [ ] The child-write bar check (S4) still prints its count

### Execution Rules
| Rule | Description |
|------|-------------|
| TASK-SEQ | Complete waves in table order, and tasks that share a file one after another |
| TASK-SCOPE | Write only the files the task names |
| TASK-VERIFY | Run the task's verify yourself and read its output and exit status |
| TASK-DOC | Mark a task `[x]` only after its verify passed |
| TASK-SYNC | Start the next wave only when every task of this one is verified |

### Status Reporting Format
Each worker reports: the task id, the files changed, each verify command with its full output and
exit status, and any open question.

### Blocked Task Protocol
A failed verify gets one retry on the same task, files and verify, on `cli-pi` at
`llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`. A second failure marks the task `[B]`
BLOCKED with its output, holds the unit and stops the wave.

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017` and `018.002`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report. Done: 017 (`e96dc2fa237`) and 002 (`ba90ffa9651`) are ancestors of `afe33607c63`, `rg -c nextFireAt` exits 1, `FATIGUE_THRESHOLD = 10` sits at line 38, and `Base:` is written. Parked: T003 until 018.006 merges, T008 until 018.003 merges, T006, T007, T009, Z1 and Z5 until the surface set reaches this unit.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] `routine-state.ts` (IO-11, IO-21, IO-24), in `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts` and `.skilled/skills/system-skilled-bots/runtime/tests/routine-state.vitest.ts`. Verify: REQ-002 `vt routine-state.vitest.ts IO-11` prints `1`, REQ-007 `vt routine-state.vitest.ts IO-21` prints `1` and REQ-008 `vt routine-state.vitest.ts IO-24` prints `1`. Done on Vibe: all three print `1`. The missed-slot half of REQ-002 lands with T003, so AC-002 stays open until then.
- [x] T002 [W1] [P] `slot-lister.ts` and `cron-translator.ts` (IO-18), in `.skilled/skills/system-skilled-bots/runtime/lib/slot-lister.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts` and `.skilled/skills/system-skilled-bots/runtime/tests/cron-translator.vitest.ts`. Verify: REQ-006 `vt cron-translator.vitest.ts IO-18` prints `1`. Done on cli-devin: prints `1`.
- [x] T003 [W1] [P] `status.ts`, `routine.ts` and `slot-accounting.ts` (IO-11), in `.skilled/skills/system-skilled-bots/runtime/lib/status.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` and `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts`. Verify: REQ-002 `vt routine-state.vitest.ts IO-11` prints `1`. Done after 018.006 merged, on cli-devin and cli-pi: `status.ts` gains `routineNextFire`, null for any start that is not an installed unheld cron schedule, and `slot-accounting.ts` gains `readLastFire`, whose missed slots are null when the fire record holds no summary. `routine.ts` needed no change, because 018.006 already phrases the `event` start in `describeStart`. Both `vt routine-state.vitest.ts IO-11` and `vt status.vitest.ts IO-11` print `1`.
- [x] T004 [W2] [P] `delivery.ts` and `runner.ts` (IO-03), in `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` and `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts`. Verify: REQ-001 `vt delivery.vitest.ts IO-03` prints `1`. Done on Vibe in two briefs, `delivery.ts` in W1 and `runner.ts` in W2: prints `1`. The local-only inbox notice of D1 is held, see the implementation summary.
- [x] T005 [W1] [P] `repo-config.ts` (IO-21), in `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` and `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts`. Verify: REQ-007 `vt repo-config.vitest.ts IO-21` prints `1`. Done on cli-pi in W1, since it reads no W1 output: prints `1`.
- [x] T006 [W3] [P] `bots.cjs` and five briefs, in `.skilled/bin/bots.cjs`. Verify: REQ-003 `vt cli-run.vitest.ts IO-11` prints `1`, REQ-005 `vt cli-run.vitest.ts IO-08` prints `1` and REQ-006 `vt cli-run.vitest.ts IO-18` prints `1`. Carried from the pre-review: `routinesVerb` calls `failureStreak` once per bot with the default threshold, so it moves to one `failureStreaks` call with the repository's `fatigueThreshold`. The preview prints a note when fewer than five slots exist, as `0 0 29 2 *` gives one. The rows carry the four keys in the shape the implementation summary records. Done on cli-pi and cli-devin in four briefs: one `failureStreaks` call with the repository threshold, the four keys, `what` in the text row and the preview with its notes. Each prints `1`.
- [x] T007 [W3] [P] `cli-run` tests, in `$RT/tests/cli-run.vitest.ts`. Verify: REQ-003 `vt cli-run.vitest.ts IO-11` prints `1`, REQ-005 `vt cli-run.vitest.ts IO-08` prints `1` and REQ-006 `vt cli-run.vitest.ts IO-18` prints `1`. Done: each prints `1`, the pair check proves an `event` start and an uninstalled cron start read `nextFireAt` null with no crash, and IO-21 proves the routines streak stops at the repository threshold.
- [x] T008 [W4] [P] The crate and both `routines.json` copies, in `.skilled/crates/bots-tui/src/model.rs`, `.skilled/crates/bots-tui/src/view/panes.rs`, `.skilled/crates/bots-tui/tests/panes.rs`, `.skilled/crates/bots-tui/tests/fixtures/payloads/routines.json` and `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/routines.json`. Verify: REQ-004 `ct io_11_` prints at least `1`, and `diff` of the two `routines.json` copies prints nothing. Done on cli-pi after Vibe's 402: `ct io_11_` prints `1`, both copies match, and the Routines frames in both `mockups.md` copies and one assertion in `tests/panes/routines.rs` changed with the drawn rows.
- [x] T010 [W4] The local-only failure notice of D1 under Q047: `failure-notice` joins `ITEM_KINDS` in `needs-you.ts`, `answer.ts` takes `dismiss` and queues no run, `routine-state.ts` raises the notice and `runner.ts` raises it once on the first failure in a row of a local-only bot, with tests in `needs-you.vitest.ts`, `answer.vitest.ts`, `routine-state.vitest.ts` and `delivery.vitest.ts`. Verify: `vt needs-you.vitest.ts IO-03`, `vt answer.vitest.ts IO-03` and `vt delivery.vitest.ts IO-03` each print `1`. Done on cli-devin and cli-pi: all three print `1`, and the revert proofs are in the implementation summary.
- [x] T009 [W4] [P] The contracts, in `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` and `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` section 6. Verify: REQ-004 `ct io_11_` prints at least `1`, and `diff` of the two `routines.json` copies prints nothing. Done: `ct io_11_` reports 2 passed and the diff prints nothing. `refusals.md`, the state sample and the screen contract section 7 changed with them.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 [W4] Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T009 is verified, in the same worker slot. Carried from the pre-review: `runtime/lib/README.md` line 65 still says ten failures and lists four state fields. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`. Done in five briefs over the catalog, the playbook, the hub, mode and command docs, the READMEs and `command-metadata.json`. The validator prints `PASS` with `scenarios=58` and `violations=0`. The two guides are left to 018.016.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: routine-clock]` to `[built: routine-clock]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: routine-clock]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 [W5] Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: routine-clock]`. Verify: `ls $F/evidence/review.md` exits 0. Done: a Fable medium pre-review read `881421254e6` and round one ran on Opus 5.5 high under Q049, VERDICT revise with 1 P1 and 9 P2. `ls` exits 0.
- [x] Z3 [W6] Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Done on cli-devin and cli-pi in eleven one-change briefs over three waves, one commit per finding, each code fix and pin proven by reverting it in place. The fail count prints nothing. The narrow round two on Opus high passed with 1 P2, fixed in `14e291702ae`, and its row is in the review record.
- [x] Z4 [W7] Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`. Done: every acceptance row reads `Met` and strict validation prints `RESULT: PASSED`. The 018 map row is the top orchestrator's to set when it merges the unit, as for 018.006.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 `routine-state.ts` (IO-11, IO-21, IO-24). T002 `slot-lister.ts` and `cron-translator.ts` (IO-18). T003 `status.ts`, `routine.ts`, `slot-accounting.ts` (IO-11) | REQ-002, REQ-007, REQ-008 |
| W2 | 2 | T004 `delivery.ts` and `runner.ts` (IO-03). T005 `repo-config.ts` (IO-21) | REQ-001 |
| W3 | 2 | T006 `bots.cjs`, five briefs. T007 `cli-run` tests | REQ-003, REQ-005, REQ-006 |
| W4 | 4 | T008 crate and both `routines.json` copies. T009 contracts. Z1 runs after T009 | REQ-004, and `diff` of the two `routines.json` copies prints nothing |
| W5 to W7 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |

Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`. A unit that fails both is held.

No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested IO-03 IO-11 IO-08 IO-18 IO-21 IO-24` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-03|IO-11|IO-08|IO-18|IO-21|IO-24) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [x] **S3** `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [x] **S4** `bash -c 'for v in "run x" drain "schedule preview x"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `3`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the six rows, D1 to D6 and REQ-001 to REQ-008.
- **Plan**: `plan.md` holds the four build waves, the three-wave tail, ADR-001 and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-015, the closure gate.
- **Goal**: `goal.md` holds the durable directive and the seven completion criteria.
- **Phase parent**: `../spec.md` holds the nineteen children, the build waves W19 to W34 and the phase handoff criteria.
- **Parent packet**: `../../spec.md` holds the eighteen phases of the OpenBot parity build.
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

Some checks below pass before the build by design. A doc guard reads this folder's own `spec.md`, `plan.md`, `tasks.md` or `acceptance-criteria.md` and checks that the plan docs agree. A pre-implementation check confirms the merged state or the Measured Behavior gap before the first wave. A regression guard says so on its own line and must still pass after the build. Every other check fails until the build lands.

A failed verify gets one retry on the same task, files and verify, then the task is marked `[B]` BLOCKED with its output and the wave stops.

- [x] CHK-001 [P0] Every `[x]` task carries its verify command, full output and exit status in the worker's report
- [x] CHK-002 [P1] A `[B]` task names its failing output and holds the unit, so no later wave starts
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-004 [P0] Each Measured Behavior check of `spec.md` still shows the gap: `rg -c nextFireAt $RT/lib $B` exits 1
- [x] CHK-005 [P1] `018.017` and `018.002` have merged into `system-skilled-bots` before W1 starts, and `018.003` and `018.006` before the first task that writes a file they own
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] `cd $RT && npm run typecheck` exits 0
- [x] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0
- [x] CHK-008 [P1] `rg deny_unknown_fields $CR/src` prints nothing, so the additive fields keep `PAYLOAD_CONTRACT` at 1 and `schemaVersion` at `'2'` (D3, 018 D6). This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-009 [P0] `rows_tested IO-03 IO-11 IO-08 IO-18 IO-21 IO-24` prints nothing
- [x] CHK-010 [P0] `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-03|IO-11|IO-08|IO-18|IO-21|IO-24) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`
- [x] CHK-011 [P0] `ct io_11_` prints at least `1` (REQ-004)
- [x] CHK-012 [P1] `diff` of the two `routines.json` copies prints nothing
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-013 [P0] Each Z3 fix commit carries a test that fails when the fix is reverted
- [x] CHK-014 [P0] `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing after Z3
- [x] CHK-015 [P1] `evidence/review.md` pins each row to its commit, not a moving branch range
- [x] CHK-034 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: routine-clock]' $SK/ARCHITECTURE.md` prints nothing
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-016 [P0] The child-write bar prints `3`: `bash -c 'for v in "run x" drain "schedule preview x"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` (S4)
- [x] CHK-017 [P0] `schedule` stays in `CHILD_REFUSED_VERBS` in `.skilled/bin/bots.cjs` (D4)
- [x] CHK-018 [P1] `bots schedule preview <id>` is a pure read and touches no launchd (D4, REQ-006)
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-019 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file
- [x] CHK-020 [P0] `$P/contracts/cli-json.md` holds `nextFireAt`, `lastRun`, `lastFire` and `missed` (D3)
- [x] CHK-021 [P1] `$P/contracts/records.md` section 6 records the last run id, instant and outcome (D2)
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-022 [P1] Both `routines.json` copies changed in one commit, because `.github/workflows/bots-runtime.yml:180-189` diffs them
- [x] CHK-023 [P1] `$F/scratch/` holds only working notes and is cleaned before completion
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 15 | 15 of 15 done |
| REQ rows | 8 | 8 of 8 done |
| Acceptance rows | 15 | 15 of 15 done |

**Verification Date**: 2026-11-30
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-024 [P0] ADR-001 is followed by T004: a failure message goes out only when the failure streak is one (D1)
- [x] CHK-025 [P1] D1 to D6 each have the task that builds them: D1 T004, D2 T001 and T003, D3 T001 and T008, D4 T002 and T006, D5 T001 and T005, D6 T001
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-026 [P1] One call on a twenty-bot repository lists the records folder once: `vt routine-state.vitest.ts IO-24` prints `1` (REQ-008, NFR-P01)
- [x] CHK-027 [P1] The streak is computed from one records read per call (D6)
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-028 [P0] The phase installs no launchd job: `bots schedule preview <id>` is a pure read (D4, REQ-006)
- [x] CHK-029 [P1] The rollback reverts this child's commits newest first, so the contracts, the crate and both `routines.json` copies come back before the runtime modules they describe
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-030 [P1] `PAYLOAD_CONTRACT` stays 1 and `schemaVersion` stays `'2'`, so the new fields are additive (018 D6)
- [x] CHK-031 [P1] `rg deny_unknown_fields $CR/src` prints nothing, so no reader rejects the new fields (018 D6). This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-032 [P1] `spec.md`, `plan.md` and `tasks.md` agree on the six rows and REQ-001 to REQ-008
- [x] CHK-033 [P1] `acceptance-criteria.md` holds AC-001 to AC-015 and each verification cell matches its REQ row
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Fable 5.2 medium, Opus 5.5 high under Q049 | Phase review, one pass (D5) | [x] Approved, every finding fixed. The narrow round two passed and its P2 is fixed | 2026-11-30 |
| Orchestrator | Runs the gates and merges the unit (Z4) | [x] Approved, gates green. The merge is the top orchestrator's | 2026-11-30 |
<!-- /ANCHOR:sign-off -->
