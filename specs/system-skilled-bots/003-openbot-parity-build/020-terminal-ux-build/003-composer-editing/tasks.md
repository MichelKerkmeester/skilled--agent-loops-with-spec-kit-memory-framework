---
title: "Tasks: Phase 3: composer-editing"
description: "Fifteen tasks that build the five composer rows of the terminal UX build, from the setup gates through the crate rows, the guide updates and the Fable review."
trigger_phrases:
  - "composer editing tasks"
  - "phase 3 composer tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: composer-editing

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output (REQ-###)`

A task is ticked in place when its verify command passes, so every task below reads `[ ]` until then.

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/003-composer-editing
```

`ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes, and fails today for every `tx_` prefix, because `rg -c 'fn tx_' .skilled/crates/bots-tui` finds nothing at `31e19203852` (exit 1).
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T000 Confirm every unit in Dependencies has merged into `system-skilled-bots`, re-run the Measured Behavior checks of `spec.md` on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. It also confirms the key map of `001-key-map-delta` reads approved on its last line, because TX-02, TX-11, TX-13 and TX-27 change keys (REQ-006), and that the 019.003 wait of PD-15 is open: 019.003 closed as a whole unit, merged with no `Unmet` row in its `acceptance-criteria.md`, or the operator approves no 019 row (019.002's `research/research.md` reads `Approved rows: none`), or 019.003's approved rows name no crate file (its Phase 2 tasks, T101 upward, name no `bots-tui` path), and in either escape case this child waits only for 019.002's approval record, its `Approved rows:` line. It writes which one passed, the whole unit or the approval record with escape A or escape B, under `### Gates` in `$F/implementation-summary.md`. It also lists which of this child's rows the approval record of `001-key-map-delta/design/key-map.md` names as struck, and for each struck row closes its REQ and AC rows `Waived` against the approval Q row and skips its build task (PD-17). It also runs the Codex pin check and writes `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` under `### Gates` in `$F/implementation-summary.md` (PD-14). Verify: `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, `rg -c '\| Unmet \|' $N/002-status-signals/acceptance-criteria.md` prints nothing, `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha, `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. The 019.003 wait is open when the whole-unit check passes, or when the approval-record check and escape A or escape B pass: whole unit `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing and `git merge-base --is-ancestor <019.003 merge sha> HEAD` exits 0, approval record `rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md` prints `1`, escape A `rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md` prints `1`, escape B `rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md` prints at least `1` and `rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md | rg -c 'bots-tui'` prints nothing. The Codex pin check is `gh api repos/openai/codex/commits/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc --jq .sha` prints that sha. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T001 [W1] TX-02: bind the readline keys `Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+K`, `Ctrl+Y`, `Alt+B`, `Alt+F` and `Alt+D` in the chat draft and the typed answer, keep `Ctrl+U` on its approved clear-draft action, and let an Alt key insert as text when Option is not Meta (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/tests/chat.rs`, `$CR/tests/answer_flow.rs`). Verify: `ct tx_02_` prints at least `1` (REQ-001).
- [ ] T002 [W1] TX-10: lift `codex-rs/tui/src/bottom_pane/paste_burst.rs` as an adapted port (PD-2, PD-14): at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, read from `https://github.com/openai/codex/blob/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc/codex-rs/tui/src/bottom_pane/paste_burst.rs`, it lands as `$CR/src/paste_burst.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md`. The module imports only `std` (`std::time::Duration` and `std::time::Instant`), so it needs no replacement, and upstream tests that use `pretty_assertions` use `assert_eq!`. Route a character burst through it so a burst inside the lifted window lands as one insertion (`$CR/src/paste_burst.rs`, `$CR/src/app.rs`, `$CR/src/state.rs`, `$CR/src/lib.rs`, `$CR/tests/chat.rs`). Verify: `ct tx_10_` prints at least `1` (REQ-002).
- [ ] T003 [W1] TX-11: push crossterm's keyboard enhancement flags where the terminal supports them, so `Shift+Enter` and `Alt+Enter` add a line feed, a backslash before `Enter` does the same in every terminal and `Ctrl+J` stays, and pop the flags on exit (`$CR/src/terminal.rs`, `$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/tests/pty_smoke.rs`). Verify: `ct tx_11_` prints at least `1` (REQ-003).
- [ ] T004 [W1] TX-13: bind `Ctrl+S` to the draft stash, so with no stash it moves the draft to the stash and empties the composer, with a stash and an empty draft it restores it, and with a stash and a non-empty draft it swaps the two, and draw a dim `stash` mark in the composer frame title while the stash holds text (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/view/panes.rs`, `$CR/tests/chat.rs`). Verify: `ct tx_13_` prints at least `1` (REQ-004).
- [ ] T005 [W1] TX-27: draw a paste over ten lines as the chip `[pasted N lines]` in the composer, send it in full, and remove the whole chip when `Backspace` follows it (`$CR/src/state.rs`, `$CR/src/view/panes.rs`, `$CR/tests/chat.rs`). Verify: `ct tx_27_` prints at least `1` (REQ-005).

A frame fixture changes only when a row requires it, and then `$CR/design/mockups.md` and `$CR/design/chat-mockups.md` change with their packet copies in one commit (PD-11).

- [ ] T006 [W2] [P] `$CR/README.md`: the licence section names `$CR/src/paste_burst.rs` and its source path (TX-10, D8), and the key table gains the stash key (TX-13). Verify: `rg -c 'paste_burst' $CR/README.md` prints at least `1` and `rg -c 'Ctrl\+S' $CR/README.md` prints at least `1` (REQ-007, REQ-004).
- [ ] T007 [W2] [P] `$TS`: the key table and the footer lines gain the readline keys, the modified Enter and the stash key (TX-02, TX-11, TX-13). Verify: `rg -c 'Ctrl\+W' $TS` prints at least `1` and `rg -c 'Ctrl\+S' $TS` prints at least `1` (REQ-001, REQ-003, REQ-004).
- [ ] T008 [W2] [P] `$UG`: the key table and the typing steps gain the stash key (TX-13). Verify: `rg -c 'Ctrl\+S' $UG` prints at least `1` (REQ-004).
- [ ] T009 [W2] [P] `$TP`: name `codex-rs/tui/src/bottom_pane/paste_burst.rs` as the lifted source path (TX-10, D8), also name the pinned commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` and point at the Apache-2.0 text in the 008-vault section (PD-14). Verify: `rg -c 'codex-rs/tui/src/bottom_pane/paste_burst\.rs' $TP` prints at least `1` and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1` (REQ-007).
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-009).
- [ ] Z5 (Vibe, 1 worker, before Z2) Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: composer-editing]` to `[built: composer-editing]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: composer-editing]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [ ] Z2 (Fable 5.2 medium, one pass) Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `$F/evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: composer-editing]`. Verify: `ls $F/evidence/review.md` exits 0 (REQ-010).
- [ ] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable 5.2 medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-010).
- [ ] Z4 (Orchestrator) Run the gates, mark the acceptance rows, write `implementation-summary.md` and set the 020 phase map status. Verify: `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0, `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` (REQ-008, REQ-009, REQ-011).
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 to T005, one crate worker in sequence, one row per brief with its code and its test: TX-02, then TX-10, then TX-11, then TX-13, then TX-27 | REQ-001, REQ-002, REQ-003, REQ-004 and REQ-005 |
| W2 | up to 4 | T006 to T009, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS`, `$UG` and `$TP` | REQ-007 and the doc rows of REQ-001, REQ-003 and REQ-004 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-009 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-010 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-010 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-006, REQ-008, REQ-009, REQ-010 and REQ-011 |

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot. Every review is Fable 5.2 medium, and a Fable usage limit stops the review and is reported, with no Opus stand-in (D5).

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in `goal.md` decide done. In helper form they are:

- [ ] Every task above is ticked
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] `ct tx_02_`, `ct tx_10_`, `ct tx_11_`, `ct tx_13_` and `ct tx_27_` each print at least `1`.
- [ ] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c 'codex-rs/tui/src/bottom_pane/paste_burst\.rs' $TP` prints at least `1`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the five rows, the ten decisions, the eleven REQ rows and the eighteen files.
- **Plan**: `plan.md` holds the architecture, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds one acceptance row per REQ, the rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map for the seven children and the shared files table.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map, the wave schedule and the shared records.
- **Research**: `$P/016-improvement-research/006-terminal-ux-research/research/research.md` holds the 28 rows, section 7 of which states this child's five.
- **Key map**: `../001-key-map-delta/design/key-map.md` holds the delta this child's four key-changing rows wait on.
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

- [ ] CHK-001 [P0] Every P0 item below is checked before Z4 runs the gates.
- [ ] CHK-002 [P1] Every deferred P1 item names its reason in `implementation-summary.md`.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-003 [P0] T000 wrote a sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [ ] CHK-004 [P0] The key map of `001-key-map-delta` reads approved, because TX-02, TX-11, TX-13 and TX-27 change keys: `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
- [ ] CHK-005 [P0] The Measured Behavior check still shows the gap: `rg -c 'fn tx_(02|10|11|13|27)_' $CR/tests` prints nothing with `(exit 1)`, and `rg -n 'Ctrl\+J new line|Ctrl\+U clear' $CR/src/keys.rs` prints the two label lines.
- [ ] CHK-006 [P1] The ten decisions are read before the first edit: `rg -c '^\| D[0-9]+ \|' $F/spec.md` prints `10`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0.
- [ ] CHK-008 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0.
- [ ] CHK-009 [P0] No new dependency enters the crate: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing (D6).
- [ ] CHK-010 [P1] Only the crate test files the Files list names changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $CR/tests` prints only `chat.rs`, `answer_flow.rs` and `pty_smoke.rs`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-011 [P0] `ct tx_02_` prints at least `1`.
- [ ] CHK-012 [P0] `ct tx_10_` prints at least `1`.
- [ ] CHK-013 [P0] `ct tx_11_` prints at least `1`.
- [ ] CHK-014 [P0] `ct tx_13_` prints at least `1`.
- [ ] CHK-015 [P0] `ct tx_27_` prints at least `1`.
- [ ] CHK-016 [P0] No acceptance row reads `Unmet`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] CHK-017 [P1] Every row has a named test: `for r in 02 10 11 13 27; do rg -q "fn tx_${r}_" $CR/tests || echo "no test for TX-$r"; done` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-018 [P0] Each finding has a row in `$F/evidence/review.md` pinned to a fix sha: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`.
- [ ] CHK-019 [P0] Each fix commit carries a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] CHK-020 [P1] Z5 left no connection of this child marked planned: `rg -c -F '[planned: composer-editing]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [ ] CHK-021 [P0] The consumer inventory covers the seven crate source files the Files list names: `keys.rs`, `state.rs`, `app.rs`, `terminal.rs`, `lib.rs`, `paste_burst.rs` and `view/panes.rs`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-022 [P0] The child-write bar holds: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [ ] CHK-023 [P0] No new write verb is added, so the S4 loop keeps its two verbs: `rg -c 'child-write-refused' .skilled/bin/bots.cjs` prints at least `1`. This is a regression guard that passes today and must still pass.
- [ ] CHK-024 [P1] No D row touches trust, signatures or loopback, so this child adds no signature or loopback check: `rg -c -e 'trust' -e 'signature' -e 'loopback' $F/spec.md` prints nothing.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-025 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] CHK-026 [P0] `$TP` names the lifted source path and the pinned commit: `rg -c 'codex-rs/tui/src/bottom_pane/paste_burst\.rs' $TP` prints at least `1` and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1`.
- [ ] CHK-027 [P0] `$CR/README.md` names the lifted file and the stash key: `rg -c 'paste_burst' $CR/README.md` prints at least `1` and `rg -c 'Ctrl\+S' $CR/README.md` prints at least `1`.
- [ ] CHK-028 [P1] `spec.md`, `plan.md` and `tasks.md` name the same eleven REQ ids: `rg -c '^\| REQ-0[01][0-9] \|' $F/spec.md` prints `11`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-029 [P1] Only the eighteen files the Files list names changed, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other file.
- [ ] CHK-030 [P1] The crate tests sit in `$CR/tests/chat.rs`, `answer_flow.rs` and `pty_smoke.rs`, the paths the Files list names.
- [ ] CHK-031 [P2] `scratch/` holds only working notes and no doc links into it.
- [ ] CHK-032 [P0] REQ-012: the W8 check prints nothing: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE" -- $CR/Cargo.toml` prints nothing (PD-14).
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 22 | 0/22 |
| P1 Items | 9 | 0/9 |
| P2 Items | 1 | 0/1 |
| Tasks | 15 | 0 of 15 done |
| REQ rows | 11 | 0 of 11 done |
| Acceptance rows | 11 | 0 of 11 done |

**Verification Date**: Not yet run
<!-- /ANCHOR:summary -->

---
