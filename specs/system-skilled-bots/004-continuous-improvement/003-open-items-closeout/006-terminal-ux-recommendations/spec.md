---
title: "Feature Specification: Phase 6: terminal-ux-recommendations"
description: "Builds the screen halves of the reference review's terminal UX items: a key to the next waiting question that moves on after each answer, the bots column sorted by attention with a click and two keys, an unseen-run mark, notices by item id, a footer that leads with the row's action, and markdown links drawn as text then target."
trigger_phrases:
  - "terminal ux recommendations"
  - "phase 6 terminal ux recommendations"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 6: terminal-ux-recommendations

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-05 |
| **Branch** | `worktrees/656-openbot-closeout-crate`, the crate lane worktree cut from `system-skilled-bots` (operator Q145) |
| **Parent Spec** | ../spec.md |
| **Phase** | 6 of 10 |
| **Predecessor** | 005-logic-recommendations |
| **Successor** | 007-terminal-visual-recommendations |
| **Handoff Criteria** | the crate suite, fmt and clippy pass, `validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`, and `evidence/scenario-runs.md` holds a stub row and an external row for each of BOT-100 to BOT-105 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the Open items closeout children specification.

**Scope Boundary**: the crate side of `fable-review.md` items 2.1, 2.4, 2.5, 2.6 and 2.7, and the markdown link drawing child 002 pinned as raw text. Only files under `runtime/bots-tui/`, the skill's docs that describe the changed behaviour and the playbook. No runtime library file.

**Dependencies**:
- Children 001 and 002 merged into `system-skilled-bots` at `5b3abed93dd`, which this lane fast-forwarded to before building.
- The status payload's `lastRun.runId`, which the runtime already prints and the crate did not read until now.
- External DeepSeek pi workers run each new scenario twice, once with the stub executor and once with a `cli-pi` bot on llmgateway `glm-5.3-flash`.

**Deliverables**:
- `Alt+N` to the next waiting item and the prompt that moves on after an answer.
- The bots column in attention order, its click and `Alt+J` and `Alt+K`.
- The unseen-run mark and the Activity tab count.
- Notices by item id naming bot and question, the opt-in failed-run kind and Kitty's OSC 99.
- The footer led by the selected row's action with one exit label.
- Markdown links drawn as their text then their target.
- Six playbook scenarios, BOT-100 to BOT-105, and their twelve runs.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The terminal screen made the operator walk to what needed them: no key reached the next waiting question, an answer closed its prompt, the bots column sat in payload order, a run that ended while the operator chatted looked like last week's, and the notice fired on a count rise, so an item swapped for another rang nothing and its text named nothing. The footer hid the one key that acts on the selected row behind two exit labels, and a markdown link drew as raw `[text](url)`.

### Purpose
The operator reaches, reads and answers what needs them from any tab with one key per step, and the screen says which bot needs them and why.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
The red runs, recorded in `evidence/red-runs.md` before any fix landed:

