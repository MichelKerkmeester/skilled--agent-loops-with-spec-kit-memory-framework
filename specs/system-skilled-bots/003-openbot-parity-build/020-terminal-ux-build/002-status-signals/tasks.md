---
title: "Tasks: Phase 2: status-signals"
description: "Fourteen tasks that build the five status-signal rows, then sync the two doc files, review on Fable 5.2 medium and close."
trigger_phrases:
  - "status signals tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: status-signals

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output`

Every task is ticked except Z2 to Z4. T001 and T007 were held under ADR-001 and are built under Q113. Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/002-status-signals
```

`ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes, and fails today for every `tx_` prefix, because `rg -c 'fn tx_' $CR` finds nothing at `31e19203852` (exit 1). `$TS`, `$UG` and `$B` come with the phase's shared helper block. This child edits none of them, because it adds no key and no flag (D2).
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm every wait of Phase Context has cleared, re-run the Measured Behavior checks of `spec.md` on the merged code, write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`, and, once 019.001 has merged, write the exact TX-21 harness edit into `$F/scratch/tx21.md` (PD-10). The waits are D2 of the phase, 019.003 closed as a whole unit or released by an escape clause of PD-15, and 019.001 merged for the TX-07 idle check and the TX-21 task, with 019.003 closed for the TX-21 task (PD-16). Run the W2 checks of PD-15 for the 019.003 wait and write which one passed, the whole unit or the approval record with escape A or escape B, under `### Gates` in `$F/implementation-summary.md`. Run the W10 check and write `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` under `### Gates` in `$F/implementation-summary.md` (PD-14). Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, the whole-unit check `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing and `git merge-base --is-ancestor <019.003 merge sha> HEAD` exits 0, or the approval-record check `rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md` prints `1` with escape A `rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md` prints `1` or escape B `rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md` prints at least `1` and `rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md | rg -c 'bots-tui'` prints nothing, `gh api repos/openai/codex/commits/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc --jq .sha` prints `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, `rg -c 'fn tx_(01|07|08|21|23)_' $CR/tests` prints nothing with `(exit 1)`, `rg 'const TICK_INTERVAL' $CR/src/event.rs` prints `const TICK_INTERVAL: Duration = Duration::from_secs(1);` or the idle tick 019.003 left, and `ls $F/scratch/tx21.md` exits 0 before T005 starts. If a Measured Behavior check other than the tick check no longer shows the gap, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

The five rows run one after another in one crate worker slot, one row per brief, code then its test, in the order below. TX-21 runs last, because it waits for 019.001 merged and 019.003 closed (PD-10, PD-16).

