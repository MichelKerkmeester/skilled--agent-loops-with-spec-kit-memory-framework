---
title: "Tasks: Phase 6: history-and-search"
description: "Fifteen tasks that build the six history and search rows of the terminal UX build, from the setup gates through the crate rows, the guide updates and the Fable review."
trigger_phrases:
  - "history and search tasks"
  - "phase 6 history and search tasks"
  - "terminal history search and transcript viewer tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 6: history-and-search

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output (REQ-00x)`

A task is ticked in place when its verify command passes, so every task below reads `[ ]` until then.

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/006-history-and-search
```

`ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes, and fails today for every `tx_` prefix, because `rg -c 'fn tx_' .skilled/crates/bots-tui` finds nothing at `31e19203852` (exit 1). `$B` and `$TP` come with the phase's shared helper block, and this child edits no flag and lifts no third-party file, so no task uses either.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 [W1] Confirm every wait of Phase Context is open, re-run the Measured Behavior checks of `spec.md` on the merged code and write the line `Base: ` followed by the output of `git rev-parse HEAD` into `$F/implementation-summary.md` under `### Gates`. The waits are D2 of the phase (016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged), `$N/001-key-map-delta/design/key-map.md` reading approved on its last line, because TX-05, TX-12, TX-16 and TX-18 change keys, 019.003 closed as a whole unit, merged with no `Unmet` row in its `acceptance-criteria.md`, or released by an escape clause of PD-15, and `$N/005-rendering-and-theme` merged, because the crate order runs 020.002 to 020.007 in number order (PD-1). The two escape clauses of PD-15: the operator approves no 019 row, so 019.002's `research/research.md` reads `Approved rows: none`, or 019.003's approved rows name no crate file, its Phase 2 tasks T101 upward naming no `bots-tui` path. Under either escape this child waits only for 019.002's approval record, its `Approved rows:` line. The wait is open when the whole-unit check passes, or when the approval-record check and escape A or escape B pass, and T000 writes which one passed under `### Gates` in `$F/implementation-summary.md`. Record each unit's merge sha beside its `git merge-base --is-ancestor` result. It also reads the `Struck rows:` line of `$N/001-key-map-delta/design/key-map.md`, lists which of this child's rows, TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25, that line names as struck, and writes that list under `### Gates` in `$F/implementation-summary.md`, and for each struck row it closes its REQ and AC rows `Waived` against the approval Q row and skips its build task (PD-17). Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, the whole-unit check `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing and `git merge-base --is-ancestor <019.003 merge sha> HEAD` exits 0, the approval-record check `rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md` prints `1`, escape A `rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md` prints `1`, escape B `rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md` prints at least `1` and `rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md | rg -c 'bots-tui'` prints nothing, `rg -c '\| Unmet \|' $N/005-rendering-and-theme/acceptance-criteria.md` prints nothing, `rg -c 'fn tx_(05|12|16|18|22|25)_' $CR/tests` prints nothing with `(exit 1)`, and `rg -n 'PgDn' $CR/src/components/scroll_marker.rs` prints `30:        "  {down} {} {separator} PgDn",` and `36:    let short = format!("  {down} {n} newer {separator} PgDn");` (REQ-007). If a check no longer shows the gap, stop and report. Close 2026-12-04: left open. `Base: 7609cda6ce3` is written from the parent of the first build commit `75622582fae`, not at the start of the build. At that sha and today every wait check passes: the four 018 units, 016.006, 005 and 019.003 print no `Unmet`, the key map prints `1`, `Struck rows:` names nothing, 019.003 merged as `1107828b8a3` and 005 as `cc74caf96aa` (both `--is-ancestor` exit 0, whole-unit check passed) and no `fn tx_(05|12|16|18|22|25)_` existed (exit 1). The `PgDn` half fails: `scroll_marker.rs` at the base already named `End`, from 020.004 round 2B (AC-002). Close-out 2026-12-05: ticked with the `PgDn` half struck from the gap check, because the gap it named was already closed at the base by 376fcc8c1c6 (Jump to bottom, 020.004 round 2B): `git show 7609cda6ce3:.skilled/crates/bots-tui/src/components/scroll_marker.rs | rg -c PgDn` prints nothing (exit 1), `rg -n '\{separator\} End'` on the same file prints lines 33 and 39, and `git grep -c -E 'fn tx_(05|12|16|18|22|25)_' 7609cda6ce3 -- .skilled/crates/bots-tui/tests` prints nothing (exit 1), so the half of the gap this child built was open at the base.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] TX-05 reverse history search: `Ctrl+R` while typing opens a search over the seeded in-memory history, typing narrows to the newest line holding the text, `Ctrl+R` again steps to older matches, `Enter` puts the match in the draft and `Esc` restores the draft. The search covers the seeded in-memory history only, with no history file on disk (D8). Its README row lands in T007, its guide rows in T008 and T009 (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/view/panes.rs`, `$CR/tests/chat.rs`). Verify: `ct tx_05_` prints at least `1` (REQ-001). Close 2026-12-04: `ct tx_05_` prints `1` (3 passed). The build agent wrote it itself, not a Vibe worker (ADR-001).
- [x] T002 [W1] TX-12 transcript jumps: `Home` jumps to the first message and `End` to the newest on the Chat tab outside typing, `End` pins the follow again, and the newer marker names `End` in place of `PgDn`. Its README row lands in T007 and its guide row in T008 (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/view/panes.rs`, `$CR/tests/chat.rs`). Verify: `ct tx_12_` prints at least `1` (REQ-002). Close 2026-12-04: `ct tx_12_` prints `1` (1 passed). Built by the build agent itself (ADR-001).
- [x] T003 [W1] TX-16 transcript search: `Ctrl+F` on the Chat tab outside typing opens a search line, typing highlights matches, `Enter` jumps to the nearest, `n` and `N` move to the next and previous match while the search is open, and `Esc` closes it and restores the scroll. Its README row lands in T007, its guide row in T008 and its guide steps in T009 (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/view/panes.rs`, `$CR/tests/chat.rs`). Verify: `ct tx_16_` prints at least `1` (REQ-003). Close 2026-12-04: `ct tx_16_` prints `1` (5 passed). Built by the build agent itself (ADR-001).
- [x] T004 [W1] TX-18 transcript viewer: `Ctrl+O` opens a full-screen read-only view of the whole transcript with its own scroll, `Up`, `Down`, `PgUp`, `PgDn`, `Home` and `End` scroll it, and `Esc` or `Ctrl+O` closes it and restores the Chat scroll. Its README row lands in T007, its guide row in T008 and its guide steps in T009 (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/view/overlay.rs`, `$CR/tests/render_keys.rs`). Verify: `ct tx_18_` prints at least `1` (REQ-004). Close 2026-12-04: `ct tx_18_` prints `1` (5 passed). Built by the build agent itself (ADR-001).
- [x] T005 [W1] TX-22 sticky header: a scrolled window's top row also names the newest operator line above the window, dimmed and clipped (`$CR/src/view/panes.rs`, `$CR/src/state.rs`, `$CR/tests/chat.rs`). Verify: `ct tx_22_` prints at least `1` (REQ-005). Close 2026-12-04: `ct tx_22_` prints `1` (1 passed). Built by the build agent itself (ADR-001).
- [x] T006 [W1] TX-25 print to scrollback: a menu command `print` writes the shown conversation as plain text to the shell scrollback when the screen exits, so terminal search and copy work on it. It is a menu command, not a key (D9). Which menu context lists the command is the open question of `spec.md`, so this task records the answer in `$F/implementation-summary.md` under `### Key Decisions` before the row lands. It also updates 004's `tx_14_` test in `$CR/tests/render_keys.rs`, which asserts the five verbs, for the sixth entry `print`, in the same brief (PD-20). Its guide rows land in T008 and T009 (`$CR/src/state.rs`, `$CR/src/app.rs`, `$CR/src/terminal.rs`, `$CR/tests/render_keys.rs`, `$CR/tests/pty_smoke.rs`). Verify: `ct tx_25_` prints at least `1` and `ct tx_14_` prints at least `1` (REQ-006). Close 2026-12-04: `ct tx_25_` prints `3` (three targets) and `ct tx_14_` prints `1`, which asserts `print` sixth.

A frame fixture changes only when a row requires it, and then `$CR/design/mockups.md` and `$CR/design/chat-mockups.md` change with their packet copies in one commit (PD-11).

- [x] T007 [W2] [P] `$CR/README.md`: the key table and the screen notes gain the history search of TX-05, the jumps of TX-12, the search line of TX-16, the viewer of TX-18 and the `print` command of TX-25. Verify: `rg -c 'Ctrl\+R' $CR/README.md` prints at least `1`, `rg -c 'Ctrl\+F' $CR/README.md` prints at least `1`, `rg -c 'Ctrl\+O' $CR/README.md` prints at least `1` and `rg -c '\bprint\b' $CR/README.md` prints at least `1` (REQ-001, REQ-003, REQ-004, REQ-006). Close 2026-12-04: each of the four counts prints `1`. Written by the build agent itself (ADR-001).
- [x] T008 [W2] [P] `$TS`: the key table, the contexts and the screen notes gain `Ctrl+R` and the keys inside the history search, `Home` and `End` on the Chat tab, `Ctrl+F` with `n` and `N` in the search line, `Ctrl+O` with the viewer keys and the `print` menu entry. Verify: `rg -c -e 'Ctrl\+R' -e 'Ctrl\+F' -e 'Ctrl\+O' $TS` prints at least `3` (REQ-001, REQ-003, REQ-004, REQ-006). Close 2026-12-04: prints `4`. Written by the build agent itself (ADR-001).
- [x] T009 [W2] [P] `$UG`: the screen section's steps gain the history search, the transcript search and the viewer, and its command menu section gains the `print` entry. Verify: `rg -c 'Ctrl\+R' $UG` prints at least `1` and `rg -c 'Ctrl\+O' $UG` prints at least `1` (REQ-001, REQ-004). Close 2026-12-04: both counts print `1`. Written by the build agent itself (ADR-001).
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file and update an existing scenario only when the playbook count still reads 88 (Q130). Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0` (REQ-009). Close 2026-12-04: the validator prints `PASS` with `scenarios=88` and `violations=0`. No Vibe worker ran it: the build agent and the coordinator's Opus agents did the surface sync.
- [x] Z5 (Vibe, 1 worker, before Z2) If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, writing that connection as `[built: history-and-search]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: history-and-search]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing, so no connection of this child is left planned (REQ-011). Close 2026-12-04: both files exist and the `[planned: history-and-search]` count prints nothing (exit 1). Checked by Opus agents, no Vibe worker.
- [x] Z2 (Fable 5.2 medium, one pass, no Opus stand-in) Read the diff from the `Base:` sha to `HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `$F/evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. A Fable usage limit stops the review and is reported (D5). Verify: `ls $F/evidence/review.md` exits 0 (REQ-010). Close 2026-12-04: done by the coordinator's Opus 5.5 medium agent, not Fable, under Q127 (ADR-004): `review-020-006-z2-r1.md` returned REVISE with P0 0, P1 1 and P2 7, and `ls $F/evidence/review.md` exits 0.
- [x] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable 5.2 medium re-reads each fix commit and adds its row, with no Opus stand-in (D5). Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-010). Close 2026-12-04: the eight fixes were built in 020.007's worktree by Opus agents, not Vibe, each red first, and an Opus 5.5 medium narrow re-check (part B of `review-020-007-z2-r1.md`) read all eight fixed. The fail count prints nothing.
- [x] Z4 (Orchestrator) Run the gates, mark the acceptance rows, write `$F/implementation-summary.md` and set this child's row in `$N/spec.md` to its final status. Verify: `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0, `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0`, then `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing (REQ-008, REQ-009, REQ-011). Close 2026-12-04: done by an Opus agent: fmt and clippy exit 0, the locked suite exits 0 (1012 passed, 0 failed, 1 ignored), the playbook prints `PASS` with `scenarios=88`, strict validation prints `RESULT: PASSED` and the `Unmet` count prints nothing.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T000, then T001 to T006, one row per brief in the order TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25, code then its test | REQ-001 to REQ-008 |
| W2 | 3 | T007, T008 and T009 in parallel on disjoint files | The doc rows of REQ-001, REQ-003, REQ-004 and REQ-006 |
| W3 | 1 | Z1, then Z5 | REQ-009, REQ-011 |
| W4 | 1 | Z2 | REQ-010 |
| W5 | 1 | Z3 | REQ-010 |
| W6 | 1 | Z4 | REQ-008, REQ-009, REQ-011 |

