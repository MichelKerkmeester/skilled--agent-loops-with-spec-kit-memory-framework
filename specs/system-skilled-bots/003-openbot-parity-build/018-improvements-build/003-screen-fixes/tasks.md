---
title: "Tasks: Phase 3: screen-fixes"
description: "Eleven tasks, with W1 for the build and W2 to W5 for the tail."
trigger_phrases:
  - "screen fixes tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: screen-fixes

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
F=$N/003-screen-fixes
```

`vt` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct` prints at least `1`, and `rows_tested` prints nothing when every row has a test and `no test for <row>` otherwise.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm every unit in Depends on has merged into `system-skilled-bots`, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. It also confirms the parity key map is approved: `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] Fix the chat tab's four deferred defects: caret, picker window, picker keyed by bot id, send pinned to its conversation (`$CR/src/state.rs`, `$CR/src/view/panes.rs`, `$CR/tests/chat.rs`). Verify: `ct io_06_f107` prints at least `1`, `ct io_06_f106` prints at least `1`, `ct io_06_f110` prints at least `1` and `ct io_06_f112` prints at least `1`.
- [x] T002 [W1] Give every screen failure a next step and never draw wrong data: a re-run line after a timed-out answer, a cancelled read not shown as a timeout, no foreign rows on the first poll, a broken payload shown as an error (`$CR/src/cli.rs`, `$CR/src/model.rs`, `$CR/src/view/overlay.rs`, `$CR/src/view/footer.rs`, `$CR/tests/answer_flow.rs`). It follows the approved parity key map and interaction spec of `016.004`. Verify: `ct io_16_f105` prints at least `1`, `ct io_16_f030` prints at least `1`, `ct io_16_f109` prints at least `1` and `ct io_16_f108` prints at least `1`.
- [x] T003 [W1] Serve small and plain terminals: frame between the size floor and the mockup size, a true `--ascii` (`$CR/src/theme.rs`, `$CR/src/view/mod.rs`, `$CR/tests/panes.rs`). Verify: `ct io_32_f114` prints at least `1` and `ct io_32_f113` prints at least `1`.
- [x] T004 [W1] [P] Fix the doc drift: all five flags in the README, the stale WhatsApp comment (`$CR/README.md`, `$RT/lib/channel-whatsapp.ts`). Verify: ``rg -c '^\| `--(repo|skilled-tree|mono|ascii|version)' $CR/README.md`` prints `5` (it prints `2` today), and `rg -c 'This build sends nothing' $RT/lib/channel-whatsapp.ts` prints nothing (it prints `1` today).
- [x] T005 [W1] The sixteen parity rows, one per commit in the order section 8 step 2 of `016.004`'s `design/interaction-spec.md` lands them, on the crate worker after T003. Its `README.md` rows for UI-28, UI-10 and UI-16 land only after T004 has finished. No key is added (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/lib.rs`, `$CR/src/main.rs`, `$CR/src/app.rs`, `$CR/src/terminal.rs`, `$CR/src/theme.rs`, `$CR/src/view/panes.rs`, `$CR/src/view/overlay.rs`, `$CR/src/view/mod.rs`, `$CR/src/view/footer.rs`, the two mockups with their packet copies, `$CR/README.md` and the `ui_` test files). Verify: REQ-008 to REQ-023, `ct ui_21_`, `ct ui_25_`, `ct ui_06_`, `ct ui_22_`, `ct ui_01_`, `ct ui_29_`, `ct ui_13_`, `ct ui_12_`, `ct ui_11_`, `ct ui_14_`, `ct ui_08_`, `ct ui_23_`, `ct ui_24_`, `ct ui_28_`, `ct ui_10_` and `ct ui_16_` each print at least `1`, and ``rg -c '^\| `--bell' $CR/README.md`` prints `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after 018.002 has merged, because 018.002's Z1 and Z5 write the same pages in W21. Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: screen-fixes]` to `[built: screen-fixes]`. It starts only after 018.002 has merged, because 018.002's Z1 and Z5 write the same pages in W21. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: screen-fixes]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 (Fable 5.2 medium, one pass) Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: screen-fixes]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 (Orchestrator) Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001 to T003 and T005, one crate worker in sequence: IO-06, then IO-16, then the IO-32 code, then the sixteen parity rows. T004 README table and the comment, ahead of T005's README rows | REQ-001 to REQ-023 |
| W2 to W5 | 1 | Z1, Z5, Z2, Z3, Z4. Z1 and Z5 start only after 018.002 has merged | Tail verifies |

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] `ct io_06_`, `ct io_16_` and `ct io_32_` each print at least `1`, and so do `ct ui_21_`, `ct ui_25_`, `ct ui_06_`, `ct ui_22_`, `ct ui_01_`, `ct ui_29_`, `ct ui_13_`, `ct ui_12_`, `ct ui_11_`, `ct ui_14_`, `ct ui_08_`, `ct ui_23_`, `ct ui_24_`, `ct ui_28_`, `ct ui_10_` and `ct ui_16_`.
- [x] `cd $RT && npm test && npm run typecheck` exits 0.
- [x] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [x] ``rg -c '^\| `--(repo|skilled-tree|mono|ascii|version|bell)' $CR/README.md`` prints `6`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the three rows, the sixteen parity rows, the five decisions, the twenty-three REQ rows and the twenty-seven files.
- **Plan**: `plan.md` holds the architecture, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the twenty-eight acceptance rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 018 improvements build, its phase documentation map for the nineteen children and the build order.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map, the wave schedule and the shared records.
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

A P0 item blocks closure. A P1 item needs a recorded reason before it may defer. A P2 item may defer with its reason written in `implementation-summary.md`.