- [x] T001 [W1] TX-01: lift `codex-rs/tui/src/notifications/osc.rs` as an adapted port (D8, PD-2, PD-14) at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, read from `https://github.com/openai/codex/blob/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc/codex-rs/tui/src/notifications/osc.rs`, landing as `$CR/src/notify_osc.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md`. Post the OSC 9 notification from `$CR/src/app.rs` when a read raises the open count, wrapped for tmux and falling back to BEL elsewhere. It uses only `std`, `crossterm`, `ratatui` and `libc`: `ratatui::crossterm::execute` becomes `crossterm::execute`. The second Codex file it needs, `codex-rs/tui/src/terminal_capabilities.rs`, is not ported: its `NotificationCapabilities` is rewritten in `notify_osc.rs` as a `TERM_PROGRAM` check, and if any line of that file is copied, `$TP` names that path too. Upstream tests that use `pretty_assertions` use `assert_eq!`. Test `$CR/tests/end_to_end.rs`. Verify: `ct tx_01_` prints at least `1` (REQ-001). Done under Q113 at `7d2058db821`: `ct tx_01_` prints `2` (lib 1 passed, end_to_end 4 passed). The W10 `gh api` check was not run: the one fetch the operator allowed (Q113) read the files at the pinned commit, and no other network call was made (ADR-001, ADR-011).
- [x] T002 [W1] TX-07: the spinner frames of D9 in `$CR/src/theme.rs`, the 250 ms tick in `$CR/src/event.rs` while any send or run is working and back to the idle tick 019.003 leaves when nothing works, and the cycling marker in the working line of `$CR/src/view/panes.rs` (PD-7, PD-21). Test `$CR/tests/panes.rs`. Verify: `ct tx_07_` prints at least `1` (REQ-002).
- [x] T008 [W1] TX-07 idle check (REQ-012, PD-21): run the W17 commands, `node $P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case ui-idle --runs 3 --out $F/scratch --name tx07-before` on the `Base:` head before T002 and the same with `--name tx07-after` after it, each followed by `--report` with the same `--out` and `--name`. Write both medians and the margin under `### Gates` in `$F/implementation-summary.md`. `measure.mjs` takes the suite lock around each run itself. Verify: each after median is at most its before median plus the margin.
- [x] T003 [W1] TX-08: the working-to-done or failed transition in `$CR/src/state.rs` and the five-second status line naming the bot and the outcome in `$CR/src/view/footer.rs`, drawn behind any failure line or exit hint. Test `$CR/tests/panes.rs`. Verify: `ct tx_08_` prints at least `1` (REQ-003).
- [x] T004 [W1] TX-23: draw as Mono when stdout is not a terminal, the same as `NO_COLOR`, so the frames carry no SGR colour or style sequence while alternate-screen and cursor sequences stay allowed (`$CR/src/lib.rs`). Test `$CR/tests/end_to_end.rs`. Verify: `ct tx_23_` prints at least `1` (REQ-004).
- [x] T005 [W1] TX-21: apply the edit `$F/scratch/tx21.md` holds to `cases.json` and `measure.mjs` in `$P/019-performance-audit/001-measure-and-audit/scratch/harness/`, so the harness records the `ui-idle` ready metric through `cases.json` and a `measure.mjs --report` step prints a later run's ready median beside 019.001's baseline ready median, not a fixed figure (D10, PD-10, PD-16). It runs only once 019.001 has merged and 019.003 has closed. It changes no crate file and adds no assertion to `$CR/tests/pty_smoke.rs`. Verify: `node $P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case ui-idle --runs 3 --out $F/scratch --name tx21-run` and `--report` with the same `--out` and `--name` write `$F/scratch/tx21-run.md`, whose `ui-idle` ready row shows the run's median beside the `ui-idle` ready median of `$P/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (REQ-010).
- [x] T006 [W2] [P] `$CR/README.md`: the licence section names `codex-rs/tui/src/notifications/osc.rs`, the glyph table lists the spinner frames of D9, and the line that says the screen reads `NO_COLOR` and `TERM` names the non-tty rule (TX-01, TX-07, TX-23) (the TX-01 sentence landed with the port under Q113). Verify: `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $CR/README.md` prints at least `1`, `rg -c '⠋' $CR/README.md` prints at least `1`, and `rg -c 'NO_COLOR' $CR/README.md` prints at least `1`, a regression guard that passes today and whose non-tty sentence Z2 reads by hand.
- [x] T007 [W2] [P] `$TP`: name `codex-rs/tui/src/notifications/osc.rs` as the lifted source path beside the notice the file keeps, name the pinned commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` and point at the Apache-2.0 text in the 008-vault section (D8, PD-14, REQ-007). Verify: `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $TP` prints at least `1`, and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1` (REQ-007). Done under Q113 at `7d2058db821`: each prints `1`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line and glyph in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file, and update an existing scenario only if the validator still prints `scenarios=58` (AUTO-DECISION 7). Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-006).
- [x] Z5 (Vibe, 1 worker, before Z2) Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: status-signals]` to `[built: status-signals]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: status-signals]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [x] Z2 (Fable 5.2 medium, one pass) Read `git diff <Base>..HEAD` against the ten REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `$F/evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`, each ending `| fable | medium | pass |` or `| fail |`. No Opus stand-in: a Fable usage limit stops the review and is reported (D5). It also checks that Z5 moved every connection this child built to `[built: status-signals]`. Verify: `ls $F/evidence/review.md` exits 0 (REQ-008).
- [ ] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable 5.2 medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Rounds 1 and 2 are fixed; the narrow re-review of the round 2 fixes N1 and N2 is still to come.
- [ ] Z4 (Orchestrator) Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 020 map status. Verify: `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 (REQ-005), `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-006), `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-008), and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` with `rg -c '\| Unmet \|' $F/acceptance-criteria.md` printing nothing (REQ-009). The gates pass after the TX-01 port and every acceptance row is Met; the row stays open until the narrow Fable re-review of the TX-01 commits.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001, T002, T008, T003, T004 and T005, one crate worker in sequence: TX-01, TX-07, the TX-07 idle check, TX-08, TX-23, then TX-21 once 019.001 has merged and 019.003 has closed | REQ-001 to REQ-004, REQ-010 and REQ-012 |
| W2 | 2 | T006 on `$CR/README.md` and T007 on `$TP`, disjoint files, after the code | REQ-007 |
| W3 | 1 | Z1, then Z5 if a connection changed | Playbook 58 and the architecture map |
| W4 | 1 | Z2, the Fable 5.2 medium review | `$F/evidence/review.md` exists |
| W5 | 1 | Z3, one fix commit per finding with its Fable re-review | No `fail` row |
| W6 | 1 | Z4, the gates and the close | `RESULT: PASSED` |

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot. Reviews are Fable 5.2 medium with no Opus stand-in (D5).

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in `goal.md` decide done. In helper form they are:

