---
title: "Tasks: Phase 9: screen-commands"
description: "Fourteen tasks across six waves: W1 builds the conversation list and its tests, W2 the four crate rows and then the eleven parity rows in sequence, W3 the README key table, the contracts and the surface sync, then W4 to W6 the rest of the five tail tasks."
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

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017` and `018.003`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. It also confirms the parity key map is approved: `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`, which it does today, since 016.004 merged as `7abc37ddf0d`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] `016.004`'s `design/key-map.md` replaces the approved delta, so this child writes no delta and `$F/design/key-map-delta.md` stays unchanged as the record of Q040 (Q042). Verify: `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1` (REQ-006). It passes today, because 016.004 merged as `7abc37ddf0d` and its approval is an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is").
- [x] T002 [W1] [P] `conversation.ts`, `bots.cjs` and tests (IO-33) (`$RT/lib/conversation.ts`, `$B`, `$RT/tests/cli-chat.vitest.ts`, `$RT/tests/conversation.vitest.ts`). Verify: `vt cli-chat.vitest.ts IO-33` prints `1` (REQ-004), and REQ-007 V-012 in `acceptance-criteria.md` prints nothing. Evidence on `2f1e1b8cb10`: `vt cli-chat.vitest.ts IO-33` prints `1`, V-012 prints nothing. `conversation.ts` landed as `e75a875e27a` and `bots.cjs` as `4a3eae068ee`.
- [x] T003 [W2] IO-12: Turn the palette into a command surface with operator verbs: run now, pause, resume, enable, disable, open item, go to bot (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/cli.rs`, `$CR/tests/render_keys.rs`). It follows the approved parity key map and interaction spec of `016.004`, where the menu holds `filter`, the five verbs and the read commands `open` and `bot`, and `y` or a second `Enter` sends a confirmed verb. Verify: `ct io_12_` prints at least `1` (REQ-001), and `ct io_12_read` and `ct io_12_confirm_y` each print at least `1` (REQ-019, REQ-022). Evidence: `ct io_12_` 3, `ct io_12_read` 1, `ct io_12_confirm_y` 1 on `e911977d28e` (commits `81bf4ae9c7e`, `f72b15b65bc`, `cbaebd86199`).
- [x] T004 [W2] IO-25: List ergonomics on every tab: `r` refresh, `Enter` drill-in from Activity and Routines, `j` and `k` to move, `?` for help and the menu command `filter <text>` as the filter (`$CR/src/view/panes.rs`, `$CR/src/view/footer.rs`, `$CR/tests/panes.rs`). It follows the approved parity key map and interaction spec of `016.004`, so the filter is the menu command `filter <text>`, and `r` refresh and `Enter` drill-in stay as 009's approved delta binds them (Q040). Verify: `ct io_25_` prints at least `1` (REQ-002), and `ct io_25_refresh` and `ct io_25_drill` each print at least `1` (REQ-020, REQ-021). Evidence: `ct io_25_` 2, `ct io_25_refresh` 1, `ct io_25_drill` 1 on `e911977d28e` (commits `5b2ef0eb451`, `0352281e53a`. `j`, `k` and `?` land with UI-26 and UI-02).
- [x] T005 [W2] IO-30: Add a first-run check page to the screen that names what is installed and what is missing (`$CR/src/view/mod.rs` and `$CR/tests/panes.rs`). Verify: `ct io_30_` prints at least `1` (REQ-003). Evidence: `ct io_30_` 1 on `e911977d28e` (commit `44ded4f8b62`, the page is drawn in `view/panes.rs`).
- [x] T006 [W2] IO-33 picker: List a bot's conversations and pick one on the chat tab (`$CR/src/cli.rs`, `$CR/src/data.rs`, `$CR/tests/chat.rs`). Verify: `ct io_33_` prints at least `1` (REQ-005). Evidence: `ct io_33_` 3 on `e911977d28e` (commits `8e6c94721a5`, `a3e7bc061d8`, `b27b113376b`).
- [x] T008 [W2] The eleven parity rows, one per commit in the order section 8 step 3 of `016.004`'s `design/interaction-spec.md` lands them, on the crate worker after T006. It binds only the keys `016.004`'s `design/key-map.md` lists for them, and UI-27 and UI-32 build after UI-02 and UI-18 after UI-19 and UI-20 (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/cli.rs`, `$CR/src/event.rs`, `$CR/src/app.rs`, `$CR/src/terminal.rs`, `$CR/src/view/mod.rs`, `$CR/src/view/footer.rs`, `$CR/src/view/panes.rs`, `$CR/src/view/overlay.rs`, `$CR/tests/render_keys.rs`, `$CR/tests/chat.rs`, `$CR/tests/chat/flow.rs`, `$CR/tests/pty_smoke.rs`). Verify: REQ-008 to REQ-017, `ct ui_02_`, `ct ui_07_`, `ct ui_17_`, `ct ui_09_`, `ct ui_26_`, `ct ui_27_`, `ct ui_32_`, `ct ui_20_`, `ct ui_15_` and `ct ui_18_` each print at least `1`, and REQ-018 `ct ui_19_` prints at least `1` unless UI-19 waits as its rule says. Evidence on `e911977d28e`: `ct ui_02_` 1, `ui_07_` 1, `ui_17_` 1, `ui_09_` 1, `ui_26_` 1, `ui_27_` 2, `ui_32_` 2, `ui_20_` 2, `ui_15_` 1, `ui_18_` 1 and `ui_19_` 2, one commit per row from `64a8cf11ee8` to `e911977d28e`. UI-19 did not wait: the pseudo-terminal test proves `Ctrl+J` reaches the screen as its own key.
- [x] T007 [W3] [P] `$CR/README.md` and contracts (`$CR/README.md`, `$P/contracts/cli-json.md`). Verify: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE" -- $CR/README.md | rg -c '^\+\| '` prints at least `11`, one added key-table row for each new key D1 names, where `Left`, `Right`, `Home` and `End` may share one row. Evidence: the README check prints `38`, commit `0823ebfda41`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T007 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`. Evidence: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`, commit `2f1e1b8cb10`.
- [x] Z5 Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: screen-commands]` to `[built: screen-commands]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: screen-commands]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing. Evidence: both files exist and the planned tag count prints nothing, commit `9e4aea5312c`.
- [x] Z2 (Fable 5.2 medium, one pass) Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `\| Commit \| Finding \| Regression test \| Fails when reverted \| Model \| Effort \| Verdict \|`. It also checks that Z5 moved every connection this child built to `[built: screen-commands]`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 (Orchestrator) Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Post-merge follow-up: the terminal hang-up

