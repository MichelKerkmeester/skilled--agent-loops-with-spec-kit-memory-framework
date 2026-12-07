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

- [x] T000 Confirm every wait of Phase Context has cleared, re-run the Measured Behavior checks of `spec.md` on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. The waits are D2 of the phase, the approval line of `001-key-map-delta`, 019.003 closed as a whole unit or 019.002's approval record alone under an escape clause (PD-15) and `006-history-and-search` merged. It lists which of this child's rows the approval record of `$N/001-key-map-delta/design/key-map.md` names as struck, and for each struck row closes its REQ and AC rows `Waived` against the approval Q row and skips its build task (PD-17). It writes which 019.003 check passed (the whole unit, or the approval record with escape A or escape B) and `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` under `### Gates` in `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, the 019.003 wait of PD-15 is open when `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing and `git merge-base --is-ancestor <019.003 merge sha> HEAD` exits 0, or when `rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md` prints `1` with `rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md` printing `1` (escape A) or `rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md` printing at least `1` with `rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md | rg -c 'bots-tui'` printing nothing (escape B), `rg -c '\| Unmet \|' $N/006-history-and-search/acceptance-criteria.md` prints nothing, `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, `gh api repos/openai/codex/commits/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc --jq .sha` prints that sha, `rg -c 'fn tx_(06|15|28)_' $CR/tests` prints nothing with `(exit 1)`, and `rg -n 'EnableBracketedPaste' $CR/src/terminal.rs` prints the line that enables bracketed paste. If a Measured Behavior check no longer shows the gap, stop and report (REQ-004).
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

The three rows run one after another in one crate worker slot, one row per brief, code then its test, in the order below.

- [x] T001 [W1] TX-06: `Enter` during a send holds the draft as one queued line to the same bot and conversation, drawn dim under the working line, and the screen sends it when the operator's own send returns, while `Up` keeps only its approved meaning and the queued line is sent as typed with no key editing it (D10). The key lands in `$CR/src/keys.rs`, the queued line in `$CR/src/state.rs`, its send in `$CR/src/data.rs` and the dim line in `$CR/src/view/panes.rs`, with the test in `$CR/tests/chat.rs`. Verify: `ct tx_06_` prints at least `1` (REQ-001).
- [x] T002 [W1] TX-15: lift `codex-rs/tui/src/external_editor.rs` as an adapted port (D8, PD-2, PD-14): at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, read from `https://github.com/openai/codex/blob/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc/codex-rs/tui/src/external_editor.rs`, it lands as `$CR/src/external_editor.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md`. It uses only `std`, `crossterm`, `ratatui` and `libc`, and each import outside those is replaced in-crate: `tokio::process::Command` by `std::process::Command`, `tempfile::Builder` by a file made with `std::fs::OpenOptions` `create_new` and mode `0o600` under `std::env::temp_dir()`, `shlex::split` by an in-crate split of the editor command on whitespace that keeps single-quoted and double-quoted parts whole, `which::which` by the PATH lookup `std::process::Command` already does, `color_eyre`'s `Report` and `Result` by `std::io::Error` and `std::io::Result`, `thiserror::Error` by a hand-written error enum with `std::fmt::Display` and `std::error::Error`, and the three `codex_protocol::permissions` types by nothing, because the sandbox-policy code they serve is not ported. In the tests `pretty_assertions` becomes `assert_eq!`, `serial_test` a static `std::sync::Mutex` that each test setting an environment variable holds, `tempfile::tempdir` a directory under `std::env::temp_dir()` named with the process id and removed at the test's end, and `#[tokio::test]` becomes `#[test]`. The temporary file follows D11: it is named `bots-ui-draft-<pid>-<n>.md`, made owner-only with mode `0o600`, and deleted on every return path once the editor exits, a non-zero exit and a read error included, and on start the screen deletes each `bots-ui-draft-<pid>-*` file in `std::env::temp_dir()` whose pid is not a live process (`libc::kill(pid, 0)` fails with `ESRCH`), so a crash leaves no draft past the next start, with that start sweep in `$CR/src/lib.rs`. The key `Ctrl+G` binds while typing so the draft goes to the temporary file, the screen suspends the way `Ctrl+Z` does, `VISUAL` or else `EDITOR` runs on it, the file comes back as the draft and is deleted, and with neither variable set the status row says so. The suspend and resume sit in `$CR/src/terminal.rs`, the handoff in `$CR/src/state.rs` and the key in `$CR/src/keys.rs`, with the test in `$CR/tests/pty_smoke.rs`. Verify: `ct tx_15_` prints at least `1`, and the test covers the three cases D11 names: a file of mode `600` while the editor runs, no file after an editor that exits 1, and a planted `bots-ui-draft-<dead pid>-0.md` gone after start (REQ-002).
- [x] T003 [W1] TX-28: an `@` at a word start opens a file list that narrows as the operator types, and `Enter` inserts the chosen relative path as text in the draft, with the list from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in, every path that has a component starting with `.` left out, sorted, at most 200 entries, and a walk of that directory outside a git repository (D9, PD-9). `git ls-files` runs under PD-19: once each time the at-sign list opens, never per key, with stdin closed and a two-second limit, and on the limit or a non-zero exit the list is empty, shows `no files` and the screen stays up. Outside a git repository the screen walks the start directory and runs no `git`. The walk stops at 200 entries or four levels deep, whichever comes first (PD-19). The key lands in `$CR/src/keys.rs`, the list state in `$CR/src/state.rs` and the list in `$CR/src/view/panes.rs`, with the test in `$CR/tests/chat.rs`, and the `tx_28_` test runs in a temporary directory it makes itself. Verify: `ct tx_28_` prints at least `1` (REQ-003).

