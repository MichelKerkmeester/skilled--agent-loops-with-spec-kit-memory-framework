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

- [ ] T001 Record the baseline: run the whole bots-tui suite on the unchanged tree and keep each `test result:` line (`.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml 2>&1 | rg "^test result:"` prints one line per test binary, each reporting `0 failed`, and the sum of passed counts is written into `implementation-summary.md`.
- [ ] T002 Re-open the cited lines before the first edit and record any drift in `implementation-summary.md` (`src/update/overlay.rs`). Verify: `rg -n "Action::Close =>" src/update/overlay.rs` prints `82:` followed by the match text.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 Add `pub(super) fn stash_answer_draft`, which drops any earlier draft for the item and pushes the new one (`src/update/overlay.rs`). Verify: `rg -n "fn stash_answer_draft" src/update/overlay.rs` prints one line.
- [ ] T004 Save a non-empty buffer on `Action::Close` unless the phase is Sending (`src/update/overlay.rs`). Verify: `rg -n "stash_answer_draft" src/update/overlay.rs` prints two lines, the helper and the Close call.
- [ ] T005 Store a refused typed answer in the `Err` arm of `on_answered` when no open overlay holds the item, the scope is Once, and the text is neither `approve` nor one of the item's options (`src/update/answers.rs`). Verify: `rg -n "stash_answer_draft" src/update/answers.rs` prints one line.
- [ ] T006 Add the reducer case `close_keeps_a_typed_answer_for_the_reopen` (`src/update/overlay.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml close_keeps_a_typed_answer_for_the_reopen 2>&1 | rg "close_keeps_a_typed_answer_for_the_reopen \.\.\. ok$"` prints one line.
- [ ] T007 Add the reducer case `refusal_after_close_keeps_the_typed_answer_for_the_reopen` (`src/update/overlay.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml refusal_after_close_keeps_the_typed_answer_for_the_reopen 2>&1 | rg "refusal_after_close_keeps_the_typed_answer_for_the_reopen \.\.\. ok$"` prints one line.
- [ ] T008 Add `notice_target: Option<(BotId, Option<String>)>` to `ChatView` with a doc comment that says it is set only when the send's text went back into the draft (`src/state/chat.rs`). Verify: `cargo check --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml 2>&1 | tail -1` prints a line that starts with `Finished`.
- [ ] T009 Write `notice_target` at every `ChatSend` status-line write in `on_chat_sent` and its helpers, set to the send's target when `here` is true and to `None` when it is false, so no earlier target survives (`src/update/chat.rs`). Verify: `rg -n "notice_target" src/update/chat.rs` prints at least six lines, one for each write site listed in `plan.md` section 3.
- [ ] T010 Write the refusal status line as `<bot>: not sent: <first five words>: <reason>` when `here` is false, built before `restore_failed_text` takes the text, and leave the line as the bare reason when `here` is true (`src/update/chat.rs`). Verify: `rg -n "not sent: " src/update/chat.rs` prints one line.
- [ ] T011 Add `fn first_words`, which returns the first five whitespace-separated words joined by one space (`src/update/chat.rs`). Verify: `rg -n "fn first_words" src/update/chat.rs` prints one line.
- [ ] T012 Draw `NoticeKey::Resend` for a `ChatSend` line only when `notice_target` equals the shown bot and conversation, and draw no key otherwise (`src/layout/chat.rs`). Verify: `rg -n "notice_target" src/layout/chat.rs` prints at least one line.
- [ ] T013 Set `notice_target` in the fixture of `a_failed_send_reads_in_the_error_role_and_offers_to_send_it_again` so its resend assertion still holds (`src/screens/chat.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml a_failed_send_reads_in_the_error_role_and_offers_to_send_it_again 2>&1 | rg "a_failed_send_reads_in_the_error_role_and_offers_to_send_it_again \.\.\. ok$"` prints one line.
- [ ] T014 Set `notice_target` in the fixture of `tx_26_a_chat_failure_draws_on_the_notice_row` so its key assertion still holds (`tests/render_keys.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml tx_26_a_chat_failure_draws_on_the_notice_row 2>&1 | rg "tx_26_a_chat_failure_draws_on_the_notice_row \.\.\. ok$"` prints one line.
- [ ] T015 Move the exact-text expectation of `io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another` at lines 615-621 to the new refusal line on another bot (`tests/chat.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another 2>&1 | rg "io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another \.\.\. ok$"` prints one line.
- [ ] T016 Add the reducer case `tx_06_a_failed_send_draws_no_resend_key_on_another_conversation` beside tx_06 (`tests/chat.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml tx_06_a_failed_send_draws_no_resend_key_on_another_conversation 2>&1 | rg "tx_06_a_failed_send_draws_no_resend_key_on_another_conversation \.\.\. ok$"` prints one line.
- [ ] T017 Add the reducer case `tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words` beside tx_06 (`tests/chat.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words 2>&1 | rg "tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words \.\.\. ok$"` prints one line.
- [ ] T018 Set `notice_target` in the `failed` case of `surrounding_state` only if the gallery frame loses its resend key, and record "not needed" in `implementation-summary.md` otherwise (`tests/gallery.rs`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery 2>&1 | rg "test result:"` prints a line that reports `0 failed`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T019 Run the four named reducer cases in one cargo invocation (`.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml -- close_keeps_a_typed_answer_for_the_reopen refusal_after_close_keeps_the_typed_answer_for_the_reopen tx_06_a_failed_send_draws_no_resend_key_on_another_conversation tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words 2>&1 | rg " \.\.\. ok$"` prints exactly four lines, one for each name.
- [ ] T020 Run the whole crate suite and compare it with the T001 baseline (`.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml 2>&1 | rg "^test result:"` prints lines that all report `0 failed`, and the sum of passed counts equals the T001 sum plus four.
- [ ] T021 Confirm the format check passes (`.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`). Verify: `cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml -- --check` exits 0 and prints nothing.
- [ ] T022 Confirm no change-set label reaches an added line of code or a test (`src/` and `tests/` under the crate). Verify: `git diff -U0 -- src tests | rg "^\+.*\b(C4|C6|R7|R20|R21|R25)\b"` prints nothing.
- [ ] T023 Fill `implementation-summary.md` with the recorded results and no placeholder (`implementation-summary.md`). Verify: `grep -c "YOUR_VALUE" specs/system-skilled-bots/005-bots-refinement-research/006-answer-send-safety/implementation-summary.md` prints `0`.
- [ ] T024 Run the spec validator once after the last edit (`specs/system-skilled-bots/005-bots-refinement-research/006-answer-send-safety/`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/006-answer-send-safety --strict --quiet` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed: the four named cases (T019) and the whole-suite comparison (T020) printed the expected lines
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