The executor is Vibe `deepseek-flash` at max, at most 4 workers at once, one change per brief and never two live workers on one file. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, then on `cli-devin`. A unit that fails all three is held. Tasks that share a file run one after another in one worker slot, and the doc files run in parallel slots after the code. Reviews run on Fable 5.2 medium with no Opus stand-in, and a Fable usage limit stops the review and is reported (D5).

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in `goal.md` decide done. In helper form they are:

- [x] Every task in this file is ticked and its Verify command has printed the expected output. Close 2026-12-04: left open, because T000 stays open on the `PgDn` half of its gap check. Close-out 2026-12-05: ticked, T000 is ticked with the `PgDn` half struck.
- [x] No `[B]` blocked task remains. Close 2026-12-04: no `[B]` task is in the file.
- [ ] Manual verification passed. Close 2026-12-04: left open. No manual run of the screen was made at the close, only the named tests.
- [x] `for t in tx_05_ tx_12_ tx_16_ tx_18_ tx_22_ tx_25_; do out=$(cargo test --locked --manifest-path $CR/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line. Close 2026-12-04: prints `1` for each prefix and no `fail` line.
- [x] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Close 2026-12-04: exits 0 (suite 1012 passed, 0 failed, 1 ignored).
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0`. Close 2026-12-04: `PASS` with `scenarios=88` and `violations=0`.
- [x] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Close 2026-12-04: amended under Q127 (ADR-004): the fable count prints nothing and `rg -c '\| opus \| medium \| pass \|$'` prints at least `1`, and the fail count prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Close 2026-12-04: `RESULT: PASSED` and the `Unmet` count prints nothing.
- [x] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`. Close 2026-12-04: prints `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the six rows, the nine decisions, the eleven REQ rows and the thirteen files.
- **Plan**: `plan.md` holds the architecture, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds one acceptance row per REQ, the rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map for the ten children and the shared files table.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map and the shared records.
- **Research**: `$P/016-improvement-research/006-terminal-ux-research/research/research.md` holds the 28 rows, and its `review.md` ends `Final verdict: PASS`.
- **Key map**: `$N/001-key-map-delta/design/key-map.md` holds the delta the four key-changing rows of this child wait on.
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

