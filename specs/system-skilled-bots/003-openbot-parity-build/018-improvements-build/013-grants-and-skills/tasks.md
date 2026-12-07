---
title: "Tasks: Phase 13: grants-and-skills"
description: "Thirteen tasks in three build waves and a three-wave tail on Vibe `deepseek-flash` at max, with the IO-31 decision record and the skill install first, the answer verb and the grant store second and the grant verbs, the numbered grant option and the contracts third."
trigger_phrases:
  - "grants and skills tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 13: grants-and-skills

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
F=$N/013-grants-and-skills
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested` prints a `no test for <ROW>` line for each row with no named test.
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

- [x] T000 [W1] Confirm every unit this child waits for by behaviour, 018.017, 018.001 and 018.008, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. It also confirms the parity key map is approved: `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] Write the IO-31 decision record from Q040, with the `**Scope**` row, the cap and the defaults, asking nothing (`$F/decision-record.md`). Verify: REQ-003's check, `rg -c -i '^\| \*\*Scope\*\* \|' $F/decision-record.md` prints `1`.
- [x] T002 [W1] [P] `skill-proposal.ts`, `skills.ts` and tests (`$RT/lib/skill-proposal.ts`, `$RT/lib/skills.ts`, `$RT/tests/skill-proposal.vitest.ts`). Verify: REQ-001's check, `vt skill-proposal.vitest.ts IO-29` prints `1`, and REQ-002's check, `vt skill-proposal.vitest.ts "IO-29 budget"` prints `1`.
- [x] T003 [W2] [P] `answer.ts` and `bots.cjs` (IO-29) (`$RT/lib/answer.ts`, `$B`, `$RT/tests/answer.vitest.ts`). Verify: `vt answer.vitest.ts IO-29` prints `1`.
- [x] T004 [W2] [P] Grant store in `state-root.ts` and the ladder rung in `approval-ladder.ts`, `needs-you.ts` and `runner.ts`, with tests (`$RT/lib/state-root.ts`, `$RT/lib/approval-ladder.ts`, `$RT/lib/needs-you.ts`, `$RT/lib/runner.ts`, `$RT/tests/approval-ladder.vitest.ts`). Verify: REQ-004's check, `vt approval-ladder.vitest.ts IO-31` prints `1`.
- [x] T005 [W3] [P] `--scope always --expires` and the grant verbs in `bots.cjs` and `answer.ts`, with tests (`$B`, `$RT/lib/answer.ts`, `$RT/tests/answer.vitest.ts`). Verify: REQ-005's check, `vt answer.vitest.ts "IO-31 expiry"` prints `1`, REQ-006's check, `vt approval-ladder.vitest.ts "IO-31 revoke"` prints `1` and REQ-007's check, `bash -c 'for v in "grants list" "grants revoke x" "grants revoke" "answer x yes --scope always"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `4`.
- [x] T006 [W3] [P] Following the parity interaction spec of `016.004`, the grant row of UI-30 in `keys.rs`, `state.rs`, `model.rs` and `view/overlay.rs`, a numbered row with a confirm line and no letter key, with crate tests (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/model.rs`, `$CR/src/cli.rs`, `$CR/src/view/overlay.rs`, `$CR/tests/answer_flow.rs`). Verify: REQ-008's check, `ct io_31_` prints at least `1`, REQ-009's check, `ct ui_30_` prints at least `1`, and S3, `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [x] T007 [W3] [P] Contracts and Z1 (`$P/contracts/records.md`, `$P/contracts/refusals.md`). Verify: `rg -c -e 'grant-expiry-required' -e 'grant-expiry-over-cap' $P/contracts/refusals.md` prints `2`, and Z1's check, `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.

**Parked at open**, with what freed each. Every row is freed and built:

| Work | Freed by | Built in |
|------|----------|----------|
| T004, the grant store in `state-root.ts` and the ladder rung | 018.011 merged, brought into this branch as `00e6af785bf` | `09b68209a43` |
| T006, the crate grant row | 018.009 merged, brought into this branch as `a44220b6c97` | `cfee983274b` |
| The `bots.cjs` briefs of T003 and T005, T007, Z1 and Z5 | The surface set, after 018.012 merged and came into this branch as `7f182738118` | `44c9eab8ede`, `e813d25efef`, `035c951c079`, `1e3f387334b` and `d4e74f6a422` |
| The pre-review's P2-6: pass `skilledTree: options.skilledTree` in the answer calls of the five chat transports | 018.012 merged, then this unit's surface turn | `3a4ba4f7043` |
| Round b pre-review finding 5: an optional `answer.grantId` that `answerByGrant` writes and the resume copies into `request.grant`, with its `records.md` row | The surface set, then T007 | `5e1b24d6dcf` and `035c951c079` |
| Round b pre-review finding 6, its `answer.ts` half: refuse `--scope always` on an item the question gate did not raise | The surface set, then T005 | `e813d25efef` |
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T007 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: grants-and-skills]` to `[built: grants-and-skills]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: grants-and-skills]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: grants-and-skills]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001 write the IO-31 decision record from Q040, with the `**Scope**` row, the cap and the defaults, asking nothing. T002 `skill-proposal.ts`, `skills.ts` and tests | REQ-001, REQ-002, REQ-003 |
| W2 | 2 | T003 `answer.ts` and `bots.cjs` (IO-29). T004 grant store in `state-root.ts` and the ladder rung in `approval-ladder.ts`, `needs-you.ts` and `runner.ts`, with tests | REQ-004 |
| W3 | 3 | T005 `--scope always --expires` and the grant verbs in `bots.cjs` and `answer.ts`, with tests. T006 the grant row of UI-30 with its confirm line, with crate tests. T007 contracts and Z1. Z1 runs after T007 | REQ-005 to REQ-009, S3 |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested IO-29 IO-31 UI-30` prints nothing, `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-29|IO-31) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1` and `rg -c -i '^\| \*\*Scope\*\* \|' $F/decision-record.md` prints `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [x] **S3** `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [x] **S4** `bash -c 'for v in "run x" drain "grants list" "grants revoke x" "grants revoke" "answer x yes --scope always"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `6`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the rows, the decisions and the nine requirements this task list builds.
- **Plan**: `plan.md` holds the architecture, the affected surfaces, the wave table and ADR-001.
- **Acceptance**: `acceptance-criteria.md` holds the sixteen rows that decide whether this packet may close.
- **Goal**: `goal.md` holds the durable directive and the seven criteria that decide done.
- **Parent spec**: `../spec.md` holds the 018 improvements build's own spec.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build's spec.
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

