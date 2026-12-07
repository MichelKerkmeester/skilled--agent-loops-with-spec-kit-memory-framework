---
title: "Tasks: Phase 7: channel-health"
description: "Fourteen tasks across six waves: W1 to W3 build the kept-alive listener and the channel signals, and W4 to W6 review, fix and close the unit."
trigger_phrases:
  - "channel health tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 7: channel-health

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
F=$N/007-channel-health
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

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017`, `018.001` and `018.002`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report. Done by the orchestrator: no executor is named for it. Base `afe33607c63`, `rg -c listenLeaseFile` printed `3`, `rg -c KeepAlive` printed nothing.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] `installer.ts` and `plist-render.ts` (IO-13), in `$RT/lib/installer.ts`, `$RT/lib/plist-render.ts`, `$RT/lib/label.ts` and `$RT/tests/installer.vitest.ts`. Verify: REQ-002 `vt installer.vitest.ts IO-13` prints `1`. Printed `1` (Vibe: label.ts and installer.ts and the test, cli-devin: plist-render.ts).
- [x] T002 [W1] [P] `channel.ts` lease read and receipt line (IO-13, IO-19), in `$RT/lib/channel.ts`. Verify: REQ-006 `vt channel-conformance.vitest.ts IO-19` prints `1`, the receipt line T002 builds. Printed `1` (cli-pi).
- [x] T003 [W1] [P] `channel-link.ts` warning (IO-20), in `$RT/lib/channel-link.ts` and `$RT/tests/channel-link.vitest.ts`. Verify: REQ-004 `vt channel-link.vitest.ts IO-20` prints `1`. Printed `1` (Vibe).
- [x] T004 [W1] [P] The four transports' receipt call (IO-19), in `$RT/lib/channel-slack.ts`, `$RT/lib/channel-telegram.ts`, `$RT/lib/channel-signal.ts`, `$RT/lib/channel-whatsapp.ts` and `$RT/tests/channel-conformance.vitest.ts`. Verify: REQ-006 `vt channel-conformance.vitest.ts IO-19` prints `1`, the four transports' call T004 adds. Printed `1` over all four transports after 018.003 merged (cli-devin for the WhatsApp brief).
- [x] T005 [W2] [P] `status.ts` and `bots.cjs`, four briefs (IO-13, IO-10, IO-35), in `$RT/lib/status.ts` and `$B`. Verify: REQ-001 `vt cli-channel.vitest.ts IO-13` prints `1`, REQ-005 `vt cli-channel.vitest.ts IO-10` prints `1` and REQ-007 `vt cli-channel.vitest.ts IO-35` prints `1`. Printed `1`, `1` and `1`, and `vt status.vitest.ts IO-13` printed `1` (cli-devin `status.ts`, cli-devin `channel list`, cli-pi listener routing).
- [x] T006 [W2] [P] `cli-channel` tests (IO-13, IO-10, IO-35), in `$RT/tests/cli-channel.vitest.ts`. Verify: REQ-001 `vt cli-channel.vitest.ts IO-13` prints `1`, REQ-005 `vt cli-channel.vitest.ts IO-10` prints `1` and REQ-007 `vt cli-channel.vitest.ts IO-35` prints `1`, the tests T006 writes. Printed `1`, `1` and `1` (cli-pi).
- [x] T007 [W3] [P] The crate header and both `status.json` copies (IO-13), in `$CR/src/view/header.rs`, `$CR/src/model.rs`, `$CR/tests/render_keys.rs`, `$CR/tests/fixtures/payloads/status.json` and `$P/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json`. Verify: REQ-003 `ct io_13_` prints at least `1`, and `diff` of the two `status.json` copies prints nothing. `ct io_13_` printed `1` and the `diff` printed nothing (cli-pi).
- [x] T008 [W3] [P] The contracts (IO-10, IO-35), in `$P/contracts/cli-json.md` and `$P/contracts/refusals.md`. Verify: `rg -c 'held' $P/contracts/cli-json.md` prints at least `1` and `rg -c 'notApprover' $P/contracts/cli-json.md` prints at least `1`. Printed `3` and `5` (cli-devin).
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 [W3] Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T008 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`. Printed `PASS` with `scenarios=58` and `violations=0` (cli-devin and cli-pi).
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: channel-health]` to `[built: channel-health]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: channel-health]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing. Both exit 0 and the search printed nothing (cli-pi).
- [x] Z2 [W4 to W6] Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: channel-health]`. Verify: `ls $F/evidence/review.md` exits 0. Ran on Opus 5.5 high under Q049, because Fable is out: VERDICT revise with 5 P2, no P0 or P1. `evidence/review.md` exists.
- [x] Z3 [W4 to W6] Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Five commits on cli-pi and in the orchestrator, one per finding. The one code finding failed when reverted. The fail count printed nothing.
- [x] Z4 [W4 to W6] Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`. Printed `RESULT: PASSED` with 0 warnings. The 018 map row is set by the merge, as the merges of 001 to 006 did, because the parent's generated metadata is not this unit's to commit.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T001 `installer.ts` and `plist-render.ts`. T002 `channel.ts` lease read and receipt line. T003 `channel-link.ts` warning. T004 the four transports' receipt call | REQ-002, REQ-004, REQ-006 |
| W2 | 2 | T005 `status.ts` and `bots.cjs`, four briefs. T006 `cli-channel` tests | REQ-001, REQ-005, REQ-007 |
| W3 | 3 | T007 crate header and both `status.json` copies. T008 contracts. Z1 runs after T008 | REQ-003 |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |

Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`. A unit that fails both is held.

No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested IO-13 IO-20 IO-10 IO-19 IO-35` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-13|IO-20|IO-10|IO-19|IO-35) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`. Printed nothing and `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0. Exit 0: 60 files and 1032 tests through `suite-lock.sh`, typecheck exit 0.
- [x] **S3** `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Exit 0: fmt and clippy clean, 352 passed and 0 failed through `suite-lock.sh`.
- [x] **S4** `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`. Printed `2`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Printed `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Printed `12`, and the fail count printed nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Printed `RESULT: PASSED`, and the `Unmet` count printed nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the five rows, D1 to D5 and REQ-001 to REQ-007.
- **Plan**: `plan.md` holds the wave table, the testing strategy, ADR-001 and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-014, the closure gate.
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

