---
title: "Tasks: Phase 6: terminal-ux-recommendations"
description: "Three setup tasks, eight implementation tasks and eight verification tasks that add the terminal UX recommendations, from the attention sort and unseen marks to the notice rings and the footer action."
trigger_phrases:
  - "terminal ux recommendations tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 6: terminal-ux-recommendations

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

- [x] T001 Fast-forward the lane to `system-skilled-bots`. Verify: `git merge --ff-only system-skilled-bots` moved the head to `5b3abed93dd`.
- [x] T002 Record the baseline suite on an export of the merged head. Verify: `cargo test --locked --no-fail-fast` printed 1101 passed, 0 failed, 1 ignored over 15 targets, exit 0.
- [x] T003 Confirm each item against the code and record its red test (`evidence/red-runs.md`). Verify: the file holds the failing output of the links, attention and notice tests.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Add `Alt+N` and the move-on after a landed answer (`C/src/update/lists.rs`, `C/src/update/overlay.rs`, `C/src/keys/`). Verify: `cargo test --locked --lib attention_tests` passes `alt_n_opens_the_next_waiting_item_from_anywhere` and `a_landed_answer_moves_on_only_after_the_next_key`.
- [x] T005 Sort the bots column by attention, add the click and `Alt+J` and `Alt+K` (`C/src/state/attention.rs`, `C/src/components/sidebar.rs`, `C/src/update/mod.rs`). Verify: `the_bots_column_sorts_by_attention` and `a_click_or_alt_j_k_selects_a_bot` pass.
- [x] T006 Add the unseen-run mark and Activity count (`C/src/state/attention.rs`, `C/src/components/tab_bar.rs`, `C/src/model.rs`). Verify: `an_unseen_run_counts_on_the_activity_tab_until_its_bot_is_shown` passes.
- [x] T007 Ring notices by item id, the failed kind and Kitty OSC 99 (`C/src/app.rs`, `C/src/notify_osc.rs`, `C/src/lib.rs`). Verify: `cargo test --locked --test end_to_end` passes the four notice tests and `kitty_gets_an_osc99_notice`.
- [x] T008 Lead the footer with the row's action and list `Ctrl+C exit` in help only (`C/src/keys/`, `C/src/components/footer_keys.rs`). Verify: `the_footer_leads_with_the_selected_rows_action` passes.
- [x] T009 Draw a markdown link as its text then its target (`C/src/text/markdown.rs`). Verify: `a_link_draws_its_text_then_its_target` and `markdown_link_draws_its_text_then_its_target` pass.
- [x] T010 Rewrite the goldens, design frames and gallery, and update the docs. Verify: `BOTS_GOLDEN_WRITE=1 BOTS_FRAMES_WRITE=1` passes and `rg -n 'Alt+N' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints lines.
- [x] T011 Author BOT-100 to BOT-105 and index them (`PB/`). Verify: the package validator prints `scenarios=98` and `violations=0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T012 Run the whole crate suite through `suite-lock.sh`. Verify: 15 targets `ok`, 1118 passed, 0 failed, 1 ignored, `EXIT 0`, against the baseline 1101 passed.
- [x] T013 Run `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`. Verify: both exit 0 with no warning printed.
- [x] T014 Run BOT-100 to BOT-105 twice each through `pi-worker.sh` (`evidence/scenario-runs.md`). Verify: `rg -c '^\| BOT-10[0-5] \|.*\| PASS \|' evidence/scenario-runs.md` prints `12`.
- [x] T015 Fix what the first runs found, each with a test (`evidence/red-runs.md`). Verify: the oldest-first walk, the later-named bot and the one-notice-per-failed-run cases each have a test that passes, and the dedupe test failed `left: 3, right: 2` with the check switched off.
- [x] T016 Rerun BOT-070 and BOT-075, whose wording changed, on the stub. Verify: both reports are in `evidence/scenario-runs/`, and the lines this child changed drew as written.
- [x] T017 Draw the finish line on every tab (`C/src/update/reads.rs`, `C/src/update/chat.rs`). Verify: `the_finish_line_draws_on_the_chat_tab` and `a_finished_send_holds_its_window_once` failed first and pass now, as `evidence/red-runs.md` records.
- [x] T018 Fix the BOT-070 and BOT-075 worlds and add their external variant (`PB/terminal-screen/`). Verify: the validator prints `violations=0`.
- [x] T019 Rerun BOT-070 and BOT-075 on both executors. Verify: `rg -c '^\| BOT-07[05] \|.*\| PASS \|' evidence/scenario-runs.md` prints `4`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: sixteen scenario runs PASS, one stub and one cli-pi run for each of BOT-070, BOT-075 and BOT-100 to BOT-105
- [x] The package validator prints `scenarios=98` and `violations=0`, and the crate suite prints 1118 passed.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the measured red runs, the scope and the REQ rows.
- **Plan**: `plan.md` holds the attention module design and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the rows that decide closure.
- **Goal**: `goal.md` holds the durable directive and the completion criteria.
- **Evidence**: `evidence/red-runs.md` and `evidence/scenario-runs.md`.
- **Decision record**: `../decision-record.md` holds the operator answers this child runs against, Q146 and Q151 among them.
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

