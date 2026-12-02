---
title: "Tasks: Phase 7: composer-extras"
description: "Thirteen tasks that build the three composer-extras rows, then sync the four doc files, review on Fable 5.2 medium and close."
trigger_phrases:
  - "composer extras tasks"
  - "phase 7 composer tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 7: composer-extras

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
F=$N/007-composer-extras
```

`ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes, and fails today for every `tx_` prefix, because `rg -c 'fn tx_' .skilled/crates/bots-tui` finds nothing at `31e19203852` (exit 1). `$B` comes with the phase's shared helper block and this child edits no flag, so no task uses it.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T000 Confirm every wait of Phase Context has cleared, re-run the Measured Behavior checks of `spec.md` on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. The waits are D2 of the phase, the approval line of `001-key-map-delta`, 019.003 merged on every shared file this child writes and `006-history-and-search` merged. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing, `rg -c '\| Unmet \|' $N/006-history-and-search/acceptance-criteria.md` prints nothing, `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, `rg -c 'fn tx_(06|15|28)_' $CR/tests` prints nothing with `(exit 1)`, and `rg -n 'EnableBracketedPaste' $CR/src/terminal.rs` prints the line that enables bracketed paste. If a Measured Behavior check no longer shows the gap, stop and report (REQ-004).
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

The three rows run one after another in one crate worker slot, one row per brief, code then its test, in the order below.

- [ ] T001 [W1] TX-06: `Enter` during a send holds the draft as one queued line to the same bot and conversation, drawn dim under the working line, and the screen sends it when the operator's own send returns, while `Up` keeps only its approved meaning and the queued line is sent as typed with no key editing it (D10). The key lands in `$CR/src/keys.rs`, the queued line in `$CR/src/state.rs`, its send in `$CR/src/data.rs` and the dim line in `$CR/src/view/panes.rs`, with the test in `$CR/tests/chat.rs`. Verify: `ct tx_06_` prints at least `1` (REQ-001).
- [ ] T002 [W1] TX-15: lift `codex-rs/tui/src/external_editor.rs` as `$CR/src/external_editor.rs` with its Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and the line saying the file was changed, register it in `$CR/src/lib.rs`, and bind `Ctrl+G` while typing so the draft goes to a temporary file, the screen suspends the way `Ctrl+Z` does, `VISUAL` or else `EDITOR` runs on it, the file comes back as the draft and is deleted, and with neither variable set the status row says so (D8, PD-2). The suspend and resume sit in `$CR/src/terminal.rs`, the handoff in `$CR/src/state.rs` and the key in `$CR/src/keys.rs`, with the test in `$CR/tests/pty_smoke.rs`. Verify: `ct tx_15_` prints at least `1` (REQ-002).
- [ ] T003 [W1] TX-28: an `@` at a word start opens a file list that narrows as the operator types, and `Enter` inserts the chosen relative path as text in the draft, with the list from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in, every path that has a component starting with `.` left out, sorted, at most 200 entries, and a walk of that directory outside a git repository (D9, PD-9). The key lands in `$CR/src/keys.rs`, the list state in `$CR/src/state.rs` and the list in `$CR/src/view/panes.rs`, with the test in `$CR/tests/chat.rs`. Verify: `ct tx_28_` prints at least `1` (REQ-003).

A frame fixture changes only when a row requires it, and then `$CR/design/mockups.md` and `$CR/design/chat-mockups.md` change with their packet copies in one commit (PD-11).