The operator approved this follow-up after the merge. When the terminal went away the screen spun on a core and ignored SIGTERM, because the input thread stayed inside crossterm's read and the main loop never woke to read the signal flag.

- [x] T-FU1 The main loop waits at most 250 ms for a message and on a quiet wait takes a pending termination signal itself, handled as a received terminate message, so the screen restores the terminal and quits. A closed channel still returns 1 (`$CR/src/app.rs`). Verify: `cargo test --locked --manifest-path $CR/Cargo.toml --lib app::` passes.
- [x] T-FU2 Pty cases start the screen with one holder thread as the only owner of the master. The hang-up case keeps stderr off the terminal, waits 1 s after the first frame so the start-up reads land, hangs the terminal up and requires exit code 129 within 3 s. The SIGTERM case sends a SIGTERM with the terminal open and requires code 143. A screen still running at the deadline is killed by its pid before the case fails (`$CR/tests/pty_smoke.rs`). Verify: `ct hangup_` prints at least `1` (REQ-023). Observed after the round one fixes: with T-FU1 undone the hang-up case fails at the 3 s deadline in 6 of 6 runs and `pgrep -lx bots-ui` prints nothing after each, and with T-FU1 it passes in 6 of 6. The case as first committed hung up before the start-up reads landed and accepted any exit code, so it could pass without T-FU1.
- [x] T-FU3 REQ-023 in `spec.md`, AC-028 in `acceptance-criteria.md`, this section and the follow-up paragraph and known limitation in `implementation-summary.md`. No citation into `app.rs` named a shifted line. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
- [x] T-FU4 The Opus high review of the follow-up returned revise with 1 P1 and 2 P2, each fixed in its own commit: the hang-up case above, a guard in `$CR/src/lib.rs` that drops ratatui's terminal only when showing the cursor succeeds and forgets it otherwise, so a hang-up with stderr on the dead terminal exits 129 and not 101 (`hangup_with_stderr_on_the_terminal_still_quits_with_the_hangup_code`), and the crate-level `TEST_LOCK` in `$CR/src/terminal.rs` that the two `app.rs` tests running the main loop now take. Verify: the rows in `evidence/review.md` and `ct hangup_` prints at least `1`.

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 confirms that `016.004`'s `design/key-map.md` replaces 009's approved delta (Q042). T002 `conversation.ts`, `bots.cjs` and tests (IO-33) | REQ-004, REQ-006, REQ-007. REQ-006 passes today, since 016.004 merged as `7abc37ddf0d` |
| W2 | 1 | T003 to T006 and T008, one crate worker in sequence: IO-12, IO-25, IO-30, IO-33 picker, then the eleven parity rows | REQ-001, REQ-002, REQ-003, REQ-005 and REQ-008 to REQ-022 |
| W3 | 2 | T007 `$CR/README.md` and contracts. Z1 runs after T007 | The README key table lists each new key |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max: a failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] `ct io_12_` prints at least `1` (REQ-001).
- [x] `ct io_25_` prints at least `1` (REQ-002).
- [x] `ct io_30_` prints at least `1` (REQ-003).
- [x] `ct io_33_` prints at least `1` (REQ-005).
- [x] `ct ui_02_`, `ct ui_07_`, `ct ui_17_`, `ct ui_09_`, `ct ui_26_`, `ct ui_27_`, `ct ui_32_`, `ct ui_20_`, `ct ui_15_` and `ct ui_18_` each print at least `1` (REQ-008 to REQ-017).
- [x] `ct io_12_read`, `ct io_25_refresh`, `ct io_25_drill` and `ct io_12_confirm_y` each print at least `1` (REQ-019 to REQ-022).
- [x] S2: `cd $RT && npm test && npm run typecheck` exits 0.
- [x] S3: `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [x] S5: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] S6: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [x] REQ-006's check: `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. It passes today, since 016.004 merged as `7abc37ddf0d`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the four rows, the eleven parity rows, the twenty-two REQ rows, the four D rows and the Measured Behavior capture.
- **Plan**: `plan.md` holds the six waves, the affected surfaces, the rollback plan and ADR-001.
- **Acceptance**: `acceptance-criteria.md` holds the twenty-seven AC rows that decide closure.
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

