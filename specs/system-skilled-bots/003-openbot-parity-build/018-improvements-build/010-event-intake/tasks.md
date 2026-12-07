---
title: "Tasks: Phase 10: event-intake"
description: "Fourteen tasks in three build waves and four tail waves, from the adapter table to the contracts."
trigger_phrases:
  - "event intake tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 10: event-intake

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
F=$N/010-event-intake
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

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017`, `018.001`, `018.006`, `018.007` and `018.008`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] Read the three signing docs and GitHub's redelivery doc, and record the adapter table in `decision-record.md` (`$F/decision-record.md`). Verify: `rg -c '^\| (clickup|github|linear) \|' $F/decision-record.md` prints `3`.
- [x] T002 [W2] [P] `event-adapters.ts` (`$RT/lib/event-adapters.ts`). Verify: REQ-002 `vt event-intake.vitest.ts "WF-09 linear"` prints `1`, and REQ-003 `vt event-intake.vitest.ts "WF-09 github"` prints `1`.
- [x] T003 [W2] [P] `event-intake.ts` (`$RT/lib/event-intake.ts`). Verify: REQ-001 `vt event-intake.vitest.ts "WF-09 clickup"` prints `1`.
- [x] T004 [W2] [P] Fixtures and tests (`$RT/tests/event-intake.vitest.ts` and its fixtures). Verify: REQ-004 `vt event-intake.vitest.ts "WF-09 paused"` prints `1`, and REQ-008 `vt event-intake.vitest.ts "WF-09 secret"` prints `1`.
- [x] T005 [W2] [P] `request-queue.ts` prune, `repo-config.ts` key, the event key and seen marker in `request-record.ts` and the marker folder in `state-root.ts` (`$RT/lib/request-queue.ts`, `$RT/lib/repo-config.ts`, `$RT/lib/request-record.ts`, `$RT/lib/state-root.ts`, `$RT/tests/request-queue.vitest.ts`, `$RT/tests/repo-config.vitest.ts`). Verify: REQ-006 `vt request-queue.vitest.ts WF-18` prints `1`.
- [x] T006 [W3] [P] `bots.cjs` verb `bots intake listen <provider> [--port <n>] [--secret <name>]`, whose secret is a vault name, and the `intake` job (`$B`, `$RT/lib/installer.ts`, `$RT/lib/plist-render.ts`, `$RT/lib/label.ts`). Verify: REQ-005 V-005 in `acceptance-criteria.md` prints `3`.
- [x] T007 [W3] [P] The recipe (`$SK/assets/recipes/clickup-code-review/`). Verify: REQ-007 `vt recipe-gate.vitest.ts WF-13` prints `1`, `ls -d $SK/assets/recipes/clickup-code-review` exits 0, and `ls -d $SK/assets/recipes/*/ | rg -c .` prints `6`.
- [x] T008 [W3] [P] Contracts and `lib/README.md` (`$P/contracts/records.md`, `$P/contracts/cli-json.md`, `$P/contracts/refusals.md`, `$RT/lib/README.md`). Verify: `rg -c 'intake-timestamp-stale' $P/contracts/refusals.md` prints at least `1`, and `rg -c 'intake' $P/contracts/cli-json.md` prints at least `1`.
- [x] T009 Per-install intake port, the operator's decision of 2026-12-01: `bots schedule install intake:<provider> --port <n>`, the port in the install record and the job argv, a plain reinstall keeping it, 47800 by default and the refusals `intake-port-invalid` and `intake-port-taken` (`$B`, `$RT/lib/installer.ts`, `$RT/lib/plist-render.ts`, `$RT/tests/event-intake.vitest.ts`, `$RT/tests/cli-intake.vitest.ts`, the scheduling docs and the contracts). Verify: `(cd $RT && NO_COLOR=1 npx vitest run tests/event-intake.vitest.ts tests/cli-intake.vitest.ts -t "port" 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`, and `rg -c 'intake-port-(invalid|taken)' $P/contracts/refusals.md` prints `2`. Each behaviour's commit and revert proof is in `implementation-summary.md` under Per-install intake port.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: event-intake]` to `[built: event-intake]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: event-intake]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: event-intake]`. Verify: `ls $F/evidence/review.md` exits 0. Observed: the round one review at `62a776aac54` returned pass with 11 P2, recorded in `evidence/review.md`.
- [x] Z3 Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Observed: prints nothing. Each of the 11 fixes is its own commit, and the three test fixes carry their mutant proofs.
- [x] Z4 Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`. Observed: prints `RESULT: PASSED` with 0 warnings. The 018 map status is the coordinator's at the merge, as it was for 009.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 read the three signing docs and GitHub's redelivery doc, and record the adapter table in `decision-record.md` | T001's verify prints `3` |
| W2 | 4 | T002 `event-adapters.ts`. T003 `event-intake.ts`. T004 fixtures and tests. T005 `request-queue.ts` prune and `repo-config.ts` key | REQ-001 to REQ-004, REQ-006, REQ-008 |
| W3 | 3 | T006 `bots.cjs` verb and the `intake` job. T007 the recipe. T008 contracts and `lib/README.md` | REQ-005, REQ-007 |
| W4 to W7 | 1 | Z1, Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested WF-09 WF-18` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(WF-09|WF-18) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`. Observed: prints nothing and `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0. Observed: exit 0 through `suite-lock.sh` at `4816bbce270`, 66 files and 1215 tests after the round two fixes, and the type check exits 0.
- [x] **S4** `bash -c 'for v in "run x" drain "intake listen clickup" "intake listen" "intake listen --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`. Observed: prints `5`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Observed: `PASS`, `scenarios=58`, `violations=0`.
- [x] **S6** `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Observed: prints `20` and nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Observed: `RESULT: PASSED` and nothing.
- [x] **D1** `rg -c "127\.0\.0\.1" $RT/lib/event-intake.ts` prints at least `1`, and `rg -c "0\.0\.0\.0" $RT/lib/event-intake.ts` prints nothing. Observed: prints `2` and nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the two rows, the eleven decisions and the eight REQ rows.
- **Plan**: `plan.md` holds the file list, the waves and the sizing.
- **Acceptance**: `acceptance-criteria.md` holds the fifteen acceptance rows that decide closure.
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

- [x] CHK-001 [P0] A failed verify gets one retry on the same task, files and verify, then marks `[B]` with its output and holds the wave: `rg -c '^- \[B\]' $F/tasks.md` prints nothing when the phase closes Prints nothing. No task was blocked.
- [x] CHK-002 [P1] No task is marked `[x]` before its verify passed: `rg -c '^- \[x\] T[0-9]{3}' $F/tasks.md` prints nothing until the first verify passes No task was ticked before its verify passed.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha Prints `384f58ee72311c20d31817b734388c1efbc9a53f`.
- [x] CHK-004 [P0] The Measured Behavior gap still shows on the merged code: `SKILLED_BOT_RUN_ID=x node $B intake listen clickup 2>&1 | head -1` prints `bots: unknown verb: intake` T000 recorded `bots: unknown verb: intake` on the merged base.
- [x] CHK-005 [P0] `018.017`, `018.001`, `018.006`, `018.007` and `018.008` have merged into `system-skilled-bots` before W1 starts, and `018.009` before the first task that writes a file it owns T000 recorded each as merged before W1, and 018.009 came in as `1d91fd48f0e` before the `bots.cjs` brief.
- [x] CHK-006 [P1] The three signing docs and GitHub's redelivery doc are read before the adapter table is fixed (D5): `rg -c '^\| (clickup|github|linear) \|' $F/decision-record.md` prints `3` Prints `3`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-007 [P0] `cd $RT && npm run typecheck` exits 0 Exit 0.
- [x] CHK-008 [P0] `cd $RT && npm test` exits 0 Exit 0, 66 files and 1215 tests at `4816bbce270`.
- [x] CHK-009 [P0] D3: one adapter row per provider, each with an event name, an event id, a signature header, a signed timestamp with tolerance and a body limit: `rg -c '^\| (clickup|github|linear) \|' $F/decision-record.md` prints `3` Prints `3`.
- [x] CHK-010 [P1] D2: `intake` joins `CHILD_REFUSED_VERBS` in `$B`: `rg -c 'intake' $B` prints at least `1` Prints `32`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-011 [P0] Every row of this phase has a named test: `rows_tested WF-09 WF-18` prints nothing Prints nothing.
- [x] CHK-012 [P0] S1: `(cd $RT && NO_COLOR=1 npx vitest run -t "^(WF-09|WF-18) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1` Prints `1`.
- [x] CHK-013 [P0] Every acceptance row reads `Met` or `Waived`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Prints nothing.
- [x] CHK-014 [P1] REQ-006: `vt request-queue.vitest.ts WF-18` prints `1` Prints `1`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-015 [P0] `$F/evidence/review.md` holds Z2's row header: `rg -c '^\| Commit \| Finding \| Regression test \| Fails when reverted \| Model \| Effort \| Verdict \|$' $F/evidence/review.md` prints `1` Prints `4`, one header each for the pre-review, round one, per-install port and round two tables.
- [x] CHK-042 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: event-intake]' $SK/ARCHITECTURE.md` prints nothing Prints nothing.
- [x] CHK-016 [P0] Every fix commit carries a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Prints nothing.
- [x] CHK-017 [P1] Fable medium re-read each fix commit and added its row: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` Prints `20`.
- [x] CHK-018 [P1] Evidence is pinned to a commit, not a moving branch range: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1` Prints `32`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-019 [P0] S4, the child-write bar: `bash -c 'for v in "run x" drain "intake listen clickup" "intake listen" "intake listen --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5` Prints `5`.
- [x] CHK-020 [P0] D1 and NFR-S01: `rg -c "127\.0\.0\.1" $RT/lib/event-intake.ts` prints at least `1`, and `rg -c "0\.0\.0\.0" $RT/lib/event-intake.ts` prints nothing Prints `2` and nothing.
- [x] CHK-021 [P0] REQ-002: a Linear fixture stamped ten minutes ago is refused `intake-timestamp-stale`, and `rg -c 'intake-timestamp-stale' $P/contracts/refusals.md` prints at least `1` The `WF-09 linear` case at `event-intake.vitest.ts:280` passes, and the count prints `1`.
- [x] CHK-022 [P1] D6: the intake answers 2xx for a duplicate, a filtered event and a paused or disabled bot: `rg -c '2xx' $P/contracts/cli-json.md` prints at least `1` Prints `2`.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-023 [P0] Z1's surface sync ran: the playbook validator prints `PASS` with `scenarios=58` and `violations=0` `PASS`, `scenarios=58`, `violations=0`.
- [x] CHK-024 [P1] `$P/contracts/records.md` names the event key and the seen marker: `rg -c 'eventKey' $P/contracts/records.md` prints at least `1` Prints `3`.
- [x] CHK-025 [P1] `$RT/lib/README.md` quotes the new modules and the verb: `rg -c 'event-intake' $RT/lib/README.md` prints at least `1` Prints `2`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-026 [P1] The listener and its adapters sit in the runtime: `ls $RT/lib/event-intake.ts $RT/lib/event-adapters.ts $RT/tests/event-intake.vitest.ts` exits 0 Exits 0.
- [x] CHK-027 [P1] The worked-case recipe sits in the recipe gallery: `ls -d $SK/assets/recipes/clickup-code-review/` exits 0 Exits 0.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 14 | 0 of 14 done |
| REQ rows | 8 | 0 of 8 done |
| Acceptance rows | 15 | 0 of 15 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-028 [P0] D1: the listener binds loopback only, so `rg -c "127\.0\.0\.1" $RT/lib/event-intake.ts` prints at least `1` and `rg -c "0\.0\.0\.0" $RT/lib/event-intake.ts` prints nothing Prints `2` and nothing.
- [x] CHK-029 [P0] D2: the intake is never a bot, so `SKILLED_BOT_RUN_ID=x node $B intake listen clickup 2>&1 | head -1` prints `bots: child-write-refused` Prints `bots: child-write-refused: intake runs no write inside a bot run`.
- [x] CHK-030 [P1] D8: `GET /healthz` answers 200 and `bots schedule install intake` reuses 007's kept-alive job: `rg -c 'healthz' $RT/lib/event-intake.ts` prints at least `1` Prints `2`.
- [x] CHK-031 [P1] D9: a prune removes only markers of sources that sign a timestamp, older than `retention.seenMarkerDays`: `rg -c 'seenMarkerDays' $RT/lib/repo-config.ts` prints at least `1` Prints `2`.
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-032 [P1] NFR-P01: each adapter row carries a body limit, so an oversized body is refused: `rg -c '^\| (clickup|github|linear) \|' $F/decision-record.md` prints `3` Prints `3`.
- [x] CHK-033 [P2] No benchmark file is added: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD | rg -c -i 'bench'` prints nothing Prints nothing.
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-034 [P0] D8: `bots schedule install intake` reuses 007's kept-alive job: `rg -c 'intake' $RT/lib/plist-render.ts` prints at least `1` Prints `8`.
- [x] CHK-035 [P1] The `intake` job id is new, and 007's kept-alive job renderer renders it, so no second renderer is added: `rg -c "'intake'" $RT/lib/plist-render.ts $RT/lib/installer.ts` prints at least `1` Prints `1` and `6`.
- [x] CHK-036 [P2] The rollback is one revert of the phase commit: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git log --oneline "$BASE"..HEAD` lists the commits it covers Lists the commits from the base to `a951160350e`, the merges of 018.018 and 009 among them.
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-037 [P1] No dependency is added: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $RT/package.json` prints nothing Prints nothing.
- [x] CHK-038 [P2] No license or notice file changes: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD | rg -c -i 'licen[cs]e'` prints nothing Prints nothing.
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-039 [P1] `spec.md` and `tasks.md` agree on the eight REQ ids: `rg -c '^\| REQ-00[1-8] \|' $F/spec.md` prints `8` Prints `8`.
- [x] CHK-040 [P1] `plan.md` and `tasks.md` agree on the three build waves: `rg -c '^\| W[1-3] \|' $F/tasks.md` prints `3` Prints `3`.
- [x] CHK-041 [P2] `implementation-summary.md` keeps T000's `Base:` line and records the deviations The `Base:` line and deviations 1 to 6 are kept.
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| The operator | Merges the phase commit into `system-skilled-bots` | [ ] Approved | |
<!-- /ANCHOR:sign-off -->
