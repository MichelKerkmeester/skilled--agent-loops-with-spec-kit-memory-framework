---
title: "Tasks: Phase 9: visual-redesign"
description: "The tasks of the visual redesign: the design and its mockups, the parent amendments after 020.008 merges, the approval handoff and thirteen build rows."
trigger_phrases:
  - "visual redesign tasks"
  - "phase 20 visual redesign tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 9: visual-redesign

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

A finished task is ticked by replacing the space inside its box with an `x`.

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output (REQ-00N)`

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/009-visual-redesign
```

`ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes. No `vr_` test exists at `ce58a78e8d9`, so every `vr_` check fails until Phase 3.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Write `Base: ce58a78e8d9` under `### Gates` in `$F/implementation-summary.md` and confirm the before set has 87 emulated PNGs. Verify: `ls /Users/michelkerkmeester/worktrees/public/638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/emulated/*.png | wc -l` prints `87`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 (Orchestrator) Write the design sheet with DV-01 to DV-18, the palette, the glyphs, the frame grammar, the four areas, the 18 tagged frames and the VR rows. Verify: `rg -c '^\| DV-[0-9]{2} \|' $F/design/visual-spec.md` prints `18` once T002 lands.
- [x] T002 [W1] Vibe writes `$F/design/visual-spec.md` from the sheet. Verify: REQ-001 and REQ-002 print `4`, `12` and `7`, and `tail -n 1 $F/design/visual-spec.md` prints `| **Approved** | Pending |`.
- [x] T003 [W1] Vibe writes `$F/design/mockups/frames.md` and `$F/design/mockups/build.py` and runs it, so the 18 frames become `.ans`, `.txt` and `.png` and `compare.html` pairs each with its before shot. Verify: REQ-003 and REQ-004.
- [x] T004 [W1] Vibe writes `$F/spec.md` and `$F/plan.md`. Verify: REQ-005 prints `13`.
- [x] T005 [W1] Vibe writes `$F/tasks.md`, `$F/acceptance-criteria.md`, `$F/goal.md` and `$F/implementation-summary.md`. Verify: `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $F` prints `RESULT: PASSED`.
- [x] T006 (Orchestrator) Open every rendered PNG and compare it with the sheet. Verify: the result is a row under `### Gates` in `$F/implementation-summary.md`.
- [ ] T007 [W3] After 020.008 merges, merge the integration head the coordinator names, then amend the 020 parent: phase map row 9, nine children wherever stated, PD-1's order (019.003, then 020.009, then 020.002 to 020.007), the shared-files rows for the files VR-01 to VR-12 write, the objective in `goal.md` at `packet_budget=ok`, and 020.002's Waits for line. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive --strict` prints `RESULT: PASSED`.
- [ ] T008 [W3] Amend the 003 parent `spec.md`: row 20 names nine children, 020.009 waits for 019.003 closed (or a PD-15 escape clause) and its approval line Met, and 020.002 waits for 020.009 merged. The 003 goal counts stay 20, 20, 20 and 19. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P --strict` prints `RESULT: PASSED`.
- [ ] T009 [W3] Add Q075 to Q078 to `$P/decision-record.md` in the format of Q066 to Q069, with the verbatim appendix. Verify: `rg -c '^### Q07[5-8]' $P/decision-record.md` prints `4`.
- [ ] T100 (Phase 3 start) Write `Build base: <sha>` under `### Gates`. Verify: `sed -n 's/^Build base: //p' $F/implementation-summary.md` prints a sha.
- [ ] T101 [W4] VR-01: the palette roles and glyphs of S2 and S3, quiet states muted, `Theme::muted()`, `Theme::state_style()`, the focus mark `❯`, `━` and rounded corners with ASCII stand-ins (`$CR/src/theme.rs`, test `vr_01_quiet_states_draw_dim_in_the_default_colour` in `$CR/tests/panes.rs`, and the theme unit tests updated for `❯`). Verify: `ct vr_01_` prints at least `1` (REQ-008).
- [ ] T102 [W4] VR-02: the five chrome rows of S4 and `body_rows` as `rows - 5` (`$CR/src/view/mod.rs`, `$CR/src/state.rs`, `$CR/src/view/banner.rs`, test `vr_02_bands_give_the_body_every_row_the_chrome_leaves` in `$CR/tests/panes.rs`). Verify: `ct vr_02_` prints at least `1`, with the body `(0,2,80,19)` at 80x24, `(0,2,140,35)` at 140x40 and `(0,2,24,3)` at 24x8 (REQ-008).
- [ ] T103 [W4] VR-03: the top bar and tab underline of S6, with its narrow fitting order (`$CR/src/view/header.rs`, `$CR/src/view/tabs.rs`, `$CR/src/view/mod.rs`, test `vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` in `$CR/tests/panes.rs`). Verify: `ct vr_03_` prints at least `1` at 140, 100 and 24 columns and with Mono (REQ-008, REQ-010).
- [ ] T104 [W4] VR-04: the status row priority and the notice of S7 (`$CR/src/view/footer.rs`, `$CR/src/view/banner.rs`, test `vr_04_status_row_holds_the_notice_beside_the_working_count` in `$CR/tests/panes.rs`). Verify: `ct vr_04_` prints at least `1` (REQ-008).
- [ ] T105 [W4] VR-05: the footer key and verb styling of S7, labels unchanged (`$CR/src/view/footer.rs`, test `vr_05_footer_keeps_every_label_and_mutes_the_verbs` in `$CR/tests/render_keys.rs`). Verify: `ct vr_05_` prints at least `1` (REQ-008).
- [ ] T106 [W4] VR-06: the list panes of S9, margins, captions, group headings, row columns and selection by `❯` (`$CR/src/view/panes.rs`, test `vr_06_selected_row_reads_by_its_mark_not_reverse_video` in `$CR/tests/panes.rs`). Verify: `ct vr_06_` prints at least `1` (REQ-008).
- [ ] T107 [W4] VR-07: the detail card of S5 and S9, sized to its fields, with human labels (`$CR/src/view/panes.rs`, test `vr_07_detail_card_is_as_tall_as_its_fields` in `$CR/tests/panes.rs`). Verify: `ct vr_07_` prints at least `1` (REQ-008).
- [ ] T108 [W4] VR-08: the empty, loading, error, stale and filter bodies and the first-run card of S9 (`$CR/src/view/panes.rs`, test `vr_08_first_run_card_names_the_next_command` in `$CR/tests/panes.rs`). Verify: `ct vr_08_` prints at least `1` (REQ-008).
- [ ] T109 [W4] VR-09: the chat headers and the composer box of S9 (`$CR/src/view/panes.rs`, `$CR/src/state.rs`, test `vr_09_composer_box_turns_accent_while_typing` in `$CR/tests/chat.rs`). Verify: `ct vr_09_` prints at least `1` (REQ-008).
- [ ] T110 [W4] VR-10: the docked panels of S5 and S9, overlay, command menu and help (`$CR/src/view/overlay.rs`, `$CR/src/view/mod.rs`, `$CR/src/state.rs`, test `vr_10_panels_dock_to_the_bottom_and_fit_their_content` in `$CR/tests/panes.rs`). Verify: `ct vr_10_` prints at least `1` (REQ-008).
- [ ] T111 [W4] VR-11: the frame fixtures regenerated for the new frames, both packet copies in the same commit (PD-11) (`$CR/design/mockups.md`, `$CR/design/chat-mockups.md`, `$P/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `$P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`). Verify: the existing frame snapshot tests pass and the `diff` pair of REQ-011 prints nothing (REQ-011).
- [ ] T112 [W4] VR-12: the docs, the glyph table, the colour roles and the `NO_COLOR` line (`$CR/README.md`, `$TS`). Verify: `rg -c '❯' $CR/README.md` and `rg -c '━' $CR/README.md` each print at least `1` (REQ-010).
- [ ] T113 [W4] VR-13: the after set, 020.008's harness takes all 87 shots into `$F/captures/after/` and `compare.html` gains the after shot as a third column (`$F/captures/after/`, `$F/design/mockups/compare.html`). Verify: `ls $F/captures/after/emulated/*.png | wc -l` prints `87` (REQ-014).
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 (Orchestrator) Strict validation on `$F`, `check-goal.cjs` on `$F`, commit, then stop at HANDOFF DESIGN. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
- [ ] Z2 (Fable 5.2 medium, sent by the coordinator) Review the design against the sheet, the constraints and the before set, writing `$F/evidence/review.md` with rows ending `| fable | medium | pass |` or `| fail |`. Verify: REQ-007.
- [ ] T010 HANDOFF APPROVAL (coordinator) Ask the operator through AskUserQuestion with `compare.html`. On approval a Vibe worker sets the last line to `| **Approved** | Met |` and records the answer as the next free Q row. Verify: REQ-006.
- [ ] Z3 Fix commits for any review finding, each re-read by Fable. Verify: no `| fail |` row.
- [ ] Z4 (Orchestrator) Run the gates, mark each acceptance row Met with its evidence, fill `implementation-summary.md`. Verify: REQ-015.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T002 visual-spec, T003 mockups, T004 spec and plan, T005 tasks, acceptance criteria, goal and summary, all file-disjoint | REQ-001 to REQ-005 |
| W2 | 1 | Z2, the Fable 5.2 medium review of the design, sent by the coordinator | REQ-007 |
| W3 | 2 | T007 and T008 parent amendments, T009 the Q rows, after 020.008 merges | Phase 1b gates |
| W4 | 1 | T101 to T113 in VR order in one crate slot, because every row writes `src/view/panes.rs` or `src/state.rs` | REQ-008 to REQ-014 |

The executor is Vibe `deepseek-flash` at max, at most 4 at once, a failed worker re-runs once on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max` and then on `cli-devin`, and a unit that fails all three is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
- [ ] `tail -n 1 $F/design/visual-spec.md` prints `| **Approved** | Met |`.
- [ ] `rg -c 'class="pair"' $F/design/mockups/compare.html` prints `18`.
- [ ] `for n in 01 02 03 04 05 06 07 08 09 10; do rg -q "fn vr_${n}_" $CR/tests || echo "no test vr_$n"; done` prints nothing.
- [ ] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`.
- [ ] `ls $F/captures/after/emulated/*.png | wc -l` prints `87`.
- [ ] `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the four areas, the eight decisions, the 15 REQ rows and the files.
- **Plan**: `plan.md` holds the phases, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the 15 acceptance rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Design**: `design/visual-spec.md` holds the four areas, the palette, the glyphs, the frame grammar and the approval record that ends it.
- **Mockups**: `design/mockups/compare.html` puts each of the 18 targets beside its before shot, and the after shot joins as a third column at VR-13.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map, which T007 amends to nine children, and the shared files table.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map and the shared records.
- **Research**: `$P/016-improvement-research/006-terminal-ux-research/research/research.md` holds the 28 rows the redesign leaves as they are.
- **Before set**: `/Users/michelkerkmeester/worktrees/public/638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/emulated/` holds the 87 before shots, run at `211659f8ff2` and committed there as `40bcf40eb75`.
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

A P0 item blocks the close. A P1 item needs a recorded reason to stay open. A P2 item may defer with its reason written in `implementation-summary.md`.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] T000's base is written: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] CHK-002 [P0] The before set is present: `ls /Users/michelkerkmeester/worktrees/public/638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/emulated/*.png | wc -l` prints `87`.
- [x] CHK-003 [P0] The approval line reads `| **Approved** | Pending |` until the coordinator sets `Met` after T010: `tail -n 1 $F/design/visual-spec.md` prints `| **Approved** | Pending |` before T010 and `| **Approved** | Met |` after it (REQ-006).
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-004 [P0] No key change and no new dependency: `BB=$(sed -n 's/^Build base: //p' $F/implementation-summary.md); test -n "$BB" && git diff "$BB" -- $CR/src/keys.rs $CR/Cargo.toml` prints nothing (REQ-009).
- [ ] CHK-006 [P0] The crate gate passes: `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0, `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0 and the full `cargo test --locked` through `suite-lock.sh` exits 0 (REQ-012).
- [ ] CHK-007 [P0] The frame documents match their packet copies: `diff $CR/design/mockups.md $P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `diff $CR/design/chat-mockups.md $P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` print nothing (REQ-011).
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-005 [P0] Each build row has its passing test: `for n in 01 02 03 04 05 06 07 08 09 10; do ct vr_${n}_ >/dev/null || echo "no test vr_$n"; done` prints nothing (REQ-008).
- [ ] CHK-008 [P0] Mono and ASCII still draw every meaning: `ct mono_` and `ct ascii_` each print at least `1`, and `vr_03_` checks the active tab under Mono (REQ-010).
- [ ] CHK-009 [P0] The playbook still validates at 58 scenarios: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-013).
- [ ] CHK-010 [P0] The review rows read pass: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-007).
- [ ] CHK-012 [P1] The after set exists: `ls $F/captures/after/emulated/*.png | wc -l` prints `87` (REQ-014).
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this child fixes no finding of a review phase. Its own review findings close in Z3.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-011 [P0] No secret sits in `$F`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=[A-Za-z0-9]' $F` prints nothing.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-013 [P1] Strict validation passes and no acceptance row reads `Unmet`: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing (REQ-015).
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-014 [P2] `$F/scratch/` holds only `.gitkeep`, because this child writes no working note.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 11 | 4/11 |
| P1 Items | 2 | 0/2 |
| P2 Items | 1 | 1/1 |
| Tasks | 26 | 8 of 26 done |
| REQ rows | 15 | 0 of 15 done |
| Acceptance rows | 15 | 0 of 15 done |

**Verification Date**: 2026-12-02, Phase 1a design only
<!-- /ANCHOR:summary -->

---