- [x] CHK-001 [P0] Every task marked `[x]` carries its verify command, its full output and its exit status in the worker's report. Each worker report in `vibe-runs/018-009/` carries its verify commands with output and exit status, and the orchestrator reran every verify before ticking.
- [x] CHK-002 [P0] No task is marked `[x]` before its verify passed, and no `[B]` task remains at Z4. No task was blocked, and no `[B]` task is left.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha. Prints `9f9968b1d35a9b7af0361baeac409a0ca06cfa10`.
- [x] CHK-004 [P0] `018.017` and `018.003` have merged into `system-skilled-bots` before W1 starts, and `018.007` and `018.008` before the first task that writes a file they own, and each Measured Behavior check of `spec.md` still shows the gap. 018.017 (`aa8a3bbb016`) and 018.003 (`abbbca6e780`) were in the base, 018.007 came in as `c5b604803a4` before the crate wave and 018.008 as `62d9a1579d8`. T000 recorded each Measured Behavior gap.
- [x] CHK-005 [P0] The parity key map is approved, and its `design/key-map.md` replaces 009's approved delta (Q042): `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1` (REQ-006). It passes today, since 016.004 merged as `7abc37ddf0d`. Prints `1`, `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md:266`.
- [x] CHK-006 [P1] `spec.md` scope is unchanged since the plan unit wrote it, so the four rows, the eleven parity rows and the twenty-two REQ rows still read as planned. The four rows, the eleven parity rows and the twenty-two REQ rows read as planned. Only the status field changed at the close.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0. Exit 0 on `ef73591c701`.
- [x] CHK-008 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0. Exit 0 on `ef73591c701`.
- [x] CHK-009 [P0] `cd $RT && npm run typecheck` exits 0. Exit 0 on `ef73591c701`.
- [x] CHK-010 [P1] The palette adds no verb: `rg -n 'pause|resume|enable|disable' $CR/src/cli.rs` names every existing verb the palette calls and no new one (D2). The menu calls `Verb::word` at `.skilled/crates/bots-tui/src/state.rs:811`, which names only `run`, `pause`, `resume`, `enable` and `disable`, and `verb_argv` at `.skilled/crates/bots-tui/src/cli.rs:109` passes that word to the existing CLI verb.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-011 [P0] `ct io_12_` prints at least `1` (REQ-001). Prints `3`.
- [x] CHK-012 [P0] `ct io_25_` prints at least `1` (REQ-002). Prints `2`.
- [x] CHK-013 [P0] `ct io_30_` prints at least `1` (REQ-003). Prints `1`.
- [x] CHK-014 [P0] `ct io_33_` prints at least `1` (REQ-005). Prints `3`.
- [x] CHK-015 [P0] `vt cli-chat.vitest.ts IO-33` prints `1` (REQ-004). Prints `1`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-016 [P0] The same-class producer inventory is run: `rg -n 'label: "Enter' $CR/src/keys.rs` names every `Enter` binding the parity key map changes. Prints 9 `Enter` rows. The changed `Enter` meanings, the drill on Activity and Routines and the menu confirm, are pinned by `io_25_drill_*` and `io_12_pause_on_a_routine_waits_for_confirm_then_sends_pause`.
- [x] CHK-017 [P0] The consumer inventory is run: `rg -n 'chat|--list' $B $RT/lib/conversation.ts $P/contracts/cli-json.md` names every reader of the conversation list. Names `.skilled/bin/bots.cjs` (96 lines), `runtime/lib/conversation.ts` (4) and `contracts/cli-json.md` (14). The screen reads the list through `chat_list_argv` alone.
- [x] CHK-018 [P1] The matrix axes are listed before completion is claimed: the key, the palette verb, the repository and the conversation count. The axes are the key, the menu verb, a repository with and without a bot and a conversation count of zero and two, each with a row test: the key rows `ui_*`, the verb rows `io_12_*`, `io_30_a_repository_with_no_bot_draws_the_check_page` and the two `IO-33 chat --list` count cases.
- [x] CHK-019 [P1] The adversarial cases are covered: a repository with no bot, a filter that matches no row, a conversation list with no conversation and a bot run marker around the chat list. `io_30_a_repository_with_no_bot_draws_the_check_page`, the filter tests in `tests/panes/filter.rs`, the empty-list case in `cli-chat.vitest.ts` and the bot-run case at `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:401`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-020 [P0] The child-write bar still prints its count (S4): `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`. Prints `2`.
- [x] CHK-021 [P0] `bots chat <id> --list [--json]` is a read and stays open inside a bot run (D4): V-012 in `acceptance-criteria.md` prints nothing. It prints `1` today. V-012 prints nothing.
- [x] CHK-022 [P1] NFR-S01 holds: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/src $RT/lib/conversation.ts $B` adds no credential and no network call. The crate diff from the base adds no network call, and its only `fetch` hits are the screen's own `issue_chat_fetch` effect. The `bots.cjs` diff from `1b7e97b8870` matches no credential or network word, count `0`.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-023 [P0] Z1 ran the surface sync over `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`, and every page that quotes a changed line is edited. Z1 in `2f1e1b8cb10` edited 16 pages, and the playbook validator passes.
- [x] CHK-024 [P0] The playbook validator prints `PASS` with `scenarios=58` and `violations=0` (S5). Prints `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58` with `violations=0`.
- [x] CHK-025 [P1] `$P/contracts/cli-json.md` holds the `--list --json` shape (REQ-004): `rg -c 'bots chat <id> --list' $P/contracts/cli-json.md` prints at least `1`. Prints `2`.
- [x] CHK-026 [P1] `$CR/README.md`'s key table lists each new key: T007's verify prints one row per new key. T007's verify prints `38`, one row per key.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-027 [P1] `$CR/design/chat-mockups.md` and its 010 packet copy change in one commit when a frame changes (R-001): `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` names both or neither. Names both `chat-mockups.md` and its 010 copy and both `mockups.md` and its 003 copy, and each pair is byte-equal.
- [x] CHK-028 [P1] `design/key-map-delta.md` is left unchanged as the record of Q040, and no file outside the Files list is added. `design/key-map-delta.md` is unchanged since the base. The four added files, `tests/answer_flow/typing.rs`, `tests/fixtures/payloads/chat-list.json`, `tests/panes/filter.rs` and `tests/panes/first_run.rs`, are recorded in deviation 1 of the crate wave. Every other added file came in with a merge.
- [x] CHK-029 [P2] `$F/scratch/` holds only working notes, and no doc links into it. `scratch/` is empty, and no doc but this checklist names it.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Item | Count | Done |
|------|-------|------|
| Tasks | 14 | 14 of 14 done |
| REQ rows | 22 | 22 of 22 done |
| Acceptance rows | 27 | 27 of 27 done |

**Verification Date**: 2026-12-01
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-030 [P0] ADR-001 is followed: the crate wave opened only after the parity key map held the approved row, which replaces 009's approved delta (Q042), and REQ-006's check prints `1`. The crate wave opened at `c5b604803a4` after the key map held its Approved row, and REQ-006's check prints `1`.
- [x] CHK-048 [P0] REQ-008 to REQ-017 pass: `ct ui_02_`, `ct ui_07_`, `ct ui_17_`, `ct ui_09_`, `ct ui_26_`, `ct ui_27_`, `ct ui_32_`, `ct ui_20_`, `ct ui_15_` and `ct ui_18_` each print at least `1`. These `ct` rows fail today, because no `ui_` test exists. Each prints `1` or `2`: `ui_02_` 1, `ui_07_` 1, `ui_17_` 1, `ui_09_` 1, `ui_26_` 1, `ui_27_` 2, `ui_32_` 2, `ui_20_` 2, `ui_15_` 1 and `ui_18_` 1.
- [x] CHK-049 [P1] REQ-018 passes: `ct ui_19_` prints at least `1`, or UI-19 waits because the pty test shows `Ctrl+J` does not reach the screen as its own key. It fails today, because no `ui_19_` test exists. `ct ui_19_` prints `2`.
- [x] CHK-050 [P0] REQ-019 to REQ-022 pass: `ct io_12_read`, `ct io_25_refresh`, `ct io_25_drill` and `ct io_12_confirm_y` each print at least `1`. These `ct` rows fail today, because no such test exists. Each prints `1`.
- [x] CHK-031 [P1] ADR-001 reads `Accepted` in `plan.md`'s ARCHITECTURE DECISION RECORD section: `rg -c 'Status.*: Accepted' $F/plan.md` prints `1`. Prints `1`.
- [x] CHK-032 [P1] ADR-001 records its alternatives: `rg -c 'Alternatives Considered' $F/plan.md` prints `1`. Prints `1`.
- [x] CHK-033 [P2] The rollback plan in `plan.md` section 7 still holds: the `--list --json` shape is additive under 018 D6, so `PAYLOAD_CONTRACT` stays 1 and `schemaVersion` stays `'2'`. The list payload is additive, its version defaults to 1 at `.skilled/crates/bots-tui/src/model.rs:366` and no `schemaVersion` changed.
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-034 [P1] NFR-P01 is N/A: `rg -c 'NFR-P01.*N/A' $F/spec.md` prints `1`. Prints `1`.
- [x] CHK-035 [P2] No load test and no benchmark is recorded, because the 018 plan sets no response time target for the screen. None is recorded.
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-036 [P0] The rollback procedure in `plan.md` section 7 was read and names the revert order: `rg -c 'Revert this child' $F/plan.md` prints `1`. Prints `1`.
- [x] CHK-037 [P1] No service is deployed and no runbook is needed: NFR-R01 reads `N/A` in `spec.md`. `rg -c 'NFR-R01.*N/A' $F/spec.md` prints `1`.
- [x] CHK-038 [P2] The merge target is `system-skilled-bots`, not `main`. The worktree branch merges into `system-skilled-bots` through the coordinator, and nothing was pushed.
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-039 [P1] No dependency is added, so no licence changes: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` names no `Cargo.toml`, `Cargo.lock` or `package.json`. The count prints nothing.
- [x] CHK-040 [P1] NFR-S01 holds: the change adds no credential and no network surface. See CHK-022.
- [x] CHK-041 [P2] No data handling changes: the change writes no file under the bots state root. The list read creates nothing, pinned by the state tree snapshot in `cli-chat.vitest.ts` and the missing-folder case in `conversation.vitest.ts`.
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-042 [P1] `spec.md`, `plan.md` and `tasks.md` agree on the six waves and the four rows. `plan.md` names W1 to W6, and the wave table here covers W1 to W3 and W4 to W6 in one row. All three name the four rows IO-12, IO-25, IO-30 and IO-33. `spec.md` names no wave by number, so it cannot disagree.
- [x] CHK-043 [P1] `acceptance-criteria.md` and `tasks.md` name the same twenty-three REQ checks. `acceptance-criteria.md` names REQ-001 to REQ-023, and this file covers the same 23 through single ids and the ranges REQ-008 to REQ-017 and REQ-019 to REQ-022, with REQ-023 in the post-merge follow-up.
- [x] CHK-044 [P2] `implementation-summary.md` keeps the `Base:` line T000 wrote. The `Base:` line is at `implementation-summary.md:76`.
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| The operator | Merges the child into `system-skilled-bots` | [ ] Approved | |

- [x] CHK-045 [P0] Z2's review records a Fable medium pass and no open failure (S6). `evidence/review.md` holds 10 `| fable | medium | pass |` rows and no `| fail |` row. The Fable medium re-review of the round one fixes is next.
- [x] CHK-047 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: screen-commands]' $SK/ARCHITECTURE.md` prints nothing Prints nothing.
- [x] CHK-046 [P1] Every acceptance row reads `Met` or `Waived` before the merge. All 28 rows read `Met`, AC-028 from the post-merge follow-up included.
<!-- /ANCHOR:sign-off -->