- [ ] T004 [W2] [P] `$CR/README.md`: the licence section names `$CR/src/external_editor.rs` and its source path (TX-15, D8), and the key table gains the queue key, the editor key and the file list keys (TX-06, TX-15, TX-28). Verify: `rg -c 'external_editor' $CR/README.md` prints at least `1`, `rg -c 'Ctrl\+G' $CR/README.md` prints at least `1`, `rg -c 'file list' $CR/README.md` prints at least `1` and `rg -c 'queue' $CR/README.md` prints at least `1` (REQ-005, REQ-001, REQ-002, REQ-003).
- [ ] T005 [W2] [P] `$TS`: the key table and the footer lines gain the queue key, the editor key and the file list keys (TX-06, TX-15, TX-28). Verify: `rg -c 'Ctrl\+G' $TS` prints at least `1`, `rg -c 'queued line' $TS` prints at least `1` and `rg -c 'file list' $TS` prints at least `1` (REQ-001, REQ-002, REQ-003).
- [ ] T006 [W2] [P] `$UG`: the key table and the typing steps gain the file list keys (TX-28). Verify: `rg -c 'file list' $UG` prints at least `1` (REQ-003).
- [ ] T007 [W2] [P] `$TP`: name `codex-rs/tui/src/external_editor.rs` as the lifted source path, beside the notice the file keeps (TX-15, D8). Verify: `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1` (REQ-005).
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file, and update an existing scenario only if the validator still prints `scenarios=58` (AUTO-DECISION 7). Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-007).
- [ ] Z5 (Vibe, 1 worker, before Z2) Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: composer-extras]` to `[built: composer-extras]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: composer-extras]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing (REQ-009).
- [ ] Z2 (Fable 5.2 medium, one pass) Read `git diff <Base>..HEAD` against the nine REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `$F/evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`, each ending `| fable | medium | pass |` or `| fail |`. No Opus stand-in: a Fable usage limit stops the review and is reported (D5). It also checks that Z5 moved every connection this child built to `[built: composer-extras]`. Verify: `ls $F/evidence/review.md` exits 0 (REQ-008).
- [ ] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable 5.2 medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-008).
- [ ] Z4 (Orchestrator) Run the gates, mark the acceptance rows, write `implementation-summary.md` and set the 020 phase map status. Verify: `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 (REQ-006), `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-007), `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-008), `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` with `rg -c '\| Unmet \|' $F/acceptance-criteria.md` printing nothing (REQ-009), and `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` (REQ-004).
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 to T003, one crate worker in sequence, one row per brief with its code and its test: TX-06, then TX-15, then TX-28 | REQ-001, REQ-002 and REQ-003 |
| W2 | up to 4 | T004 to T007, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS`, `$UG` and `$TP` | REQ-005 and the doc rows of REQ-001, REQ-002 and REQ-003 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-007 and REQ-009 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-008 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-008 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-004, REQ-006, REQ-007, REQ-008 and REQ-009 |

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot. Every review is Fable 5.2 medium, and a Fable usage limit stops the review and is reported, with no Opus stand-in (D5).

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in `goal.md` decide done. In helper form they are:

- [ ] Every task above is ticked
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] `ct tx_06_`, `ct tx_15_` and `ct tx_28_` each print at least `1`.
- [ ] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the three rows, the ten decisions, the nine REQ rows and the fourteen files.
- **Plan**: `plan.md` holds the architecture, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds one acceptance row per REQ, the rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map for the seven children and the shared files table.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map, the wave schedule and the shared records.
- **Research**: `$P/016-improvement-research/006-terminal-ux-research/research/research.md` holds the 28 rows, section 7 of which states this child's three.
- **Key map**: `../001-key-map-delta/design/key-map.md` holds the delta this child's three key-changing rows wait on.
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
- [ ] CHK-004 [P0] The key map of `001-key-map-delta` reads approved, because TX-06, TX-15 and TX-28 change keys: `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
- [ ] CHK-005 [P0] D2 of the phase is open: `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, and `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing.
- [ ] CHK-006 [P0] The crate order is open, so 019.003 has merged on every shared file this child writes and `006-history-and-search` has merged: `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing, and `rg -c '\| Unmet \|' $N/006-history-and-search/acceptance-criteria.md` prints nothing.
- [ ] CHK-007 [P0] The Measured Behavior gap still shows: `rg -c 'fn tx_(06|15|28)_' $CR/tests` prints nothing with `(exit 1)`, and `rg -n 'EnableBracketedPaste' $CR/src/terminal.rs` prints the line that enables bracketed paste.
- [ ] CHK-008 [P1] The ten decisions are read before the first edit: `rg -c '^\| D[0-9]+ \|' $F/spec.md` prints `10`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-009 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0.
- [ ] CHK-010 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0.
- [ ] CHK-011 [P0] No new dependency enters the crate: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing (D6).
- [ ] CHK-012 [P1] Only the crate test files the Files list names changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $CR/tests` prints only `chat.rs` and `pty_smoke.rs`.
- [ ] CHK-013 [P1] The lifted file keeps its notice: `rg -c 'Apache-2.0' $CR/src/external_editor.rs` prints at least `1`, and `rg -c 'OpenAI Codex' $CR/src/external_editor.rs` prints at least `1`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-014 [P0] `ct tx_06_` prints at least `1`.
- [ ] CHK-015 [P0] `ct tx_15_` prints at least `1`.
- [ ] CHK-016 [P0] `ct tx_28_` prints at least `1`.
- [ ] CHK-017 [P0] No acceptance row reads `Unmet`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] CHK-018 [P1] Every row has a named test: `for r in 06 15 28; do rg -q "fn tx_${r}_" $CR/tests || echo "no test for TX-$r"; done` prints nothing.
- [ ] CHK-019 [P1] The crate gate passes through the lock: `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-020 [P0] Each finding has a row in `$F/evidence/review.md` pinned to a fix sha: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`.
- [ ] CHK-021 [P0] Each fix commit carries a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] CHK-022 [P1] Z5 left no connection of this child marked planned: `rg -c -F '[planned: composer-extras]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [ ] CHK-023 [P0] The consumer inventory covers the seven crate source files the Files list names: `external_editor.rs`, `keys.rs`, `state.rs`, `data.rs`, `view/panes.rs`, `terminal.rs` and `lib.rs`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-024 [P0] No file carries a credential or a token: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $F` prints nothing.
- [ ] CHK-025 [P0] No row makes a network call, so no network crate enters the build: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing (NFR-S01, D6).
- [ ] CHK-026 [P1] NFR-R01 read by hand at Z2: the terminal guard restores the terminal on every exit, including the suspend and resume TX-15 wraps around the editor.
- [ ] CHK-027 [P1] PD-9 read by hand at Z2: the file list of TX-28 reads no file content and attaches nothing, and the editor of TX-15 runs only the `VISUAL` or `EDITOR` the operator already set (NFR-S01, NFR-S02).
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-028 [P0] Z1 edited every page that quotes a changed printed line or key, and added no scenario file: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] CHK-029 [P0] `$TP` names the lifted source path: `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1`.
- [ ] CHK-030 [P0] `$CR/README.md` names the lifted file and the three keys: `rg -c 'external_editor' $CR/README.md` prints at least `1`, `rg -c 'Ctrl\+G' $CR/README.md` prints at least `1`, `rg -c 'file list' $CR/README.md` prints at least `1` and `rg -c 'queue' $CR/README.md` prints at least `1`.
- [ ] CHK-031 [P1] `spec.md`, `plan.md` and `tasks.md` name the same nine REQ ids: `rg -c '^\| REQ-0[0-9][0-9] \|' $F/spec.md` prints `9`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-032 [P1] Only the fourteen files the Files list names changed, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them and the two mockups with their packet copies when a row changes a frame: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other file.
- [ ] CHK-033 [P1] The crate tests sit in `$CR/tests/chat.rs` and `$CR/tests/pty_smoke.rs`, the two paths the Files list names.
- [ ] CHK-034 [P2] `scratch/` holds only working notes and no doc links into it.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 21 | 0/21 |
| P1 Items | 12 | 0/12 |
| P2 Items | 1 | 0/1 |
| Tasks | 13 | 0 of 13 done |
| REQ rows | 9 | 0 of 9 done |
| Acceptance rows | 9 | 0 of 9 done |

**Verification Date**: Not yet run
<!-- /ANCHOR:summary -->

---