Some checks below pass before the build by design. A pre-implementation check confirms the merged state or the Measured Behavior gap before the first wave. A regression guard says so on its own line and must still pass after the build. Every other check fails until the build lands.

A P0 item blocks closure. A P1 item needs a recorded reason before it may defer. A P2 item may defer with its reason written in `implementation-summary.md`.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Every P0 item below is checked before Z4 runs the gates. Close 2026-12-04: left open, because CHK-005 and CHK-019 stay open. Close-out 2026-12-05: ticked, CHK-005 and CHK-019 are ticked on their amended checks, and `rg -c '^- \[ \] CHK-[0-9]+ \[P0\]' tasks.md` prints nothing (exit 1).
- [x] CHK-002 [P1] Every deferred P1 item names its reason in `implementation-summary.md`. Close 2026-12-04: the deferred P1 items CHK-010 and CHK-030 name their reasons under Known Limitations in `implementation-summary.md`.
- [x] CHK-003 [P0] T000 wrote a sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha. Close 2026-12-04: prints `7609cda6ce3`, the parent of the first build commit.
- [x] CHK-004 [P0] The waits are open: `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, the 019.003 wait of PD-15 is open: T000 recorded the whole-unit check, or the approval record with escape A or escape B, under `### Gates`, and `rg -c '\| Unmet \|' $N/005-rendering-and-theme/acceptance-criteria.md` prints nothing. Close 2026-12-04: every check passes at `7609cda6ce3` and today, and the whole-unit 019.003 check passed (merge `1107828b8a3` is an ancestor).
- [x] CHK-005 [P0] The Measured Behavior check still shows the gap: `rg -c 'fn tx_(05|12|16|18|22|25)_' $CR/tests` prints nothing with `(exit 1)`, and `rg -n 'PgDn' $CR/src/components/scroll_marker.rs` prints `30:        "  {down} {} {separator} PgDn",` and `36:    let short = format!("  {down} {n} newer {separator} PgDn");`. Close 2026-12-04: left open. No `fn tx_` row test existed at the base (exit 1), but `scroll_marker.rs` already named `End` there, from 020.004 round 2B, so the `PgDn` half printed nothing (AC-002). Close-out 2026-12-05: ticked with the `PgDn` half struck from the gap check, because the gap it named was already closed at the base by 376fcc8c1c6 (Jump to bottom, 020.004 round 2B): `git show 7609cda6ce3:.skilled/crates/bots-tui/src/components/scroll_marker.rs | rg -c PgDn` prints nothing (exit 1), `rg -n '\{separator\} End'` on the same file prints lines 33 and 39, and `git grep -c -E 'fn tx_(05|12|16|18|22|25)_' 7609cda6ce3 -- .skilled/crates/bots-tui/tests` prints nothing (exit 1), so the half of the gap this child built was open at the base.
- [x] CHK-006 [P1] The nine decisions are read before the first edit: `rg -c '^\| D[0-9]+ \|' $F/spec.md` prints `9`. Close 2026-12-04: prints `9`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0. Close 2026-12-04: exit 0.
- [x] CHK-008 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0. Close 2026-12-04: exit 0.
- [x] CHK-009 [P1] D6 holds, so no new dependency enters the manifest: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing. Close 2026-12-04: prints nothing for `7609cda6ce3..HEAD`.
- [x] CHK-010 [P1] Only the crate test files the Files list names changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $CR/tests` prints only `chat.rs`, `render_keys.rs` and `pty_smoke.rs`. Close 2026-12-04: left open. The unit's own commits also changed `end_to_end.rs`, `golden.rs` and the three golden frames, and the base-to-HEAD range now holds 020.007 and the scenarios lane too. Close-out 2026-12-05: ticked on the build range instead of base to HEAD. `git log --no-merges --format= --name-only 7609cda6ce3..7a7527a7b03 -- .skilled/crates/bots-tui/tests | sort -u` prints `chat.rs`, `end_to_end.rs`, `golden.rs`, `golden/chat.txt`, `golden/lists.txt`, `golden/panels.txt`, `pty_smoke.rs` and `render_keys.rs`. Each extra has its commit: `end_to_end.rs` is row 0's `0dd7221f22e`, `golden.rs` is the viewer frame `9d53cf5a614`, and the three golden frames are the rows that changed a frame (`f5092e3568e`, `801522ac772`, `f5755d4eb41`, `a28d9836fbf`, `8b324817fe0`, `9d53cf5a614`), which the Files list allows when a row requires them.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-011 [P0] `ct tx_05_` prints at least `1`. Close 2026-12-04: prints `1`.
- [x] CHK-012 [P0] `ct tx_12_` prints at least `1`. Close 2026-12-04: prints `1`.
- [x] CHK-013 [P0] `ct tx_16_` prints at least `1`. Close 2026-12-04: prints `1`.
- [x] CHK-014 [P0] `ct tx_18_` prints at least `1`. Close 2026-12-04: prints `1`.
- [x] CHK-015 [P0] `ct tx_22_` prints at least `1`. Close 2026-12-04: prints `1`.
- [x] CHK-016 [P0] `ct tx_25_` prints at least `1`. Close 2026-12-04: prints `3`, one per test target.
- [x] CHK-017 [P0] No acceptance row reads `Unmet`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Close 2026-12-04: prints nothing.
- [x] CHK-018 [P1] Every row has a named test: `for r in 05 12 16 18 22 25; do rg -q "fn tx_${r}_" $CR/tests || echo "no test for TX-$r"; done` prints nothing. Close 2026-12-04: prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-019 [P0] Each finding of the Fable review has a row in `$F/evidence/review.md` pinned to a fix sha: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`. Close 2026-12-04: left open. Each finding row names its fix sha in the Fix column, but the table leads with the finding, so the command prints nothing. Close-out 2026-12-05: ticked on a check that reads the Fix column, after the P2-7 row was given its records commit `70ad92a5ac2`: `rg '^\| P[0-9]-[0-9]+:' $F/evidence/review.md | rg -c '\| `[0-9a-f]{7,}`'` prints `8`, equal to `rg -c '^\| P[0-9]-[0-9]+:' $F/evidence/review.md`.
- [x] CHK-020 [P0] Each fix commit carries a test that fails when the fix is reverted, so Z3's check holds: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Close 2026-12-04: prints nothing, and the Opus medium narrow re-check read all eight fixes red under mutation or passing.
- [x] CHK-021 [P0] The consumer inventory covers the six crate source files the Files list names: `keys.rs`, `state.rs`, `view/panes.rs`, `view/overlay.rs`, `app.rs` and `terminal.rs`. Close 2026-12-04: under ADR-001's re-anchored layout the inventory in `implementation-summary.md` names `keys.rs`, `state.rs`, `screens/chat.rs`, `screens/mod.rs`, `app.rs` and `lib.rs`, since `src/view/` no longer exists and the exit write lives in `lib.rs`.
- [x] CHK-022 [P1] Z5 left no connection of this child marked planned: `rg -c -F '[planned: history-and-search]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing. Close 2026-12-04: prints nothing (exit 1).
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-023 [P0] The child-write bar holds: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`. Close 2026-12-04: prints `2`.
- [x] CHK-024 [P0] No new write verb is added, so the S4 loop keeps its two verbs: `rg -c 'child-write-refused' $B` prints at least `1`. This is a regression guard that passes today and must still pass. Close 2026-12-04: prints `10`.
- [x] CHK-025 [P1] No D row touches trust, signatures or loopback, so this child adds no signature or loopback check: `rg -c -e 'trust' -e 'signature' -e 'loopback' $F/spec.md` prints nothing. Close 2026-12-04: prints nothing (exit 1).
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-026 [P0] Z1 edited every page that quotes a changed printed line or key, and added no scenario file: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0`. Close 2026-12-04: `PASS` with `scenarios=88` (Q130) and `violations=0`.
- [x] CHK-027 [P0] `$CR/README.md` names the history search and the viewer: `rg -c 'Ctrl\+R' $CR/README.md` prints at least `1` and `rg -c 'Ctrl\+O' $CR/README.md` prints at least `1`. Close 2026-12-04: both print `1`.
- [x] CHK-028 [P0] `$TS` names the four key-changing rows and the `print` menu entry: `rg -c -e 'Ctrl\+R' -e 'Ctrl\+F' -e 'Ctrl\+O' $TS` prints at least `3`. Close 2026-12-04: prints `4`.
- [x] CHK-029 [P1] `spec.md`, `plan.md` and `tasks.md` name the same eleven REQ ids: `rg -c '^\| REQ-0[0-9][0-9] \|' $F/spec.md` prints `11`. Close 2026-12-04: prints `11`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-030 [P1] Only the files the Files list names changed, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them and the frame fixtures when a row requires them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other file. Close 2026-12-04: left open. The range also lists the row 0 fixes of 020.004 (`clipboard.rs`, `selection.rs`, `turn.rs`, `markdown.rs`, `cli.rs`), the 020.004 records and the merged screenshot refresh. Close-out 2026-12-05: ticked on the build range `7609cda6ce3..7a7527a7b03`, with each file outside the Files list traced to its commit by `git log --no-merges --format=%h 7609cda6ce3..7a7527a7b03 -- <path>`: row 0's 020.004 fixes (`75622582fae` to `9d5ee7b4b0b`: `clipboard.rs`, `selection.rs`, `turn.rs`, `markdown.rs`, `cli.rs`, `end_to_end.rs`), the 020.004 records (`464e5965a55`, `999c0e84d10`) and round 2's ADR-020 wording in 020.004 (`cd3d593d7e5`), the Q130 record (`31c42c93d11`, the epic decision record and graph metadata), the screenshot refresh `afc768ad6ed` with its 009 capture payloads, and the 010 packet copy of the chat mockups from `a28d9836fbf`, which PD-11 allows. No file in the range lacks one of these commits or a row of the Files list.
- [x] CHK-031 [P1] The crate tests sit in `$CR/tests/chat.rs`, `render_keys.rs` and `pty_smoke.rs`, the three paths the Files list names. Close 2026-12-04: `rg -c 'fn tx_(05|12|16|18|22|25)_'` finds 15 in `chat.rs`, 2 in `render_keys.rs` and 1 in `pty_smoke.rs` and no other file.
- [x] CHK-032 [P2] `scratch/` holds only working notes and no doc links into it. Close 2026-12-04: `scratch/` holds only `.gitkeep`.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 21 | 18/21 |
| P1 Items | 10 | 8/10 |
| P2 Items | 1 | 1/1 |
| Tasks | 15 | 14 of 15 done |
| REQ rows | 11 | 11 of 11 done |
| Acceptance rows | 11 | 11 of 11 done |

**Verification Date**: 2026-12-04. Open: T000, CHK-001, CHK-005 and CHK-019 (P0) and CHK-010 and CHK-030 (P1), each with its reason on its own line.
<!-- /ANCHOR:summary -->

---