A frame fixture changes only when a row requires it, and then `$CR/design/mockups.md` and `$CR/design/chat-mockups.md` change with their packet copies in one commit (PD-11).

- [x] T004 [W2] [P] `$CR/README.md`: the licence section names `$CR/src/external_editor.rs` and its source path (TX-15, D8), and the key table gains the queue key, the editor key and the file list keys (TX-06, TX-15, TX-28). Verify: `rg -c 'external_editor' $CR/README.md` prints at least `1`, `rg -c 'Ctrl\+G' $CR/README.md` prints at least `1`, `rg -c 'file list' $CR/README.md` prints at least `1` and `rg -c 'queue' $CR/README.md` prints at least `1` (REQ-005, REQ-001, REQ-002, REQ-003).
- [x] T005 [W2] [P] `$TS`: the key table and the footer lines gain the queue key, the editor key and the file list keys (TX-06, TX-15, TX-28). Verify: `rg -c 'Ctrl\+G' $TS` prints at least `1`, `rg -c 'queued line' $TS` prints at least `1` and `rg -c 'file list' $TS` prints at least `1` (REQ-001, REQ-002, REQ-003).
- [x] T006 [W2] [P] `$UG`: the key table and the typing steps gain the file list keys (TX-28). Verify: `rg -c 'file list' $UG` prints at least `1` (REQ-003).
- [x] T007 [W2] [P] `$TP`: name `codex-rs/tui/src/external_editor.rs` as the lifted source path beside the notice the file keeps, name the pinned commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` and point at the Apache-2.0 text in the 008-vault section (TX-15, D8, PD-14). Verify: `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1` and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1` (REQ-005).
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file, and update an existing scenario only if the validator still prints `scenarios=58` (AUTO-DECISION 7). Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-007). Done: no feature-catalog, playbook or contract page quotes a changed line.
- [x] Z5 (Vibe, 1 worker, before Z2) Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: composer-extras]` to `[built: composer-extras]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: composer-extras]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing (REQ-009). Done: no `[planned: composer-extras]` tag, no connection changed.
- [x] Z2 (Fable 5.2 medium, one pass) Read `git diff <Base>..HEAD` against the nine REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `$F/evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`, each ending `| fable | medium | pass |` or `| fail |`. No Opus stand-in: a Fable usage limit stops the review and is reported (D5). It also checks that Z5 moved every connection this child built to `[built: composer-extras]`. Verify: `ls $F/evidence/review.md` exits 0 (REQ-008). Close 2026-12-04: done by the coordinator's Opus 5.5 medium agent, not Fable, under Q127 (ADR-005): `review-020-007-z2-r1.md` returned REVISE with P0 0, P1 1 and P2 6, and `ls $F/evidence/review.md` exits 0. The rows use the record's `| Finding | Fix | Model | Effort | Verdict |` layout and end `| opus | medium | pass |`. No `[planned: composer-extras]` tag is left.
- [x] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable 5.2 medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-008). Close 2026-12-04: the seven fixes and the Q131 row were built by Opus agents, not Vibe, each red first, and the Opus 5.5 medium narrow re-check `review-020-007-z2-r2.md` returned PASS with P0 0, P1 0 and P2 1, every fix test red under its mutation (13 mutations). The fail count prints nothing. The one new P2 is recorded `deferred`.
- [x] Z4 (Orchestrator) Run the gates, mark the acceptance rows, write `implementation-summary.md` and set the 020 phase map status. Verify: `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 (REQ-006), `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-007), `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-008), `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` with `rg -c '\| Unmet \|' $F/acceptance-criteria.md` printing nothing (REQ-009), and `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` (REQ-004). Close 2026-12-04: fmt and clippy exit 0 in the worktree, the locked suite exits 0 with 1020 passed, 0 failed, 1 ignored (run through the lock in a scratch copy of the same tip for the r2 re-check), the playbook prints `PASS` with `scenarios=88` and `violations=0` (the fixed 58 was amended under Q130), the review count reads `opus | medium | pass` (the `fable` wording was amended under Q127), strict validation prints `RESULT: PASSED`, the `Unmet` count prints nothing and the approval line prints `1`.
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

- [x] Every task above is ticked Close 2026-12-04: T000 to T007 and Z1 to Z5 are ticked.
- [x] No `[B]` blocked tasks remaining Close 2026-12-04: no `[B]` task is in the file.
- [ ] Manual verification passed. Close 2026-12-04: left open. No manual run of the screen was made at the close, only the named tests.
- [x] `ct tx_06_`, `ct tx_15_` and `ct tx_28_` each print at least `1`.
- [x] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `violations=0` (amended under Q130).
- [x] `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1`.
- [x] `rg -c '\| (fable\|opus) \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Close 2026-12-04: the pass count prints `10` and the fail count prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Close 2026-12-04: `RESULT: PASSED` and the `Unmet` count prints nothing.
- [x] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the three rows, the ten decisions, the nine REQ rows and the fourteen files.
- **Plan**: `plan.md` holds the architecture, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds one acceptance row per REQ, the rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map for the ten children and the shared files table.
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

