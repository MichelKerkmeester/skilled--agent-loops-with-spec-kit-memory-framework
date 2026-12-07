---
title: "Tasks: Phase 11: desktop-grade-look"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "desktop grade look tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 11: desktop-grade-look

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

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`$F` is `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look` and `$P` is its parent `020-terminal-ux-build`.

The build rows' Verify cells use `ct`, copied from `004-navigation-and-help/tasks.md`. Run from the repository root:

```bash
CR=.skilled/crates/bots-tui
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
```

`ct <prefix>` prints how many test binaries ran at least one passing test whose name holds the prefix, so two tests in one binary print `1`.
<!-- /ANCHOR:notation -->

---

## AI Execution Protocol

### Pre-Task Checklist

Before starting any task, verify:
1. [x] The stage's gate holds: the research run done for stage 2, the synthesis reviewed for stage 3, the approval line Met and 020.010 cut 2 merged for stage 4. Observed: AC-001 to AC-003 read Met and the build started after 020.010 cut 2 merged
2. [x] The task's files sit inside this folder, unless it is a stage 4 build row. Observed: AC-005's per-commit check prints nothing under `.skilled/` for stages 1 to 3
3. [x] `spec.md` scope unchanged since the last stage. Observed: the DL rows changed only through the design review and DL-17, both before the approval under Q116

### Execution Rules

| Rule | Description |
|------|-------------|
| TASK-SEQ | Run the stages in order: research, synthesis, design, build |
| TASK-SCOPE | Stages 1 to 3 write only this folder; a build row writes only the files the design names for it |
| TASK-VERIFY | Mark a task `[x]` only after its Verify command printed the expected output |

### Status Reporting Format

End each stage with one line: `HANDOFF <STAGE> <sha>`, then the files changed, the checks run with their output and anything held.

### Blocked Task Protocol

