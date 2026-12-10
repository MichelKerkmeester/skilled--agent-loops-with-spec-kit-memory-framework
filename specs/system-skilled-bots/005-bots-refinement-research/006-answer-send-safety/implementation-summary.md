---
title: "Implementation Summary"
description: "Implemented. A typed answer survives Esc and a refusal on a closed panel, and the resend key draws only on the conversation its send was written for."
trigger_phrases:
  - "answer send safety implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/006-answer-send-safety"
    last_updated_at: "2026-12-10T13:15:20Z"
    last_updated_by: "markdown-agent"
    recent_action: "Implemented change set D"
    next_safe_action: "Review the scoped diff, then commit change set D and start phase 008"
    blockers: []
    key_files:
      - "specs/system-skilled-bots/005-bots-refinement-research/006-answer-send-safety/spec.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/006-answer-send-safety/plan.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/006-answer-send-safety/tasks.md"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-answer-send-safety"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions:
      - "The extra state and fixture files are in scope, as section 7 of the spec records for Q1"
      - "A chat line stores its notice target only while its text went back into the shared draft, as Q2 records"
      - "The gallery fixture that needed the target lives in tests/chat/support.rs, and tests/gallery.rs needed no edit"
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 006-answer-send-safety |
| **Status** | Complete |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A typed answer now survives the panel that closed it, and a resend key now draws only where `Enter` sends the line it names.

### Phase 6: answer-send-safety

`update/overlay.rs` gained `stash_answer_draft`, which drops any earlier draft for an item and then pushes the new text. `Action::Close` calls it for a non-empty buffer unless the phase is Sending, so Esc on a typed answer leaves the words in `answer_drafts` and opening that item again restores them in the Typing phase. A buffer that was never typed stores nothing.

The `Err` arm of `on_answered` in `update/answers.rs` calls the same helper when three things hold: the scope is Once, the text is neither `approve` nor one of the item's own options, and no open panel holds the item. An approval and an option press are keys rather than typed text, so neither leaves a draft, and a panel that is still open keeps its own refusal path.

`ChatView` in `state/chat.rs` gained `notice_target`, which names the bot and the named conversation that the shown send line was written for. `on_chat_sent` writes it at every status line it draws: the send's own target when the reply landed on the conversation on screen, and `None` when it did not, when the line is a waiting line, when it is a removal notice and when a note made the line. The clear that drops a send line drops its target with it, so no earlier target outlives the line it belonged to. `chat_notice` in `layout/chat.rs` draws `NoticeKey::Resend` only while that target equals the bot and conversation on screen, so `Enter` no longer sends the shared draft into a conversation that never held the refused line.

A refusal that lands on another bot now reads `<bot>: not sent: <first five words>: <reason>`, built before `restore_failed_text` takes the text. The same view keeps the bare reason, because `chat_notice_row` hides the row when its text equals the failed turn's reason. `first_words` returns the first five whitespace-separated words joined by one space and adds no ellipsis.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs` | Modified | Added `stash_answer_draft`, kept a non-empty buffer on `Action::Close` unless Sending, and added two reducer cases |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/answers.rs` | Modified | The refusal arm stores a typed answer that no open panel holds |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | Modified | Wrote `notice_target` at every send line, built the other-bot refusal line and added `first_words` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | Modified | The resend key draws only while `notice_target` equals the shown bot and conversation |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | Modified | `ChatView` gained `notice_target` with the rule that decides it |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | Modified | Added two tx_06 cases, moved the `io_06_f106` expectation to the new refusal line and set the target in one at-rest notice fixture |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | Modified | The failed-send unit fixture sets `notice_target`, so its resend assertion still holds |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | Modified | The `tx_26` chat failure fixture sets `notice_target` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/support.rs` | Modified | The shared `Chat, failed with its reason` fixture sets `notice_target`, so the gallery and golden frames keep their resend key |

`tests/gallery.rs` is unchanged. The plan expected the gallery fixture there, but the states the gallery and golden suites draw come from `tests/chat/support.rs`, and `surrounding_state` in `tests/gallery.rs` passes its assertions without a target.
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Before any edit, the whole suite printed 1300 passed tests across every binary and two failures in `tests/pty_smoke.rs`. Those two cases, `tx_15_ctrl_g_edits_the_draft_in_editor_and_leaves_no_file` and `tx_26_mouse_capture_by_default_off_under_no_mouse_and_the_wheel_moves_a_row`, fail the same way on the unchanged tree and again in isolation, in a session with no terminal attached. This phase touched no PTY file.

