---
title: "Tasks: Phase 6: declared-workflows"
description: "Fourteen tasks in three build waves and four tail waves, from the workflow reader to the contracts."
trigger_phrases:
  - "declared workflows tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 6: declared-workflows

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
F=$N/006-declared-workflows
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1`, and `rows_tested` prints one `no test for <ROW>` line per row that has no named test.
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

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017`, `018.001` and `018.002`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] `workflow.ts` reader and tests (`$RT/lib/workflow.ts`, `$RT/tests/workflow.vitest.ts`). Verify: `ls $RT/lib/workflow.ts $RT/tests/workflow.vitest.ts` exits 0, and `(cd $RT && npm run typecheck)` exits 0.
- [x] T002 [W1] [P] `definition.ts`, `routine.ts`, `request-record.ts` event start and tests (`$RT/lib/definition.ts`, `$RT/lib/routine.ts`, `$RT/lib/request-record.ts`, `$RT/tests/definition.vitest.ts`, `$RT/tests/routine.vitest.ts`). Verify: REQ-004 `vt definition.vitest.ts WF-07` prints `1` and `vt routine.vitest.ts WF-07` prints `1`.
- [ ] T003 [W1] [P] `bot-template.txt` and `bot-definition.md` (`$SK/assets/bot-template.txt`, `$SK/skilled-bot-creation/references/bot-definition.md`). Verify: `rg -c -i 'workflow' $SK/assets/bot-template.txt` prints at least `1`, and `rg -c -i 'workflow' $SK/skilled-bot-creation/references/bot-definition.md` prints at least `1`. The `bot-template.txt` brief landed and its grep prints `1`. The `bot-definition.md` brief is parked until `018.005` merges, so the task stays open.
- [x] T004 [W2] [P] `bot-check.cjs`, three briefs: workflow scan, step and needs checks, event checks (`$SK/scripts/bot-check.cjs`). Verify: REQ-005 `vt bot-check.vitest.ts WF-08` prints `1`.
- [x] T005 [W2] [P] Fixtures and `bot-check` tests (`$SK/scripts/fixtures/workflow-*`, `$RT/tests/bot-check.vitest.ts`). Verify: REQ-006 `ls -d $SK/scripts/fixtures/workflow-*/ | rg -c .` prints at least `7`.
- [ ] T006 [W3] [P] `bots.cjs` verb (`$B`). Verify: REQ-001 `vt workflow.vitest.ts WF-03` prints `1`, REQ-002 `vt workflow.vitest.ts WF-05` prints `1`, REQ-003 `vt workflow.vitest.ts "WF-05 precheck gate"` prints `1`, and REQ-008 `SKILLED_BOT_RUN_ID=x node $B workflow check 2>&1 | rg -c 'child-write-refused'` prints nothing while its first line is not `bots: unknown verb: workflow`.
- [x] T007 [W3] [P] Doctor presentation and router line (`.skilled/commands/doctor/bots.md`, `.skilled/commands/doctor/assets/doctor-bots-presentation.txt`). Verify: REQ-007 `rg -c -F 'bots workflow check' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1`.
- [ ] T008 [W3] [P] Contracts and `lib/README.md` (`$P/contracts/records.md`, `$P/contracts/cli-json.md`, `$P/contracts/refusals.md`, `$RT/lib/README.md`). Verify: `rg -c 'routine-event-source-unknown' $P/contracts/refusals.md` prints at least `1`, and `rg -c 'workflow check' $P/contracts/cli-json.md` prints at least `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] Z1 Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: declared-workflows]` to `[built: declared-workflows]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: declared-workflows]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [ ] Z2 Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: declared-workflows]`. Verify: `ls $F/evidence/review.md` exits 0.
- [ ] Z3 Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] Z4 Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 `workflow.ts` reader and tests. T002 `definition.ts`, `routine.ts`, `request-record.ts` event start and tests. T003 `bot-template.txt` and `bot-definition.md` | REQ-004 |
| W2 | 2 | T004 `bot-check.cjs`, three briefs: workflow scan, step and needs checks, event checks. T005 fixtures and `bot-check` tests | REQ-005, REQ-006 |
| W3 | 3 | T006 `bots.cjs` verb. T007 doctor presentation and router line. T008 contracts and `lib/README.md` | REQ-001 to REQ-003, REQ-007, REQ-008 |
| W4 to W7 | 1 | Z1, Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [ ] **S1** `rows_tested WF-05 WF-07 WF-03 WF-08` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(WF-05|WF-07|WF-03|WF-08) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`.
- [ ] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [ ] **S4** `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [ ] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] **S6** `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] **REQ-006** `ls -d $SK/scripts/fixtures/workflow-*/ | rg -c .` prints at least `7`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the five rows, the six decisions and the eight REQ rows.
- **Plan**: `plan.md` holds the file list, the waves and the sizing.
- **Acceptance**: `acceptance-criteria.md` holds the fourteen acceptance rows that decide closure.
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
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-002 [P0] The Measured Behavior gap still shows on the merged code: `node $B workflow check 2>&1 | head -1` prints `bots: unknown verb: workflow`
- [x] CHK-003 [P0] `018.017`, `018.001` and `018.002` have merged into `system-skilled-bots` before W1 starts, and `018.005` before the first task that writes a file it owns
- [x] CHK-004 [P1] `rg -n "TRIGGER_KINDS" $RT/lib/*.ts | head -3` prints the four kinds `cron`, `queue`, `git-hook` and `manual` before T002 adds `event`
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-005 [P0] `cd $RT && npm run typecheck` exits 0
- [ ] CHK-006 [P0] `cd $RT && npm test` exits 0
- [ ] CHK-007 [P0] Each of the seven hard ids is in the checker: `for id in workflow.file-invalid workflow.duplicate-id workflow.step-bot-unknown workflow.step-precheck-mismatch workflow.needs-unknown workflow.needs-cycle workflow.event-source-unknown; do rg -q -F "$id" $SK/scripts/bot-check.cjs || echo "missing $id"; done` prints nothing
- [ ] CHK-008 [P1] No step starts a run (D3): `rg -c 'enqueue' $RT/lib/workflow.ts` prints nothing
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-009 [P0] Every row in `acceptance-criteria.md` reads `Met` or `Waived`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing
- [ ] CHK-010 [P0] S1: `rows_tested WF-05 WF-07 WF-03 WF-08` prints nothing and the vitest filter prints `1`
- [ ] CHK-011 [P0] REQ-006: `ls -d $SK/scripts/fixtures/workflow-*/ | rg -c .` prints at least `7`
- [ ] CHK-012 [P1] REQ-008: V-008 in `acceptance-criteria.md` prints nothing, so the verb exists and is not refused
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-013 [P0] `$F/evidence/review.md` holds Z2's row header: `rg -c '^\| Commit \| Finding \| Regression test \| Fails when reverted \| Model \| Effort \| Verdict \|$' $F/evidence/review.md` prints `1`
- [ ] CHK-037 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: declared-workflows]' $SK/ARCHITECTURE.md` prints nothing
- [ ] CHK-014 [P0] Every fix commit carries a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing
- [ ] CHK-015 [P1] Fable medium re-read each fix commit and added its row: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`
- [ ] CHK-016 [P1] Evidence is pinned to a commit, not a moving branch range: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-017 [P0] S4, the child-write bar: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`
- [ ] CHK-018 [P0] D4 and NFR-S01: an unknown event source is refused `routine-event-source-unknown`, and `rg -c 'routine-event-source-unknown' $P/contracts/refusals.md` prints at least `1`
- [ ] CHK-019 [P1] The event start accepts only a listed source: `rg -c -e 'clickup' -e 'github' -e 'linear' $RT/lib/definition.ts` prints at least `1`
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-020 [P0] Z1's surface sync ran: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`
- [ ] CHK-021 [P1] `$P/contracts/cli-json.md` names the verb: `rg -c 'workflow check' $P/contracts/cli-json.md` prints at least `1`
- [ ] CHK-022 [P1] `$P/contracts/records.md` names the event start fields: `rg -c 'routine.starts' $P/contracts/records.md` prints at least `1`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-023 [P1] The reader and its tests sit in the runtime: `ls $RT/lib/workflow.ts $RT/tests/workflow.vitest.ts` exits 0
- [ ] CHK-024 [P1] Each hard id has its own fixture folder: `ls -d $SK/scripts/fixtures/workflow-*/` lists at least seven folders
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 14 | 0 of 14 done |
| REQ rows | 8 | 0 of 8 done |
| Acceptance rows | 14 | 0 of 14 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [ ] CHK-025 [P0] D1: `needs` is parsed and checked here with no runtime effect until 011, and `rg -c 'needs' $RT/lib/workflow.ts` prints at least `1`
- [ ] CHK-026 [P0] D2: one checker and a pure read, so `node $B workflow check 2>&1 | head -1` no longer prints `bots: unknown verb: workflow`
- [ ] CHK-027 [P1] D4: `TRIGGER_KINDS` gains `event`, and `rg -c "'event'" $RT/lib/definition.ts` prints at least `1`
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [ ] CHK-028 [P1] NFR-P01: the phase adds a read-only check and no timed path, so no latency limit applies and no benchmark is added
- [ ] CHK-029 [P2] The check stays a pure read: `rg -c 'writeFile' $RT/lib/workflow.ts` prints nothing
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [ ] CHK-030 [P0] D4: an event start renders no launchd job, so `rg -c 'launchd' $RT/lib/workflow.ts` prints nothing
- [ ] CHK-031 [P1] The phase adds no job id, because `listen:<channel>` and `intake` belong to 007 and 010: `rg -c -e 'listen:' -e 'intake' $RT/lib/workflow.ts` prints nothing
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [ ] CHK-032 [P1] No dependency is added: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $RT/package.json` prints nothing
- [ ] CHK-033 [P2] No license or notice file changes: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD | rg -c -i 'licen[cs]e'` prints nothing
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [ ] CHK-034 [P1] `spec.md` and `tasks.md` agree on the eight REQ ids: `rg -c '^\| REQ-00[1-8] \|' $F/spec.md` prints `8`
- [ ] CHK-035 [P1] `plan.md` and `tasks.md` agree on the three build waves: `rg -c '^\| W[1-3] \|' $F/tasks.md` prints `3`
- [ ] CHK-036 [P2] `implementation-summary.md` keeps T000's `Base:` line and records the deviations
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| The operator | Merges the phase commit into `system-skilled-bots` | [ ] Approved | |
<!-- /ANCHOR:sign-off -->