- [ ] Every task above is ticked
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] `ct tx_01_`, `ct tx_07_`, `ct tx_08_` and `ct tx_23_` each print at least `1`.
- [ ] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $TP` prints at least `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the five rows, the ten decisions, the ten REQ rows and the files.
- **Plan**: `plan.md` holds the architecture, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the acceptance rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map for the ten children and the shared files table.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map and the shared records.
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
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] T000 wrote a sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] CHK-002 [P0] D2 of the phase is open: `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, and `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing.
- [x] CHK-003 [P0] The 019.003 wait of PD-15 is open: T000 recorded the whole-unit check, or the approval record with escape A or escape B, under `### Gates`.
- [x] CHK-004 [P0] The Measured Behavior gap still shows: `rg -c 'fn tx_(01|07|08|21|23)_' $CR/tests` prints nothing with `(exit 1)`, and `rg 'const TICK_INTERVAL' $CR/src/event.rs` prints `const TICK_INTERVAL: Duration = Duration::from_secs(1);` or the idle tick 019.003 left.
- [x] CHK-005 [P1] The ten decisions are read before the first edit: `rg -c '^\| D[0-9]+ \|' $F/spec.md` prints `10`.
- [x] CHK-006 [P1] T000 wrote the TX-21 edit before T005 runs: `ls $F/scratch/tx21.md` exits 0.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0.
- [x] CHK-011 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0.
- [x] CHK-012 [P0] No new dependency entered the manifest: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml | grep '^[-+][^-+]' | grep -v '^[-+]license = '` prints nothing and `git diff "$BASE"..HEAD -- $CR/Cargo.lock` prints nothing; the freeze covers dependencies, and the `license` field names the ported file's licence (operator Q117).
- [x] CHK-013 [P1] The lifted file keeps its notice: `rg -c 'Apache-2.0' $CR/src/notify_osc.rs` prints at least `1`, and `rg -c 'OpenAI Codex' $CR/src/notify_osc.rs` prints at least `1`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] `ct tx_01_` prints at least `1`.
- [x] CHK-021 [P0] `ct tx_07_` prints at least `1`.
- [x] CHK-022 [P0] `ct tx_08_` prints at least `1`.
- [x] CHK-023 [P0] `ct tx_23_` prints at least `1`.
- [ ] CHK-024 [P0] No acceptance row reads `Unmet`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [x] CHK-025 [P1] TX-21's check passes: `node $P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case ui-idle --runs 3 --out $F/scratch --name tx21-run` and `--report` with the same `--out` and `--name` write `$F/scratch/tx21-run.md`, whose `ui-idle` ready row shows the run's median beside the `ui-idle` ready median of `$P/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (PD-10, PD-16).
- [x] CHK-026 [P1] The crate gate passes through the lock: `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this child fixes no finding of a review phase. Its own review findings close in Z3.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No file carries a credential or a token: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $F` prints nothing.
- [x] CHK-031 [P0] No row makes a network call, so no network crate enters the build: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml | grep '^[-+][^-+]' | grep -v '^[-+]license = '` prints nothing and `git diff "$BASE"..HEAD -- $CR/Cargo.lock` prints nothing; the freeze covers dependencies, and the `license` field names the ported file's licence (operator Q117) (NFR-S01, D6).
- [ ] CHK-032 [P1] NFR-R01 read by hand at Z2: the terminal guard restores the terminal on every exit, including the non-tty path of TX-23.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P0] `$CR/README.md` names the lifted file and lists the spinner frames: `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $CR/README.md` prints at least `1`, and `rg -c '⠋' $CR/README.md` prints at least `1`.
- [ ] CHK-041 [P0] `$TP` names the lifted source path and the pinned commit: `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $TP` prints at least `1`, and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1`.
- [x] CHK-042 [P0] Z1 edited every page that quotes a changed printed line or glyph, and added no scenario file: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] CHK-043 [P1] `spec.md`, `plan.md` and `tasks.md` name the same ten REQ ids: `rg -c '^\| REQ-0[0-9][0-9] \|' $F/spec.md` prints `10`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] Only the files the Files list names changed, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other file.
- [ ] CHK-051 [P1] `scratch/` holds only `tx21.md` and working notes, and no doc links into it.
- [x] CHK-052 [P2] The crate tests sit in `$CR/tests/end_to_end.rs` and `$CR/tests/panes.rs`, the two paths the Files list names.
- [x] CHK-053 [P0] REQ-011: the W8 check prints nothing: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml | grep '^[-+][^-+]' | grep -v '^[-+]license = '` prints nothing and `git diff "$BASE"..HEAD -- $CR/Cargo.lock` prints nothing; the freeze covers dependencies, and the `license` field names the ported file's licence (operator Q117).
- [x] CHK-054 [P1] REQ-012: T000's `### Gates` holds the idle medians and margin, each after median at most its before median plus the margin.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 18 | 14/18 |
| P1 Items | 10 | 6/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-04
<!-- /ANCHOR:summary -->

---
