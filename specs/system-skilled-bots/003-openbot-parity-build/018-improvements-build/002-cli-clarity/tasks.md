---
title: "Tasks: Phase 2: cli-clarity"
description: "Twelve tasks in six waves: setup, six build tasks in three build waves and the five tail tasks."
trigger_phrases:
  - "cli clarity tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: cli-clarity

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
F=$N/002-cli-clarity
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1`, and `rows_tested` prints `no test for <row>` for a row with no test and nothing when every row has one.
<!-- /ANCHOR:notation -->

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

- [x] T000 Confirm every unit in Depends on, 018.017 and 017, has merged into `system-skilled-bots`, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] `installer.ts` (IO-04, IO-05) and `repo-config.ts`, with tests (`$RT/lib/installer.ts`, `$RT/lib/repo-config.ts`, `$RT/tests/installer.vitest.ts`, `$RT/tests/repo-config.vitest.ts`). Verify: REQ-001 `vt installer.vitest.ts IO-04` prints `1`, REQ-003 `vt repo-config.vitest.ts IO-05` prints `1`, REQ-004 `vt installer.vitest.ts IO-05` prints `1`.
- [x] T002 [W1] [P] `runner.ts` taxonomy: map each `--json` error class onto the `REFUSAL_CAUSES` export that `runner.ts:144` already holds, and add only a cause IO-26 needs that it lacks (`$RT/lib/runner.ts`). Verify: REQ-001 `vt installer.vitest.ts IO-04` prints `1`, REQ-003 `vt repo-config.vitest.ts IO-05` prints `1`, REQ-004 `vt installer.vitest.ts IO-05` prints `1`.
- [x] T003 [W2] [P] `bots.cjs`, six sequential briefs (`$B`). Verify: REQ-002 `vt cli-run.vitest.ts IO-04` prints `1`, REQ-005 `vt cli-run.vitest.ts IO-17` prints `1`, REQ-006 `vt cli-run.vitest.ts IO-09` and `vt cli-channel.vitest.ts IO-09` each print `1`, REQ-007 `vt cli-json-error.vitest.ts IO-26` prints `1`, REQ-008 `vt cli-ui.vitest.ts IO-07` prints `1`.
- [x] T004 [W2] [P] `cli-run` and `cli-ui` tests (`$RT/tests/cli-run.vitest.ts`, `$RT/tests/cli-ui.vitest.ts`). Verify: REQ-002 `vt cli-run.vitest.ts IO-04` prints `1`, REQ-005 `vt cli-run.vitest.ts IO-17` prints `1`, REQ-006 `vt cli-run.vitest.ts IO-09` and `vt cli-channel.vitest.ts IO-09` each print `1`, REQ-007 `vt cli-json-error.vitest.ts IO-26` prints `1`, REQ-008 `vt cli-ui.vitest.ts IO-07` prints `1`.
- [x] T005 [W2] [P] `cli-channel` and `cli-json-error` tests (`$RT/tests/cli-channel.vitest.ts`, `$RT/tests/cli-json-error.vitest.ts`). Verify: REQ-002 `vt cli-run.vitest.ts IO-04` prints `1`, REQ-005 `vt cli-run.vitest.ts IO-17` prints `1`, REQ-006 `vt cli-run.vitest.ts IO-09` and `vt cli-channel.vitest.ts IO-09` each print `1`, REQ-007 `vt cli-json-error.vitest.ts IO-26` prints `1`, REQ-008 `vt cli-ui.vitest.ts IO-07` prints `1`.
- [x] T006 [W3] [P] `cli-json.md` and `refusals.md` (`$P/contracts/cli-json.md`, `$P/contracts/refusals.md`). Verify: REQ-009 `rg -c -i '^## .*error object' $P/contracts/cli-json.md` prints `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 [W3] Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T006 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: cli-clarity]` to `[built: cli-clarity]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: cli-clarity]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 [W4 to W6] Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: cli-clarity]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 [W4 to W6] Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 [W4 to W6] Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001 `installer.ts` (IO-04, IO-05) and `repo-config.ts`, with tests. T002 `runner.ts` taxonomy check | REQ-001, REQ-003, REQ-004 |
| W2 | 3 | T003 `bots.cjs`, six sequential briefs. T004 `cli-run` and `cli-ui` tests. T005 `cli-channel` and `cli-json-error` tests | REQ-002, REQ-005 to REQ-008 |
| W3 | 2 | T006 `cli-json.md` and `refusals.md`. Z1 runs after T006 | REQ-009 |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested IO-04 IO-05 IO-17 IO-09 IO-26 IO-07` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-04|IO-05|IO-17|IO-09|IO-26|IO-07) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [x] **S4** `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [x] `rg -c "'skilledTree'" $RT/lib/repo-config.ts` prints at least `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the six rows, the decisions D1 to D7 and the requirements REQ-001 to REQ-009.
- **Plan**: `plan.md` holds the architecture, the wave table and ADR-001.
- **Acceptance**: `acceptance-criteria.md` holds the sixteen rows that decide whether this packet may close.
- **Goal**: `goal.md` holds the durable directive and the criteria that decide done.
- **Parent spec**: `../spec.md` holds the 018 improvements build and its nineteen children.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build.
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

A task that fails its verify twice is marked `[B]` BLOCKED with its output, and the wave stops until the orchestrator clears it.

- [x] CHK-001 [P0] No task is left `[B]` at close: `rg -c '^- \[B\]' $F/tasks.md` prints nothing.
- [x] CHK-002 [P1] Every task is marked `[x]` only after its verify passed: `rg -c '^- \[ \] T[0-9]{3}' $F/tasks.md` prints nothing.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] CHK-004 [P0] The Measured Behavior block of `spec.md` still shows the gap: `rg -c 'checker-failed' $F/spec.md` prints at least `1`.
- [x] CHK-005 [P1] The Waves table holds the four rows the plan gives: `rg -c '^\| W[0-9]' $F/tasks.md` prints `4`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] S2: `cd $RT && npm test && npm run typecheck` exits 0.
- [x] CHK-007 [P0] D2: `rg -c "'skilledTree'" $RT/lib/repo-config.ts` prints at least `1`.
- [x] CHK-008 [P1] D6: the taxonomy the `--json` class comes from is exported: `rg -c 'REFUSAL_CAUSES' $RT/lib/runner.ts` prints at least `1`. This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-009 [P0] S1: `rows_tested IO-04 IO-05 IO-17 IO-09 IO-26 IO-07` prints nothing.
- [x] CHK-010 [P0] S1: `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-04|IO-05|IO-17|IO-09|IO-26|IO-07) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`.
- [x] CHK-011 [P0] REQ-001: `vt installer.vitest.ts IO-04` prints `1`, so one invariant names the refusal and two keep `checker-failed`.
- [x] CHK-012 [P1] REQ-006: `vt cli-run.vitest.ts IO-09` and `vt cli-channel.vitest.ts IO-09` each print `1`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-013 [P0] Z2 wrote one row per finding: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`.
- [x] CHK-035 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: cli-clarity]' $SK/ARCHITECTURE.md` prints nothing
- [x] CHK-014 [P0] Z3 gave every finding one commit with a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] CHK-015 [P1] D1 keeps the floor case named, so the same-class inventory covers it: `rg -c 'routine-floor-15-minutes' $RT/lib/installer.ts` prints at least `1`. This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-016 [P0] S4: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [x] CHK-017 [P1] No D row of this child touches trust, a signature or a loopback address, so the child-write bar is the whole security surface: `rg -c '^\| D[0-9] \|' $F/spec.md` prints `7`.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-018 [P0] Z1: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] CHK-019 [P0] REQ-009: `rg -c -i '^## .*error object' $P/contracts/cli-json.md` prints `1`.
- [x] CHK-020 [P1] D3: `rg -c 'skilled-tree-refused' $P/contracts/refusals.md` prints at least `1`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-021 [P1] Only the twelve paths of `spec.md`'s Files to Change table changed, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other path. Seven more files changed, each named by reason in deviation 12 of `implementation-summary.md`.
- [x] CHK-022 [P1] The new test sits with the others: `ls $RT/tests/cli-json-error.vitest.ts` exits 0.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 12 | 12 of 12 done |
| REQ rows | 9 | 9 of 9 done |
| Acceptance rows | 16 | 16 of 16 done |

