---
title: "Tasks: Phase 4: navigation-and-help"
description: "The fifteen tasks of the navigation and help child, one per row plus the doc, review and close tasks, each naming its files and the command that proves it."
trigger_phrases:
  - "navigation and help tasks"
  - "phase 4 navigation and help tasks"
  - "terminal detail and help tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: navigation-and-help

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

A task is done when its box is ticked and its Verify command has printed the expected output. Every box in this file is unticked, because nothing is built yet.

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/004-navigation-and-help
```

`ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes, and it fails today for every `tx_` prefix, because `rg -c 'fn tx_' .skilled/crates/bots-tui` finds nothing at `31e19203852` (exit 1).
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 [W1] Confirm every wait of Phase Context is open, re-run the Measured Behavior checks of `spec.md` on the merged code and write the line `Base: ` followed by the output of `git rev-parse HEAD` into `$F/implementation-summary.md` under `### Gates`. The waits are D2 of the phase, `$N/001-key-map-delta/design/key-map.md` reading approved on its last line, the 019.003 wait of PD-15, and `$N/003-composer-editing` merged. Record each unit's merge sha beside its `git merge-base --is-ancestor` result. The 019.003 wait is open when the whole-unit check passes, or when the approval-record check and escape A or escape B pass, and T000 writes which one passed under `### Gates` in `$F/implementation-summary.md`. T000 also reads the `Struck rows:` line of `$N/001-key-map-delta/design/key-map.md` and lists which of this child's rows it names as struck. For each struck row it closes that row's REQ and AC rows `Waived` against the approval Q row and skips that row's build task (PD-17). Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, `rg -c '\| Unmet \|' $N/003-composer-editing/acceptance-criteria.md` prints nothing, the whole-unit check `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing and `git merge-base --is-ancestor <019.003 merge sha> HEAD` exits 0, or the approval-record check `rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md` prints `1` with escape A `rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md` prints `1` or escape B `rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md` prints at least `1` and `rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md | rg -c 'bots-tui'` prints nothing, `rg -c 'fn tx_(03|09|14|20|24|26)_' $CR/tests` prints nothing with `(exit 1)` and `rg -n 'const WIDE' $CR/src/style/metrics.rs` prints `21:pub const WIDE: u16 = 120;` (REQ-007). If a check no longer shows the gap, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] TX-03 detail at any width: `d` in a list opens the selected row's detail over the body at any width, `d` or `Esc` closes it, and from 120 columns `d` does nothing because the detail is already drawn. The detail view is a new context `detail` (PD-6, D8). Its README key row lands in T007 and its guide row in T008 (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/view/panes.rs`, `$CR/tests/render_keys.rs`). Verify: `ct tx_03_` prints at least `1` (REQ-001).
- [x] T002 [W1] TX-09 described help: one help row per key, the key then a longer description, still grouped by context and scrolled with the same keys, with the text in a new `description` field on each key row (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/view/mod.rs`, `$CR/tests/render_keys.rs`). Verify: `ct tx_09_` prints at least `1` (REQ-002).
- [x] T003 [W1] TX-14 palette over actions: the command menu lists the rows of the context it was opened from, `main`, `inbox` or `list`, ranked by the existing two-tier match, and `Enter` runs the chosen action exactly as its key does. It never lists a prompt row, so approve and deny never appear, and a verb still waits on the confirm line (D10). Its README row lands in T007 and its guide rows in T008 and T009 (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/view/mod.rs`, `$CR/tests/render_keys.rs`). Verify: `ct tx_14_` prints at least `1` (REQ-003).
- [x] T004 [W1] TX-20 match highlight: the letters of each menu entry that match the filter draw bold, and ASCII and Mono keep the bold (`$CR/src/view/mod.rs`, `$CR/tests/render_keys.rs`). Verify: `ct tx_20_` prints at least `1` (REQ-004).
- [x] T005 [W1] TX-24 back after a drill: after a drill, `Esc` in `main` or `inbox` returns to the tab and row the drill left, and the tab bar shows the origin as a short crumb until then. With no drill pending `Esc` there still does nothing (PD-6, D8). Its README key row lands in T007 and its guide row in T008 (`$CR/src/keys.rs`, `$CR/src/state.rs`, `$CR/src/view/tabs.rs`, `$CR/tests/render_keys.rs`). Verify: `ct tx_24_` prints at least `1` (REQ-005).
- [x] T006 [W1] TX-26 mouse: `--mouse` turns on capture so the wheel scrolls lists, the transcript and panels one step and a click selects a tab or a row, and without the flag the guard never enables capture and native selection stays. The `ui` verb passes the flag through to `bots-ui` (PD-4, D9). Its README flag row lands in T007 and its guide row in T009 (`$CR/src/terminal.rs`, `$CR/src/event.rs`, `$CR/src/state.rs`, `$CR/src/lib.rs`, `$B`, `$CR/tests/pty_smoke.rs`). Verify: `ct tx_26_` prints at least `1` (REQ-006).
- [x] T007 [W2] [P] `$CR/README.md`: the key table gains the detail key of TX-03 and the back key of TX-24, and the flags table gains `--mouse` (TX-26). Verify: ``rg -c '^\| `--mouse' $CR/README.md`` prints `1` (REQ-006).
- [x] T008 [W2] [P] `$TS`: the key table and the screen notes gain the detail context of TX-03, the described help of TX-09, the palette of TX-14, the back key of TX-24 and the mouse flag of TX-26. Verify: `rg -c -e 'detail' -e 'mouse' $TS` prints at least `2` (REQ-006).
- [x] T009 [W2] [P] `$UG`: the key table and the steps gain the palette of TX-14 and the mouse flag of TX-26. Verify: `rg -c 'mouse' $UG` prints at least `1` (REQ-006).
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] Z1 (Vibe, 1 worker) Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-009).
- [ ] Z5 (Vibe, 1 worker, before Z2) If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0 (REQ-011).
- [x] Z2 (Fable 5.2 medium, one pass, no Opus stand-in) Read the diff from the `Base:` sha to `HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `$F/evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. A Fable usage limit stops the review and is reported (D5). Verify: `ls $F/evidence/review.md` exits 0 (REQ-010). Done: Z2 round 1 returned pass 0/0/6 at `7aa94f3d88c`, recorded in `$F/evidence/review.md`.
- [ ] Z3 (Vibe, one worker per file group) One commit per finding, each with a test that fails when the fix is reverted. Fable 5.2 medium re-reads each fix commit and adds its row, with no Opus stand-in (D5). Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-010). Fix round 1 committed one fix per finding, each red first, and the narrow re-review (round 2) passed 0/0/2. The close-up fixed both round-2 items; the coordinator's narrow check of the N-1 commit is still to run, so this stays open.
- [ ] Z4 (Orchestrator) Run the gates, mark the acceptance rows, write `$F/implementation-summary.md` and set this child's row in `$N/spec.md` to its final status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing (REQ-011).
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T000, then T001 to T006, one row per brief in the order TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26, code then its test | REQ-001 to REQ-008 |
| W2 | 3 | T007, T008 and T009 in parallel on disjoint files | REQ-006 |
| W3 | 1 | Z1, then Z5 | REQ-009, REQ-011 |
| W4 | 1 | Z2 | REQ-010 |
| W5 | 1 | Z3 | REQ-010 |
| W6 | 1 | Z4 | REQ-008, REQ-011 |

