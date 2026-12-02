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

- [x] T001 (Orchestrator) Write the design sheet with DV-01 to DV-19, the palette, the glyphs, the frame grammar, the four areas, the 24 tagged frames and the VR rows. Verify: `rg -c '^\| DV-[0-9]{2} \|' $F/design/visual-spec.md` prints `19` once T002 lands.
- [x] T002 [W1] Vibe writes `$F/design/visual-spec.md` from the sheet. Verify: REQ-001 and REQ-002 print `4`, `12` and `7`, and `tail -n 1 $F/design/visual-spec.md` prints `| **Approved** | Pending |`.
- [x] T003 [W1] Vibe writes `$F/design/mockups/frames.md` and `$F/design/mockups/build.py` and runs it, so the 24 frames become `.ans`, `.txt` and `.png` and `compare.html` pairs each with its before shot. Verify: REQ-003 and REQ-004.
- [x] T004 [W1] Vibe writes `$F/spec.md` and `$F/plan.md`. Verify: REQ-005 prints `13`.
- [x] T005 [W1] Vibe writes `$F/tasks.md`, `$F/acceptance-criteria.md`, `$F/goal.md` and `$F/implementation-summary.md`. Verify: `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $F` prints `RESULT: PASSED`.
- [x] T006 (Orchestrator) Open every rendered PNG and compare it with the sheet. Verify: the result is a row under `### Gates` in `$F/implementation-summary.md`.
- [ ] T007 [W3] After 020.008 merges, merge the integration head the coordinator names, then amend the 020 parent: phase map row 9, nine children wherever stated, PD-1's order (019.003, then 020.009, then 020.002 to 020.007), the shared-files rows for the files VR-01 to VR-12 write, the objective in `goal.md` at `packet_budget=ok`, and 020.002's Waits for line. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive --strict` prints `RESULT: PASSED`.
- [ ] T008 [W3] Amend the 003 parent `spec.md`: row 20 names nine children, 020.009 waits for 019.003 closed (or a PD-15 escape clause) and its approval line Met, and 020.002 waits for 020.009 merged. The 003 goal counts stay 20, 20, 20 and 19. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P --strict` prints `RESULT: PASSED`.
- [ ] T009 [W3] Add Q075 to Q078 to `$P/decision-record.md` in the format of Q066 to Q069, with the verbatim appendix. Verify: `rg -c '^### Q07[5-8]' $P/decision-record.md` prints `4`.
- [ ] T100 (Phase 3 start) Write `Build base: <sha>` under `### Gates`. Verify: `sed -n 's/^Build base: //p' $F/implementation-summary.md` prints a sha.
- [ ] T101 [W4] VR-01: Palette roles and glyphs of visual-spec.md sections 3 and 4 as values: quiet states at the default colour, `Theme::muted()`, `Theme::state_style()`, focus mark `❯`, `━` and rounded corners with ASCII stand-ins. Files: `src/theme.rs`. Test: `vr_01_theme_roles_hold_the_designed_values` in `src/theme.rs`, on the returned values and styles only. Breaks, updated in the same commit: `src/theme.rs` unit tests, `src/view/mod.rs` unit tests, `tests/panes/activity.rs`, `tests/panes/routines.rs`, `tests/panes/reorder.rs`, `tests/panes/budget.rs`, `tests/panes/support.rs`, `tests/chat.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` (the mark `›` becomes `❯`). Verify: `ct vr_01_` prints at least `1` (REQ-008).
- [ ] T102 [W4] VR-02: Five chrome rows of visual-spec.md section 5 and `body_rows` as `rows - 5`. Files: `src/view/mod.rs`, `src/state.rs`, `src/view/banner.rs`. Test: `vr_02_bands_give_the_body_every_row_the_chrome_leaves` in `tests/panes.rs`: body `(0,2,80,19)` at 80x24, `(0,2,140,35)` at 140x40 and `(0,2,24,3)` at 24x8. Breaks, updated in the same commit: One wave with VR-03 and VR-04: `src/view/mod.rs`, `src/view/overlay.rs` and `src/state.rs` unit tests, `tests/panes.rs`, `tests/panes/activity.rs`, `tests/panes/budget.rs`, `tests/panes/chat.rs`, `tests/panes/markers.rs`, `tests/panes/routines.rs`, `tests/panes/states.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `tests/chat.rs`, `tests/chat/flow.rs`, `tests/render_keys.rs`, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/answer_flow/support.rs`, `tests/end_to_end.rs`, `tests/cli_client.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`. One wave and one commit with T102 to T104. Verify: `ct vr_02_` prints at least `1`, with the body `(0,2,80,19)` at 80x24, `(0,2,140,35)` at 140x40 and `(0,2,24,3)` at 24x8 (REQ-008).
- [ ] T103 [W4] VR-03: Top bar and tab underline of visual-spec.md section 7, with its narrow fitting order. Files: `src/view/header.rs`, `src/view/tabs.rs`, `src/view/mod.rs`. Test: `vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` in `tests/panes.rs`, at 140, 100 and 24 columns and with Mono. Breaks, updated in the same commit: The wave list of VR-02, and `src/view/header.rs` and `src/view/tabs.rs` unit tests. One wave and one commit with T102 to T104. Verify: `ct vr_03_` prints at least `1` at 140, 100 and 24 columns and with Mono (REQ-008, REQ-010).
- [ ] T104 [W4] VR-04: Status row priority, the notice and the footer's left margin of visual-spec.md section 8. Files: `src/view/footer.rs`, `src/view/banner.rs`, `src/view/mod.rs`. Test: `vr_04_status_row_holds_the_notice_beside_the_working_count` in `tests/panes.rs`. Breaks, updated in the same commit: The wave list of VR-02, and `src/view/footer.rs` and `src/view/banner.rs` unit tests and `tests/pty_smoke.rs` (it waits for `pending approval`). One wave and one commit with T102 to T104. Verify: `ct vr_04_` prints at least `1` (REQ-008).
- [ ] T105 [W4] VR-05: Footer key and verb styling of visual-spec.md section 8, labels unchanged. Files: `src/view/footer.rs`. Test: `vr_05_footer_keeps_every_label_and_mutes_the_verbs` in `tests/render_keys.rs`: the typing line whole at 80x24, `type` never in the key style, line 2 muted whole only with `? help`. Breaks, updated in the same commit: None: the frame documents compare text and no text moves. Verify: `ct vr_05_` prints at least `1` (REQ-008).
- [ ] T106 [W4] VR-06: List panes of visual-spec.md section 10: margins, captions, group headings, row columns, an unselected routine name in plain text, quiet markers drawn through `Theme::state_style()`, selection by `❯`. Files: `src/view/panes.rs`. Test: `vr_06_selected_row_reads_by_its_mark_not_reverse_video` in `tests/panes.rs`, which also asserts the dim drawn style of a quiet marker and that only the selected routine name is bold. Breaks, updated in the same commit: `src/view/panes.rs` unit tests, `tests/panes.rs`, `tests/panes/activity.rs`, `tests/panes/budget.rs`, `tests/panes/filter.rs`, `tests/panes/inbox.rs`, `tests/panes/markers.rs`, `tests/panes/reorder.rs`, `tests/panes/routines.rs`, `tests/panes/sanitize.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `tests/render_keys.rs`, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/end_to_end.rs`, `tests/cli_client.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`. Verify: `ct vr_06_` prints at least `1` (REQ-008).
- [ ] T107 [W4] VR-07: Detail card of visual-spec.md sections 6 and 10, sized to its fields, with human labels. Files: `src/view/panes.rs`. Test: `vr_07_detail_card_is_as_tall_as_its_fields` in `tests/panes.rs`. Breaks, updated in the same commit: `src/view/panes.rs` unit tests, `tests/panes.rs`, `tests/panes/activity.rs`, `tests/panes/inbox.rs`, `tests/panes/routines.rs`, `tests/panes/sanitize.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`. Verify: `ct vr_07_` prints at least `1` (REQ-008).
- [ ] T108 [W4] VR-08: Empty, loading, error, stale and filter bodies and the first-run card of visual-spec.md section 10. Files: `src/view/panes.rs`. Test: `vr_08_first_run_card_names_the_next_command` in `tests/panes.rs`. Breaks, updated in the same commit: `src/view/panes.rs` unit tests, `tests/panes/filter.rs`, `tests/panes/first_run.rs`, `tests/panes/routines.rs`, `tests/panes/states.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`. Verify: `ct vr_08_` prints at least `1` (REQ-008).
- [ ] T109 [W4] VR-09: Chat headers and the composer box of visual-spec.md section 10. Files: `src/view/panes.rs`, `src/state.rs`. Test: `vr_09_composer_box_turns_accent_while_typing` in `tests/chat.rs`. Breaks, updated in the same commit: `src/view/panes.rs` and `src/state.rs` unit tests, `tests/panes.rs`, `tests/panes/chat.rs`, `tests/chat.rs`, `tests/chat/flow.rs`, `tests/chat/support.rs`, `tests/pty_smoke.rs`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`. Verify: `ct vr_09_` prints at least `1` (REQ-008).
- [ ] T110 [W4] VR-10: Docked panels of visual-spec.md sections 6, 9 and 10: overlay, command menu, help. Files: `src/view/overlay.rs`, `src/view/mod.rs`, `src/state.rs`. Test: `vr_10_panels_dock_to_the_bottom_and_fit_their_content` and `vr_10_ascii_draws_a_stand_in_for_every_new_glyph` in `tests/panes.rs`. Breaks, updated in the same commit: `src/view/overlay.rs`, `src/view/mod.rs` and `src/state.rs` unit tests, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/answer_flow/support.rs`, `tests/render_keys.rs`, `tests/end_to_end.rs`, `tests/pty_smoke.rs`, `tests/panes/support.rs`, `tests/chat.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`. Verify: `ct vr_10_` prints at least `1`, and `ct vr_10_ascii_` prints at least `1` (REQ-008, REQ-010).
- [ ] T111 [W4] VR-11: Final sweep: confirm every frame document and packet copy pair is identical and run the whole crate gate once more. No copy work, because each row updates its packet copies in its own commit (PD-11). Files: none, a check only. Test: The diff CI runs, `diff specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md .skilled/crates/bots-tui/design/mockups.md` and `diff specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md .skilled/crates/bots-tui/design/chat-mockups.md` from the repository root, prints nothing, and the full crate gate passes. Verify: the `diff` pair of REQ-011 prints nothing and the full crate gate passes (REQ-011, REQ-012).
- [ ] T112 [W4] VR-12: Docs: the glyph table, the colour roles, the `NO_COLOR` line, the five bands, the top bar and the status row. Files: `README.md`, `src/README.md`, `src/view/README.md`, `tests/README.md`, `tests/panes/README.md`, `tests/chat/README.md`, `tests/answer_flow/README.md`, `design/README.md`, and from the repository root `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`. Test: `rg -c '❯' README.md` and `rg -c '━' README.md` each print at least `1`, and `rg -n 'row above the status row|bracketed and reversed|h-4' src/view/README.md` prints nothing. Verify: `rg -c '❯' $CR/README.md` and `rg -c '━' $CR/README.md` each print at least `1` (REQ-010).
- [ ] T113 [W4] VR-13: The after set: 020.008's harness takes all 87 shots into `F/captures/after/` and `compare.html` gains the after shot as a third column. Files: `F/captures/after/`, `F/design/mockups/compare.html`. Test: `ls F/captures/after/emulated/*.png | wc -l` prints `87`. Verify: `ls $F/captures/after/emulated/*.png | wc -l` prints `87` (REQ-014).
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
| W4 | 1 | T101 to T113 in VR order in one crate slot, T102 to T104 as one wave with one commit, because the rows share the frame documents and the view files | REQ-008 to REQ-014 |

