---
title: "Implementation Plan: Phase 6: answer-send-safety"
description: "Plans the typed-answer and failed-send fixes in the bots-tui reducer: save an answer draft on close and on refusal, tie the resend key to its send's conversation, and name the bot on a refusal elsewhere."
trigger_phrases:
  - "answer send safety plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 6: answer-send-safety

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust terminal screen crate `bots-tui` on ratatui, under `.skilled/skills/system-skilled-bots/runtime/bots-tui/` |
| **Framework** | Reducer tests call `update()` and `on_answered()` directly, and the notice row is read through `chat_notice()` |
| **Storage** | In-memory `State` only. Nothing is persisted, so no migration is needed |
| **Testing** | `cargo test` (libtest). Unit tests live in `src/update/overlay.rs`, and integration tests in `tests/chat.rs` |

### Overview
This change edits two reducer arms and the chat send handler, adds one field to the chat view state and changes one layout guard. It adds four reducer cases and updates one exact-text assertion and three fixtures. It is proven by one cargo run of the four cases and by a whole-suite run compared with a baseline taken before any edit.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` prints `0 failed` on every `test result:` line, and the four named cases print `... ok`
- [ ] `cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml -- --check` exits 0
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Reducer with a read-only view. The reducer in `update/` changes `State`, and the layout in `layout/chat.rs` reads it on each frame.

### Key Components
- **`update/overlay.rs` `Action::Close`**: saves a typed buffer the way the next-item walk does, unless the phase is Sending.
- **`update/overlay.rs` `stash_answer_draft`**: the one helper for both draft stores. It drops any earlier draft for the item, then pushes the new one.
- **`update/answers.rs` `on_answered` `Err` arm**: keeps a refused typed answer when no open panel holds the item.
- **`update/chat.rs` `on_chat_sent`**: the one place that writes a send's status line, and the target that goes with it.
- **`state/chat.rs` `ChatView.notice_target`**: the bot and named conversation that the resend key is allowed to name.
- **`layout/chat.rs` `chat_notice`**: draws the resend key only where the target matches the shown view.

### Data Flow
Typed text sits in `Overlay.buffer`. On Close it moves into `answer_drafts`, and the open path in `update/overlay.rs` takes it back for an item in the Idle phase. A refused answer takes the same route through the `Err` arm in `update/answers.rs`. A chat send returns through `Msg::ChatSent` into `on_chat_sent`, which writes `last_error` and `notice_target` together, and `chat_notice` reads both on every frame.

### Citation Re-check
Every citation in combined-synthesis C4 and C6 was re-opened on this pass. No cited range moved. Some ranges grew by a line or two, and one reference was added.

| Synthesis citation | Current location | Status |
|--------------------|------------------|--------|
| `keys/overlay.rs:149-157` (Esc maps to Close when not confirming) | 149-157. Close sits at 153 under `When::NotConfirming` | Holds |
| `keys/chat.rs:164-172` (chat Esc keeps the draft) | 164-172, "Esc leave" maps to Close | Holds |
| `update/overlay.rs:82-87` (Close drops the panel) | 82-87 | Holds |
| `update/overlay.rs:441-443` (no panel, early return) | 441-443 inside `overlay_on_answered`, which starts at 436 | Holds |
| `update/overlay.rs:57-63` (opening restores a saved draft) | Idle-only take at 58-63. The whole restore block is 57-69 | Holds |
| `update/answers.rs:59-64` (`Err` arm writes only the status line) | 59-64. The whole `on_answered` runs 24-67 | Holds |
| `update/lists.rs:335-341` (walk saves, skips Sending) | 335-342. The Sending test is at 336 | Holds |
| `layout/chat.rs:176-185` (resend for any `ChatSend` line) | 176-185. The resend arm is at 185 | Holds |
| `state/chat.rs:493` (the resend label while typing) | 493 | Holds |
| `update/chat.rs:712-723` (Enter sends the shown draft) | 712-723, `Action::SendText` | Holds |
| `update/chat.rs:1043` (failed turn needs `here`) | 1043 `if here` | Holds |
| `update/chat.rs:1040-1050` (failed turn block) | 1040-1050 | Holds |
| `update/chat.rs:1147-1151` (draft restore needs `here`) | `here` at 1147-1148. Early return 1149-1152 | Holds |
| `update/chat.rs:1137-1140` (doc: no other draft) | 1137-1140 | Holds |
| `update/chat.rs:1287-1290` (queued note names the bot) | Sentence starts at 1285, `bot_name` at 1287 | Holds |
| `update/reads.rs:291-308` (another bot's read replaces the history) | 291-309 | Holds |
| `update/mod.rs:88-97` (`drop_stale_failed_turn`) | Doc 87-88, function 89-97 | Holds |
| `tests/chat.rs:3962-3968` (tx_06 asserts draft and status row) | 3962-3968 | Holds |
| `cli/write.rs:447-453` (exits 2 and 4 are refusals) | 447-453 | Holds |
| Not cited: `here` binding in `on_chat_sent` | `update/chat.rs:895-896` | New reference |

### Approach per item

**C4: keep a typed answer when the panel closes**

1. Add `stash_answer_draft(state, id, text)` in `update/overlay.rs`. It runs `retain` on `answer_drafts` for the item, then pushes `(id, text)`. These are the same two statements as `update/lists.rs:339-340`. The walk keeps its inline code, so this phase adds no edit to `lists.rs`.
2. In `Action::Close` (82-87), before the overlay is cleared, read the open overlay. If its buffer is non-empty and its phase is not Sending, call `stash_answer_draft` with its item id and a clone of its buffer.
3. In the `Err` arm of `on_answered` (59-64), call `stash_answer_draft` when all three hold. The scope is `Scope::Once`. The text is neither `"approve"` nor one of the item's `options`, read from the matching row in `state.inbox.rows` (`InboxItem.options`, `model.rs:255`). No open overlay holds the item, meaning `state.overlay` is absent or its `item_id` differs. The check runs before `overlay_on_answered` at line 66, which still sees the overlay. `Scope` derives `Copy` (`state/messages.rs:386`), so the arm can compare it by value.
4. A panel that is still open and holds the item is left alone, because its own refusal path already keeps the text on screen.

**C6: tie the failed send's notice to its bot and conversation**

1. Add `pub notice_target: Option<(BotId, Option<String>)>` to `ChatView` in `state/chat.rs`. Its doc comment says that it names the bot and the named conversation (absent for the bot's own) that the shown status line's send was written for, and that it is set only when the send's text went back into the shared draft.
2. Set `notice_target` in the same statement as every write of a `ChatSend` status line in `update/chat.rs`. Use `here.then(|| (bot.clone(), conversation.clone()))` for the send's own lines. The write sites are:
   - the unsent branch (`on_chat_sent`, 905-916)
   - the warning arm for a non-6 code (994-999)
   - the refusal arm (1052-1055)
   - the removed-characters notice (1079-1082, set to `None` because `is_notice` already draws no key)
   - `add_send_note` (1297-1300, `None` when it creates the line and unchanged when it appends at 1294)
   - the clear at 1011, which sets `None`
   A `ChatWaiting` line gets `None`. Setting the target at each write is what keeps a stale target from matching a later line.
3. Follow the `here` rule in the refusal arm. When `here` is true, the status line stays the bare reason, which `chat_notice_row` at `layout/chat.rs:160-161` depends on. When `here` is false, the line becomes `format!("{}: not sent: {}: {}", bot_name(state, &bot.0), first_words(&text), error.line)`. Build it before `restore_failed_text` takes `text` at line 1051.
4. Add `first_words(text: &str) -> String` in `update/chat.rs`. It returns the first five whitespace-separated words joined by one space.
5. In `chat_notice` (`layout/chat.rs` 179-185), keep the empty-draft arm as it is. Guard the `ChatSend` resend arm so that it returns `Some((line, Some(NoticeKey::Resend)))` only when `notice_target` equals `Some((shown bot, shown conversation))`. Otherwise it returns `Some((line, None))`.
6. Store nothing when `here` is false, as Q2 in `spec.md` records. The literal reading of the synthesis would store the target for a refusal elsewhere. Then, when the operator came back to that conversation, the key would read "Enter sends it again" over a draft that never held the refused line.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

- Setup records the baseline suite and re-reads the cited lines before the first edit (T001 to T002).
- Implementation makes the C4 change, then the C6 change, with their fixtures and assertions (T003 to T018).
- Verification runs the four named cases, the whole suite, the format and comment checks and the spec validator (T019 to T024).
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Four new reducer cases are the observable check. The coverage floor and the regression gate sit beside them.

| # | Test | File | What it asserts |
|---|------|------|-----------------|
| 1 | `close_keeps_a_typed_answer_for_the_reopen` | `src/update/overlay.rs` test module | Typing `later` and pressing Esc leaves `answer_drafts` holding the item and `later`. Reopening restores `later`. An empty buffer on Esc stores nothing. |
| 2 | `refusal_after_close_keeps_the_typed_answer_for_the_reopen` | `src/update/overlay.rs` test module | Enter sends `later`, Esc during Sending stores nothing, and the `Err` arm stores `later`. Reopening restores it. A second state refused with `approve`, and with one of the item's options, stores nothing. |
| 3 | `tx_06_a_failed_send_draws_no_resend_key_on_another_conversation` | `tests/chat.rs`, beside tx_06 | After a refused send from conversation A, with B shown, `chat_notice` returns no key. Back on A with the same draft, it returns `NoticeKey::Resend`. |
| 4 | `tx_06_a_refusal_on_another_bot_names_the_bot_and_the_first_words` | `tests/chat.rs`, beside tx_06 | A refusal for bot `hello` on a 6-word line, with bot `charlie` shown, leaves `hello: not sent: please check the weekly digest: bots: chat --message exited 2: nothing appended` in the status row. |

**Coverage floor.** Each surface the change touches has a happy path and one edge. Close has case 1 for the happy path, the empty-buffer edge, and case 2 for the Sending edge. The `Err` arm has case 2 for the happy path and the approve and option exclusion for the edge. `chat_notice` has case 3 for the off-view key, and the existing `tx_00_a_failed_send_offers_enter_send_again_only_with_its_text_back` for the on-view key. The refusal text has case 4 for the other-bot line, and the existing same-conversation tx_06 assertion for the reason-only line.

**Existing tests that must keep passing without edits.** `tx_00_a_failed_send_offers_enter_send_again_only_with_its_text_back` (`tests/chat.rs`), `tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from` and `tx_06_a_failed_send_names_a_queued_line_written_for_another_conversation` (`tests/chat.rs`), `exit_1_reads_the_failure_and_names_it`, `exit_2_puts_the_draft_back` and `exit_4_puts_the_draft_back_and_sends_once_more` (`tests/chat/flow.rs`), and `close_while_sending_keeps_the_answer` (`src/update/overlay.rs`).

**Expectations that change on purpose.** `io_06_f106_a_send_stays_with_its_bot_when_the_operator_picks_another` (`tests/chat.rs`) asserts the reason alone for a refusal on bot `hello` while `digest` is shown. Its expectation at lines 615-621 moves to the new line. The fixtures in `src/screens/chat.rs`, `tests/render_keys.rs` and, only if needed, `tests/gallery.rs` set `notice_target` so that their resend assertions still hold.

**Regression gate.** T001 records the whole-suite totals before any edit. T020 reruns the whole suite after the edits. Any failure outside the named list is explained before the phase closes, and a golden frame is never regenerated to make it pass.

**Commands.** The four cases run in one invocation with `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml -- <name> <name> <name> <name>`. libtest accepts several name filters. If the installed toolchain rejects them, the implementer runs the four names one at a time and records that in the implementation summary.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

- The `bots-tui` crate's `Cargo.toml` and `Cargo.lock`, and a Rust toolchain that builds them. No crate is added.
- Predecessor phase `005-command-assets-drift-test` is landed, so the crate on this branch is the base that every citation above was read from.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: one of the four named cases stays red after two fix attempts, or the whole-suite run shows a failure outside the fixtures named in `spec.md` Files to Change.

Revert the phase's implementation commit with `git revert <sha>`. The change keeps its state in memory only, so no data needs cleaning up after a revert. The spec folder stays, and its status moves back to Planned.
<!-- /ANCHOR:rollback -->

---