- [x] CHK-001 [P0] Every P0 item below is checked before Z4 runs the gates.
- [x] CHK-002 [P1] Every deferred P1 item names its reason in `implementation-summary.md`.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote a sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] CHK-004 [P0] 018.017 and 018.001 have merged, so `view/overlay.rs`, `keys.rs` and `channel-whatsapp.ts` are in file order, and 016.004 is approved, the Claude Code parity key map and interaction spec this child's screen work follows: `rg -c 'mayStartFromChat' $RT/lib/channel-whatsapp.ts` prints at least `1`, `test -f $SK/ARCHITECTURE.md` exits 0, and `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. 016.004 merged as `7abc37ddf0d`, so its last check passes today
- [x] CHK-005 [P0] The Measured Behavior check still shows the gap: `rg -n -e F030 -e F041 -e F105 -e F106 -e F107 -e F108 -e F109 -e F110 -e F112 -e F113 -e F114 $P/015-deep-review/review/fix-ledger.md | rg -c deferred` prints `11`.
- [x] CHK-006 [P1] The five decisions are read before the first edit: `rg -c '^\| D[1-5] \|' $F/spec.md` prints `5`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0.
- [x] CHK-008 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0.
- [x] CHK-009 [P0] `cd $RT && npm run typecheck` exits 0.
- [x] CHK-010 [P1] D5 holds, so only the crate test files the Files list names changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $CR/tests` prints only `chat.rs`, `chat/flow.rs`, `answer_flow.rs`, `panes.rs`, `render_keys.rs`, `cli_client.rs`, `end_to_end.rs` and `pty_smoke.rs`. At close the eight test files are joined by `tests/chat/support.rs`, `tests/fixtures/bots` and the two test READMEs, which deviations 3, 8 and 9 of `implementation-summary.md` record.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-011 [P0] `ct io_06_` prints at least `1`.
- [x] CHK-012 [P0] `ct io_16_` prints at least `1`.
- [x] CHK-013 [P0] `ct io_32_` prints at least `1`.
- [x] CHK-032 [P0] REQ-008 to REQ-023 pass: `ct ui_21_`, `ct ui_25_`, `ct ui_06_`, `ct ui_22_`, `ct ui_01_`, `ct ui_29_`, `ct ui_13_`, `ct ui_12_`, `ct ui_11_`, `ct ui_14_`, `ct ui_08_`, `ct ui_23_`, `ct ui_24_`, `ct ui_28_`, `ct ui_10_` and `ct ui_16_` each print at least `1`. These `ct` rows fail today, because no `ui_` test exists.
- [x] CHK-014 [P0] No acceptance row reads `Unmet`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [x] CHK-015 [P1] Every row has a named test: `rows_tested IO-06 IO-16 IO-32` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-016 [P0] Each of the eleven findings has a row in `$F/evidence/review.md` pinned to a fix sha: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`.
- [x] CHK-017 [P0] Each fix commit carries a test that fails when the fix is reverted, so Z3's check holds: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] CHK-031 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: screen-fixes]' $SK/ARCHITECTURE.md` prints nothing
- [x] CHK-018 [P0] The consumer inventory covers the thirteen crate source files the Files list names: `state.rs`, `cli.rs`, `model.rs`, `theme.rs`, `view/panes.rs`, `view/overlay.rs`, `view/mod.rs`, `view/footer.rs`, `keys.rs`, `lib.rs`, `main.rs`, `app.rs` and `terminal.rs`.
- [x] CHK-019 [P1] The adversarial table covers a payload with no envelope key, a read cancelled at quit, a first poll holding another checkout's rows, a 24 by 8 frame and an 80 by 24 frame.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-020 [P0] The child-write bar holds: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`. Prints `2` at close.
- [x] CHK-021 [P0] No new write verb is added, so the S4 loop keeps its two verbs: `rg -c 'child-write-refused' .skilled/bin/bots.cjs` prints at least `1`. This is a regression guard that passes today and must still pass.
- [x] CHK-022 [P0] D3 holds, so a payload without its envelope key is an error, never an empty list: `ct io_16_` prints at least `1`.
- [x] CHK-023 [P1] No D row touches trust, signatures or loopback, so this child adds no signature or loopback check: `rg -c -e 'trust' -e 'signature' -e 'loopback' $F/spec.md` prints nothing.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-024 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] CHK-025 [P0] `$CR/README.md` lists all six flags: ``rg -c '^\| `--(repo|skilled-tree|mono|ascii|version|bell)' $CR/README.md`` prints `6`.
- [x] CHK-026 [P0] The stale comment is gone: `rg -c 'This build sends nothing' $RT/lib/channel-whatsapp.ts` prints nothing.
- [x] CHK-027 [P1] `spec.md`, `plan.md` and `tasks.md` name the same twenty-three REQ ids: `rg -c '^\| REQ-0[0-2][0-9] \|' $F/spec.md` prints `23`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-028 [P1] Only the twenty-seven files the Files list names changed, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other file. At close this unit's own commits (`git log --first-parent --no-merges --name-only` from Base) changed the Files list, the pages Z1 and Z5 synced, `src/README.md` and the files deviations 3, 8, 9, 10 and 11 record. The plain diff from Base also lists 018.002's files, which arrived in the merge `7788c4ffebe`.
- [x] CHK-029 [P1] The crate tests sit in `$CR/tests/chat.rs`, `chat/flow.rs`, `answer_flow.rs`, `panes.rs`, `render_keys.rs`, `cli_client.rs`, `end_to_end.rs`, `pty_smoke.rs` and the unit tests of `$CR/src/view/overlay.rs`, the paths the Files list names.
- [x] CHK-030 [P2] `scratch/` holds only working notes and no doc links into it.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 11 | 0 of 11 done |
| REQ rows | 23 | 0 of 23 done |
| Acceptance rows | 28 | 0 of 28 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---