The executor is Vibe `deepseek-flash` at max, at most 4 at once, a failed worker re-runs once on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max` and then on `cli-devin`, and a unit that fails all three is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
- [ ] `tail -n 1 $F/design/visual-spec.md` prints `| **Approved** | Met |`.
- [ ] `rg -c 'class="pair"' $F/design/mockups/compare.html` prints `24`.
- [ ] `for n in 01 02 03 04 05 06 07 08 09 10; do rg -q "fn vr_${n}_" $CR/src $CR/tests || echo "no test vr_$n"; done` prints nothing.
- [ ] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`, and `rg -c '^\| build: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`.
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
- **Mockups**: `design/mockups/compare.html` puts each of the 24 targets beside its before shot, and the after shot joins as a third column at VR-13.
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

- [ ] CHK-004 [P0] No key change and no new dependency: `BB=$(sed -n 's/^Build base: //p' $F/implementation-summary.md); test -n "$BB" && git diff --quiet "$BB" -- $CR/src/keys.rs $CR/Cargo.toml && echo unchanged` prints `unchanged` (REQ-009).
- [ ] CHK-006 [P0] The crate gate passes: `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0, `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0 and the full `cargo test --locked` through `suite-lock.sh` exits 0 (REQ-012).
- [ ] CHK-007 [P0] The frame documents match their packet copies: `diff $CR/design/mockups.md $P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `diff $CR/design/chat-mockups.md $P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` print nothing (REQ-011).
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-005 [P0] Each build row has its passing test: `for n in 01 02 03 04 05 06 07 08 09 10; do ct vr_${n}_ >/dev/null || echo "no test vr_$n"; done` prints nothing (REQ-008).
- [ ] CHK-008 [P0] Mono and ASCII still draw every meaning: `ct vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` and `ct vr_10_ascii_draws_a_stand_in_for_every_new_glyph` each print `1` (REQ-010).
- [ ] CHK-009 [P0] The playbook still validates at 58 scenarios: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-013).
- [ ] CHK-010 [P0] The review rows read pass: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`, and `rg -c '^\| build: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-007).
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