The build ran the tasks in order. Setup recorded the baseline and re-opened the cited lines, and `Action::Close =>` still sat at line 82. Implementation made the answer-draft change and its two cases, then the chat change with the state field, the layout guard, the three fixtures and the two tx_06 cases. Verification ran the four named cases in one invocation, the whole suite against the baseline, the format check, the label check and the spec validator.

Two things differ from the plan's sketch. The refusal arm calls the helper as `super::overlay::stash_answer_draft`, which keeps one reference in `update/answers.rs` and matches how this crate already calls `super::reads` and `super::lists`. The gallery fixture that needed the target was `tests/chat/support.rs` rather than `tests/gallery.rs`, found by tracing which drawn state lost its `turn_failed` cell.

The whole-suite run after the change prints 1304 passed tests, which is the baseline 1300 plus the four new cases, and the same two PTY failures.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Store `notice_target` only when the refused text went back into the shared draft | A store on every refusal would let a refusal on another conversation draw "Enter sends it again" over a draft that never held the line, once the operator returns to that conversation. |
| Share one `stash_answer_draft` helper between Close and the refusal arm, and leave the next-item walk's inline code as it is | Two call sites justify one helper. The walk is outside this phase, so `update/lists.rs` does not change. |
| Keep the bare reason on a refusal on the shown view | `chat_notice_row` hides the row when the status text equals the failed turn's reason, so rewriting the same-view line would repeat the reason. |
| Write `None` for a waiting line, a removal notice and a note that made the line | None of the three offers a resend key, and a target left over from an earlier send would match a later line. |
| Call the helper through `super::overlay::` from the refusal arm | The answers module then holds one reference to it, and this crate already calls sibling modules by path. |
| Set the target in `tests/chat/support.rs`, not `tests/gallery.rs` | The gallery, golden and panes suites build their chat states from that shared fixture, and the drawer that lost its cell was traced to it. |
| Set the target in the at-rest notice fixture in `tests/chat.rs` | That fixture stands for a refusal on the shown conversation, and its clickable `Enter type` label is what the test exists to check. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Whole suite before any edit | 1300 passed. Every binary reported `0 failed` except `tests/pty_smoke.rs`, which reported `FAILED` with 35 passed and 2 failed, the two cases named above |
| `cargo test -- close_keeps_a_typed_answer_for_the_reopen refusal_after_close_keeps_the_typed_answer_for_the_reopen tx_06_a_failed_send_draws_no_resend_key_on_another_conversation tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words` | PASS: exactly four `... ok` lines, one for each name |
| Whole suite after the change | PASS against the baseline: 1304 passed, which is 1300 plus 4. `tests/chat.rs` went from 213 to 215 and the library tests from 656 to 658. The only failures are the same two PTY cases, unchanged |
| `cargo fmt -- --check` | PASS: exit 0 and no output |
| `git diff -U0 -- src tests \| rg "^\+\..*\b(C4\|C6\|R7\|R20\|R21\|R25)\b"` | PASS: no match, so no change-set label reached an added line |
| `validate.sh <packet> --strict --quiet` | PASS: `RESULT: PASSED (errors=0 warnings=0)` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Drafts for items that stop being open are kept.** `answer_drafts` has no pruning, and the next-item walk already keeps such drafts. The cost is memory only. Q3 in `spec.md` decides whether pruning belongs in a later phase.
2. **The resend key stays after an edit in the same conversation.** The key names the send that failed, and the shared draft may have changed since then. The spec keeps this behavior, because a fix would need its own rule for draft edits.
3. **A refusal elsewhere draws no failed mark.** The notice row draws its mark only beside a key, so a refusal on another bot or conversation reads plain while it still names the bot and the words. That is the existing rule for a keyless row rather than a new one.
4. **Two PTY cases fail in a session with no terminal.** `tests/pty_smoke.rs` reported the same two failures before and after this change, so the whole-suite gate is read as a comparison with the baseline rather than as zero failures.
<!-- /ANCHOR:limitations -->

---
