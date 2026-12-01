---
title: "Tasks: Phase 11: declared-chain"
description: "Thirteen tasks in three build waves and four tail waves, from the chain reader to the contracts."
trigger_phrases:
  - "declared chain tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 11: declared-chain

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
F=$N/011-declared-chain
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested` prints one `no test for <ROW>` line per row that has no named test.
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

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017`, `018.006` and `018.008`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] `chain.ts` reader and planner (`$RT/lib/chain.ts`). Verify: `ls $RT/lib/chain.ts` exits 0.
- [x] T002 [W1] [P] Approval store in `installer.ts` and `state-root.ts`, made the default of the drain's `approvedWorkflowDigest` seam in `request-drain.ts` (`$RT/lib/installer.ts`, `$RT/lib/state-root.ts`, `$RT/lib/request-drain.ts`). Verify: REQ-002 `vt chain.vitest.ts "WF-10 drift"` prints `1`, and `rg -c 'approvedWorkflowDigest \?\? \(\(\) => null\)' $RT/lib/request-drain.ts` prints nothing.
- [x] T003 [W1] [P] `bot-check.cjs` chain fixture (`$SK/scripts/bot-check.cjs` and its chain fixture). Verify: `rg -c 'chain' $SK/scripts/bot-check.cjs` prints at least `1`.
- [x] T004 [W2] [P] The drain hook and `run-record.ts` (`$RT/lib/request-drain.ts`, `$RT/lib/run-record.ts`). Verify: REQ-001 `vt chain.vitest.ts "WF-10 follows"` prints `1`, REQ-003 `vt chain.vitest.ts "WF-10 bounds"` prints `1`, and REQ-006 `vt chain.vitest.ts "WF-10 record"` prints `1`.
- [x] T005 [W2] [P] `chain` tests (`$RT/tests/chain.vitest.ts`). Verify: REQ-004 `vt chain.vitest.ts "WF-10 bar"` prints `1`.
- [x] T006 [W3] [P] `bots.cjs` approve verb (`$B`). Verify: REQ-005 `SKILLED_BOT_RUN_ID=x node $B workflow approve x 2>&1 | head -1 | rg -c '^bots: child-write-refused'` prints `1`.
- [x] T007 [W3] [P] Contracts and `lib/README.md` (`$P/contracts/records.md`, `$P/contracts/refusals.md`, `$RT/lib/README.md`). Verify: `rg -c 'workflow runs no write inside a bot run' $P/contracts/refusals.md` prints at least `1`, and `rg -c 'CHAIN_STEP_CAP' $P/contracts/records.md` prints at least `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: declared-chain]` to `[built: declared-chain]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: declared-chain]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 Fable 5.2 medium, one pass. Read `git diff <Own-change base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: declared-chain]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Post-merge follow-up: the chain race case under load

The operator approved this follow-up after the merge, on 2026-12-01. Under disk-flush load the two-drain race case failed with `Hook timed out in 10000ms`, because the file's afterEach hook deleted all eight rounds' temp folders, about 2,700 entries, in one synchronous pass that took 12 to 16 s. An aborted case also left its two followers spinning for up to 60 s.

