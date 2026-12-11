---
title: "Feature Specification: Phase 6: answer-send-safety"
description: "Phase 6 of the bots refinement build. Keeps a typed answer when the answer panel closes, and ties a failed chat send's resend key and refusal line to the bot and conversation the line was written for."
trigger_phrases:
  - "answer send safety"
  - "phase 6 answer send safety"
  - "typed answer kept on close"
  - "resend key conversation"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 6: answer-send-safety

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 6 of 10 |
| **Predecessor** | 005-command-assets-drift-test |
| **Successor** | 007-commit-hook-trace |
| **Handoff Criteria** | The four named reducer cases pass, the whole bots-tui suite has no failure outside the fixtures named in Files to Change, and this folder passes `validate.sh --strict`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the Build phases that implement the 20 combined bots recommendations and the terminal app polish observations specification. It is change set D in the parent's combined synthesis, which covers items C4 and C6 in the Rust terminal app.

**Scope Boundary**: The reducer and one layout function of the `bots-tui` crate, plus the chat view state they share. No CLI, library, command asset or hook file changes.

**Dependencies**:
- The `bots-tui` crate builds and passes its suite on this branch before the first edit (T001).

**Deliverables**:
- A typed answer survives Esc, and a refused typed answer survives a closed panel.
- A failed chat send draws its resend key only on the conversation it was written for.
- A refusal on another bot or conversation names the bot and the first words of the line.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator can lose typed text in two places on the terminal screen. In the answer panel, Esc on a typed answer discards it, so reopening the item shows an empty panel, and a typed answer that the CLI refuses after Esc is lost the same way. In the chat pane, a send that fails while another bot or conversation is on screen keeps its "Enter sends it again" key, so Enter sends whatever the shown draft holds into the shown conversation. A line refused on another bot leaves a status row that names neither the bot nor the line.

### Purpose
An operator who types an answer or a chat line and then presses Esc, changes view or gets a refusal finds the text again. A resend key appears only where Enter sends the failed line.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
N/A: this packet plans the change and runs no build or test. The current behavior is the code path that the citation table in `plan.md` section 3 names, and the four reducer cases measure it once the change is implemented.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Save a typed answer on Esc: `Action::Close` in `update/overlay.rs` keeps a non-empty buffer in `answer_drafts` unless the phase is Sending, which is the rule the next-item walk already applies.
- Keep a refused typed answer: the `Err` arm of `on_answered` in `update/answers.rs` stores the text when no open panel holds the item, the scope is Once, and the text is neither `approve` nor one of the item's options.
- Tie the resend key to its send: `ChatView` gains `notice_target`, every write of a `ChatSend` status line sets it when `here` is true, and a refusal with `here` false sets it to `None`, which clears any target left by an earlier send. `chat_notice` draws `NoticeKey::Resend` only while it equals the shown bot and conversation.
- Name the bot on a refusal elsewhere: when a refusal ends with `here` false, the status line reads `<bot>: not sent: <first five words of the line>: <reason>`.
- Add four reducer cases, change one exact-text assertion (`io_06_f106`) to the new refusal line, and set `notice_target` in the fixtures named in Files to Change.

### Out of Scope
- Items C1, C2, C3, C5, C7 and C8, and the other change sets: other phases own them.
- The next-item walk in `update/lists.rs`: its save rule is reused, and its code stays as it is.
- The `StatusLine` and `Source` shapes: about 68 `StatusLine` literals would change for one new field, which is wider than this fix.
- Per-conversation chat drafts: the pane keeps one draft on purpose (`state/chat.rs:88` says the line is kept across Esc and tab switches), so a per-conversation store is a redesign.
- Pruning `answer_drafts` for items that are no longer open: this phase keeps the walk's rule and adds no pruning (Q3 in Open Questions).
- Clearing the resend key after the operator edits the shared draft in the same conversation: that is ordinary composing, and the key still names the send that failed.

### Files to Change

