---
title: "Tasks: Phase 9: screen-commands"
description: "Seven tasks across six waves: W1 builds the conversation list and its tests, W2 the four crate rows in sequence, W3 the README key table and the contracts, then W4 to W6 the three tail tasks."
trigger_phrases:
  - "screen commands tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 9: screen-commands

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
F=$N/009-screen-commands
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested <rows>` prints nothing when every row has a test, so `vt` and `ct` both fail today.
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

- [ ] T000 Confirm every unit in Depends on has merged into `system-skilled-bots`, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. It also confirms the parity key map is approved: `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T001 [W1] [P] The delta was written in the plan unit (`$F/design/key-map-delta.md`) and is superseded by the parity key map (Q042). Verify: `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1` (REQ-006). The check fails until the operator approves the parity key map. T001 waits for that, and the crate wave waits for T001.
- [ ] T002 [W1] [P] `conversation.ts`, `bots.cjs` and tests (IO-33) (`$RT/lib/conversation.ts`, `$B`, `$RT/tests/cli-chat.vitest.ts`, `$RT/tests/conversation.vitest.ts`). Verify: `vt cli-chat.vitest.ts IO-33` prints `1` (REQ-004), and REQ-007 V-012 in `acceptance-criteria.md` prints nothing. REQ-006 fails until the operator approves the parity key map.
- [ ] T003 [W2] IO-12: Turn the palette into a command surface with operator verbs: run now, pause, resume, enable, disable, open item, go to bot (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/cli.rs`, `$CR/tests/render_keys.rs`). It follows the approved parity key map and interaction spec of `016.004`. Verify: `ct io_12_` prints at least `1` (REQ-001).
- [ ] T004 [W2] IO-25: List ergonomics on every tab: `/` filter, `Enter` drill-in from Activity and Routines, `r` refresh, `j` and `k`, and `?` as a help view (`$CR/src/view/panes.rs`, `$CR/src/view/footer.rs`, `$CR/tests/panes.rs`). It follows the approved parity key map and interaction spec of `016.004`. Verify: `ct io_25_` prints at least `1` (REQ-002).
- [ ] T005 [W2] IO-30: Add a first-run check page to the screen that names what is installed and what is missing (`$CR/src/view/mod.rs` and `$CR/tests/panes.rs`). Verify: `ct io_30_` prints at least `1` (REQ-003).
- [ ] T006 [W2] IO-33 picker: List a bot's conversations and pick one on the chat tab (`$CR/src/data.rs`, `$CR/tests/chat.rs`). Verify: `ct io_33_` prints at least `1` (REQ-005).
- [ ] T007 [W3] [P] `$CR/README.md` and contracts (`$CR/README.md`, `$P/contracts/cli-json.md`). Verify: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE" -- $CR/README.md | rg -c '^\+\| '` prints at least `6`, one added key-table row for each new key.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T007 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: screen-commands]` to `[built: screen-commands]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: screen-commands]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [ ] Z2 (Fable 5.2 medium, one pass) Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `\| Commit \| Finding \| Regression test \| Fails when reverted \| Model \| Effort \| Verdict \|`. It also checks that Z5 moved every connection this child built to `[built: screen-commands]`. Verify: `ls $F/evidence/review.md` exits 0.
- [ ] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] Z4 (Orchestrator) Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 waits for the parity key map of `016.004` to be approved. 009's delta was written in the plan unit and is superseded by that map (Q042). T002 `conversation.ts`, `bots.cjs` and tests (IO-33) | REQ-004, REQ-007. REQ-006 fails until the parity key map is approved |
| W2 | 1 | T003 to T006, one crate worker in sequence: IO-12, IO-25, IO-30, IO-33 picker | REQ-001, REQ-002, REQ-003, REQ-005 |
| W3 | 2 | T007 `$CR/README.md` and contracts. Z1 runs after T007 | The README key table lists each new key |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max: a failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [ ] `ct io_12_` prints at least `1` (REQ-001).
- [ ] `ct io_25_` prints at least `1` (REQ-002).
- [ ] `ct io_30_` prints at least `1` (REQ-003).
- [ ] `ct io_33_` prints at least `1` (REQ-005).
- [ ] S2: `cd $RT && npm test && npm run typecheck` exits 0.
- [ ] S3: `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [ ] S5: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] S6: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] REQ-006's check: `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the four rows, the seven REQ rows, the four D rows and the Measured Behavior capture.
- **Plan**: `plan.md` holds the six waves, the affected surfaces, the rollback plan and ADR-001.
- **Acceptance**: `acceptance-criteria.md` holds the twelve AC rows that decide closure.
- **Goal**: `goal.md` holds the durable directive and the seven criteria that decide done.
- **Parent spec**: `../spec.md` holds the 018 improvements-build phase parent and its nineteen children.
- **Build packet**: `../../spec.md` holds the 003-openbot-parity-build packet this phase belongs to.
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

A failed verify gets one retry on the same task, files and verify. Then the task is marked `[B]` BLOCKED with its output, the unit is held and the wave stops.