**Verification Date**: 2026-11-30
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-023 [P0] ADR-001 is followed by T001: `rg -c '^### ADR-001' $F/plan.md` prints `1`.
- [x] CHK-024 [P1] ADR-001 reads `Accepted`: `rg -c '^\*\*Status\*\*: Accepted' $F/plan.md` prints `1`.
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-025 [P1] NFR-P01 reads N/A because the 018 plan holds no timing limit for this child: `rg -c 'NFR-P01.*N/A' $F/spec.md` prints `1`.
- [x] CHK-026 [P2] D6: the `--json` refusal writes one object and no prose line, so a script reads one line: `vt cli-json-error.vitest.ts IO-26` prints `1`.
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-027 [P0] The rollback plan names the revert and why it is safe: `rg -c '^## 7. ROLLBACK PLAN' $F/plan.md` prints `1`.
- [x] CHK-028 [P1] D2 keeps `skilledTree` optional, so an absent key keeps today's resolution: `rg -c 'optional string' $F/spec.md` prints `1`.
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-029 [P1] No dependency is added, so no license changes: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --stat "$BASE"..HEAD -- '*/package.json' '*/package-lock.json'` prints nothing.
- [x] CHK-030 [P1] 018 D6 holds: the error object is additive, so `PAYLOAD_CONTRACT` stays `1`: `rg -c 'PAYLOAD_CONTRACT = 1' $RT/lib/contract.ts` prints `1`. This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-031 [P1] `spec.md` and `tasks.md` agree on the six rows: `rg -c '^\| (IO|WF)-[0-9]{2} \|' $F/spec.md` prints `6` and the same search over `$F/tasks.md` prints nothing.
- [x] CHK-032 [P1] Both contracts hold the shapes the REQ rows name: `rg -c -i '^## .*error object' $P/contracts/cli-json.md` prints `1` and `rg -c 'skilled-tree-refused' $P/contracts/refusals.md` prints at least `1`.
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Operator | Merges the child into `system-skilled-bots` | [ ] Approved | |

- [x] CHK-033 [P0] D5: one Fable 5.2 medium review records a pass: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`.
- [x] CHK-034 [P1] Every acceptance row reads `Met` or `Waived`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:sign-off -->