A failed verify gets one retry on the same task, files and verify. A second failure marks the task `[B]` BLOCKED with its output, holds the unit and stops the wave.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-002 [P0] 018.017, 018.001 and 018.008 have merged into `system-skilled-bots` before W1 starts, and `018.009` and `018.012` before the first task that writes a file they own, and 016.004 is approved, the Claude Code parity key map and interaction spec this child's screen work follows Observed at the close: 018.009 came in as `a44220b6c97` before T006, 018.011 as `00e6af785bf` before T004 and 018.012 as `7f182738118` before the surface set.
- [x] CHK-003 [P0] The Measured Behavior gap still shows on the merged code: `node $B answer x yes --scope always 2>&1 | head -1` prints `bots: grant-scope-unsupported: stored approval rules are not supported, answer with --scope once or --scope deny`
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-004 [P0] The runtime type check passes: `cd $RT && npm run typecheck` exits 0
- [x] CHK-005 [P0] The crate's format check and lint pass: `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0
- [x] CHK-006 [P1] The numbered grant option names the kind, the bot and the expiry: `ct io_31_` prints at least `1`, and the grant row opens a confirm line with no letter key: `ct ui_30_` prints at least `1`. That `ct` row fails today, because no `ui_30_` test exists Observed at the close: `ct io_31_` prints `1` and `ct ui_30_` prints `2`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-007 [P0] Every row of this phase has a named test and every one passes: V-S1 in `acceptance-criteria.md` prints `1` and no `no test for` line
- [x] CHK-008 [P0] The runtime suite passes: `cd $RT && npm test` exits 0
- [x] CHK-009 [P0] The crate suite passes: `cargo test --locked --manifest-path $CR/Cargo.toml` exits 0
- [x] CHK-010 [P1] The over-budget draft writes nothing: `vt skill-proposal.vitest.ts "IO-29 budget"` prints `1`
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-011 [P0] The same-class producer inventory ran: `rg -n 'grant-expiry-required|grant-expiry-over-cap|--expires|grants list|grants revoke' $RT/lib/answer.ts $RT/lib/state-root.ts $RT/lib/approval-ladder.ts $RT/lib/needs-you.ts $RT/lib/runner.ts $B` lists every producer Observed at the close: the producers are `answer.ts`, `state-root.ts` and `bots.cjs`.
- [x] CHK-012 [P0] The consumer inventory ran: `rg -n 'grant-expiry-required|grant-expiry-over-cap|grants list|grants revoke|--expires' $RT $B $CR/src $P/contracts --glob '*.ts' --glob '*.cjs' --glob '*.rs' --glob '*.md'` lists every consumer Observed at the close: the consumers are the crate's `cli.rs` and `state.rs`, three test files and the `answer-seam.md`, `cli-json.md`, `records.md` and `refusals.md` contracts.
- [x] CHK-013 [P1] The matrix axes are listed before completion is claimed: the expiry flag (absent, 1 hour or 25 hours), the grant state (live, expired or revoked), the run marker (set or unset) and the draft size (within 16 KiB or over) Observed at the close: the expiry flag in `IO-31 expiry`, the grant state in `IO-31` and `IO-31 revoke`, the run marker in S4 and the draft size in `IO-29 budget`.
- [x] CHK-014 [P1] The algorithm invariant holds: a grant exists only with an expiry of 1 to 24 hours for one bot and one action kind, and a refused draft writes nothing Observed at the close: `IO-31 no grant exists without an expiry of 1 to 24 hours` and `IO-29 budget` pass.
- [x] CHK-034 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: grants-and-skills]' $SK/ARCHITECTURE.md` prints nothing
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-015 [P0] The child-write bar refuses both grant verbs and the grant answer: S4's check prints `6`
- [x] CHK-016 [P0] No grant exists without an expiry under the 24-hour cap (D3): `vt answer.vitest.ts "IO-31 expiry"` prints `1`
- [x] CHK-017 [P1] The grant store holds no credential: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $RT/lib/state-root.ts` prints nothing. This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-018 [P0] Z1's surface sync ran: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`
- [x] CHK-019 [P0] `$P/contracts/refusals.md` holds the two grant refusals: `rg -c -e 'grant-expiry-required' -e 'grant-expiry-over-cap' $P/contracts/refusals.md` prints at least `1`
- [x] CHK-020 [P1] `$P/contracts/refusals.md` holds both refusal names: `rg -c -e 'grant-expiry-required' -e 'grant-expiry-over-cap' $P/contracts/refusals.md` prints `2`
- [x] CHK-021 [P1] `$F/decision-record.md` carries its `**Scope**` row: `rg -c -i '^\| \*\*Scope\*\* \|' $F/decision-record.md` prints `1`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-022 [P1] The decision record sits in this folder: `ls $F/decision-record.md` exits 0
- [x] CHK-023 [P1] The crate test for the numbered grant option passes in `$CR/tests/answer_flow.rs`: `ct io_31_` prints at least `1`
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 13 | 13 of 13 done |
| REQ rows | 9 | 9 of 9 done |
| Acceptance rows | 16 | 16 of 16 done |