- [x] CHK-001 [P0] Requirements documented in spec.md. Evidence: `spec.md` section 4 holds REQ-001 to REQ-007.
- [x] CHK-002 [P0] Technical approach defined in plan.md. Evidence: `plan.md` sections 1 to 3 name the attention module and the data flow.
- [x] CHK-003 [P1] Dependencies identified and available. Evidence: the status payload's `lastRun.runId` is read as an optional field, and `cargo test` builds with no new crate.
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Code passes lint/format checks. Evidence: `cargo fmt --check` exit 0 and `cargo clippy --locked --all-targets -- -D warnings` finished with no warning.
- [x] CHK-011 [P0] No console errors or warnings. Evidence: the suite log holds no `warning:` line.
- [x] CHK-012 [P1] Error handling implemented. Evidence: `Alt+N` with nothing waiting sets the `nothing waits on you` toast, and a refused answer keeps its prompt, as `a_landed_answer_moves_on_only_after_the_next_key` shows.
- [x] CHK-013 [P1] Code follows project patterns. Evidence: `tests/architecture.rs` passes 5 of 5, so no colour or glyph entered `components/` or `screens/`.
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met. Evidence: `acceptance-criteria.md` rows AC-001 to AC-007 are `Met`; the review row stays open by design.
- [x] CHK-021 [P0] Manual testing complete. Evidence: `evidence/scenario-runs.md`, sixteen PASS rows and no FAIL row.
- [x] CHK-022 [P1] Edge cases tested. Evidence: the empty walk (toast), the wrap, a newest-first inbox and a bot named by a later read each have a test.
- [x] CHK-023 [P1] Error scenarios validated. Evidence: BOT-103's failing run, a crash on the stub and a timeout on cli-pi, posts one `run failed` notice.
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class. Evidence: the three scenario-found defects are `algorithmic` (walk order), `cross-consumer` (seen runs) and `cross-consumer` (two reads ringing one failure).
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed. Evidence: `rg -n 'fn ring' src/app.rs` names the one notice writer, and `rg -n 'min_by' src/update/lists.rs` shows the drill already picks the oldest item, which the walk now matches.
- [x] CHK-FIX-003 [P0] Consumer inventory completed. Evidence: `waiting_items` feeds the walk and the notices, and `seen_runs` feeds the sidebar and the tab bar, each covered by a test above.
- [x] CHK-FIX-004 [P0] Adversarial table tests. Evidence: N/A, no security, path, parser or redaction fix.
- [x] CHK-FIX-005 [P1] Matrix axes listed. Evidence: scenario by executor, six by two, twelve rows.
- [x] CHK-FIX-006 [P1] Hostile env variant. Evidence: every run started under `env -i` in its own tmux server.
- [x] CHK-FIX-007 [P1] Evidence pinned to a fix SHA. Evidence: the commit that carries this child holds every fix and every evidence file.
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets. Evidence: a grep of the evidence folder for key patterns printed nothing.
- [x] CHK-031 [P0] Input validation implemented. Evidence: `a_link_draws_its_text_then_its_target` keeps `[x] done`, an image, a target with a space and an empty target as plain text.
- [x] CHK-032 [P1] Auth/authz working correctly. Evidence: N/A, the screen adds no write and no new reader.
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized. Evidence: all three name the same six items and the same handoffs.
- [x] CHK-041 [P1] Code comments adequate. Evidence: each new function carries a doc comment that states why, with no spec path or id.
- [x] CHK-042 [P2] README updated. Evidence: the crate `README.md` lists `--bell-failed`, and `USER-GUIDE.md` describes `Alt+N`, `Alt+J` and `Alt+K`.
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only. Evidence: worker run folders live under the gitignored `.skilled/skills/.state/vibe-runs/c006/`.
- [x] CHK-051 [P1] scratch/ cleaned before completion. Evidence: each worker removed its world with `clean-path.sh`.
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-05
<!-- /ANCHOR:summary -->

---



