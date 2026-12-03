---
title: "Tasks: Phase 1: trust-gates"
description: "Thirteen tasks: seven build tasks in waves W1 and W2, five tail tasks in W3 to W5 and one setup task, each with a command that proves it."
trigger_phrases:
  - "trust gates tasks"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates"
    last_updated_at: "2026-11-29T18:40:56Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Wrote the task list"
    next_safe_action: "Start W1 once 017 has merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-tasks-001"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: trust-gates

<!-- SPECKIT_LEVEL: 2 -->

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
F=$N/001-trust-gates
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested <rows>` prints a `no test for <row>` line for each row with no named test and nothing when every row has one.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm every unit in Depends on has merged into `system-skilled-bots`, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. It also confirms the parity key map is approved: `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] Gate, unlink, lock (`$RT/lib/channel-link.ts`, `$RT/lib/channel-telegram.ts`, `$RT/lib/channel-slack.ts`, `$RT/lib/channel-whatsapp.ts`, `$RT/lib/channel-signal.ts`). Verify: REQ-001 `vt channel-link.vitest.ts IO-02` prints `1`.
- [x] T002 [W1] [P] Its tests (`$RT/tests/channel-link.vitest.ts`, `$RT/tests/channel-conformance.vitest.ts`). Verify: REQ-002 `vt channel-conformance.vitest.ts IO-02` prints `1`, and REQ-003 `vt channel-link.vitest.ts "IO-02 unlink"` and `vt channel-link.vitest.ts "IO-02 roster lock"` each print `1`.
- [x] T003 [W1] [P] Label and `renderEventFields` (`$RT/lib/dispatch.ts`, `$RT/lib/request-record.ts`). Verify: REQ-004 `vt dispatch.vitest.ts WF-01` prints `1`.
- [x] T004 [W1] [P] Their tests (`$RT/tests/dispatch.vitest.ts`, `$RT/tests/request-record.vitest.ts`). Verify: REQ-005 `vt request-record.vitest.ts WF-01` prints `1`.
- [x] T005 [W1] [P] The prompt's numbered list, then its typed-answer row, then its wrap and scroll, rows UI-05, UI-03 and UI-04 in that order (`$CR/src/view/overlay.rs`, `$CR/src/keys.rs`, `$CR/src/state.rs`). It builds to section 7 of `016.004`'s `design/interaction-spec.md` and binds only the keys `016.004`'s `design/key-map.md` lists for them. Verify: REQ-006 `ct io_01_` prints at least `1`, and REQ-008 to REQ-010 `ct ui_05_`, `ct ui_03_` and `ct ui_04_` each print at least `1`.
- [x] T006 [W1] [P] Its tests (`$CR/tests/answer_flow.rs`). Verify: REQ-006 `ct io_01_` prints at least `1`, and `ct ui_05_`, `ct ui_03_` and `ct ui_04_` each print at least `1`, the tests T006 writes.
- [x] T007 [W2] [P] `prompt-sections.md` (`$P/contracts/prompt-sections.md`). Verify: REQ-007 `rg -c 'REQUEST_UNTRUSTED_LABEL' $P/contracts/prompt-sections.md` prints `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T007 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: trust-gates]` to `[built: trust-gates]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: trust-gates]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: trust-gates]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 gate, unlink, lock. T002 its tests. T003 label and `renderEventFields`. T004 their tests. T005 the prompt's list, typed-answer row, wrap and scroll. T006 their tests | REQ-001 to REQ-006 and REQ-008 to REQ-010 |
| W2 | 2 | T007 `prompt-sections.md`. Z1, which starts only after 018.015 has merged, because both write catalog, playbook and `runtime/lib/README.md` pages. Z1 runs after T007 | REQ-007 |
| W3 to W5 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested IO-02 WF-01` prints nothing, `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-02|WF-01) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1` and `ct io_01_`, `ct ui_05_`, `ct ui_03_` and `ct ui_04_` each print at least `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0.
- [x] **S3** `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [x] **S4** `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the rows table, D1 to D6, REQ-001 to REQ-010 and the Measured Behavior block.
- **Plan**: `plan.md` holds the implementation phases, the quality gates, the testing strategy, the dependencies and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-017, the rows that decide whether this phase may close.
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

- [x] CHK-001 [P0] No task line reads `[B]` when the phase closes: `rg -c '^- \[ \] T[0-9]{3} \[B\]' $F/tasks.md` prints nothing
- [x] CHK-002 [P1] A P1 item left undone names its approval in `$F/implementation-summary.md`
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-004 [P0] 018.017 and 017 have merged and the five `enqueueFromCheckout(` call sites still read as the Measured Behavior block holds: `rg -n 'enqueueFromCheckout\(' $RT/lib/channel-*.ts` lists five lines
- [x] CHK-005 [P1] D6 is superseded by the parity interaction spec, so the prompt keys in `$CR/src/keys.rs` are only the ones `016.004`'s `design/key-map.md` lists for UI-05, UI-03 and UI-04
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] D1's gate runs before every `enqueueFromCheckout(` in the four chat transports: `vt channel-conformance.vitest.ts IO-02` prints `1`
- [x] CHK-007 [P0] D5's `renderEventFields` is the only path an event field takes: `vt request-record.vitest.ts WF-01` prints `1`
- [x] CHK-008 [P0] The crate passes format, lint and tests: `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0
- [x] CHK-009 [P1] The runtime passes its suite and type check: `cd $RT && npm test && npm run typecheck` exits 0
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-010 [P0] Every row has a named test and every one passes: `rows_tested IO-02 WF-01` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-02|WF-01) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`
- [x] CHK-011 [P0] REQ-003 passes: `vt channel-link.vitest.ts "IO-02 unlink"` and `vt channel-link.vitest.ts "IO-02 roster lock"` each print `1`
- [x] CHK-012 [P0] REQ-006 passes: `ct io_01_` prints at least `1`
- [x] CHK-027 [P0] REQ-008 to REQ-010 pass: `ct ui_05_`, `ct ui_03_` and `ct ui_04_` each print at least `1`. These `ct` rows fail today, because no `ui_` test exists
- [x] CHK-013 [P1] Every acceptance row reads `Met` or `Waived`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-014 [P0] Z2's review records one row per finding with its commit, its regression test and whether that test fails when the fix is reverted: `ls $F/evidence/review.md` exits 0
- [x] CHK-015 [P0] Z3 leaves no open failure: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing
- [x] CHK-016 [P1] Z2's review records a pass: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`
- [x] CHK-026 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: trust-gates]' $SK/ARCHITECTURE.md` prints nothing
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-017 [P0] D1's gate refuses a chat line from an actor off the roster and answers `M24`, or `M17` when the host has no roster: `vt channel-link.vitest.ts IO-02` prints `1`
- [x] CHK-018 [P0] D4's label wraps the request text of a queued request whose source is not `answer`: `vt dispatch.vitest.ts WF-01` prints `1`
- [x] CHK-019 [P0] The child-write bar refuses every write verb inside a bot run (S4): `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`
- [x] CHK-020 [P1] D1 leaves `channel-terminal.ts:357` ungated, because its actor is the OS user. This is a regression guard that passes today and must still pass: `rg -n 'enqueueFromCheckout\(' $RT/lib/channel-terminal.ts` prints one line
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-021 [P0] Z1 synced every page that quotes a changed printed line, flag or key: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`
- [x] CHK-022 [P0] REQ-007 holds, so `$P/contracts/prompt-sections.md` names `REQUEST_UNTRUSTED_LABEL`: `rg -c 'REQUEST_UNTRUSTED_LABEL' $P/contracts/prompt-sections.md` prints `1`
- [x] CHK-023 [P1] `spec.md` holds the ten REQ rows this task list verifies: `rg -c '^\| REQ-0[01][0-9] \|' $F/spec.md` prints `10`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-024 [P1] The phase changes only the sixteen files the Files list names, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them, which Z2's `git diff <Base>..HEAD` reads. Met with a recorded deviation: the build also changed 26 files this list does not name, each named by reason in `implementation-summary.md` deviation 7, which Z2 judged legitimate (P2-10)
- [x] CHK-025 [P1] The four runtime tests and the crate test sit where the Files list puts them: `ls $RT/tests/channel-link.vitest.ts $RT/tests/channel-conformance.vitest.ts $RT/tests/dispatch.vitest.ts $RT/tests/request-record.vitest.ts $CR/tests/answer_flow.rs` exits 0. This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 13 | 13 of 13 done |
| REQ rows | 10 | 10 of 10 done |
| Acceptance rows | 17 | 17 of 17 done |

**Verification Date**: 2026-11-30
<!-- /ANCHOR:summary -->

---