- [ ] CHK-001 [P0] Every task marked `[x]` carries its verify command, its full output and its exit status in the worker's report.
- [ ] CHK-002 [P0] No task is marked `[x]` before its verify passed, and no `[B]` task remains at Z4.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [ ] CHK-004 [P0] 018.017, 018.007 and 018.008 have merged into `system-skilled-bots`, and each Measured Behavior check of `spec.md` still shows the gap.
- [ ] CHK-005 [P0] The parity key map is approved, and 009's delta is superseded by it (Q042): `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1` (REQ-006).
- [ ] CHK-006 [P1] `spec.md` scope is unchanged since the plan unit wrote it, so the four rows and the seven REQ rows still read as planned.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0.
- [ ] CHK-008 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0.
- [ ] CHK-009 [P0] `cd $RT && npm run typecheck` exits 0.
- [ ] CHK-010 [P1] The palette adds no verb: `rg -n 'pause|resume|enable|disable' $CR/src/cli.rs` names every existing verb the palette calls and no new one (D2).
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-011 [P0] `ct io_12_` prints at least `1` (REQ-001).
- [ ] CHK-012 [P0] `ct io_25_` prints at least `1` (REQ-002).
- [ ] CHK-013 [P0] `ct io_30_` prints at least `1` (REQ-003).
- [ ] CHK-014 [P0] `ct io_33_` prints at least `1` (REQ-005).
- [ ] CHK-015 [P0] `vt cli-chat.vitest.ts IO-33` prints `1` (REQ-004).
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-016 [P0] The same-class producer inventory is run: `rg -n 'label: "Enter' $CR/src/keys.rs` names every `Enter` binding the delta adds to.
- [ ] CHK-017 [P0] The consumer inventory is run: `rg -n 'chat|--list' $B $RT/lib/conversation.ts $P/contracts/cli-json.md` names every reader of the conversation list.
- [ ] CHK-018 [P1] The matrix axes are listed before completion is claimed: the key, the palette verb, the repository and the conversation count.
- [ ] CHK-019 [P1] The adversarial cases are covered: a repository with no bot, a filter that matches no row, a conversation list with no conversation and a bot run marker around the chat list.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-020 [P0] The child-write bar still prints its count (S4): `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [ ] CHK-021 [P0] `bots chat <id> --list [--json]` is a read and stays open inside a bot run (D4): V-012 in `acceptance-criteria.md` prints nothing. It prints `1` today.
- [ ] CHK-022 [P1] NFR-S01 holds: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/src $RT/lib/conversation.ts $B` adds no credential and no network call.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-023 [P0] Z1 ran the surface sync over `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`, and every page that quotes a changed line is edited.
- [ ] CHK-024 [P0] The playbook validator prints `PASS` with `scenarios=58` and `violations=0` (S5).
- [ ] CHK-025 [P1] `$P/contracts/cli-json.md` holds the `--list --json` shape (REQ-004): `rg -c 'bots chat <id> --list' $P/contracts/cli-json.md` prints at least `1`.
- [ ] CHK-026 [P1] `$CR/README.md`'s key table lists each new key: T007's verify prints one row per new key.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-027 [P1] `$CR/design/chat-mockups.md` and its 010 packet copy change in one commit when a frame changes (R-001): `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` names both or neither.
- [ ] CHK-028 [P1] `design/key-map-delta.md` sits under `$F/design/`, and no file outside the Files list is added.
- [ ] CHK-029 [P2] `$F/scratch/` holds only working notes, and no doc links into it.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Item | Count | Done |
|------|-------|------|
| Tasks | 13 | 0 of 13 done |
| REQ rows | 7 | 0 of 7 done |
| Acceptance rows | 12 | 0 of 12 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [ ] CHK-030 [P0] ADR-001 is followed: the crate wave opened only after the parity key map held the approved row, which supersedes 009's delta (Q042), and REQ-006's check prints `1`.
- [ ] CHK-031 [P1] ADR-001 reads `Accepted` in `plan.md`'s ARCHITECTURE DECISION RECORD section: `rg -c 'Status.*: Accepted' $F/plan.md` prints `1`.
- [ ] CHK-032 [P1] ADR-001 records its alternatives: `rg -c 'Alternatives Considered' $F/plan.md` prints `1`.
- [ ] CHK-033 [P2] The rollback plan in `plan.md` section 7 still holds: the `--list --json` shape is additive under 018 D6, so `PAYLOAD_CONTRACT` stays 1 and `schemaVersion` stays `'2'`.
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [ ] CHK-034 [P1] NFR-P01 is N/A: `rg -c 'NFR-P01.*N/A' $F/spec.md` prints `1`.
- [ ] CHK-035 [P2] No load test and no benchmark is recorded, because the 018 plan sets no response time target for the screen.
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [ ] CHK-036 [P0] The rollback procedure in `plan.md` section 7 was read and names the revert order: `rg -c 'Revert this child' $F/plan.md` prints `1`.
- [ ] CHK-037 [P1] No service is deployed and no runbook is needed: NFR-R01 reads `N/A` in `spec.md`.
- [ ] CHK-038 [P2] The merge target is `system-skilled-bots`, not `main`.
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [ ] CHK-039 [P1] No dependency is added, so no licence changes: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` names no `Cargo.toml`, `Cargo.lock` or `package.json`.
- [ ] CHK-040 [P1] NFR-S01 holds: the change adds no credential and no network surface.
- [ ] CHK-041 [P2] No data handling changes: the change writes no file under the bots state root.
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [ ] CHK-042 [P1] `spec.md`, `plan.md` and `tasks.md` agree on the six waves and the four rows.
- [ ] CHK-043 [P1] `acceptance-criteria.md` and `tasks.md` name the same seven REQ checks.
- [ ] CHK-044 [P2] `implementation-summary.md` keeps the `Base:` line T000 wrote.
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| The operator | Merges the child into `system-skilled-bots` | [ ] Approved | |

- [ ] CHK-045 [P0] Z2's review records a Fable medium pass and no open failure (S6).
- [ ] CHK-047 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: screen-commands]' $SK/ARCHITECTURE.md` prints nothing
- [ ] CHK-046 [P1] Every acceptance row reads `Met` or `Waived` before the merge.
<!-- /ANCHOR:sign-off -->