- [x] T-FU1 The race case deletes each round's temp folders at the end of the round and has its own 180 s budget, and `RACE_ROUNDS` stays 8. A hook kills every follower still live when a case ends by its pid, and the follower driver stops spinning once the test process that started it is gone (`$RT/tests/chain.vitest.ts`, `$RT/tests/fixtures/chain-race-driver.cjs`). No file under `$RT/lib` changed. Verify: `vt chain.vitest.ts "WF-10 bounds"` prints `1`.
- [x] T-FU2 Under eight node loops that write, flush and unlink small files, the case passed 5 of 5 with case times of 58.8 to 65.7 s and an afterEach hook of 0 to 1 ms. Without load it passed 5 of 5 in 8.6 to 9.9 s. With the per-round delete undone under the same load it failed 2 of 2 with `Hook timed out in 10000ms`, the hook taking 17.9 s and 15.3 s. Aborted by a temporary 5 s timeout, 2 of 2 runs left no follower behind. Verify: `pgrep -fl chain-race-driver` printed nothing at once and for 3 s after each aborted run.
- [x] T-FU3 This section, the follow-up paragraph in `implementation-summary.md` and the race case evidence in AC-003. The ten citations into `chain.vitest.ts` in `acceptance-criteria.md` moved by the lines the fix added. No REQ was added, because no behaviour changed. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 `chain.ts` reader and planner. T002 approval store in `installer.ts` and `state-root.ts`. T003 `bot-check.cjs` chain fixture | REQ-002 |
| W2 | 2 | T004 the drain hook and `run-record.ts`. T005 `chain` tests | REQ-001, REQ-003, REQ-004, REQ-006 |
| W3 | 2 | T006 `bots.cjs` approve verb. T007 contracts and `lib/README.md` | REQ-005 |
| W4 to W7 | 1 | Z1, Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested WF-10` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(WF-10) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [x] **S4** `bash -c 'for v in "run x" drain "workflow approve x" "workflow approve" "enqueue x --source t --key k"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [x] **SC-007** `ls $RT/lib/chain.ts` exits 0, `rg -c 'enqueue' $RT/lib/chain.ts` prints nothing, and `rg -c 'enqueue' $RT/lib/request-drain.ts` prints at least `1`, so only the drain holds the enqueue call.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the row, the six decisions and the six REQ rows.
- **Plan**: `plan.md` holds the file list, the waves and the sizing.
- **Acceptance**: `acceptance-criteria.md` holds the thirteen acceptance rows that decide closure.
- **Goal**: `goal.md` holds the completion criteria that decide done.
- **Parent spec**: `../spec.md` holds the 018 improvements build and its nineteen children, and `../goal.md` holds the D1 to D9 decisions.
- **Parent packet spec**: `../../spec.md` holds the 003 openbot parity build, the packet this phase sits under.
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

A blocked task gets one retry on the same task, files and verify, then marks `[B]` with its output and holds the wave.

