---
title: "Tasks: Phase 14: trigger-extensions"
description: "Thirteen tasks in three build waves and four tail waves: the shared-key decision, the cursor, several cron starts and the reconcile leg."
trigger_phrases:
  - "trigger extensions tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 14: trigger-extensions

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
F=$N/014-trigger-extensions
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested` prints nothing when every row has a test and one `no test for <row>` line for each row that has none.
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

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017` and `018.010`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] The shared-key decision: which ClickUp field identifies one entry into a status, and whether the poll can rebuild 010's key (`$F/decision-record.md`). Verify: `rg -c -i '^\| \*\*Shared key\*\* \|' $F/decision-record.md` prints `1` (REQ-002).
- [x] T002 [W1] [P] `definition.ts`, `state-root.ts`, `runner.ts` cursor and tests (`$RT/lib/definition.ts`, `$RT/lib/state-root.ts`, `$RT/lib/runner.ts`, `$RT/tests/runner.vitest.ts`). Verify: `vt runner.vitest.ts WF-15` prints `1` (REQ-001).
- [x] T003 [W2] [P] `routine.ts`, `cron-translator.ts`, `slot-lister.ts`, `slot-accounting.ts` (`$RT/lib/routine.ts`, `$RT/lib/cron-translator.ts`, `$RT/lib/slot-lister.ts`, `$RT/lib/slot-accounting.ts`, `$RT/tests/routine.vitest.ts`, `$RT/tests/cron-translator.vitest.ts`). Verify: `vt routine.vitest.ts IO-37` prints `1` (REQ-005).
- [x] T004 [W2] [P] `installer.ts` (`$RT/lib/installer.ts`, `$RT/tests/installer.vitest.ts`). Verify: `vt installer.vitest.ts IO-37` prints `1` (REQ-004).
- [x] T005 [W2] [P] `bot-check.cjs`, fixtures and template (`$SK/scripts/bot-check.cjs` and its fixtures, `$SK/assets/bot-template.txt`, `$RT/tests/bot-check.vitest.ts`). Verify: `vt bot-check.vitest.ts IO-37` prints `1` (REQ-004).
- [x] T006 [W3] [P] The reconcile leg in `event-intake.ts` (`$RT/lib/event-intake.ts`). Verify: `vt event-intake.vitest.ts WF-17` prints `1` (REQ-003).
- [x] T007 [W3] [P] The reconcile leg's tests and contracts (`$RT/tests/event-intake.vitest.ts`, `$P/contracts/records.md`). Verify: `vt event-intake.vitest.ts WF-17` prints `1`, and `rg -c -i 'cursor' $P/contracts/records.md` prints at least `1`.
- [x] T008 [W3] The ClickUp poll fetcher and its tests, operator decision 2026-12-01 (`$RT/lib/event-poll-clickup.ts`, `$RT/tests/event-poll-clickup.vitest.ts`). It runs inside the operator-side intake, reads the token by vault name, sends every request through an injected fetch and fails closed. Verify: `vt event-poll-clickup.vitest.ts WF-17` prints `1`.
- [x] T009 [W3] The poll's cron wiring inside the intake job, operator decision 2026-12-01. Runs with T004 and the surface turn. Its brief holds these decided points:
  - The ClickUp team id follows the per-install port pattern (Q052). `bots schedule install intake:clickup --team <digits>` records `team` in the install record, and a plain reinstall keeps it.
  - The plist argv passes `--team <id>` to `bots intake listen`, and the intake job's process runs `pollClickUp` on the slots of the cron start that sits beside an event start. The token stays a vault name and never reaches argv, the plist, the install record, a log line or a refusal.
  - A clickup install with no team while a bot holds a poll start is refused `intake-poll-team-invalid` at install. `--team` on any id other than `intake:clickup` is refused.
  - The runner passes every cron expression of a bot to slot accounting, so a fire at a second start's slot is accounted on time.
  - `$P/contracts/refusals.md` gets rows for `intake-poll-failed` and `intake-poll-team-invalid`, and the doc sync covers `--team` and the poll.
  Verify: `vt event-poll-clickup.vitest.ts WF-17` and `vt installer.vitest.ts WF-17` each print `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: trigger-extensions]` to `[built: trigger-extensions]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: trigger-extensions]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: trigger-extensions]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`. The 018 map row is the coordinator's to set at the merge.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001 the shared-key decision. T002 `definition.ts`, `state-root.ts`, `runner.ts` cursor and tests | REQ-001, REQ-002 |
| W2 | 3 | T003 `routine.ts`, `cron-translator.ts`, `slot-lister.ts`, `slot-accounting.ts`. T004 `installer.ts`. T005 `bot-check.cjs`, fixtures and template | REQ-004, REQ-005 |
| W3 | 2 | T006 the reconcile leg in `event-intake.ts`. T007 its tests and contracts | REQ-003 |
| W4 to W7 | 1 | Z1, Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max, and a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, with a unit that fails both held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed

The criteria in goal.md decide done. In helper form they are:

- [ ] **S1** `rows_tested WF-15 WF-17 IO-37` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(WF-15|WF-17|IO-37) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`.
- [ ] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [ ] **S4** `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [ ] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] **S6** `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] **REQ-002** `rg -c -i '^\| \*\*Shared key\*\* \|' $F/decision-record.md` prints `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the three rows, the decisions D1 to D4 and the five REQ rows.
- **Plan**: `plan.md` holds the technical context, the three build waves and the executor.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-011, the closure gate.
- **Goal**: `goal.md` holds the durable directive and the criteria that decide done.
- **Parent spec**: `../spec.md` holds the nineteen phases, and `../goal.md` holds the 018 build goal and its decisions D1 to D9.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build this phase belongs to.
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

