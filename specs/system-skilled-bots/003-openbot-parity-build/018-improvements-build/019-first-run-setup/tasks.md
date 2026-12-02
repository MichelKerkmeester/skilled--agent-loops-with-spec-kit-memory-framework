---
title: "Tasks: Phase 19: first-run-setup"
description: "Sixteen tasks across eight waves: W1 to W4 read and build the two stages, the verb, the crate line and the doctor routes, and W5 to W8 keep the map current, review, fix and close the unit."
trigger_phrases:
  - "first run setup tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 19: first-run-setup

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
F=$N/019-first-run-setup
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested <rows>` prints a `no test for <row>` line for each row with no named test and nothing when every row has one.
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

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017`, `018.002`, `018.005`, `018.009`, `018.015` and `018.018`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] Read and record 005's instantiate exports, 002's `skilledTree` key, 009's first-run page, 018's engine exports and the doctor contract test's step table, in `$F/scratch/surface.md`. Verify: `ls $F/scratch/surface.md` exits 0.
- [x] T002 [W2] [P] `setup-bootstrap.cjs` and its test, in `$SK/scripts/setup-bootstrap.cjs` and `$RT/tests/setup-bootstrap.vitest.ts`. Verify: REQ-003 `vt setup-bootstrap.vitest.ts FS-02` prints `1` and REQ-004 `vt setup-bootstrap.vitest.ts "FS-02 consent"` prints `1`.
- [x] T003 [W2] [P] `first-run-setup.ts`, five sequential briefs, in `$RT/lib/first-run-setup.ts`. Verify: REQ-005 `vt first-run-setup.vitest.ts FS-03` prints `1`, REQ-006 `vt first-run-setup.vitest.ts "FS-03 modes"` and `vt first-run-setup.vitest.ts "FS-03 resume"` print `1`, REQ-007 `vt first-run-setup.vitest.ts FS-04` prints `1`, REQ-008 `vt first-run-setup.vitest.ts FS-05` prints `1`, REQ-009 `vt first-run-setup.vitest.ts FS-06` prints `1`, REQ-011 `vt first-run-setup.vitest.ts FS-08` prints `1` and REQ-014 `vt first-run-setup.vitest.ts FS-10` prints `1`.
- [x] T004 [W2] [P] Its tests, plus the `cargo` row, in `$RT/tests/first-run-setup.vitest.ts` and `$RT/lib/host-tools.ts`. Verify: `rows_tested FS-03 FS-04 FS-05 FS-06 FS-07 FS-08 FS-10` prints nothing, so every row T003 builds has a named test.
- [x] T005 [W3] [P] `bots.cjs`: the verb, usage and the `ui` offer, in `$B`. Verify: REQ-001 `bash -c 'for v in setup "setup --check" "setup --remove" "setup --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `4`.
- [x] T006 [W3] [P] `cli-setup` and `cli-ui` tests, in `$RT/tests/cli-setup.vitest.ts` and `$RT/tests/cli-ui.vitest.ts`. Verify: REQ-002 `vt cli-setup.vitest.ts "FS-01 no tty"` prints `1`, REQ-010 `vt first-run-setup.vitest.ts FS-07` and `vt cli-ui.vitest.ts FS-07` print `1` and REQ-012 `vt cli-setup.vitest.ts FS-09` prints `1`.
- [x] T007 [W3] [P] The crate line and its test, in `$CR/src/view/mod.rs` and `$CR/tests/`. Verify: REQ-013 `ct fs_09_` prints at least `1`.
- [x] T008 [W4] [P] The `/doctor:bots` files and `_routes.yaml`, in `.skilled/commands/doctor/bots.md`, `.skilled/commands/doctor/_routes.yaml`, `.skilled/commands/doctor/assets/doctor-bots-auto.yaml`, `.skilled/commands/doctor/assets/doctor-bots-confirm.yaml` and `.skilled/commands/doctor/assets/doctor-bots-presentation.txt`. Verify: REQ-016 `rg -c -F 'bots.cjs setup --check --json' .skilled/commands/doctor/_routes.yaml` prints `1` and `rg -c -F 'node .skilled/bin/bots.cjs setup' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1`.
- [x] T009 [W4] [P] The `/doctor:install` files, the contract test and the `/doctor:setup` row, in `.skilled/commands/doctor/install.md`, `.skilled/commands/doctor/assets/doctor-install.yaml`, `.skilled/commands/doctor/assets/doctor-install-presentation.txt`, `.skilled/commands/doctor/assets/doctor-setup-presentation.txt`, `.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs`, a `describe('FS-11 ...')` in `$RT/tests/cli-setup.vitest.ts` that asserts step 6 and the check leg, and the runtime mirrors. Verify: REQ-015 `rg -c -F '6) /doctor:bots --root <dir>' .skilled/commands/doctor/assets/doctor-install-presentation.txt` prints `1` and `node --test .skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` exits 0, and `vt cli-setup.vitest.ts FS-11` prints `1`.
- [x] T010 [W4] [P] Contracts and `lib/README.md`, in `$P/contracts/refusals.md`, `$P/contracts/cli-json.md`, `$P/contracts/records.md` and `$RT/lib/README.md`. Verify: REQ-017 `rg -c -F 'bots setup --check --json' $P/contracts/cli-json.md` and `rg -c 'first-run' $P/contracts/records.md` each print at least `1`.
- [x] Z5 [W5] Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: first-run-setup]` to `[built: first-run-setup]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: first-run-setup]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 [W4] Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. This child's Z1 also covers the doctor skill's README and playbook pages and the mirrors. It starts only after T010 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z2 [W6 to W8] Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: first-run-setup]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 [W6 to W8] Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Round one returned revise and round two pass, and each code or test fix commit has a test that fails when it is reverted. Two fix commits are docs only.
- [x] Z4 [W6 to W8] Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`. The 018 map row is the coordinator's to set at the merge.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 read and record: 005's instantiate exports, 002's `skilledTree` key, 009's first-run page, 018's engine exports, the doctor contract test's step table | `ls $F/scratch/surface.md` exits 0 |
| W2 | 3 | T002 `setup-bootstrap.cjs` and its test. T003 `first-run-setup.ts`, five sequential briefs. T004 its tests, plus the `cargo` row | REQ-003 to REQ-009, REQ-011, REQ-014 |
| W3 | 3 | T005 `bots.cjs`: the verb, usage, the `ui` offer. T006 `cli-setup` and `cli-ui` tests. T007 the crate line and its test | REQ-001, REQ-002, REQ-010, REQ-012, REQ-013 |
| W4 | 4 | T008 the `/doctor:bots` files and `_routes.yaml`. T009 the `/doctor:install` files, the contract test and the `/doctor:setup` row. T010 contracts and `lib/README.md`. Z1, which also covers the doctor skill's README and playbook pages and the mirrors. Z1 runs after T010 | REQ-015 to REQ-017 |
| W5 | 1 | Z5 | The 017 loops print nothing |
| W6 to W8 | 1 | Z2, Z3, Z4 | Tail verifies |

Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`. A unit that fails both is held.

No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed The row tests, the child bar loops and the gates were run by hand at the close. No host action was run, by the host safety rule.

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested FS-01 FS-02 FS-03 FS-04 FS-05 FS-06 FS-07 FS-08 FS-09 FS-10 FS-11` prints nothing, `(cd $RT && NO_COLOR=1 npx vitest run -t "^(FS-01|FS-02|FS-03|FS-04|FS-05|FS-06|FS-07|FS-08|FS-09|FS-10|FS-11) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1` and `ct fs_09_` prints at least `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [x] **S3** `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [x] **S4** `bash -c 'for v in "run x" drain setup "setup --remove"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `4`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [x] **REQ-015** `rg -c -F '6) /doctor:bots --root <dir>' .skilled/commands/doctor/assets/doctor-install-presentation.txt` prints `1`, and `node --test .skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` exits 0, and `vt cli-setup.vitest.ts FS-11` prints `1`.
- [x] **REQ-016** `rg -c -F 'bots.cjs setup --check --json' .skilled/commands/doctor/_routes.yaml` prints `1`, and `rg -c -F 'node .skilled/bin/bots.cjs setup' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the eleven rows, D1 to D15 and REQ-001 to REQ-017.
- **Plan**: `plan.md` holds the implementation phases, the testing strategy, ADR-001 to ADR-003 and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-024, the closure gate.
- **Goal**: `goal.md` holds the durable directive and the seven completion criteria.
- **Phase parent**: `../spec.md` holds the nineteen children, the build waves and the phase handoff criteria.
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

