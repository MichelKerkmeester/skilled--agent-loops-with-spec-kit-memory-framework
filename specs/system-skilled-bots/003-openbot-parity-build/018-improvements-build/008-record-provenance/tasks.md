---
title: "Tasks: Phase 8: record-provenance"
description: "Thirteen tasks in six waves: one setup task, seven build tasks in waves W1 to W3 and five tail tasks from W3 to W6."
trigger_phrases:
  - "record provenance tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 8: record-provenance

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
F=$N/008-record-provenance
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

- [x] T000 Confirm every unit this child waits for by behaviour, 018.017, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] `needs-you.ts`, `answer.ts` and the five transports (IO-14), in `$RT/lib/needs-you.ts`, `$RT/lib/answer.ts`, `$RT/lib/channel-telegram.ts`, `$RT/lib/channel-slack.ts`, `$RT/lib/channel-signal.ts`, `$RT/lib/channel-whatsapp.ts`, `$RT/lib/channel-terminal.ts` and `$RT/tests/answer.vitest.ts`. Verify: REQ-001 `vt answer.vitest.ts IO-14` prints `1`.
  - Built in two parts: the `needs-you.ts`, `answer.ts` and `channel-terminal.ts` briefs at open, then the telegram, slack, signal and whatsapp briefs once 018.007 merged, each passing `channel:<name>`. `vt answer.vitest.ts IO-14` and `vt channel-conformance.vitest.ts IO-14` each print `1`, and each transport's surface fails its test when put back to `channel`.
- [x] T002 [W1] [P] `run-record.ts`, `status-index.ts`, `runner.ts` (WF-14, IO-34, IO-22), in `$RT/lib/run-record.ts`, `$RT/lib/status-index.ts`, `$RT/lib/runner.ts`, `$RT/lib/request-drain.ts`, `$RT/tests/run-record.vitest.ts` and `$RT/tests/status-index.vitest.ts`. Verify: REQ-006 `vt run-record.vitest.ts WF-14` prints `1`, and REQ-007 `vt status-index.vitest.ts IO-34` prints `1`.
  - Built in two parts: the `run-record.ts` and `status-index.ts` briefs at open, then the `runner.ts` and `request-drain.ts` briefs and WF-14's drained-run and manual-run cases once 018.004 merged. `vt run-record.vitest.ts WF-14` and `vt status-index.vitest.ts IO-34` each print `1`.
- [x] T003 [W1] [P] `memory.ts` (IO-22), in `$RT/lib/memory.ts` and `$RT/tests/memory.vitest.ts`. Verify: REQ-004 `vt memory.vitest.ts IO-22` prints `1`.
- [x] T004 [W1] [P] `run-history.ts` and `request-queue.ts` (IO-15, WF-11), in `$RT/lib/run-history.ts`, `$RT/lib/request-queue.ts`, `$RT/tests/run-history.vitest.ts` and `$RT/tests/request-queue.vitest.ts`. Verify: REQ-002 `vt run-history.vitest.ts IO-15` prints `1`.
- [x] T005 [W2] [P] `status.ts` (WF-11, IO-23), in `$RT/lib/status.ts` and `$RT/tests/status.vitest.ts`. Verify: REQ-003 `vt status.vitest.ts WF-11` prints `1`, and REQ-005 `vt status.vitest.ts IO-23` prints `1`.
  - `vt status.vitest.ts WF-11` and `vt status.vitest.ts IO-23` each print `1`. The same briefs pass the installed bot ids to `identityRowCount` and keep 007's listener filter and `listeners` key. A stale-index case pins that the count refreshes first.
- [x] T006 [W2] [P] `bots.cjs`, five briefs (IO-15), in `$B`. Verify: REQ-008 `SKILLED_BOT_RUN_ID=x node $B runs 2>&1 | head -1 | rg -c -e 'unknown verb' -e 'child-write-refused'` prints nothing.
  - Five briefs: the `runs` verb, its two CLI tests, the unregister line and its CLI test. REQ-008 prints nothing, and `rg -c` counts `2` for `run` and `drain` still refused inside a bot run.
- [x] T007 [W3] [P] Contracts and `lib/README.md` (D1, D2, D4, D6), in `$P/contracts/records.md` sections 2, 4 and 7, `$P/contracts/cli-json.md` and `$RT/lib/README.md`. Verify: `rg -c -F 'channel:<name>' $P/contracts/records.md` prints at least `1`.
  - `rg -c -F 'channel:<name>' $P/contracts/records.md` prints `1`. `cli-json.md` gains the `runs` row, section 3.5 and the `quarantined` and `durationMinutes` keys.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 [W3] Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T007 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
  - The playbook validator prints `PASS` with `scenarios=58` and `violations=0`, and the catalog validator prints `PASS`. Run on cli-pi, not Vibe. Every line citation into a changed runtime file in `ARCHITECTURE.md` and `$P/contracts/` was moved with its line and then audited, see deviation 11.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: record-provenance]` to `[built: record-provenance]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: record-provenance]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
  - `rg -c -F '[planned: record-provenance]'` prints nothing for both files, and `[built: record-provenance]` stands on every connection this child built.
