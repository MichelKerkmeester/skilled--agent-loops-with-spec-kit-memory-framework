---
title: "Tasks: Phase 6: answer-send-safety"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "answer send safety tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 6: answer-send-safety

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation

Every cargo call in a verify clause names its manifest in full, `--manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`, so each command runs as written from the repository root.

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

- [x] T001 Record the baseline: run the whole bots-tui suite on the unchanged tree and keep each `test result:` line (`.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml 2>&1 | rg "^test result:"` prints one line per test binary, each reporting `0 failed`, and the sum of passed counts is written into `implementation-summary.md`. Evidence: it printed one `test result:` line per binary, and every one reported `0 failed` except `tests/pty_smoke.rs`, which reported `35 passed` and `2 failed` on the unchanged tree, with the same two cases failing again in isolation. The passed sum was 1300.
- [x] T002 Re-open the cited lines before the first edit and record any drift in `implementation-summary.md` (`src/update/overlay.rs`). Verify: `rg -n "Action::Close =>" src/update/overlay.rs` prints `82:` followed by the match text. Evidence: it printed `82:        Action::Close => {`, so no cited line moved.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add `pub(super) fn stash_answer_draft`, which drops any earlier draft for the item and pushes the new one (`src/update/overlay.rs`). Verify: `rg -n "fn stash_answer_draft" src/update/overlay.rs` prints one line. Evidence: it printed one line, the helper at 444.
- [x] T004 Save a non-empty buffer on `Action::Close` unless the phase is Sending (`src/update/overlay.rs`). Verify: `rg -n "stash_answer_draft" src/update/overlay.rs` prints two lines, the helper and the Close call. Evidence: it printed two lines, the call at 88 and the helper at 444.
- [x] T005 Store a refused typed answer in the `Err` arm of `on_answered` when no open overlay holds the item, the scope is Once, and the text is neither `approve` nor one of the item's options (`src/update/answers.rs`). Verify: `rg -n "stash_answer_draft" src/update/answers.rs` prints one line. Evidence: it printed one line, the call at 75.
- [x] T006 Add the reducer case `close_keeps_a_typed_answer_for_the_reopen` (`src/update/overlay.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml close_keeps_a_typed_answer_for_the_reopen 2>&1 | rg "close_keeps_a_typed_answer_for_the_reopen \.\.\. ok$"` prints one line. Evidence: it printed `test update::overlay::on_overlay_action::close_keeps_a_typed_answer_for_the_reopen ... ok`.
- [x] T007 Add the reducer case `refusal_after_close_keeps_the_typed_answer_for_the_reopen` (`src/update/overlay.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml refusal_after_close_keeps_the_typed_answer_for_the_reopen 2>&1 | rg "refusal_after_close_keeps_the_typed_answer_for_the_reopen \.\.\. ok$"` prints one line. Evidence: it printed `test update::overlay::on_overlay_action::refusal_after_close_keeps_the_typed_answer_for_the_reopen ... ok`.
- [x] T008 Add `notice_target: Option<(BotId, Option<String>)>` to `ChatView` with a doc comment that says it is set only when the send's text went back into the draft (`src/state/chat.rs`). Verify: `cargo check --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml 2>&1 | tail -1` prints a line that starts with `Finished`. Evidence: its last line read `Finished dev profile [unoptimized + debuginfo] target(s) in 0.72s`.
- [x] T009 Write `notice_target` at every `ChatSend` status-line write in `on_chat_sent` and its helpers, set to the send's target when `here` is true and to `None` when it is false, so no earlier target survives (`src/update/chat.rs`). Verify: `rg -n "notice_target" src/update/chat.rs` prints at least six lines, one for each write site listed in `plan.md` section 3. Evidence: it printed six lines, one for each write site the plan lists.
- [x] T010 Write the refusal status line as `<bot>: not sent: <first five words>: <reason>` when `here` is false, built before `restore_failed_text` takes the text, and leave the line as the bare reason when `here` is true (`src/update/chat.rs`). Verify: `rg -n "not sent: " src/update/chat.rs` prints one line. Evidence: it printed one line, the format string at 1073.
- [x] T011 Add `fn first_words`, which returns the first five whitespace-separated words joined by one space (`src/update/chat.rs`). Verify: `rg -n "fn first_words" src/update/chat.rs` prints one line. Evidence: it printed one line, the helper at 848.
- [x] T012 Draw `NoticeKey::Resend` for a `ChatSend` line only when `notice_target` equals the shown bot and conversation, and draw no key otherwise (`src/layout/chat.rs`). Verify: `rg -n "notice_target" src/layout/chat.rs` prints at least one line. Evidence: it printed one line, the guard at 193.
- [x] T013 Set `notice_target` in the fixture of `a_failed_send_reads_in_the_error_role_and_offers_to_send_it_again` so its resend assertion still holds (`src/screens/chat.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml a_failed_send_reads_in_the_error_role_and_offers_to_send_it_again 2>&1 | rg "a_failed_send_reads_in_the_error_role_and_offers_to_send_it_again \.\.\. ok$"` prints one line. Evidence: it printed `test screens::chat::tests::a_failed_send_reads_in_the_error_role_and_offers_to_send_it_again ... ok`.
- [x] T014 Set `notice_target` in the fixture of `tx_26_a_chat_failure_draws_on_the_notice_row` so its key assertion still holds (`tests/render_keys.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml tx_26_a_chat_failure_draws_on_the_notice_row 2>&1 | rg "tx_26_a_chat_failure_draws_on_the_notice_row \.\.\. ok$"` prints one line. Evidence: it printed `test tx_26_a_chat_failure_draws_on_the_notice_row ... ok`.
- [x] T015 Move the exact-text expectation of `io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another` at lines 615-621 to the new refusal line on another bot (`tests/chat.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another 2>&1 | rg "io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another \.\.\. ok$"` prints one line. Evidence: it printed `test io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another ... ok` with the expectation now `hello: not sent: hi: <reason>`.
- [x] T016 Add the reducer case `tx_06_a_failed_send_draws_no_resend_key_on_another_conversation` beside tx_06 (`tests/chat.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml tx_06_a_failed_send_draws_no_resend_key_on_another_conversation 2>&1 | rg "tx_06_a_failed_send_draws_no_resend_key_on_another_conversation \.\.\. ok$"` prints one line. Evidence: it printed `test tx_06_a_failed_send_draws_no_resend_key_on_another_conversation ... ok`.
- [x] T017 Add the reducer case `tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words` beside tx_06 (`tests/chat.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words 2>&1 | rg "tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words \.\.\. ok$"` prints one line. Evidence: it printed `test tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words ... ok`.
- [x] T018 Set `notice_target` in the `failed` case of `surrounding_state` only if the gallery frame loses its resend key, and record "not needed" in `implementation-summary.md` otherwise (`tests/gallery.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery 2>&1 | rg "test result:"` prints a line that reports `0 failed`. Evidence: the gallery reported `6 passed` and `0 failed`. The state that lost its resend key was the shared `Chat, failed with its reason` fixture in `tests/chat/support.rs`, which now sets the target. `surrounding_state` in `tests/gallery.rs` passes without one, so that file is unchanged.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T019 Run the four named reducer cases in one cargo invocation (`.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml -- close_keeps_a_typed_answer_for_the_reopen refusal_after_close_keeps_the_typed_answer_for_the_reopen tx_06_a_failed_send_draws_no_resend_key_on_another_conversation tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words 2>&1 | rg " \.\.\. ok$"` prints exactly four lines, one for each name. Evidence: it printed exactly four `... ok` lines, one for each name.
- [x] T020 Run the whole crate suite and compare it with the T001 baseline (`.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml 2>&1 | rg "^test result:"` prints lines that all report `0 failed`, and the sum of passed counts equals the T001 sum plus four. Evidence: every binary reported `0 failed` except `tests/pty_smoke.rs`, whose same two cases failed as at T001. The passed sum was 1304, which is the T001 sum of 1300 plus four.
- [x] T021 Confirm the format check passes (`.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`). Verify: `cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml -- --check` exits 0 and prints nothing. Evidence: it exited 0 and printed nothing.
- [x] T022 Confirm no change-set label reaches an added line of code or a test (`src/` and `tests/` under the crate). Verify: `git diff -U0 -- src tests | rg "^\+.*\b(C4|C6|R7|R20|R21|R25)\b"` prints nothing. Evidence: it printed nothing, so no change-set label reached an added line.
- [x] T023 Fill `implementation-summary.md` with the recorded results and no placeholder (`implementation-summary.md`). Verify: `grep -c "YOUR_VALUE" specs/system-skilled-bots/005-bots-refinement-research/006-answer-send-safety/implementation-summary.md` prints `0`. Evidence: `grep -c "YOUR_VALUE"` printed 0, and the summary holds the baseline, the four cases, the whole-suite comparison, the format check and the scoped file list.
- [x] T024 Run the spec validator once after the last edit (`specs/system-skilled-bots/005-bots-refinement-research/006-answer-send-safety/`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/006-answer-send-safety --strict --quiet` prints `RESULT: PASSED`. Evidence: it printed `RESULT: PASSED (errors=0 warnings=0)`. The derived metadata was re-minted first with `repair-derived.cjs --apply`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the four named cases (T019) printed four `... ok` lines and the whole suite (T020) printed 1304 passed, which is the baseline 1300 plus four
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