- [x] CHK-001 [P0] Every `[x]` task carries its verify command, full output and exit status in the worker's report Each worker report under `vibe-runs/018-019/` carries its commands and exit status.
- [x] CHK-002 [P1] A `[B]` task names its failing output and holds the unit, so no later wave starts No task was blocked.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha Prints `7df3d5a1474c38c53c4bfea4ccdb417a2f9d6645`.
- [x] CHK-004 [P0] Each Measured Behavior check of `spec.md` still shows the gap: `SKILLED_BOT_RUN_ID=x node $B setup 2>&1 | head -1` prints `bots: unknown verb: setup`, and `ls $SK/scripts/setup-bootstrap.cjs` exits non-zero Held at T000 on the base. The gap closed with T002 and T005.
- [x] CHK-005 [P1] `018.017`, `018.002`, `018.005`, `018.009`, `018.015` and `018.018` have merged into `system-skilled-bots` before W1 starts, and `018.006` before the first task that writes a file it owns Read at T000 from the 018 phase map, all `Complete`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] `cd $RT && npm test && npm run typecheck` exits 0 (S2) Exit 0, 71 files and 1573 tests, typecheck exit 0.
- [x] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 (S3) Exit 0 each, 10 suites and 467 tests.
- [x] CHK-008 [P1] `setup` is dispatched in `main` before `loadRuntime()`, as `ui` is, and uses 018's bar and `confirmChange` (D1), read in `$B` Read in `main`, where `setup` returns before `loadRuntime()` is reached.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-009 [P0] `rows_tested FS-01 FS-02 FS-03 FS-04 FS-05 FS-06 FS-07 FS-08 FS-09 FS-10 FS-11` prints nothing Prints nothing.
- [x] CHK-010 [P0] `(cd $RT && NO_COLOR=1 npx vitest run -t "^(FS-01|FS-02|FS-03|FS-04|FS-05|FS-06|FS-07|FS-08|FS-09|FS-10|FS-11) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1` 127 tests pass.
- [x] CHK-011 [P0] `ct fs_09_` prints at least `1` (REQ-013) Prints `1`.
- [x] CHK-012 [P1] The edge cases of `spec.md` section 8 hold: `vt first-run-setup.vitest.ts FS-04` prints `1` for the empty case and `vt cli-setup.vitest.ts FS-09` prints `1` for the full fake setup Prints `1` for each.
- [x] CHK-013 [P0] Every row in `acceptance-criteria.md` reads `Met` or `Waived`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-014 [P0] Each Z3 fix commit carries a test that fails when the fix is reverted Each of the six code or test fix commits does, by a revert or a named mutant. `31406d572b0` and `32b32a410aa` are docs only.
- [x] CHK-015 [P0] `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing after Z3 Prints nothing.
- [x] CHK-016 [P1] `evidence/review.md` pins each row to its commit, not a moving branch range Each row names its commit.
- [x] CHK-017 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: first-run-setup]' $SK/ARCHITECTURE.md` prints nothing Prints nothing.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-018 [P0] The child-write bar prints `4`: `bash -c 'for v in setup "setup --check" "setup --remove" "setup --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` (S4, REQ-001) Prints `4`.
- [x] CHK-019 [P0] The state root is created at 0700 and `setup.json` at 0600: `vt first-run-setup.vitest.ts "FS-03 modes"` prints `1` (D4, NFR-S01) Prints `1`.
- [x] CHK-020 [P0] The dependency consent text names the tree's real path, says so when it is outside the repo and says npm runs package install scripts: `vt setup-bootstrap.vitest.ts "FS-02 consent"` prints `1` (D3) Prints `1`.
- [x] CHK-021 [P1] `--remove` deletes a file only when its sha256 still matches what setup wrote, and never touches the state root, records, memory or other secrets: `vt first-run-setup.vitest.ts FS-10` prints `1` (D13) Prints `1`.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-022 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file: the playbook validator prints `PASS` with `scenarios=58` and `violations=0` (S5) Prints `PASS` with `scenarios=58` and `violations=0`.
- [x] CHK-023 [P0] The contracts hold the verb and the scope: `rg -c -F 'bots setup --check --json' $P/contracts/cli-json.md` and `rg -c 'first-run' $P/contracts/records.md` each print at least `1` (REQ-017) Prints `3` and `3`.
- [x] CHK-024 [P1] `$P/contracts/refusals.md` holds the `setup` refusals and `$RT/lib/README.md` names the new verb and the `first-run` scope (REQ-017, T010) Both name `setup`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-025 [P1] The new files sit where the Files list names them: `ls $SK/scripts/setup-bootstrap.cjs $RT/lib/first-run-setup.ts $RT/tests/setup-bootstrap.vitest.ts $RT/tests/first-run-setup.vitest.ts $RT/tests/cli-setup.vitest.ts` exits 0 Exit 0.
- [x] CHK-026 [P1] `$F/scratch/` holds only T001's `surface.md` and is cleaned before completion `surface.md` was the only note and is removed at the close, and `.gitkeep` stays.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 16 | 16 of 16 done |
| REQ rows | 17 | 17 of 17 done |
| Acceptance rows | 24 | 24 of 24 done |

