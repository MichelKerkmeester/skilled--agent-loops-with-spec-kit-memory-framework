---
title: "Tasks: Phase 7: terminal-visual-recommendations"
description: "Three setup tasks, twenty-seven implementation tasks and six verification tasks that redraw the terminal in direction B, from the three bands and the compact column to the mode 2031 input reader."
trigger_phrases:
  - "terminal visual recommendations tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 7: terminal-visual-recommendations

<!-- SPECKIT_LEVEL: 2 -->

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

`C` is `.skilled/skills/system-skilled-bots/runtime/bots-tui`. `PB` is `.skilled/skills/system-skilled-bots/manual-testing-playbook`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Start on child 006's fix-round head in the crate lane worktree. Verify: `git log --oneline` shows `8dd90a287d7`, the Q150 direction doc, under this child's first commit.
- [x] T002 Record the baseline suite. Verify: child 006's close at `a727f995f8c` recorded 1123 passed, 0 failed, 1 ignored.
- [x] T003 Confirm each item against the code and record its red test (`evidence/red-runs.md`). Verify: the file names 22 red outputs under `evidence/red/`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Draw direction B: three bands and every pane in a titled rule, with the six Q149 polish changes (`C/src/components/rule.rs`, `C/src/components/pane_frame.rs`, `C/src/layout/`). Verify: commits `75b3b13a07b` and `b16676a1ced`, and the pane tests pass.
- [x] T005 Retire the status row and the needs-you banner (`C/src/components/status_line.rs`, `C/src/components/banner.rs`). Verify: commit `462051ae830`, and `the_bar_end_holds_no_count_and_no_notice` passes.
- [x] T006 Fold the quiet Activity groups when the list outgrows the pane (`C/src/state/rows.rs`, `C/src/screens/activity.rs`, `C/src/components/group_heading.rs`). Verify: the five `tests/panes/fold.rs` tests pass.
- [x] T007 Count the dock threshold in text rows (`C/src/layout/pane.rs`). Verify: `the_dock_counts_the_text_rows_inside_the_rules` passes.
- [x] T008 Draw the compact column from 107 columns and route its clicks (`C/src/state/mod.rs`, `C/src/components/sidebar.rs`, `C/src/layout/frame.rs`, `C/src/update/mod.rs`). Verify: `from_107_columns_the_compact_column_draws` and `a_click_on_a_compact_tile_shows_its_bot` pass.
- [x] T009 List every defined bot, a never-run bot last with its idle mark (`C/src/update/reads.rs`, `C/src/state/attention.rs`). Verify: `every_defined_bot_is_listed_and_a_new_one_stands_last` passes.
- [x] T010 Draw a failed or stopped row's reason and a fresh done run's weight (`C/src/components/activity_row.rs`, `C/src/components/routine_row.rs`, `C/src/model.rs`, `C/src/style/sheet.rs`). Verify: `a_failed_or_stopped_row_says_why_on_its_second_line`, `a_row_with_no_reason_keeps_one_line`, `a_done_run_not_yet_seen_draws_heavier` and `a_failed_last_run_names_its_reason` pass.
- [x] T011 Add `--no-motion` and `BOTS_NO_MOTION=1` (`C/src/lib.rs`, `C/src/style/look.rs`, `C/src/app.rs`). Verify: `no_motion_comes_from_the_flag_or_the_switch`, `a_still_look_draws_the_working_glyph` and `a_still_screen_never_ticks_faster_for_a_send` pass.
- [x] T012 Draw quotes, task items, tables and rules in a reply (`C/src/text/markdown.rs`, `C/src/components/markdown.rs`). Verify: `markdown_quotes_tables_and_rules_draw_as_structure` and `markdown_task_items_draw_a_mark_for_their_state` pass.
- [x] T013 Pass a bot a list cannot show in the `Alt+J` and `Alt+K` walk (`C/src/update/lists.rs`, `C/src/state/attention.rs`). Verify: `alt_j_on_a_list_passes_a_bot_with_no_row` passes.
- [x] T014 Rewrite the goldens, design frames and gallery, and update the docs. Verify: `BOTS_GOLDEN_WRITE=1 cargo test --locked --test golden` passes, and the gallery test passes at 151 states.
- [x] T015 Author BOT-120 to BOT-126 and index them (`PB/`). Verify: the package validator prints `scenarios=105` and `violations=0`.
- [x] T022 Name compact tiles by their shortest unique leading part (`C/src/components/sidebar.rs`). Verify: `a_compact_tile_reads_the_shortest_unique_leading_part` failed first (`evidence/red/compact-tile-prefix.txt`) and passes.
- [x] T023 Mark a reply taller than the transcript (`C/src/layout/chat.rs`, `C/src/components/scroll_marker.rs`). Verify: `a_reply_taller_than_the_pane_says_more_is_below` failed first (`evidence/red/more-below-marker.txt`) and passes.
- [x] T024 Read child 005's fields and offer `stop` (`C/src/model.rs`, `C/src/components/{activity_row,header}.rs`, `C/src/state/{messages,palette}.rs`). Verify: the field, progress, waiting-elsewhere and menu tests failed first (`evidence/red/progress-and-elsewhere-fields.txt`, `waiting-elsewhere-count.txt`, `stop-in-menu.txt`) and pass.
- [x] T025 Follow the terminal's background live (`C/src/{app,event,terminal,lib}.rs`, `C/src/screens/mod.rs`). Verify: `a_live_probe_answer_turns_into_a_background_and_keeps_input_whole` failed first (`evidence/red/theme-follow.txt`) and passed. Superseded by T027 under Q163.
- [x] T027 Read mode-2031 reports through the crate's own input parser and remove the OSC 11 re-probe (`C/src/input/{mod,parse}.rs`, `C/src/{event,terminal,lib,app}.rs`, `C/src/{state,update,screens}/mod.rs`). Verify: the parser tests, `tests/panes/ground.rs`, `scheme_reports_are_off_on_every_way_out_and_back_on_after` and `scheme_reports_retheme_the_frame_and_lose_no_key` failed first (`evidence/red/scheme-report-*.txt`, `scheme-reports-guard.txt`) and pass.
- [x] T028 Sum the waiting-elsewhere counts without overflow (`C/src/components/header.rs`). Verify: `waiting_counts_past_the_largest_stop_there` failed first (`evidence/red/waiting-count-overflow.txt`) and passes.
- [x] T029 Rerun BOT-129 on both executors after its Q163 rewrite (`evidence/scenario-runs.md`). Verify: a stub row and an external row for BOT-129 under the Q163 heading, both PASS.
- [x] T030 Capture the Q163 frames (`evidence/screens/q163/`). Verify: `index.md` names the three PNGs and their fills.
- [x] T031 Replace the Q163 reader with the Q164 interposer (`C/src/input/{mod,filter}.rs`, `C/src/{event,terminal,lib,external_editor}.rs`), and remove `C/src/input/parse.rs` and its notice row. Verify: `interposer_puts_a_pseudo_terminal_on_stdin` and `keys_go_through_crossterms_own_reader` (then spelled with a doubled s) failed first against the Q163 build (`evidence/red/interposer-pty.txt`, `interposer-architecture.txt`), the restore cases failed with the real terminal's restore taken out (`interposer-restore.txt`), and all pass with the filter, copy-thread, split, paste, editor, resize and Ctrl+Z cases. The BOT-129 stub run then found a report split for 100 ms and a report to a screen that does not follow both wedged crossterm; `interposer_holds_a_report_split_for_a_tenth_of_a_second` and `a_report_to_a_screen_that_does_not_follow_loses_no_key` failed first (`evidence/red/interposer-slow-split-and-unasked.txt`) and pass. The copy thread drains the master and the restore flushes the slave before closing it; `bytes_written_to_stdin_do_not_hold_the_restore` passes.
- [x] T032 Accept upper-case hex in a late start-up OSC 11 answer (`C/src/event.rs`, r1 F1). Verify: `dl_02_a_late_reply_in_upper_case_hex_is_not_typed` failed first (`evidence/red/osc11-upper-case-late-answer.txt`) and passes.
- [x] T033 Rerun BOT-129 and BOT-130 on both executors after Q164 (`evidence/scenario-runs.md`). Verify: a stub and an external row for each under the Q164 heading, PASS or SKIP with a named blocker, BOT-130's runtime-field signals run.
- [x] T034 Fix review r2 F1 to F5 (`C/src/input/{mod,filter}.rs`, `C/src/terminal.rs`, `C/tests/{interposer,architecture}.rs`). Verify: `an_esc_then_a_sequence_reaches_crossterm_as_two_events`, `a_late_pause_answer_is_still_followed_by_a_resume`, `a_panic_while_the_terminal_is_lent_leaves_the_interposer_in` and `a_pause_keeps_a_held_report_prefix` (rewritten under T036 as `a_pause_drops_a_held_report_prefix`) failed first (`evidence/red/r2-*.txt`) and pass; the drain and flush cases each fail with only their own guard removed (`evidence/red/r2-teardown-each-alone.txt`); the large-paste case passes.
- [x] T036 Fix review r3 N1: a pause drops a held report prefix of three bytes or more (`C/src/input/{filter,mod}.rs`). Verify: `a_pause_drops_a_held_report_prefix` and `a_pause_lets_only_a_lone_escape_go` failed first (`evidence/red/r3-pause-drops-prefix.txt`) and pass; the suite printed 1169 passed, 0 failed, 1 ignored (`evidence/close-final-suite.txt`).
- [x] T035 Rerun BOT-129 on both executors on the r2 build (`evidence/scenario-runs.md`). Verify: a stub and an external row under the review r2 heading, PASS or SKIP with a named blocker.
- [x] T026 Author BOT-127 to BOT-130, capture `evidence/screens/step-4/`. Verify: the validator prints `scenarios=109` and `violations=0`; commits `b524a2edafb` and `551a56adb71`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T016 Run the whole crate suite through `suite-lock.sh`. Verify: 1122 passed, 0 failed, 1 ignored at `6045d0e01d4`, 1134 passed, 0 failed, 1 ignored with the step 4 code of `b524a2edafb`, 1173 passed, 0 failed, 1 ignored with the Q163 code of `f7e222f807d`, 1160 passed, 0 failed, 1 ignored with the Q164 code (`evidence/q164-final-suite.txt`, against 1173 at `0fbc151861a`), and 1169 passed, 0 failed, 1 ignored with the review r2 fixes (`evidence/r2-final-suite.txt`, against 1160 at `e3ac1552ef9`), against the baseline 1123; `git diff a727f995f8c 6045d0e01d4` adds 27 tests and removes 28 with the retired frame, banner and status row.
- [x] T017 Run `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`. Verify: both exit 0 with no warning printed.
- [x] T018 Capture real frames per step (`evidence/screens/step-1/`, `step-2/`, `step-3/`, `step-4/`). Verify: each folder holds an `index.md` and the PNGs it names.
- [x] T019 Run every new or changed scenario twice through `pi-worker.sh` (`evidence/scenario-runs.md`). Verify: the file holds a stub row and an external row per scenario.
- [x] T020 Fix what the runs found, each with a test. Verify: `dock-text-rows.txt` and `walk-skips-rowless-bot.txt` under `evidence/red/` failed first and their tests pass now.
- [x] T021 Pass `validate.sh --strict` on this child. Verify: it prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: a stub and an external run for each of BOT-120 to BOT-130, recorded in `evidence/scenario-runs.md`
- [x] The package validator prints `scenarios=105` and `violations=0`, and the crate suite prints 1122 passed.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the measured red runs, the scope and the REQ rows.
- **Plan**: `plan.md` holds the three steps and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the rows that decide closure.
- **Goal**: `goal.md` holds the durable directive and the completion criteria.
- **Evidence**: `evidence/red-runs.md`, `evidence/scenario-runs.md` and `evidence/screens/`.
- **Decision record**: `../decision-record.md` holds the operator answers this child runs against, Q147 to Q155 among them.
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

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md. Evidence: `spec.md` section 4 holds REQ-001 to REQ-008.
- [x] CHK-002 [P0] Technical approach defined in plan.md. Evidence: `plan.md` sections 1 to 3 name the three steps and the data flow.
- [x] CHK-003 [P1] Dependencies identified and available. Evidence: `checkout.bots` is read as an optional field, `reason` and `detail` default, and `cargo test` builds with no new crate.
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Code passes lint/format checks. Evidence: `cargo fmt --check` printed `FMT_OK` and `cargo clippy --locked --all-targets -- -D warnings` finished with no warning.
- [x] CHK-011 [P0] No console errors or warnings. Evidence: the clippy run's last line is `Finished`, with no `warning:` line before it.
- [x] CHK-012 [P1] Error handling implemented. Evidence: an empty or blank reason keeps one line, and a table wider than the reply keeps its rows, as `a_row_with_no_reason_keeps_one_line` and `a_table_too_wide_or_without_a_separator_stays_as_typed` show.
- [x] CHK-013 [P1] Code follows project patterns. Evidence: the new glyphs and the role live in `style/sheet.rs`, and the gallery test reaches every glyph and role.
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met. Evidence: every row of `acceptance-criteria.md` reads Met, AC-009 on reviews r1, r2 and r3.
- [x] CHK-021 [P0] Manual testing complete. Evidence: `evidence/scenario-runs.md` holds a latest stub and external row for each of BOT-120 to BOT-130, PASS or SKIP with a named blocker; BOT-129 last passed on the review r2 build.
- [x] CHK-022 [P1] Edge cases tested. Evidence: 106 and 107 columns, a list that fits, a blank reason, a too-wide table and a bot with no list row each have a test.
- [x] CHK-023 [P1] Error scenarios validated. Evidence: a payload with no `checkout`, `reason` or `detail` parses and draws as before, which every existing fixture exercises.
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class. Evidence: the dock at 90x30 is `class-of-bug` (a row threshold read with the rules), and the walk stall is `algorithmic`.
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed. Evidence: `rg -n 'DOCK_FROM_ROWS' src` names the one threshold read, in `layout/pane.rs`.
- [x] CHK-FIX-003 [P0] Consumer inventory completed. Evidence: `rg -n 'step_bot|show_bot_step' src` names the one walk and its two keys.
- [x] CHK-FIX-004 [P0] Adversarial table tests. Evidence: N/A, no security, path, parser or redaction fix.
- [x] CHK-FIX-005 [P1] Matrix axes listed. Evidence: scenario by executor, seven new scenarios by two plus the reworded BOT-066 and BOT-076.
- [x] CHK-FIX-006 [P1] Hostile env variant. Evidence: every run started under `env -i` in its own tmux server.
- [x] CHK-FIX-007 [P1] Evidence pinned to a fix SHA. Evidence: the dock fix is in `775d76dc1a2` and the walk fix in `6045d0e01d4`.
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets. Evidence: the worker prompts pass the llmgateway key through the environment, and no evidence file holds it.
- [x] CHK-031 [P0] Input validation implemented. Evidence: a reason and a table cell pass through `printable`, so a control byte in a payload never reaches the cell.
- [x] CHK-032 [P1] Auth/authz working correctly. Evidence: N/A, the screen adds no write and no new reader.
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized. Evidence: all three name the same three steps and the same handoffs.
- [x] CHK-041 [P1] Code comments adequate. Evidence: each new function carries a doc comment that states why, with no spec path or id.
- [x] CHK-042 [P2] README updated. Evidence: the crate `README.md` lists `--no-motion`, and `USER-GUIDE.md` describes the fold, the compact column and the markdown blocks.
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only. Evidence: worker run folders live under the gitignored `.skilled/skills/.state/vibe-runs/c007/`, and the capture harness under `scratch/capture/`.
- [x] CHK-051 [P1] scratch/ cleaned before completion. Evidence: each worker removed its world with `clean-path.sh`, and a probe test was moved out of the crate.
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 10/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-06
<!-- /ANCHOR:summary -->

---