Paths are relative to the crate root `.skilled/skills/system-skilled-bots/runtime/bots-tui/`.

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `src/update/overlay.rs` | Modify | `Action::Close` keeps a non-empty buffer unless Sending, through a new `stash_answer_draft` helper. Two reducer tests join the module's tests. |
| `src/update/answers.rs` | Modify | The `Err` arm of `on_answered` calls `stash_answer_draft` for a typed answer that no open panel holds. |
| `src/update/chat.rs` | Modify | `on_chat_sent` writes `notice_target` at each `ChatSend` write, only when `here` is true. The refusal arm writes the `<bot>: not sent:` line when `here` is false. A `first_words` helper is added. |
| `src/layout/chat.rs` | Modify | `chat_notice` draws the resend key only when `notice_target` equals the shown bot and conversation. |
| `src/state/chat.rs` | Modify | `ChatView` gains `notice_target`. This file is not in the parent synthesis list for change set D, and the field cannot exist without it. |
| `tests/chat.rs` | Modify | Two new tx_06 reducer cases. The exact-text expectation in `io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another` moves to the new refusal line. |
| `src/screens/chat.rs` | Modify (test fixture only) | The unit test `a_failed_send_reads_in_the_error_role_and_offers_to_send_it_again` sets `notice_target`, so its resend assertion still holds. Not in the parent synthesis list. |
| `tests/render_keys.rs` | Modify (test fixture only) | `tx_26_a_chat_failure_draws_on_the_notice_row` sets `notice_target`. Not in the parent synthesis list. |
| `tests/gallery.rs` | Modify (fixture only, conditional) | `surrounding_state` sets `notice_target` only when the `failed` gallery frame loses its resend key. |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Esc on an open answer panel keeps a typed answer for the next open of that item. | `cargo test` filtered to `close_keeps_a_typed_answer_for_the_reopen` prints `... ok`. The test asserts that `answer_drafts` holds the item and text after Esc, that reopening restores the text, and that an empty buffer stores nothing. |
| REQ-002 | A refused typed answer whose panel is closed goes back into `answer_drafts`. | `refusal_after_close_keeps_the_typed_answer_for_the_reopen` prints `... ok`. Its second state asserts that an `approve` reply and an option reply store nothing. |
| REQ-003 | The resend key draws only while the shown bot and conversation equal `notice_target`. | `tx_06_a_failed_send_draws_no_resend_key_on_another_conversation` prints `... ok`, and `tx_00_a_failed_send_offers_enter_send_again_only_with_its_text_back` still prints `... ok`. |
| REQ-004 | A refusal with `here` false writes `<bot>: not sent: <first five words>: <reason>` to the status line. | `tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words` prints `... ok`, and `io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another` prints `... ok` with the new expectation. |
| REQ-006 | The whole crate suite shows no new failure. | `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` reports `0 failed` on every `test result:` line, and the sum of passed tests equals the baseline sum plus four. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-005 | The next-item walk and the same-conversation refusal keep their current behavior. | `tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from` and `tx_06_a_failed_send_names_a_queued_line_written_for_another_conversation` print `... ok` unchanged. `rg -n "answer_drafts" src/update/lists.rs` still matches the walk's save lines. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The four named reducer cases pass in one `cargo test` invocation, with one `... ok` line for each.
- **SC-002**: The whole crate suite has zero failures. The only changed expectations are the `io_06_f106` assertion and the fixtures in Files to Change.
- **SC-003**: The refusal on another bot reads `<bot>: not sent: <first five words>: <reason>` in the status row, as the fourth case asserts.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The `bots-tui` crate builds and passes its suite on this branch before any edit. | If the baseline fails, the phase cannot tell its own failures from the existing ones. | T001 records the baseline before the first edit. A baseline failure stops the phase and is reported with the first failing test name. |
| Risk | Requiring `notice_target` breaks the fixtures that set a `ChatSend` line without a target (`src/screens/chat.rs` at the resend unit test, `tests/render_keys.rs` at `tx_26`, and possibly `tests/gallery.rs`). The `io_06_f106` expectation changes on purpose. | Med | T013, T014 and T018 set the target in those fixtures in the same change. T020 compares the whole run with the baseline, so any other break is seen and explained before the phase closes. |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Q1: May the change reach `src/state/chat.rs`, `src/screens/chat.rs`, `tests/render_keys.rs` and, only if the gallery frame needs it, `tests/gallery.rs`? These sit outside the parent synthesis list for change set D. Default: yes, because the target field and these fixtures cannot change without them. Decision: yes, the extra files are in scope, operator accepted the recommended default.
- Q2: Store `notice_target` only when the refused text went back into the shared draft (`here` true)? The literal reading stores it on every refusal. That would let a refusal on another conversation draw "Enter sends it again" over a draft that never held the line, once the operator returns to that conversation. Default: store it only when `here` is true, and draw no key otherwise. Decision: store notice_target only when `here` is true, operator accepted the recommended default.
- Q3: Keep an answer draft for an item that is no longer open? The next-item walk already keeps such drafts, and nothing prunes `answer_drafts`. Default: keep the walk's rule and add no pruning in this phase. Decision: keep the walk's rule with no pruning, operator accepted the recommended default.
- Q4: Is five words the right length for "first words"? Default: five words, joined by single spaces, with no ellipsis. Decision: five words, joined by single spaces with no ellipsis, operator accepted the recommended default.
<!-- /ANCHOR:questions -->

---