**Verification Date**: 2026-12-02
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-027 [P0] ADR-001 is followed by T005: `setup` is dispatched in `main` before `loadRuntime()`, as `ui` is (D1) Read in `.skilled/bin/bots.cjs`.
- [x] CHK-028 [P1] D1 to D15 each have the task that builds them: D1 T005, D2 T002 and T003, D3 T002, D4 T003, D5 T003, D6 T003, D7 T003, D8 T003, D9 T003, D10 T004 and T005, D11 T003, D12 T003 and T006, D13 T003, D14 T003, D15 T008 and T009 The task list names one for each.
- [x] CHK-029 [P1] The `first-run` scope is the one scope this child adds to 018's `setup.json` record, read in `$RT/lib/setup-steps.ts` `FIRST_RUN_SCOPE` is the one scope added.
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-030 [P1] `setup --check` does local reads only and makes no network call: `vt cli-setup.vitest.ts FS-09` prints `1` (D12, NFR-P01) Prints `1`.
- [x] CHK-031 [P2] No task adds a timing or throughput target, because the phase makes no performance claim beyond D12's local reads No timing target was added.
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-032 [P0] `--remove` reverses only what setup did, in reverse order, and leaves the state root: `vt first-run-setup.vitest.ts FS-10` prints `1` (D13) Prints `1`.
- [x] CHK-033 [P1] Setup never runs a bot and never enables a bot's schedule, and ends by printing the next commands: `vt first-run-setup.vitest.ts FS-05` prints `1` (D14) Prints `1`.
- [x] CHK-034 [P1] The doctor routes point at the command and no doctor route runs setup: `rg -c -F 'bots.cjs setup --check --json' .skilled/commands/doctor/_routes.yaml` prints `1` (D15) Prints `1`.
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-035 [P1] The phase adds no dependency: D3 runs `npm ci --prefix` on the two existing runtime roots and names no new package The unit's diff touches no `package.json`, lock file or `Cargo.toml`.
- [x] CHK-036 [P1] `--remove` never touches the state root: D13 keeps the state root, records, memory and other secrets out of `--remove`, and one manual line names the state root Covered by the `FS-10` tests.
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-037 [P1] `spec.md`, `plan.md` and `tasks.md` agree on the eleven rows, D1 to D15 and REQ-001 to REQ-017 Each of the three names 11 FS rows, 15 D rows and 17 REQ rows, counted at the close.
- [x] CHK-038 [P1] `acceptance-criteria.md` holds AC-001 to AC-024 and each verification cell matches its REQ row AC-001 to AC-024 are present, and each cell was run at the close.
- [x] CHK-039 [P2] `implementation-summary.md` keeps T000's `Base:` line and records the deviations table Both are present.
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Fable 5.2 medium | Phase review, one pass (D5) | [ ] Approved | |
| Orchestrator | Runs the gates and merges the unit (Z4) | [ ] Approved | |
<!-- /ANCHOR:sign-off -->