A task that cannot run is marked `[B]` with its reason on the same line. The stage stops and reports `HELD at step <n> (<reason>)` rather than working around the block.

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Scaffold this child at the level `recommend-level.sh` gives (`$F/`). Verify: `rg -n 'SPECKIT_LEVEL: 3' $F/spec.md` prints one line.
- [x] T002 Add phase map row 11, 011 in PD-1's crate order after 020.010 cut 2, and eleven children (`$P/spec.md`). Verify: `rg -c '^\| 11 \| `011-desktop-grade-look/`' $P/spec.md` prints `1`, and `rg -c '\bten (children|child folders)\b' $P/spec.md` prints nothing.
- [x] T003 Name 011 and eleven children in the epic's row 20 Focus (`specs/system-skilled-bots/003-openbot-parity-build/spec.md`). Verify: `rg -c '^\| 20 \| .*eleven children.*011' specs/system-skilled-bots/003-openbot-parity-build/spec.md` prints `1`.
- [x] T004 Write the research topic, the one-lineage matrix and a six-node frontier seed (`$F/research/`). Verify: `node -e 'console.log(require("./$F/research/frontier-seed.json").length)'` prints `6`.
- [x] T005 Run one `/deep:research:auto` run of 12 DeepSeek flash max iterations through `cli-pi`, one lineage `pi` (`$F/research/lineages/pi/`). Verify: `ls $F/research/lineages/pi/iterations/iteration-*.md | wc -l` prints `12`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T006 Write the ranked synthesis through Fable 5.2 medium, dispatched by the coordinator (`$F/research/research.md`). Verify: `rg -c '^\| DG-[0-9]{2} \|' $F/research/research.md` prints at least `1`. Observed: it prints `15`, the ranked rows DG-01 to DG-24 less the nine merged or dropped ids.
- [x] T007 Peer-review the synthesis through Opus medium and answer each finding (`$F/research/review.md`). Verify: `rg -c '\| (P0|P1) \|.*\| open \|' $F/research/review.md` prints nothing. Observed: it prints nothing, and the nine rows read `fixed`.
- [x] T008 Write the visual spec, the mockups and the DL build rows (`$F/design/visual-spec.md`, `$F/design/mockups/`, `$F/spec.md`). The build rows sit in `spec.md`, the one copy, as 009's VR rows do, so the check reads `spec.md`. Verify: `rg -c '^\| DL-[0-9]{2} \|' $F/spec.md` prints `14`, and `/usr/bin/python3 $F/design/mockups/build.py --check` prints `checked=12 stale=0`. Observed at `cf0c61c26f5`: `14` and `checked=12 stale=0`.
- [x] T014 Fix the 13 findings of the design review, round 1 (`$F/design/review.md`, `$F/design/`, `$F/spec.md`, `$F/decision-record.md`). Verify: `rg -c '\| fixed \|' $F/design/review.md` prints `13`, `rg -c '^\| DL-[0-9]{2} \|' $F/spec.md` prints `16`, and `build.py --check` prints `checked=18 stale=0`.
- [x] T009 Record the operator's approval as a Q row and set the approval line (`$F/design/visual-spec.md`). Verify: `tail -n 1 $F/design/visual-spec.md` prints `| **Approved** | Met |`.
- [x] T010 Build DL-01 to DL-17, DL-11, DL-13 and DL-14 included, in the order of `spec.md` section 3, each approved row in its own commit with its test, after 020.010 cut 2 has merged (`.skilled/crates/bots-tui/src/`). Verify: each row's Verify cell in `spec.md` section 3 prints what it names. Observed 2026-12-05: DL-11, DL-13 and DL-14 landed in `29ffee88676`, `767857a242a` and `1b719abb2b1`, DL-16 and DL-17 in `e7bb245ab8a` and `a3d7e83a95d`, the rest across `7df6b83805f..HEAD`, and the `ct dl_NN_` counts match `spec.md` section 3.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T011 Validate this child and the 020 parent strictly (`$F`, `$P`). Verify: each `validate.sh --strict` run prints `RESULT: PASSED`. Observed 2026-12-05 at the close: `$F --strict` and `$P --recursive --strict` each print `RESULT: PASSED`.
- [x] T012 Keep the epic goal counts (`specs/system-skilled-bots/003-openbot-parity-build/goal.md`). Verify: the counts command of its completion criteria prints `20`, `20`, `20` and `19`. Observed 2026-12-05: `20`, `20`, `20` and `19`.
- [x] T013 Run the crate gate after the last build row (`.skilled/crates/bots-tui/`). Verify: `cargo test --locked` through `suite-lock.sh`, `cargo fmt --check` and `cargo clippy -D warnings` each exit 0. Observed 2026-12-05 on the final code head: `cargo fmt --check` exit 0, `cargo clippy --locked --all-targets -- -D warnings` exit 0 and the suite through `suite-lock.sh` exit 0 with `1085` passed and `0` failed over 14 test binaries.
- [x] T015 Review the build's diff once on Opus 5.5 medium (Q127), with a narrow re-review per fix commit, and record each verdict row (`$F/evidence/review.md`). Verify: `rg -c '\| (fable|opus) \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Observed 2026-12-05: r1 returned REVISE 0/1/5, the fix round landed one commit per finding and the narrow z2 r2 re-check returned PASS 0/0/1. The pass count prints `10` and the fail count prints nothing.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [ ] Manual verification passed on the desktop window and the phone grids. Open: no window was checked by hand. The phone grids are drawn by the 46x36 and 92x12 captures and the sweep, and the real-window check is a step the operator runs (AC-011 Waived under ADR-007 and Q136)
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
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
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
- [x] CHK-003 [P1] Dependencies identified and available
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] The build passes `cargo fmt --check` and `cargo clippy -D warnings`
- [x] CHK-011 [P0] No warning in the crate build
- [x] CHK-012 [P1] A terminal without a protocol draws the plain form. Observed: `dl_01_surfaces_draw_nothing_at_16_colours_mono_or_ascii`, `dl_02_the_query_is_gated`, `dl_03_a_piped_stdout_gets_no_bracket` and `dl_11_other_schemes_mono_and_ascii_write_none` pass in the 1090-test suite
- [x] CHK-013 [P1] The build extends 020.010's style sheet and component library rather than adding a parallel one
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met. Observed: every row reads `Met` except AC-011, `Waived` under ADR-007 and Q136, and `rg -c '\| (Unmet|Pending) \|'` on `acceptance-criteria.md` prints nothing
- [ ] CHK-021 [P0] The desktop window and the phone grids checked by hand. Open: no agent may drive the operator's windows, so the check stays a step the operator runs (AC-011 Waived under ADR-007, confirmed under Q136)
- [x] CHK-022 [P1] `NO_COLOR` and `TERM=dumb` draw the mono form (PD-18). Observed: `ui_28_no_color_and_a_dumb_term_draw_mono`, `tx_17_no_color_beats_theme`, `tx_17_term_dumb_and_a_pipe_beat_the_theme_and_the_list` and `dl_12_no_color_beats_theme_for_surfaces` pass
- [x] CHK-023 [P1] A narrow terminal keeps every row readable. Observed: the surface sweep checks every recorded state at its golden sizes, 46x36 and down to 10x10 included, and the `a_narrow_` component tests pass
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A. This child fixes no finding. A review fix of the build, if any, follows the build review's own rows.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets
- [x] CHK-031 [P0] Repo and web content treated as data in the research topic
- [x] CHK-032 [P1] No worker reads the keychain, launchctl or brew
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized
- [x] CHK-041 [P1] Code comments carry the durable why and no spec, REQ or task ids. Observed: an `rg` over the added comment lines of `git diff 7df6b83805f..HEAD` in the crate's `src` and `tests` for DL, REQ, ADR, AC, CHK, DG, PD, Q and T ids and `specs/` prints nothing
- [x] CHK-042 [P2] Crate `README.md` updated when a row changes a documented look
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only
- [x] CHK-051 [P1] scratch/ cleaned before completion. Observed: `scratch/` holds only the capture harness copy and the perf records `implementation-summary.md` cites. It holds no temporary output
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 10 | 9/10 |
| P1 Items | 20 | 20/20 |
| P2 Items | 4 | 4/4 |

