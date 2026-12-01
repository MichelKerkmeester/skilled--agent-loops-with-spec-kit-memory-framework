---
title: "Tasks: Phase 12: channel-messages"
description: "Twelve tasks across six waves: W1 to W3 build the WhatsApp window, the in-place prompt edit and the Slack thread, and W4 to W6 review, fix and close the unit."
trigger_phrases:
  - "channel messages tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 12: channel-messages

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
F=$N/012-channel-messages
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

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017`, `018.007` and `018.008`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] `channel.ts` and `channel-queue.ts` shared shapes for all three rows (IO-28, IO-27, IO-38), in `$RT/lib/channel.ts` and `$RT/lib/channel-queue.ts`. Verify: `cd $RT && npm run typecheck` exits 0.
- [x] T002 [W2] [P] `channel-whatsapp.ts` (IO-28), in `$RT/lib/channel-whatsapp.ts`. Verify: REQ-001 `vt channel-transports.vitest.ts IO-28` prints `1`.
- [x] T003 [W2] [P] `channel-slack.ts`, two briefs (IO-27, IO-38), in `$RT/lib/channel-slack.ts`. Verify: REQ-003 `vt channel-transports.vitest.ts IO-27` prints `1` and REQ-004 `vt channel-transports.vitest.ts IO-38` prints `1`.
- [x] T004 [W2] [P] `channel-telegram.ts` and `channel-approval.ts` (IO-27), in `$RT/lib/channel-telegram.ts` and `$RT/lib/channel-approval.ts`. Verify: REQ-005 `vt channel-transports.vitest.ts "IO-27 telegram"` prints `1`.
- [x] T005 [W3] [P] `bots.cjs` and the `cli-channel` test (IO-28), in `$B` and `$RT/tests/cli-channel.vitest.ts`. The same task passes `beforePass: (now) => approval.queueAnsweredPromptEdits({ stateRoot, identity, now })` in the `drainHooks` of `$B`, so a prompt answered on the host is rewritten by the listener and drain verbs (D2). Verify: REQ-002 `vt cli-channel.vitest.ts IO-28` prints `1`.
- [x] T006 [W3] [P] Contracts and Z1 (D1), in `$P/contracts/records.md` section 14 and `$P/contracts/refusals.md`. Verify: `rg -c 'whatsapp-window-closed' $P/contracts/records.md` prints at least `1` and `rg -c 'whatsapp-window-closed' $P/contracts/refusals.md` prints at least `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 [W3] Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T006 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: channel-messages]` to `[built: channel-messages]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: channel-messages]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 [W4 to W6] Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: channel-messages]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 [W4 to W6] Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 [W4 to W6] Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 `channel.ts` and `channel-queue.ts` shared shapes for all three rows | `npm run typecheck` exits 0 |
| W2 | 3 | T002 `channel-whatsapp.ts`. T003 `channel-slack.ts`, two briefs. T004 `channel-telegram.ts` and `channel-approval.ts` | REQ-001, REQ-003, REQ-004, REQ-005 |
| W3 | 2 | T005 `bots.cjs` and the `cli-channel` test. T006 contracts and Z1 runs after T006 | REQ-002 |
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