- [x] CHK-001 [P0] A failed verify gets one retry on the same task, files and verify, then marks `[B]` with its output and holds the wave: `rg -c '^- \[B\]' $F/tasks.md` prints nothing when the phase closes
- [x] CHK-002 [P1] No task is marked `[x]` before its verify passed: `rg -c '^- \[x\] T[0-9]{3}' $F/tasks.md` prints nothing until the first verify passes
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-004 [P0] The Measured Behavior gap still shows on the merged code: `ls $RT/lib/chain.ts` fails and `rg -c 'workflow approve' $B` prints nothing
- [x] CHK-005 [P0] `018.017`, `018.006` and `018.008` have merged into `system-skilled-bots` before W1 starts, and `018.010` before the first task that writes a file it owns: `ls $SK/ARCHITECTURE.md` exits 0, `rg -c 'needs' $RT/lib/workflow.ts` prints at least `1` and `rg -c 'workflow' $RT/lib/run-record.ts` prints at least `1`
- [x] CHK-006 [P1] The child-write bar still prints its count before the first write: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-007 [P0] `cd $RT && npm run typecheck` exits 0
- [x] CHK-008 [P0] `cd $RT && npm test` exits 0
- [x] CHK-009 [P0] D4: `CHAIN_STEP_CAP` is 8: `rg -c 'CHAIN_STEP_CAP' $RT/lib/chain.ts` prints at least `1`
- [x] CHK-010 [P1] D1: the drain enqueues a ready step with source `chain`: `rg -c 'source: CHAIN_SOURCE' $RT/lib/request-drain.ts` prints at least `1`. The drain names the source through `CHAIN_SOURCE`, which `chain.ts` defines as `'chain'`, so the original literal search for `'chain'` in `request-drain.ts` printed nothing
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-011 [P0] Every row of this phase has a named test: `rows_tested WF-10` prints nothing
- [x] CHK-012 [P0] S1: `(cd $RT && NO_COLOR=1 npx vitest run -t "^(WF-10) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`
- [x] CHK-013 [P0] Every acceptance row reads `Met` or `Waived`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing
- [x] CHK-014 [P1] REQ-003: `vt chain.vitest.ts "WF-10 bounds"` prints `1`
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-015 [P0] `$F/evidence/review.md` holds Z2's row header: `rg -c '^\| Commit \| Finding \| Regression test \| Fails when reverted \| Model \| Effort \| Verdict \|$' $F/evidence/review.md` prints `1`
- [x] CHK-042 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: declared-chain]' $SK/ARCHITECTURE.md` prints nothing
- [x] CHK-016 [P0] Every fix commit carries a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing
- [x] CHK-017 [P1] Fable medium re-read each fix commit and added its row: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`
- [x] CHK-018 [P1] Evidence is pinned to a commit, not a moving branch range: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-019 [P0] S4, the child-write bar: `bash -c 'for v in "run x" drain "workflow approve x" "workflow approve" "enqueue x --source t --key k"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`
- [x] CHK-020 [P0] D2 and NFR-S01: approve is refused inside a bot run: `SKILLED_BOT_RUN_ID=x node $B workflow approve x 2>&1 | head -1 | rg -c '^bots: child-write-refused'` prints `1`
- [x] CHK-021 [P0] D2: the refusal text is recorded: `rg -c 'workflow runs no write inside a bot run' $P/contracts/refusals.md` prints at least `1`
- [x] CHK-022 [P1] D5: `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS`: `rg -c "'enqueue'" $B` prints at least `1` and `rg -c "'drain'" $B` prints at least `1`. This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-023 [P0] Z1's surface sync ran: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`
- [x] CHK-024 [P1] `$P/contracts/records.md` names the chain's step cap beside the run record's `workflow` group: `rg -c 'CHAIN_STEP_CAP' $P/contracts/records.md` prints at least `1`
- [x] CHK-025 [P1] `$P/contracts/refusals.md` and `$RT/lib/README.md` quote the new refusal and the chain: `rg -c 'workflow runs no write inside a bot run' $P/contracts/refusals.md` prints at least `1`, and `rg -c -F 'chain.ts' $RT/lib/README.md` prints at least `1`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-026 [P1] The chain module and its tests sit in the runtime: `ls $RT/lib/chain.ts $RT/tests/chain.vitest.ts` exits 0
- [x] CHK-027 [P1] The chain fixture sits beside `bot-check.cjs`: `rg -c 'chain' $SK/scripts/bot-check.cjs` prints at least `1`
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 13 | 5 of 13 done: T000, T001, T003, T004 and T005 |
| REQ rows | 6 | 5 of 6 have a passing named test. REQ-002 passes on the drain's approval seam until T002 writes the store. REQ-005 waits for T006 |
| Acceptance rows | 13 | 0 of 13 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-028 [P0] D1: the actor is the drain, so `chain.ts` holds no enqueue call: `ls $RT/lib/chain.ts` exits 0, `rg -c 'enqueue' $RT/lib/chain.ts` prints nothing, and `rg -c 'enqueue' $RT/lib/request-drain.ts` prints at least `1`
- [x] CHK-029 [P0] D2: the approved sha256 is stored by the installer: `rg -c 'sha256' $RT/lib/installer.ts` prints at least `1`
- [x] CHK-030 [P1] D2: the approved hash lives under the state root: `rg -c 'sha256' $RT/lib/state-root.ts` prints at least `1`
- [x] CHK-031 [P1] D6: the drain hook sets the run record's `workflow` group: `vt chain.vitest.ts "WF-10 record"` prints `1`
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-032 [P1] NFR-P01: the cap is 8, so a ninth step is refused: `vt chain.vitest.ts "WF-10 bounds"` prints `1`
- [x] CHK-033 [P2] No benchmark file is added: `BASE=$(sed -n 's/^Own-change base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Own-change base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD | rg -c -i 'bench'` prints nothing
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-034 [P0] No new launchd job or schedule is added: `BASE=$(sed -n 's/^Own-change base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Own-change base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $RT/lib/plist-render.ts` prints nothing
- [x] CHK-035 [P1] No new config key is added, because the approved hash lives under the state root: `BASE=$(sed -n 's/^Own-change base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Own-change base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $RT/lib/repo-config.ts` prints nothing
- [x] CHK-036 [P2] The rollback is one revert of the phase commit: `BASE=$(sed -n 's/^Own-change base: //p' $F/implementation-summary.md); test -n "$BASE" && git log --oneline "$BASE"..HEAD` lists the commits it covers
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-037 [P1] No dependency is added: `BASE=$(sed -n 's/^Own-change base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Own-change base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $RT/package.json` prints nothing
- [x] CHK-038 [P2] No license or notice file changes: `BASE=$(sed -n 's/^Own-change base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Own-change base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD | rg -c -i 'licen[cs]e'` prints nothing
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-039 [P1] `spec.md` and `tasks.md` agree on the six REQ ids: `rg -c '^\| REQ-00[1-6] \|' $F/spec.md` prints `6`
- [x] CHK-040 [P1] `plan.md` and `tasks.md` agree on the three build waves: `rg -c '^\| W[1-3] \|' $F/tasks.md` prints `3`
- [x] CHK-041 [P2] `implementation-summary.md` keeps T000's `Base:` line and records the deviations: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| The operator | Merges the phase commit into `system-skilled-bots` | [ ] Approved | |
<!-- /ANCHOR:sign-off -->