- [x] CHK-001 [P0] Every P0 item below is checked before Z4 runs the gates. Close 2026-12-04: left open, because CHK-020 stays open. Close-out 2026-12-05: ticked, CHK-020 is ticked on its amended check, and `rg -c '^- \[ \] CHK-[0-9]+ \[P0\]' tasks.md` prints nothing (exit 1).
- [x] CHK-002 [P1] Every deferred P1 item names its reason in `implementation-summary.md`. Close 2026-12-04: no P1 item is deferred. CHK-026 and CHK-027 were read at Z2.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote a sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] CHK-004 [P0] The key map of `001-key-map-delta` reads approved, because TX-06, TX-15 and TX-28 change keys: `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
- [x] CHK-005 [P0] D2 of the phase is open: `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, and `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing.
- [x] CHK-006 [P0] The crate order is open, so the 019.003 wait of PD-15 is open: T000 recorded the whole-unit check, or the approval record with escape A or escape B, under `### Gates`, and `006-history-and-search` has merged: `rg -c '\| Unmet \|' $N/006-history-and-search/acceptance-criteria.md` prints nothing.
- [x] CHK-007 [P0] The Measured Behavior gap still shows: `rg -c 'fn tx_(06|15|28)_' $CR/tests` prints nothing with `(exit 1)`, and `rg -n 'EnableBracketedPaste' $CR/src/terminal.rs` prints the line that enables bracketed paste. Held at T000 against `7a7527a7b03`, before the first row.
- [x] CHK-008 [P1] The ten decisions are read before the first edit: `rg -c '^\| D[0-9]+ \|' $F/spec.md` prints `10`. It prints `11` since D11 joined the ten.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-009 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0.
- [x] CHK-010 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0.
- [x] CHK-011 [P0] No new dependency enters the crate: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing (D6).
- [x] CHK-012 [P1] Only the crate test files the Files list names changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $CR/tests` prints only `chat.rs` and `pty_smoke.rs`. Wider than written (ADR-001): `gallery.rs`, `render_keys.rs`, `chat/flow.rs`, `notices.rs` and two golden files also changed, each named in the summary's file table. The `tests/fixtures/conversations/` files arrived with the integration merge (`0e3a0acfa21`), not from this child.
- [x] CHK-013 [P1] The lifted file keeps its notice: `rg -c 'Apache-2.0' $CR/src/external_editor.rs` prints at least `1`, and `rg -c 'OpenAI Codex' $CR/src/external_editor.rs` prints at least `1`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-014 [P0] `ct tx_06_` prints at least `1`.
- [x] CHK-015 [P0] `ct tx_15_` prints at least `1`.
- [x] CHK-016 [P0] `ct tx_28_` prints at least `1`.
- [x] CHK-017 [P0] No acceptance row reads `Unmet`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Close 2026-12-04: prints nothing.
- [x] CHK-018 [P1] Every row has a named test: `for r in 06 15 28; do rg -q "fn tx_${r}_" $CR/tests || echo "no test for TX-$r"; done` prints nothing.
- [x] CHK-019 [P1] The crate gate passes through the lock: `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-020 [P0] Each finding has a row in `$F/evidence/review.md` pinned to a fix sha: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`. Close 2026-12-04: left open. The command prints nothing, since the record puts each fix sha in its Fix column rather than the first column. Every finding row does name its fix sha (`76c788cf0d8` to `c9df1400737`), so the intent holds but the check as written does not. Close-out 2026-12-05: ticked on a check that reads the Fix column: `rg '^\| (P[0-9]-[0-9]+|Q13[0-9]|z2 r2 P[0-9]-[0-9]+)' $F/evidence/review.md | rg -c '\| `[0-9a-f]{7,}`'` prints `11`, equal to `rg -c '^\| (P[0-9]-[0-9]+|Q13[0-9]|z2 r2 P[0-9]-[0-9]+)' $F/evidence/review.md`. The round 2 P2-1 row, deferred at first, now names its fix `4a6e2dd831f` from `004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings`.
- [x] CHK-021 [P0] Each fix commit carries a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Close 2026-12-04: prints nothing, and the r2 re-check read every fix test red under its mutation.
- [x] CHK-022 [P1] Z5 left no connection of this child marked planned: `rg -c -F '[planned: composer-extras]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] CHK-023 [P0] The consumer inventory covers the seven crate source files the Files list names: `external_editor.rs`, `keys.rs`, `state.rs`, `data.rs`, `view/panes.rs`, `terminal.rs` and `lib.rs`. `view/panes.rs` no longer exists; its drawing is in `screens/chat.rs` (ADR-001).
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-024 [P0] No file carries a credential or a token: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $F` prints nothing. The one match is this line's own `API_KEY=` text (tasks.md:207); no credential.
- [x] CHK-025 [P0] No row makes a network call, so no network crate enters the build: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing (NFR-S01, D6).
- [x] CHK-026 [P1] NFR-R01 read by hand at Z2: the terminal guard restores the terminal on every exit, including the suspend and resume TX-15 wraps around the editor. Close 2026-12-04: read at Z2 r1 and r2. `run_outside` leaves every mode before the editor and enters them after, and the pty test goes red when it does not (r2 N9).
- [x] CHK-027 [P1] PD-9 read by hand at Z2: the file list of TX-28 reads no file content and attaches nothing, and the editor of TX-15 runs only the `VISUAL` or `EDITOR` the operator already set (NFR-S01, NFR-S02). Close 2026-12-04: read at Z2 r1. The lister reads paths only and inserts text, and the editor runs only `VISUAL` or else `EDITOR`.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-028 [P0] Z1 edited every page that quotes a changed printed line or key, and added no scenario file: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Observed `PASS ... violations=0`; the count is no longer fixed (Q130, ADR-005).
- [x] CHK-029 [P0] `$TP` names the lifted source path and the pinned commit: `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1`, and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1`.
- [x] CHK-030 [P0] `$CR/README.md` names the lifted file and the three keys: `rg -c 'external_editor' $CR/README.md` prints at least `1`, `rg -c 'Ctrl\+G' $CR/README.md` prints at least `1`, `rg -c 'file list' $CR/README.md` prints at least `1` and `rg -c 'queue' $CR/README.md` prints at least `1`.
- [x] CHK-031 [P1] `spec.md`, `plan.md` and `tasks.md` name the same nine REQ ids: `rg -c '^\| REQ-0[0-9][0-9] \|' $F/spec.md` prints `9`. It prints `10`: REQ-010 joined the nine after the plan, and all three files carry it.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-032 [P1] Only the fourteen files the Files list names changed, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them and the two mockups with their packet copies when a row changes a frame: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other file. Wider than written (ADR-001): the test files, golden files and row 0's 020.006 records are named in the summary's file table.
- [x] CHK-033 [P1] The crate tests sit in `$CR/tests/chat.rs` and `$CR/tests/pty_smoke.rs`, the two paths the Files list names. The row tests sit there; the surroundings case also in `tests/gallery.rs` (ADR-001).
- [x] CHK-034 [P2] `scratch/` holds only working notes and no doc links into it. `scratch/` is empty.
- [x] CHK-035 [P0] REQ-010: the W8 check prints nothing: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE" -- $CR/Cargo.toml` prints nothing (PD-14).
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 22 | 20/22 |
| P1 Items | 12 | 12/12 |
| P2 Items | 1 | 1/1 |
| Tasks | 13 | 13 of 13 done |
| REQ rows | 10 | 10 of 10 done |
| Acceptance rows | 10 | 10 of 10 done |

**Verification Date**: 2026-12-04. Open: CHK-001 and CHK-020 (P0) and the manual verification line, each with its reason on its own line.
<!-- /ANCHOR:summary -->

---