**Verification Date**: 2026-12-02
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-024 [P0] ADR-001 in `plan.md` is followed by T002: `rg -c '^### ADR-001: An approved draft lands as a skill' $F/plan.md` prints `1`
- [x] CHK-025 [P1] ADR-001's status reads `Accepted`: `rg -c '^\*\*Status\*\*: Accepted' $F/plan.md` prints `1`
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-026 [P1] A skill file the loader reads stays within 16 KiB (NFR-P01): `vt skill-proposal.vitest.ts "IO-29 budget"` prints `1`
- [x] CHK-027 [P2] The phase claims no throughput target: `rg -c 'NFR-P02' $F/spec.md` prints nothing
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-028 [P0] The rollback plan in `plan.md` section 7 names its trigger and its procedure: `rg -c -e '^- \*\*Trigger\*\*' -e '^- \*\*Procedure\*\*' $F/plan.md` prints `2`
- [x] CHK-029 [P1] A revert leaves `PAYLOAD_CONTRACT` at 1 and `schemaVersion` at `'2'` (018 D6). This is a regression guard that passes today and must still pass after a revert: `rg -c -e 'PAYLOAD_CONTRACT' -e 'schemaVersion' $P/contracts/records.md` prints at least `1`
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-030 [P1] The phase adds no dependency: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $RT/package.json` prints nothing
- [x] CHK-031 [P1] No license file changes: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- 'LICENSE*'` prints nothing
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-032 [P1] `spec.md` holds the nine REQ rows: `rg -c '^\| REQ-00[1-9] \|' $F/spec.md` prints `9`
- [x] CHK-033 [P1] `acceptance-criteria.md` holds one row per criterion: `rg -c '^\| AC-0[01][0-9] \|' $F/acceptance-criteria.md` prints `16`
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Operator | Merges the commit | [ ] Approved | |
<!-- /ANCHOR:sign-off -->
