---
title: "Tasks: Phase 5: rendering-and-theme"
description: "Twelve tasks that build the three rendering and theme rows of the terminal UX build, from the setup gates through the crate rows, the guide updates and the Fable review."
trigger_phrases:
  - "rendering and theme tasks"
  - "phase 5 rendering tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 5: rendering-and-theme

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
F=$N/005-rendering-and-theme
```

`ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes, and fails today for every `tx_` prefix, because `rg -c 'fn tx_' .skilled/crates/bots-tui` finds nothing at `31e19203852` (exit 1).
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T000 Confirm every unit in Dependencies has merged into `system-skilled-bots`, re-run the Measured Behavior checks of `spec.md` on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. It also confirms the key map of `001-key-map-delta` reads approved on its last line, because TX-17 and TX-19 change keys (REQ-004), and that the 019.003 wait of PD-15 is open: 019.003 closed as a whole unit, merged with no `Unmet` row in its `acceptance-criteria.md`, or the operator approves no 019 row (019.002's `research/research.md` reads `Approved rows: none`), or 019.003's approved rows name no crate file (its Phase 2 tasks, T101 upward, name no `bots-tui` path), and in either escape case this child waits only for 019.002's approval record, its `Approved rows:` line. It writes which one passed, the whole unit or the approval record with escape A or escape B, under `### Gates` in `$F/implementation-summary.md`. It also lists which of this child's rows the approval record of `001-key-map-delta/design/key-map.md` names as struck, and for each struck row closes its REQ and AC rows `Waived` against the approval Q row and skips its build task (PD-17). It also confirms `004-navigation-and-help` has merged, because the crate order runs 020.002 to 020.007 in number order (PD-1). Verify: `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, `rg -c '\| Unmet \|' $N/004-navigation-and-help/acceptance-criteria.md` prints nothing, `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha, `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. The 019.003 wait is open when the whole-unit check passes, or when the approval-record check and escape A or escape B pass: whole unit `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing and `git merge-base --is-ancestor <019.003 merge sha> HEAD` exits 0, approval record `rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md` prints `1`, escape A `rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md` prints `1`, escape B `rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md` prints at least `1` and `rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md | rg -c 'bots-tui'` prints nothing. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T001 [W1] TX-04: render a reply's markdown in the Chat transcript with the new in-crate line renderer for bold, italic, inline code, fenced code blocks, lists and headings, wrapped to the pane, with no new dependency, and register the module in `$CR/src/view/mod.rs` (PD-3, D8) (`$CR/src/view/markdown.rs`, `$CR/src/view/mod.rs`, `$CR/src/state.rs`, `$CR/src/view/panes.rs`, `$CR/tests/chat.rs`). Verify: `ct tx_04_` prints at least `1` (REQ-001).
- [ ] T002 [W1] TX-17: add `--theme <system|dark|light|mono>` with `system` as the default, the four palettes of PD-5, the `ui` verb pass-through and `Alt+T` in `main` opening a theme list that previews each theme as the cursor moves, with `Enter` keeping it and `Esc` restoring the theme the screen opened with, and the test `tx_17_no_color_beats_theme`, in which `NO_COLOR=1` with `--theme light` draws no cell with a colour (PD-4, PD-5, PD-18, D9) (`$CR/src/theme.rs`, `$CR/src/keys.rs`, `$CR/src/lib.rs`, `$CR/src/view/overlay.rs`, `$CR/src/view/mod.rs`, `$CR/src/state.rs`, `$B`, `$CR/tests/panes.rs`). Verify: `ct tx_17_` prints at least `1`, `ct tx_17_no_color_beats_theme` prints at least `1` (REQ-002) and `ct mono_` prints at least `1` (REQ-002).
- [ ] T003 [W1] TX-19: colour a fenced block tagged TypeScript or JavaScript, Python, Rust, shell, JSON or diff with the new in-crate tokenizer, draw an untagged or other block plain, keep Mono and ASCII without colour and toggle highlighting with `Alt+H` in `main` on the Chat tab, after TX-04 because it colours the blocks TX-04 draws (PD-3, D10) (`$CR/src/view/highlight.rs`, `$CR/src/view/mod.rs`, `$CR/src/view/panes.rs`, `$CR/src/theme.rs`, `$CR/src/state.rs`, `$CR/src/keys.rs`, `$CR/tests/chat.rs`). Verify: `ct tx_19_` prints at least `1` (REQ-003).

A frame fixture changes only when a row requires it, and then `$CR/design/mockups.md` and `$CR/design/chat-mockups.md` change with their packet copies in one commit (PD-11).

- [ ] T004 [W2] [P] `$CR/README.md`: the flags table gains `--theme` with its four values and its `system` default, and the key table gains `Alt+T`, the theme list keys and `Alt+H` (TX-17, TX-19). Verify: `rg -c -- '--theme' $CR/README.md` prints at least `1` and `rg -c 'Alt\+H' $CR/README.md` prints at least `1` (REQ-002, REQ-003).
- [ ] T005 [W2] [P] `$TS`: the key table and the screen notes gain the theme list, `Alt+T`, `Alt+H` and the `--theme` flag (TX-17, TX-19). Verify: `rg -c 'Alt\+T' $TS` prints at least `1` and `rg -c -- '--theme' $TS` prints at least `1` (REQ-002, REQ-003).
- [ ] T006 [W2] [P] `$UG`: the flags and the steps gain the theme flag and the highlight toggle (TX-17, TX-19). Verify: `rg -c -- '--theme' $UG` prints at least `1` and `rg -c 'Alt\+H' $UG` prints at least `1` (REQ-002, REQ-003).
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-007).
- [ ] Z5 (Vibe, 1 worker, before Z2) Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: rendering-and-theme]` to `[built: rendering-and-theme]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: rendering-and-theme]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [ ] Z2 (Fable 5.2 medium, one pass) Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `$F/evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: rendering-and-theme]`. Verify: `ls $F/evidence/review.md` exits 0 (REQ-008).
- [ ] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable 5.2 medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-008).
- [ ] Z4 (Orchestrator) Run the gates, mark the acceptance rows, write `implementation-summary.md` and set the 020 phase map status. Verify: `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0, `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`, then `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` (REQ-004, REQ-005, REQ-006, REQ-007, REQ-009).
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 to T003, one crate worker in sequence, one row per brief with its code and its test: TX-04, then TX-17, then TX-19, because TX-19 colours the fenced blocks TX-04 draws (D10) | REQ-001, REQ-002 and REQ-003 |
| W2 | up to 3 | T004 to T006, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS` and `$UG` | The doc rows of REQ-002 and REQ-003 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-007 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-008 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-008 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-004, REQ-005, REQ-006, REQ-007 and REQ-009 |

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot. Every review is Fable 5.2 medium, and a Fable usage limit stops the review and is reported, with no Opus stand-in (D5).

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in `goal.md` decide done. In helper form they are:

- [ ] Every task above is ticked
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] `ct tx_04_`, `ct tx_17_`, `ct tx_19_` and `ct mono_` each print at least `1`.
- [ ] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing.
- [ ] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
- [ ] `rg -c -- '--theme' $CR/README.md` prints at least `1` and `rg -c -- '--theme' $B` prints at least `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the three rows, the ten decisions, the nine REQ rows and the sixteen files.
- **Plan**: `plan.md` holds the architecture, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds one acceptance row per REQ, the rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map for the eight children and the shared files table.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map, the wave schedule and the shared records.
- **Research**: `$P/016-improvement-research/006-terminal-ux-research/research/research.md` holds the 28 rows, section 7 of which states this child's three.
- **Key map**: `../001-key-map-delta/design/key-map.md` holds the delta this child's two key-changing rows wait on.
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
- [ ] CHK-004 [P0] The key map of `001-key-map-delta` reads approved, because TX-17 and TX-19 change keys: `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
- [ ] CHK-005 [P0] The Measured Behavior check still shows the gap: `rg -c 'fn tx_(04|17|19)_' $CR/tests` prints nothing with `(exit 1)`, and `rg -n 'pub const SYSTEM' $CR/src/theme.rs` prints `21:pub const SYSTEM: Colors = Colors {`.
- [ ] CHK-006 [P1] The ten decisions are read before the first edit: `rg -c '^\| D[0-9]+ \|' $F/spec.md` prints `10`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0.
- [ ] CHK-008 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0.
- [ ] CHK-009 [P0] No new dependency enters the crate: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing (D6, D8).
- [ ] CHK-010 [P1] Only the crate test files the Files list names changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $CR/tests` prints only `chat.rs` and `panes.rs`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-011 [P0] `ct tx_04_` prints at least `1`.
- [ ] CHK-012 [P0] `ct tx_17_` prints at least `1`.
- [ ] CHK-013 [P0] `ct tx_19_` prints at least `1`.
- [ ] CHK-014 [P0] `ct mono_` prints at least `1`, so the mono coverage still passes unchanged (REQ-002).
- [ ] CHK-015 [P0] No acceptance row reads `Unmet`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] CHK-016 [P1] Every row has a named test: `for r in 04 17 19; do rg -q "fn tx_${r}_" $CR/tests || echo "no test for TX-$r"; done` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-017 [P0] Each finding has a row in `$F/evidence/review.md` pinned to a fix sha: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`.
- [ ] CHK-018 [P0] Each fix commit carries a test that fails when the fix is reverted: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] CHK-019 [P1] Z5 left no connection of this child marked planned: `rg -c -F '[planned: rendering-and-theme]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
- [ ] CHK-020 [P0] The consumer inventory covers the nine crate source files the Files list names: `view/markdown.rs`, `view/highlight.rs`, `view/mod.rs`, `view/panes.rs`, `view/overlay.rs`, `state.rs`, `theme.rs`, `keys.rs` and `lib.rs`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-021 [P0] The child-write bar holds: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [ ] CHK-022 [P0] No new write verb is added, so the S4 loop keeps its two verbs: `rg -c 'child-write-refused' .skilled/bin/bots.cjs` prints at least `1`. This is a regression guard that passes today and must still pass.
- [ ] CHK-023 [P1] No D row touches trust, signatures or loopback, so this child adds no signature or loopback check: `rg -c -e 'trust' -e 'signature' -e 'loopback' $F/spec.md` prints nothing.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-024 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] CHK-025 [P0] `$CR/README.md` names the theme flag and the highlight toggle: `rg -c -- '--theme' $CR/README.md` prints at least `1` and `rg -c 'Alt\+H' $CR/README.md` prints at least `1`.
- [ ] CHK-026 [P0] `$B` passes the theme flag through: `rg -c -- '--theme' $B` prints at least `1`.
- [ ] CHK-027 [P1] `spec.md`, `plan.md` and `tasks.md` name the same nine REQ ids: `rg -c '^\| REQ-0[0-9][0-9] \|' $F/spec.md` prints `9`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-028 [P1] Only the sixteen files the Files list names changed, plus the frame fixtures and the architecture map when a row requires them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other file.
- [ ] CHK-029 [P1] The crate tests sit in `$CR/tests/chat.rs` and `panes.rs`, the paths the Files list names.
- [ ] CHK-030 [P2] `scratch/` holds only working notes and no doc links into it.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 20 | 0/20 |
| P1 Items | 9 | 0/9 |
| P2 Items | 1 | 0/1 |
| Tasks | 12 | 0 of 12 done |
| REQ rows | 9 | 0 of 9 done |
| Acceptance rows | 9 | 0 of 9 done |

**Verification Date**: Not yet run
<!-- /ANCHOR:summary -->

---