A task whose verify fails twice is marked `[B]` with its output, and the wave stops.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] T000 wrote a `Base:` line: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [ ] CHK-002 [P0] Each Measured Behavior check of `spec.md` still shows the gap on the merged code: `rg -c 'routine-starts-multiple-cron' $RT/lib/routine.ts` prints at least `1`
- [ ] CHK-003 [P1] `018.017` and `018.010` have merged into `system-skilled-bots` before W1 starts, and `018.011` and `018.013` before the first task that writes a file they own
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] `cd $RT && npm run typecheck` exits 0
- [ ] CHK-011 [P0] `cd $RT && npm test` exits 0
- [ ] CHK-012 [P1] The cursor is stored only on a completed run (D1): `rg -c 'CURSOR' $RT/lib/state-root.ts` prints at least `1`
- [ ] CHK-013 [P1] The poller sits in the operator-side intake and in no precheck and no bot (D3): the diff of `$RT/lib/event-intake.ts` adds it there
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] REQ-001: `vt runner.vitest.ts WF-15` prints `1`
- [ ] CHK-021 [P0] REQ-003: `vt event-intake.vitest.ts WF-17` prints `1`
- [ ] CHK-022 [P0] REQ-004: `vt bot-check.vitest.ts IO-37` and `vt installer.vitest.ts IO-37` each print `1`
- [ ] CHK-023 [P0] REQ-005: `vt routine.vitest.ts IO-37` prints `1`
- [ ] CHK-024 [P1] Every row has a named test: `rows_tested WF-15 WF-17 IO-37` prints nothing
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-FIX-001 [P0] Every finding in `$F/evidence/review.md` names one commit and one regression test
- [ ] CHK-FIX-002 [P0] Each fix commit carries a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing
- [ ] CHK-FIX-003 [P1] Fable medium re-read each fix commit and added its row: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`
- [ ] CHK-FIX-004 [P1] The review covers the REQ rows, the build goal's D1 to D6, D1 to D4 of this child and the child-write bar
- [ ] CHK-033 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: trigger-extensions]' $SK/ARCHITECTURE.md` prints nothing
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] The child-write bar still refuses both write verbs (S4): `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`
- [ ] CHK-031 [P0] The poller runs inside the operator-side intake and opens no new listener (NFR-S01, D3): the diff of `$RT/lib/event-intake.ts` adds no listener
- [ ] CHK-032 [P1] The decision record `$F/decision-record.md` and `$P/contracts/records.md` hold no credential
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`
- [ ] CHK-041 [P0] `$SK/skilled-bot-creation/references/bot-definition.md` documents `cursor: true` (D1): `rg -c 'cursor: true' $SK/skilled-bot-creation/references/bot-definition.md` prints at least `1`
- [ ] CHK-042 [P1] `$P/contracts/records.md` holds the cursor and the shared key (D1, D2): `rg -c -i 'cursor' $P/contracts/records.md` prints at least `1`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] Every file this phase changes sits in the Files to Change table of `spec.md`
- [ ] CHK-051 [P1] `$F/scratch/` holds only working notes, and no task writes outside the files it names
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 13 | 0 of 13 done |
| REQ rows | 5 | 0 of 5 done |
| Acceptance rows | 11 | 0 of 11 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [ ] CHK-100 [P0] D1 to D4 in `spec.md` and `$F/decision-record.md` agree
- [ ] CHK-101 [P1] The decision record holds one `**Shared key**` row (REQ-002): `rg -c -i '^\| \*\*Shared key\*\* \|' $F/decision-record.md` prints `1`
- [ ] CHK-102 [P1] The poller sits in the operator-side intake and in no precheck and no bot (D3)
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [ ] CHK-110 [P1] The 15-minute floor is measured over the merged slots of every cron start on one routine (NFR-P01, D4): `vt routine.vitest.ts IO-37` prints `1`
- [ ] CHK-111 [P1] Calendar entries merge into one job (D4): the diff of `$RT/lib/cron-translator.ts` merges them
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [ ] CHK-120 [P0] The plist holds the entries of both cron starts (REQ-004): `vt installer.vitest.ts IO-37` prints `1`
- [ ] CHK-121 [P1] The phase ships no service and no migration, so no rollback step is needed
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [ ] CHK-130 [P1] The phase adds no dependency: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --stat "$BASE"..HEAD -- $RT/package.json` prints nothing
- [ ] CHK-131 [P1] No license changes, because the phase adds no package
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [ ] CHK-140 [P1] `spec.md`, `plan.md` and `tasks.md` agree on the five REQ rows and the three build waves
- [ ] CHK-141 [P1] Z1's surface sync left the playbook at 58 scenarios: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`
- [ ] CHK-142 [P2] `$SK/skilled-bot-creation/references/bot-definition.md` and `$SK/assets/bot-template.txt` both carry `cursor: true`
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Fable 5.2 medium | Reviewer, one pass per child | [ ] Approved | |
| Orchestrator | Runs the gates and closes the unit | [ ] Approved | |
<!-- /ANCHOR:sign-off -->