The executor is Vibe `deepseek-flash` at max, at most 4 workers at once, one change per brief and never two live workers on one file. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, then on `cli-devin`. A unit that fails all three is held. Tasks that share a file run one after another in one worker slot, and the doc files run in parallel slots after the code. Reviews run on Fable 5.2 medium with no Opus stand-in.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in `goal.md` decide done. In helper form they are:

- [ ] Every task in this file is ticked and its Verify command has printed the expected output.
- [ ] No `[B]` blocked task remains.
- [ ] Manual verification passed.
- [ ] `for t in tx_03_ tx_09_ tx_14_ tx_20_ tx_24_ tx_26_; do out=$(cargo test --locked --manifest-path $CR/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [ ] `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the six rows, the ten decisions, the eleven REQ rows and the eighteen files.
- **Plan**: `plan.md` holds the architecture, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the acceptance rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map for the ten children and the shared files table.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map and the shared records.
- **Research**: `$P/016-improvement-research/006-terminal-ux-research/research/research.md` holds the 28 rows, and its `review.md` ends `Final verdict: PASS`.
- **Key map**: `$N/001-key-map-delta/design/key-map.md` holds the delta the three key-changing rows of this child wait on.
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

- [ ] CHK-001 [P0] Every P0 item below is checked before Z4 runs the gates.
- [ ] CHK-002 [P1] Every deferred P1 item names its reason in `implementation-summary.md`.
- [ ] CHK-003 [P0] T000 wrote a sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [ ] CHK-004 [P0] The waits are open: `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, and `rg -c '\| Unmet \|' $N/003-composer-editing/acceptance-criteria.md` prints nothing. The 019.003 wait of PD-15 is open: T000 recorded the whole-unit check, or the approval record with escape A or escape B, under `### Gates`.
- [ ] CHK-005 [P0] The Measured Behavior check still shows the gap: `rg -c 'fn tx_(03|09|14|20|24|26)_' $CR/tests` prints nothing with `(exit 1)`, and `rg -n 'const WIDE' $CR/src/style/metrics.rs` prints `21:pub const WIDE: u16 = 120;`.
- [ ] CHK-006 [P1] The ten decisions are read before the first edit: `rg -c '^\| D[0-9]+ \|' $F/spec.md` prints `10`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-007 [P0] `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0.
- [ ] CHK-008 [P0] `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0.
- [ ] CHK-009 [P1] D6 holds, so no new dependency enters the manifest: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing.
- [ ] CHK-010 [P1] Only the crate test files the Files list names changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- $CR/tests` prints only `render_keys.rs` and `pty_smoke.rs`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-011 [P0] `ct tx_03_` prints at least `1`.
- [ ] CHK-012 [P0] `ct tx_09_` prints at least `1`.
- [ ] CHK-013 [P0] `ct tx_14_` prints at least `1`.
- [ ] CHK-014 [P0] `ct tx_20_` prints at least `1`.
- [ ] CHK-015 [P0] `ct tx_24_` prints at least `1`.
- [ ] CHK-016 [P0] `ct tx_26_` prints at least `1`.
- [ ] CHK-017 [P0] No acceptance row reads `Unmet`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] CHK-018 [P1] Every row has a named test: `for r in 03 09 14 20 24 26; do rg -q "fn tx_${r}_" $CR/tests || echo "no test for TX-$r"; done` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-019 [P0] Each finding of the Fable review has a row in `$F/evidence/review.md` pinned to a fix sha: `rg -c '^\| [0-9a-f]{7,} \|' $F/evidence/review.md` prints at least `1`.
- [ ] CHK-020 [P0] Each fix commit carries a test that fails when the fix is reverted, so Z3's check holds: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] CHK-021 [P1] Z5 updated `$SK/ARCHITECTURE.md` and `$SK/assets/architecture-map.html` in the same commit as any connection this child changes: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-022 [P0] The child-write bar holds: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [ ] CHK-023 [P0] No new write verb is added, so the S4 loop keeps its two verbs: `rg -c 'child-write-refused' $B` prints at least `1`. This is a regression guard that passes today and must still pass.
- [ ] CHK-024 [P1] No D row touches trust, signatures or loopback, so this child adds no signature or loopback check: `rg -c -e 'trust' -e 'signature' -e 'loopback' $F/spec.md` prints nothing.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-025 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] CHK-026 [P0] `$CR/README.md` names the mouse flag: ``rg -c '^\| `--mouse' $CR/README.md`` prints `1`.
- [ ] CHK-027 [P1] `spec.md`, `plan.md` and `tasks.md` name the same eleven REQ ids: `rg -c '^\| REQ-0[0-9][0-9] \|' $F/spec.md` prints `11`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-028 [P1] Only the files the Files list names changed, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other file.
- [ ] CHK-029 [P1] The crate tests sit in `$CR/tests/render_keys.rs` and `$CR/tests/pty_smoke.rs`, the two paths the Files list names.
- [ ] CHK-030 [P2] `scratch/` holds only working notes and no doc links into it.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 19 | 0/19 |
| P1 Items | 10 | 0/10 |
| P2 Items | 1 | 0/1 |

**Verification Date**: 2026-12-02
<!-- /ANCHOR:summary -->

---
