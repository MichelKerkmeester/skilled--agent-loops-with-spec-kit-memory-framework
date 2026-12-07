---
title: "Tasks: Claude Code look for the bots screen"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "claude code look tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Claude Code look for the bots screen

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
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the baseline: the crate's test count and the five golden files at `164d7c60536` (`scratch/baseline.txt`). Verify: `cargo test --locked` exits 0 and its pass count is in `scratch/baseline.txt`. Evidence: `scratch/baseline.txt`, 1224 passed 0 failed at `164d7c60536`, measured from an archive of that commit.
- [x] T002 [P] List every role and glyph the C frames use and the sheet entry each maps to (`scratch/role-map.md`). Verify: `rg -c '^\| ' scratch/role-map.md` prints at least 12. Evidence: `scratch/role-map.md` holds 16 table rows.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Write the failing sheet test for the Claude Code roles, then set the system and dark inks and the light sheet's darker roles (`bots-tui/src/style/sheet.rs`). Verify: the test failed before the change and `cargo test --locked style::` passes after it. Evidence: `style::sheet::tests::dark_page_inks_hold_the_agent_app_roles` passes; the palette landed in `5410f26f5b3`.
- [x] T004 Rewrite the goldens and gallery for the palette alone and commit them on their own (`bots-tui/tests/golden/`). Verify: `git diff --stat` for that commit names only the sheet and frame files. Evidence: `5410f26f5b3` carries the sheet, the goldens and seven tests that pin ink values, and no layout change.
- [x] T005 Write failing goldens for the open transcript, then drop the chat box and draw the `▎` bar, the sender row and the `●` reply mark (`bots-tui/src/components/turn.rs`, `pane_frame.rs`). Verify: the chat goldens at 132x30 and 80x24 match the C rows. Evidence: `6c716df5ac5`; `golden_chat` passes and the chat goldens hold no `┌` or `└`.
- [x] T006 Write a failing test for a ten-line draft, then draw the rounded input frame naming the bot and raise `COMPOSER_MAX_ROWS` to 6 (`bots-tui/src/components/composer.rs`, `style/metrics.rs`). Verify: the test shows six rows and `↑ 4 more lines`. Evidence: `components::composer::tests::a_ten_line_draft_shows_six_rows_and_counts_the_four_above` passes; `COMPOSER_MAX_ROWS: usize = 6`.
- [x] T007 Write failing tests for the status line at widths 80 and 132 and outside git, then add the branch read and the line (`bots-tui/src/state/context.rs`, `components/chat_status.rs`, `screens/chat.rs`, `layout/chat.rs`). Verify: width 80 drops the keys, a folder with no `.git` drops the branch, both tests pass. Evidence: `a_wide_line_names_the_branch_the_count_the_keys_and_what_waits`, `a_narrow_line_drops_the_keys`, `the_branch_is_read_only_where_a_branch_is_out` pass.
- [x] T008 [P] Write a failing golden for the bot list, then draw it with no box behind one thin rule on every tab (`bots-tui/src/components/sidebar.rs`). Verify: the four tab goldens show the rule and no box corner. Evidence: the tiers golden at 140x40 shows the bot list behind one rule with no box on all four tabs (lines 448, 2545, 4461, 6137).
- [x] T009 [P] Write a failing test for the line-counting chip and the failed-send row, then change both (`bots-tui/src/components/scroll_marker.rs`, `turn.rs`). Verify: a tall reply shows `lines above` and a failed send shows `Enter sends it again`. Evidence: `the_earlier_chip_counts_the_lines_above` and `a_failed_reply_mark_takes_the_failed_chip` pass.
- [x] T010 Write a failing test for the icon tier, then add the Nerd Font field, the `--nerd-font` flag and today's mark as the fallback (`bots-tui/src/style/look.rs`, `app.rs`, `main.rs`). Verify: with the flag the bot icon draws, without it today's mark draws, with `--ascii` the stand-in draws. Evidence: `an_icon_draws_only_under_the_nerd_font`, `the_frame_names_the_bot_with_its_icon_under_the_nerd_font`, `the_heading_opens_on_the_bot_icon_under_the_nerd_font` pass.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T011 Run the whole crate suite and clippy (`bots-tui/`). Verify: `cargo test --locked` and `cargo clippy --locked --all-targets -- -D warnings` exit 0, and the pass count is above the T001 count. Evidence: at `1f4d9886cd8` `cargo test --locked` passed 1248 failed 0 (above 1224), clippy `-D warnings` and `cargo fmt --check` exit 0.
- [x] T012 Capture the release binary on the stub at 132x30 and 80x24 and set it beside the C frames (`scratch/captures/`). Verify: the sheet shows the same rows in the same roles. Evidence: `scratch/captures/compare-132x30.png` and `compare-80x24.png` at `1f4d9886cd8`; the strip and key-row fills it found were fixed under an approved amendment.
- [x] T013 Write the look scenario and run it on an external executor CLI (`manual-testing-playbook/`). Verify: the playbook validator prints `PASS` and the run's verdict is recorded in `goal.md`. Evidence: BOT-185 written, validator `PASS` 161 scenarios `violations=0`; a cli-pi DeepSeek V4.1 Flash worker ran it, PASS on the stub and on cli-pi llmgateway `glm-5.3-flash` (`scratch/bot-185-verdict.md`).
- [x] T014 Validate this phase (`validate.sh --strict`). Verify: `RESULT: PASSED`. Evidence: `validate.sh --strict` printed `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the capture beside the C frames and the executor scenario
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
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

- [x] CHK-001 [P0] Requirements documented in spec.md Evidence: `spec.md` §3 and §4.
- [x] CHK-002 [P0] Technical approach defined in plan.md Evidence: `plan.md`.
- [x] CHK-003 [P1] Dependencies identified and available Evidence: The crate, tmux, the Nerd Font and `pi` were all present.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Code passes lint/format checks Evidence: clippy `-D warnings` and `cargo fmt --check` exit 0 at `1f4d9886cd8`.
- [x] CHK-011 [P0] No console errors or warnings Evidence: The build prints no warning.
- [x] CHK-012 [P1] Error handling implemented Evidence: A failed branch read draws nothing (`the_branch_is_read_only_where_a_branch_is_out`).
- [x] CHK-013 [P1] Code follows project patterns Evidence: Each draw takes its ink from the sheet roles.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met Evidence: Every row of `acceptance-criteria.md` is Met.
- [x] CHK-021 [P0] Manual testing complete Evidence: The capture comparison and BOT-185 on two variants.
- [x] CHK-022 [P1] Edge cases tested Evidence: 80x24, the 16-colour tier, mono and `--ascii` frames in the goldens and in BOT-185.
- [x] CHK-023 [P1] Error scenarios validated Evidence: A refused send keeps a failed turn (`a_failed_reply_mark_takes_the_failed_chip`); no git checkout draws no branch.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class: `instance-only`, `class-of-bug`, `cross-consumer`, `algorithmic`, `matrix/evidence`, or `test-isolation`. Evidence: One finding after the capture: the strip fills, class `cross-consumer`.
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed, or instance-only status proven by grep. Evidence: `rg` for `Surface::Chrome` and the chips found header, footer, shell and tab bar, all changed.
- [x] CHK-FIX-003 [P0] Consumer inventory completed for changed helpers, policies, schema fields, response fields, docs, and tests. Evidence: Consumers: `dl_04`, `dl_08`, `tx_17`, `dl_02`, `vr_05`, the gallery bar, the tiers golden, BOT-094; all updated.
- [x] CHK-FIX-004 [P0] Security/path/parser/redaction fixes include adversarial table tests for delimiter, joined-input, outside-root, no-op, and fallback cases. Evidence: No security, path, parser or redaction change in this phase.
- [x] CHK-FIX-005 [P1] Matrix axes and row count are listed before completion is claimed. Evidence: `dl_04` matrix: five sizes by four looks (truecolor dark, c256, light, mono).
- [x] CHK-FIX-006 [P1] Hostile env/global-state variant executed when tests or code read process-wide state. Evidence: The light page is set through `Ground`, the theme through `Options`; no process-wide state is read.
- [x] CHK-FIX-007 [P1] Evidence is pinned to a fix SHA or explicit diff range, not a moving branch-relative range. Evidence: Pinned to `1f4d9886cd8`.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] The branch read runs `git` with a fixed argv and no shell: `rg -n 'Command::new\("git"\)' bots-tui/src/state/context.rs` prints one line and no `sh -c`. Evidence: `rg -n 'Command::new\("git"\)' src/state/context.rs` prints the read at line 229 and the test helper; no `sh -c`.
- [x] CHK-031 [P0] No capture holds a key, token or account name. Evidence: The captures run on a throwaway world with `local/bots-playbook` and no key.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized Evidence: `spec.md` amended for the four files; tasks and plan agree.
- [x] CHK-041 [P1] Code comments adequate Evidence: Comments name the reason, no ids.
- [x] CHK-042 [P2] README updated (if applicable) Evidence: Deferred to the parent phase 003 docs pass: the crate README and the components README still name the chrome fill.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only Evidence: Captures, notes and the verdict are under `scratch/`.
- [x] CHK-051 [P1] scratch/ cleaned before completion Evidence: Superseded capture sets are removed; the kept ones are the evidence.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 12 | 12/12 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-07
<!-- /ANCHOR:summary -->

---