- [x] Z2 [W4 to W6] Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: record-provenance]`. Verify: `ls $F/evidence/review.md` exits 0. Pre-review on Fable 5.2 medium returned revise with 3 P1 and 8 P2. Round one ran on Opus 5.5 high under Q049, killed 52 of 56 mutants and returned revise with 1 P1 and 6 P2. `evidence/review.md` holds 18 rows, and Z5's tags were checked built.
- [x] Z3 [W4 to W6] Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. On cli-pi and in the orchestrator. The four code and test findings of round one each fail their filtered test when reverted. The WF-11 test of r1-2 landed one commit early in `e67d579069a`, and r1-5 and r1-7 share `16a6d50d62f`, both recorded in `evidence/review.md`. The routing finding r1-6 is the coordinator's. The fail count printed nothing.
- [x] Z4 [W4 to W6] Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`. Printed `RESULT: PASSED` with 0 warnings. Every acceptance row reads `Met`. The 018 map row is set by the merge, as the merges of 001 to 007 did, because the parent's generated metadata is the coordinator's to commit.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T001 `needs-you.ts`, `answer.ts` and the five transports. T002 `run-record.ts`, `status-index.ts`, `runner.ts`, `request-drain.ts`. T003 `memory.ts`. T004 `run-history.ts` and `request-queue.ts` | REQ-001, REQ-004, REQ-006 |
| W2 | 2 | T005 `status.ts`. T006 `bots.cjs`, five briefs | REQ-002, REQ-003, REQ-005, REQ-007, REQ-008 |
| W3 | 2 | T007 contracts and `lib/README.md`. Z1 runs after T007 | `rg -c -F 'channel:<name>' $P/contracts/records.md` prints at least `1` |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max, and a failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested IO-14 IO-15 WF-11 IO-22 IO-23 WF-14 IO-34` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-14|IO-15|WF-11|IO-22|IO-23|WF-14|IO-34) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`. Printed nothing and `1` (8 files, 48 tests).
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0. Through `suite-lock.sh`: 61 files and 1080 tests passed, `npm_exit=0`. Typecheck exit 0.
- [x] **S4** `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`. Printed `2`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Printed `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Printed `17`, and the fail count printed nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Printed `RESULT: PASSED` with 0 warnings, and the `Unmet` count printed nothing.
- [x] **REQ-008** `SKILLED_BOT_RUN_ID=x node $B runs 2>&1 | head -1 | rg -c -e 'unknown verb' -e 'child-write-refused'` prints nothing. Printed nothing (rg exit 1).
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the rows table, D1 to D7, REQ-001 to REQ-008 and the Measured Behavior block.
- **Plan**: `plan.md` holds the architecture, the wave table, the testing strategy, the rollback plan and ADR-001.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-014, the rows that decide whether this phase may close.
- **Goal**: `goal.md` holds the seven completion criteria that decide done.
- **Parent packet**: `../spec.md` holds the 018 improvements build, its nineteen children and the build waves W19 to W34.
- **Build spec**: `../../spec.md` holds the 003 openbot parity build, the phase parent that holds this packet.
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

- [x] CHK-001 [P0] No task is left `[B]` at close: `rg -c '^- \[B\]' $F/tasks.md` prints nothing. Printed nothing.
- [x] CHK-002 [P1] Every task is marked `[x]` only after its verify passed: `rg -c '^- \[ \] T[0-9]{3}' $F/tasks.md` prints nothing. Printed nothing.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha. Printed `afe33607c635d14e5f25215c5c313c38866d63d3`.
- [x] CHK-004 [P0] Both Measured Behavior checks still show the gap on the merged code: `rg -c quarantin $RT/lib/status.ts` and `rg -c surface $RT/lib/needs-you.ts` each exit 1. At the base `afe33607c63` both searches exit 1. The build has since closed both gaps.
- [x] CHK-005 [P1] The Waves table holds the four rows the plan gives: `rg -c '^\| W[0-9]' $F/tasks.md` prints `4`. Printed `4`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] S2: `cd $RT && npm test && npm run typecheck` exits 0. 61 files and 1080 tests passed through `suite-lock.sh`, typecheck exit 0.
- [x] CHK-007 [P0] D2: `bots runs` is a pure read over `run-history.ts`: `rg -c 'run-history' $B` prints at least `1`. Printed `1`.
- [x] CHK-008 [P1] D6 keeps the new fields additive, so the crate still deserialises the run record: `rg deny_unknown_fields $CR/src` prints nothing. This is a regression guard that passes today and must still pass. Printed nothing.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-009 [P0] S1: `rows_tested IO-14 IO-15 WF-11 IO-22 IO-23 WF-14 IO-34` prints nothing. Printed nothing.
- [x] CHK-010 [P0] S1: `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-14|IO-15|WF-11|IO-22|IO-23|WF-14|IO-34) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`. Printed `1`.
- [x] CHK-011 [P0] REQ-001 to REQ-007 each pass: `vt answer.vitest.ts IO-14`, `vt run-history.vitest.ts IO-15`, `vt status.vitest.ts WF-11`, `vt memory.vitest.ts IO-22`, `vt status.vitest.ts IO-23`, `vt run-record.vitest.ts WF-14` and `vt status-index.vitest.ts IO-34` each print `1`. Each printed `1`.
- [x] CHK-012 [P1] Every acceptance row reads `Met` or `Waived`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Printed nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-013 [P0] Z2 wrote one row per finding: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`. Printed `17`.
- [x] CHK-036 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: record-provenance]' $SK/ARCHITECTURE.md` prints nothing Prints nothing on both files.
- [x] CHK-014 [P0] Z3 gave every finding one commit with a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Printed nothing.
- [x] CHK-015 [P1] D4 keeps a five-field memory line readable, so the same-class inventory covers it: `vt memory.vitest.ts IO-22` prints `1`. Printed `1`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-016 [P0] S4: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`. Printed `2`.
- [x] CHK-017 [P0] REQ-008: `SKILLED_BOT_RUN_ID=x node $B runs 2>&1 | head -1 | rg -c -e 'unknown verb' -e 'child-write-refused'` prints nothing. Printed nothing.
- [x] CHK-018 [P1] No D row of this child touches trust, a signature or a loopback address, so the child-write bar is the whole security surface: `rg -c '^\| D[0-9] \|' $F/spec.md` prints `7`. Printed `7`.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-019 [P0] Z1: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Printed `PASS` with `scenarios=58` and `violations=0`.
- [x] CHK-020 [P0] T007's contracts check: `rg -c -F 'channel:<name>' $P/contracts/records.md` prints at least `1`. Printed `1`.
- [x] CHK-021 [P1] `cli-json.md` names the `runs` verb: `rg -c 'runs' $P/contracts/cli-json.md` prints at least `1`. Printed `7`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-022 [P1] Only the paths of `spec.md`'s Files to Change table changed, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other path. The literal range also lists the 004 and 007 heads merged into this worktree. The unit's own commits, `git log --first-parent --no-merges --name-only afe33607c635..HEAD`, list only the table's paths, the architecture pair, the unit folder and the Z1 pages deviation 13 records.
- [x] CHK-023 [P1] The new read and its test sit where the Files list puts them: `ls $RT/lib/run-history.ts $RT/tests/run-history.vitest.ts` exits 0. Both exist.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 13 | 0 of 13 done |
| REQ rows | 8 | 0 of 8 done |
| Acceptance rows | 14 | 0 of 14 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-024 [P0] ADR-001 is followed by T001: `rg -c '^### ADR-001' $F/plan.md` prints `1`. Printed `1`.
- [x] CHK-025 [P1] ADR-001 reads `Accepted`: `rg -c '^\*\*Status\*\*: Accepted' $F/plan.md` prints `1`. Printed `1`.
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-026 [P1] NFR-P01 reads N/A because the plan holds no latency limit for the `runs` read: `rg -c 'NFR-P01.*N/A' $F/spec.md` prints `1`. Printed `1`.
- [x] CHK-027 [P2] D2: `bots runs` is a pure read, so a listing writes nothing: `vt run-history.vitest.ts IO-15` prints `1`. Printed `1`.
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-028 [P0] The rollback plan names the revert and why it is safe: `rg -c '^## 7. ROLLBACK PLAN' $F/plan.md` prints `1`. Printed `1`.
- [x] CHK-029 [P1] D6 keeps the new fields additive, so a revert needs no contract bump: `rg -c 'PAYLOAD_CONTRACT = 1' $RT/lib/contract.ts` prints `1`. This is a regression guard that passes today and must still pass. Printed `1`.
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-030 [P1] No dependency is added, so no license changes: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --stat "$BASE"..HEAD -- '*/package.json' '*/package-lock.json'` prints nothing. Printed nothing.
- [x] CHK-031 [P1] The crate still deserialises the run record, because 018 D6 keeps the fields additive: `rg deny_unknown_fields $CR/src` prints nothing. This is a regression guard that passes today and must still pass. Printed nothing.
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-032 [P1] `spec.md` and `tasks.md` agree on the seven rows: `rg -c '^\| (IO|WF)-[0-9]{2} \|' $F/spec.md` prints `7` and the same search over `$F/tasks.md` prints nothing. Printed `7`, and the search over tasks.md printed nothing.
- [x] CHK-033 [P1] Both contracts hold the shapes the REQ rows name: `rg -c -F 'channel:<name>' $P/contracts/records.md` prints at least `1` and `rg -c 'runs' $P/contracts/cli-json.md` prints at least `1`. Printed `1` and `7`.
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Operator | Merges the child into `system-skilled-bots` | [ ] Approved | |

- [x] CHK-034 [P0] D5: one Fable 5.2 medium review, or under Q049 one Opus 5.5 high review, records a pass: `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md` prints at least `1`. Printed `17`.
- [x] CHK-035 [P1] Every acceptance row reads `Met` or `Waived`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Printed nothing.
<!-- /ANCHOR:sign-off -->