```text
$ cargo test --locked --lib attention_tests
thread 'update::attention_tests::the_footer_leads_with_the_selected_rows_action' panicked at src/update/attention_tests.rs:251:5:
  left: Some("Alt+1..4 tabs")
 right: Some("Enter answer")
thread 'update::attention_tests::alt_n_opens_the_next_waiting_item_from_anywhere' panicked at src/update/attention_tests.rs:104:5:
  left: Chat
 right: Inbox
thread 'update::attention_tests::a_click_or_alt_j_k_selects_a_bot' panicked at src/update/attention_tests.rs:194:5:
  left: Some(BotId("alpha"))
 right: Some(BotId("gamma"))
test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 555 filtered out; finished in 0.00s
$ cargo test --locked --test end_to_end a_new_item
thread 'a_new_item_posts_even_when_the_count_stays_level' panicked at tests/end_to_end.rs:377:9:
  left: 0
 right: 1
$ cargo test --locked --lib a_link_draws
  left: ["See [the handbook](https://example.com/docs) now"]
 right: ["See the handbook (https://example.com/docs) now"]
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add `Alt+N`, which opens the next waiting item on the Inbox tab from any tab and wraps, and make a prompt it opened move on to the next waiting item once its answer lands (2.1).
- Sort the bots column by attention, show the bot under a click on its line and step through the column with `Alt+J` and `Alt+K` (2.5).
- Mark a bot `new` while its last run ended after the run last seen for it, count those bots on the Activity tab and clear the mark when the bot is shown (2.4).
- Ring once per new waiting item by id, naming bot and question, add a failed-run kind behind `--bell-failed` and Kitty's OSC 99 (2.6).
- Lead footer line 1 with the selected row's action and list `Ctrl+C exit` in help only (2.7), and draw a markdown link as its text then its target.
- Draw the `✓ <bot> done` finish line on every tab: a chat send that ends names its bot at once, every poll reads Activity, and one run is named once (coordinator ruling on the BOT-070 and BOT-075 reruns).

### Out of Scope
- 2.2's runtime half (`reason` and `detail` on activity rows, the contract bump, `bots activity --explain`) and its drawing, which is item 3.1 - runtime files and child 007's visual item.
- 2.3's `bots runs show` and the run viewer - the screen half needs the verb, so both go to child 005 and a later crate round.
- 2.8's cross-identity count - a runtime payload field, handed to child 005 with the screen flag.
- Block quotes, tables, rules and task items in a reply - a visual treatment, child 007's direction B per Q151.
- Child 005's stop verb in the command menu and its now-doing line - 005 has not started, so a later crate round builds them.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `runtime/bots-tui/src/state/attention.rs` | Create | Waiting items, next item, attention order, unseen runs, shown bot |
| `runtime/bots-tui/src/update/attention_tests.rs` | Create | The reducer-level tests of every key and click |
| `runtime/bots-tui/src/keys/{mod,shell,chat,overlay,lists}.rs` | Modify | The new actions, rows, condition and footer lead rule |
| `runtime/bots-tui/src/update/{mod,lists,overlay}.rs` | Modify | The handlers, the sidebar click and the move-on after an answer |
| `runtime/bots-tui/src/components/{sidebar,tab_bar,footer_keys}.rs` | Modify | Attention order, `new`, Activity count, footer lead |
| `runtime/bots-tui/src/{app,notify_osc,lib,model}.rs` | Modify | Notices by id, failed kind, `--bell-failed`, OSC 99, `runId` |
| `runtime/bots-tui/src/text/markdown.rs` | Modify | A link draws its text then its target |
| `runtime/bots-tui/src/update/{reads,chat}.rs` | Modify | Activity read on every tab, the finish line from a chat send, one window per run |
| `runtime/bots-tui/tests/*`, `runtime/bots-tui/design/*.md`, `tests/golden/*.txt` | Modify | Pinned frames, goldens and expectations |
| `USER-GUIDE.md`, `ARCHITECTURE.md`, `skilled-bot-status/references/terminal-screen.md`, `runtime/bots-tui/README.md`, `feature-catalog/terminal-screen/terminal-screen.md` | Modify | The changed behaviour |
| `manual-testing-playbook/` | Create and modify | BOT-100 to BOT-105, the index, and BOT-070 and BOT-075 reworked for both executors |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | `Alt+N` opens the next waiting item from any tab and wraps, and a prompt it opened moves on after a landed answer | `alt_n_opens_the_next_waiting_item_from_anywhere` and `a_landed_answer_moves_on_only_after_the_next_key` pass, and BOT-100 passes on both executors |
| REQ-002 | The bots column draws in attention order, and a click on a bot line, `Alt+J` and `Alt+K` show a bot | `the_bots_column_sorts_by_attention` and `a_click_or_alt_j_k_selects_a_bot` pass, and BOT-101 passes on both executors |
| REQ-003 | A run that ended after the run last seen marks its bot `new` and counts on the Activity tab until the bot is shown | `an_unseen_run_counts_on_the_activity_tab_until_its_bot_is_shown` passes, and BOT-102 passes on both executors |
| REQ-004 | A notice rings once per new waiting item by id and names bot and question, a failed run rings under `--bell-failed` and Kitty gets OSC 99 | the four notice tests in `tests/end_to_end.rs` pass, and BOT-103 passes on both executors |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-005 | Footer line 1 leads with the selected row's action and line 2 names one exit key | `the_footer_leads_with_the_selected_rows_action` passes, and BOT-104 passes on both executors |
| REQ-006 | A markdown link in a reply draws its text then its target | `a_link_draws_its_text_then_its_target` and `markdown_link_draws_its_text_then_its_target` pass, and BOT-105 passes on both executors |
| REQ-007 | Every changed frame, golden and doc matches the code | the whole crate suite, fmt, clippy and the playbook validator pass |
| REQ-008 | The `✓ <bot> done` finish line draws on every tab and holds one window per run | `the_finish_line_draws_on_the_chat_tab` and `a_finished_send_holds_its_window_once` pass, and BOT-070 and BOT-075 pass on both executors |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `cargo test --locked` over the crate passes with more tests than the 1101 the head before this child passed.
- **SC-002**: `evidence/scenario-runs.md` holds a PASS row for the stub and the external executor of each of BOT-070, BOT-075 and BOT-100 to BOT-105, and no FAIL row.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The status payload's `lastRun.runId` | Without it no run reads as unseen | The field is optional, so an older payload marks nothing and draws as before |
| Risk | A prompt that moves on after an answer could take a stray `y` as an answer to the next item | High | Only a prompt `Alt+N` opened moves on, the new prompt opens idle, and `y` still needs the whole question in view |
| Risk | Dropping `Ctrl+C exit` from the footer hides a quit key | Low | Help still lists it and both keys still quit on a second press |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The attention sort and the unseen check read only the payloads in memory, so a frame starts no process and reads no file.

### Security
- **NFR-S01**: A notice carries only this screen's own items and bots, so another repository's question never reaches the desktop.

### Reliability
- **NFR-R01**: A payload without `runId` marks nothing unseen and draws as before.

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: `Alt+N` with nothing waiting opens nothing and the status row reads `nothing waits on you`.
- Maximum input: a read that brings several new items posts one notice naming the first and `(+<n> more)`.
- Failure path: an answer that is refused keeps its prompt open as before, and only a landed answer moves on.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 15/25 | About 900 lines across 25 crate files plus docs and six scenarios |
| Risk | 8/25 | Key table, footer and notice changes, all screen-only |
| Research | 6/20 | Each item confirmed against the code before it was built |
| **Total** | **29/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None blocks this child. The handed-off halves are named under Out of Scope.
<!-- /ANCHOR:questions -->

---