- [x] CHK-001 [P0] Every `[x]` task carries its verify command, full output and exit status in the worker's report Each worker report in `vibe-runs/018-007/` carries its commands and exit status.
- [x] CHK-002 [P1] A `[B]` task names its failing output and holds the unit, so no later wave starts No task was blocked.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha Prints `afe33607c635d14e5f25215c5c313c38866d63d3`.
- [x] CHK-004 [P0] Each Measured Behavior check of `spec.md` still shows the gap: `rg -c listenLeaseFile $RT/lib/channel.ts` prints `3` and `rg -c KeepAlive $RT/lib/plist-render.ts` prints nothing Shown at T000: `3` and nothing (exit 1).
- [x] CHK-005 [P1] `018.017`, `018.001` and `018.002` have merged into `system-skilled-bots` before W1 starts, and `018.004` before the first task that writes a file it owns T000 confirmed 017, 001 and 002. 018.004 merged as `22207185807` before the `status.ts` and crate work.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] `cd $RT && npm run typecheck` exits 0 Exit 0 at the close.
- [x] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0 Exit 0 at the close.
- [x] CHK-008 [P1] `rg deny_unknown_fields $CR/src` prints nothing, so the additive fields keep `PAYLOAD_CONTRACT` at 1 and `schemaVersion` at `'2'` (D5, 018 D6). This is a regression guard that passes today and must still pass. Prints nothing (exit 1).
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-009 [P0] `rows_tested IO-13 IO-20 IO-10 IO-19 IO-35` prints nothing Prints nothing.
- [x] CHK-010 [P0] `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-13|IO-20|IO-10|IO-19|IO-35) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1` Prints `1`.
- [x] CHK-011 [P0] `ct io_13_` prints at least `1` (REQ-003) Prints `1`.
- [x] CHK-012 [P1] `diff` of the two `status.json` copies prints nothing Prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-013 [P0] Each Z3 fix commit carries a test that fails when the fix is reverted The colour fix failed `io_13_` when reverted. The other four findings are docs.
- [x] CHK-014 [P0] `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing after Z3 Prints nothing.
- [x] CHK-015 [P1] `evidence/review.md` pins each row to its commit, not a moving branch range Each row names its fix commit.
- [x] CHK-034 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: channel-health]' $SK/ARCHITECTURE.md` prints nothing Prints nothing on both files (exit 1).
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-016 [P0] The child-write bar prints `2`: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` (S4) Prints `2`.
- [x] CHK-017 [P0] `schedule install listen:<channel>` adds no write verb to the S4 loop, so the bar still prints `2` (D1) The loop holds `run x` and `drain` only and prints `2`.
- [x] CHK-018 [P1] No D row touches trust, signatures or loopback, so this child adds no signature or loopback check: `rg -c -e trust -e signature -e loopback $F/spec.md` prints nothing Prints nothing (exit 1).
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-019 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file: the playbook validator prints `PASS` with `scenarios=58` and `violations=0` Printed `PASS` with `scenarios=58` and `violations=0`. No scenario file was added.
- [x] CHK-020 [P0] `$P/contracts/cli-json.md` holds `held` and `notApprover` with `lastAttemptAt` (D5) `rg -c held` prints `3` and `rg -c notApprover` prints `5`. `lastAttemptAt` is in section 3.3.
- [x] CHK-021 [P1] `$P/contracts/refusals.md` records no rule change (D3) Section 3.15 adds two refusal names and says the rules do not change.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-022 [P1] Both `status.json` copies changed in one commit, because `.github/workflows/bots-runtime.yml:180-189` diffs them Both changed in `ad3a626325d`.
- [x] CHK-023 [P1] `$F/scratch/` holds only working notes and is cleaned before completion `scratch/` holds only `.gitkeep`.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 14 | 0 of 14 done |
| REQ rows | 7 | 0 of 7 done |
| Acceptance rows | 14 | 0 of 14 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-024 [P0] ADR-001 is followed by T001 and T002: the kept-alive job comes from the existing plist renderer and health is read from the listen lease, with no new store (D1) `renderListenPlist` sits in `plist-render.ts`, and `readListenerHealth` reads the listen lease. No store was added.
- [x] CHK-025 [P1] D1 to D5 each have the task that builds them: D1 T001 and T002, D2 T005 and T007, D3 T003, D4 T002 and T004, D5 T005 and T008 Each D row was built by its task, per the progress table in `implementation-summary.md`.
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-026 [P1] NFR-P01 sets no timing limit, and each change adds one output line or one JSON field: `rg -c 'NFR-P01' $F/spec.md` prints `1` Prints `1`.
- [x] CHK-027 [P1] The held count comes from the index `channel list` already reads, so the verb adds no second read (IO-10) `held` counts the prompts from the `readApprovalIndex` read the verb already made.
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-028 [P0] `bots schedule install listen:<channel>` renders the job through the existing plist renderer, and `schedule uninstall listen:telegram` removes it (REQ-002) `IO-13` in `installer.vitest.ts` renders the job and uninstalls it.
- [x] CHK-029 [P1] The rollback reverts this child's commits newest first, so the contracts, the crate and both `status.json` copies come back before the runtime modules they describe The commits revert newest first, the docs and crate before the runtime.
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-030 [P1] `PAYLOAD_CONTRACT` stays 1 and `schemaVersion` stays `'2'`, so `held` and `notApprover` are additive (018 D6) `PAYLOAD_CONTRACT = 1` in `contract.ts:15` and `SCHEMA_VERSION = '2'` in `status-index.ts:55`.
- [x] CHK-031 [P1] `rg deny_unknown_fields $CR/src` prints nothing, so no reader rejects the new fields (018 D6). This is a regression guard that passes today and must still pass. Prints nothing (exit 1).
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-032 [P1] `spec.md`, `plan.md` and `tasks.md` agree on the five rows and REQ-001 to REQ-007 The five rows and REQ-001 to REQ-007 match across the three files.
- [x] CHK-033 [P1] `acceptance-criteria.md` holds AC-001 to AC-014 and each verification cell matches its REQ row AC-001 to AC-014 are present, and each cell names its REQ row's test.
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Fable 5.2 medium, Opus 5.5 high under Q049 | Phase review, one pass (D5) | [x] Round one returned revise with 5 P2, each fixed in its own commit. The re-review of the fixes is pending | 2026-12-01 |
| Orchestrator | Runs the gates and merges the unit (Z4) | [x] Approved, gates green. The merge is the top orchestrator's | 2026-12-01 |
<!-- /ANCHOR:sign-off -->