CHK-021 stays open: it is the real-window check the operator runs (ADR-007, Q136).

**Verification Date**: 2026-12-05
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-100 [P0] Architecture decisions documented in `decision-record.md`
- [x] CHK-101 [P1] All ADRs have status (Proposed/Accepted)
- [x] CHK-102 [P1] Alternatives documented with rejection rationale
- [x] CHK-103 [P2] The build's move from today's look to the approved look is named row by row in the design. Observed: `design/visual-spec.md` sections 7 to 10 name each row's current form and its target, and section 13 points to the 17 DL rows of `spec.md` section 3
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-110 [P1] Idle redraw unchanged after the build (NFR-P01). Observed: `after-skip` passes its wake-ups bar in `implementation-summary.md` Measurements
- [x] CHK-111 [P1] No busy redraw added by synchronized output or richer frames. Observed: the bracket writes only around a drawn frame, idle wake-ups pass and CPU per key is 0.45 ms after the fix round, within the 0.55 ms bar
- [x] CHK-112 [P2] 019's idle check re-run after the build
- [x] CHK-113 [P2] The result recorded in `implementation-summary.md`
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-120 [P0] Each build row reverts with its own commit. Observed: `git log --no-merges 7df6b83805f..57555cad691 -- .skilled/crates/bots-tui` lists 24 commits, one per crate row plus its test and docs commits, DL-14's captures landed alone in `1b719abb2b1` and each review fix has its own commit
- [x] CHK-121 [P1] The after captures taken with 020.008's harness
- [x] CHK-123 [P1] The playbook stays at 88 scenarios (Q130) or records a gap. Observed 2026-12-05: `validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` and `violations=0`
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-130 [P1] The build review passes with no open P0 or P1. Observed: the z2 r2 re-check returned PASS 0/0/1 and `evidence/review.md` holds no `open` or `fail` row
- [x] CHK-131 [P1] Any lifted pattern or glyph set names its licence in `THIRD_PARTY_NOTICES.md`. Observed: nothing was lifted (`design/visual-spec.md` section 13), and `git diff 7df6b83805f..HEAD` on the notices file prints nothing
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-140 [P1] All spec documents synchronized
- [x] CHK-141 [P1] `terminal-screen.md` updated when a row changes a documented screen
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| The operator | Design approval at stage 3 | [x] Approved (Q116) | 2026-12-04 |
<!-- /ANCHOR:sign-off -->