- [x] **S1** `rows_tested IO-28 IO-27 IO-38` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-28|IO-27|IO-38) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [x] **S4** `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Under operator decision Q049 an Opus high pass row counts as the review pass.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the three rows, D1 to D3 and REQ-001 to REQ-005.
- **Plan**: `plan.md` holds the implementation phases, the testing strategy, ADR-001 and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-011, the closure gate.
- **Goal**: `goal.md` holds the durable directive and the six completion criteria.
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

- [x] CHK-001 [P0] Every `[x]` task carries its verify command, full output and exit status in the worker's report
- [x] CHK-002 [P1] A `[B]` task names its failing output and holds the unit, so no later wave starts
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-004 [P0] Each Measured Behavior check of `spec.md` still shows the gap: `rg -c -e thread_ts -e "chat\.update" $RT/lib` prints nothing and `rg -c 'edit: false' $RT/lib/channel.ts` prints at least `1`
- [x] CHK-005 [P1] `018.017`, `018.007` and `018.008` have merged into `system-skilled-bots` before W1 starts, and `018.011` before the first task that writes a file it owns
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] `cd $RT && npm run typecheck` exits 0
- [x] CHK-007 [P0] Slack and Telegram declare the edit: `rg -c 'edit: true' $RT/lib/channel.ts` prints at least `1` (D2)
- [x] CHK-008 [P1] The thread and the edit call exist in the Slack adapter: `rg -c 'thread_ts' $RT/lib/channel-slack.ts` prints at least `1` and `rg -c 'chat\.update' $RT/lib/channel-slack.ts` prints at least `1` (D2, D3)
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-009 [P0] `rows_tested IO-28 IO-27 IO-38` prints nothing
- [x] CHK-010 [P0] `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-28|IO-27|IO-38) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`
- [x] CHK-011 [P0] `vt channel-transports.vitest.ts IO-28`, `vt channel-transports.vitest.ts IO-27`, `vt channel-transports.vitest.ts IO-38` and `vt channel-transports.vitest.ts "IO-27 telegram"` each print `1` (REQ-001, REQ-003, REQ-004, REQ-005)
- [x] CHK-012 [P0] `vt cli-channel.vitest.ts IO-28` prints `1` (REQ-002)
- [x] CHK-013 [P1] Every row in `acceptance-criteria.md` reads `Met` or `Waived`
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-014 [P0] Each Z3 fix commit carries a test that fails when the fix is reverted
- [x] CHK-015 [P0] `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing after Z3
- [x] CHK-016 [P1] `evidence/review.md` pins each row to its commit, not a moving branch range
- [x] CHK-035 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: channel-messages]' $SK/ARCHITECTURE.md` prints nothing
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-017 [P0] The child-write bar prints `2`: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` (S4)
- [x] CHK-018 [P0] This child adds no write verb, so the S4 loop stays at `run x` and `drain` and the bar still prints `2` (018 D3)
- [x] CHK-019 [P1] No D row touches trust, signatures or loopback, so this child adds no signature or loopback check: `rg -c -e trust -e signature -e loopback $F/spec.md` prints nothing
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-020 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`
- [x] CHK-021 [P0] `$P/contracts/records.md` section 14 records the closed-window failure: `rg -c 'whatsapp-window-closed' $P/contracts/records.md` prints at least `1` (D1)
- [x] CHK-022 [P1] `$P/contracts/refusals.md` names the refusal: `rg -c 'whatsapp-window-closed' $P/contracts/refusals.md` prints at least `1` (D1)
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-023 [P1] The six runtime modules, the three tests, `tests/channel.vitest.ts`, `tests/channel-support.ts`, `bots.cjs` and the two contract files are the only files this child changes, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other path Observed at the close: `Base..HEAD` also lists the files of the five units merged into this worktree, so the check reads this unit's own commits with `git log --first-parent --no-merges`. Those add the Z1 surface pages and the Z3 test `tests/channel-queue.vitest.ts`, which the Z1 and Z3 tasks allow.
- [x] CHK-024 [P1] `$F/scratch/` holds only working notes and is cleaned before completion
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 12 | 12 of 12 done |
| REQ rows | 5 | 5 of 5 done |
| Acceptance rows | 11 | 11 of 11 done |

**Verification Date**: 2026-12-01
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-025 [P0] ADR-001 is followed by T001 and T002: the WhatsApp window is checked before any network call, so a closed window costs no round trip (D1, NFR-P01)
- [x] CHK-026 [P1] D1 to D3 each have the task that builds them: D1 T001, T002 and T006, D2 T001, T003 and T004, D3 T001 and T003
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-027 [P1] NFR-P01 sets no timing limit, and the closed-window refusal returns before any fetch call: `rg -c 'NFR-P01' $F/spec.md` prints `1`
- [x] CHK-028 [P1] The last inbound instant is recorded per WhatsApp chat, so the window check reads one stored value and adds no network call (D1)
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-029 [P0] The rollback reverts this child's commits newest first, so the contracts and the tests come back before the runtime modules they describe
- [x] CHK-030 [P1] `channel list` shows each linked WhatsApp chat's window as one `window whatsapp <chatId> open until <instant>`, `closed since <instant>` or `unknown` line and as a top-level `windows` key under `--json`, so no existing line or key changes (REQ-002, 018 D6)
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-031 [P1] `PAYLOAD_CONTRACT` stays 1 and `schemaVersion` stays `'2'`, so the closed-window value is additive (018 D6)
- [x] CHK-032 [P1] No dependency changes: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no `package.json` and no `Cargo.toml`
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-033 [P1] `spec.md`, `plan.md` and `tasks.md` agree on the three rows and REQ-001 to REQ-005
- [x] CHK-034 [P1] `acceptance-criteria.md` holds AC-001 to AC-011 and each verification cell matches its REQ row
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Fable 5.2 medium | Phase review, one pass (D5) | [x] Approved by Opus 5.5 high under Q049, round three pass at `6157db8d3cb` | 2026-12-01 |
| Orchestrator | Runs the gates and merges the unit (Z4) | [x] Approved, gates run. The coordinator merges | 2026-12-01 |
<!-- /ANCHOR:sign-off -->
