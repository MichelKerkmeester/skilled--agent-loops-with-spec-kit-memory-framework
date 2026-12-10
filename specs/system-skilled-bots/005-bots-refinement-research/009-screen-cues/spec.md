---
title: "Feature Specification: Phase 9: screen-cues"
description: "Build set G of the bots refinement research: one needs-you count that leaves out an answer in flight (C14), PgUp and PgDn that scroll from the composer (C15) and Alt+T on the Inbox tab (C16)."
trigger_phrases:
  - "screen cues"
  - "phase 9 screen cues"
  - "one waiting count"
  - "pgup while typing"
  - "alt t on inbox"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 9: screen-cues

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
| **Phase** | 9 of 10 |
| **Predecessor** | 008-docs-and-router |
| **Successor** | 010-terminal-polish |
| **Handoff Criteria** | The one `cargo test` run passes with the golden files reviewed, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 9** of the build phases that implement the 20 combined bots recommendations and the terminal app polish observations. It builds change set G of `research/combined-synthesis.md` (section 4), with items C14, C15 and C16 from section 3.

**Scope Boundary**: Three screen cues in the terminal app at `TUI/`, where `TUI` means `.skilled/skills/system-skilled-bots/runtime/bots-tui`. No CLI, command asset, skill doc or parent spec change.

**Dependencies**:
- `006-answer-send-safety` also edits `TUI/src/update/chat.rs` (change set D), so this phase lands after it or rebases onto it.

**Deliverables**:
- One predicate, `waiting`, that the tab bar count and the Inbox needs-you mark both read.
- Two composer rows for PgUp and PgDn, and their branch in the Typing arm.
- One Inbox row for Alt+T.
- Reducer and unit tests, updated pinned counts and reviewed golden files.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement

Three screen cues disagree with what the user can do.

With one answer in flight, the tab bar still counts it as an open item and the Inbox row keeps its needs-you mark, while the chat status line and Alt+N say nothing waits. The screen shows a question that the rest of the screen says is already answered.

A user typing a reply sees the scroll marker, such as `↑ 12 lines above · PgUp`, presses PgUp and nothing moves. The paging keys only scroll once the composer loses focus.

Alt+T opens the theme list on Activity, Routines and the chat transcript. On Inbox it does nothing, and the Inbox command menu has no theme entry either.

### Purpose

One answer in flight counts as not waiting on every screen surface, the composer pages the transcript and Alt+T opens the theme list on Inbox as it does on the other tabs.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

The counts below are the rows the key tables hold today. The tests in `TUI/src/keys/tests.rs` pin the same numbers.

```text
$ cd .skilled/skills/system-skilled-bots/runtime/bots-tui && echo "chat.rs Row blocks: $(grep -c '    Row {' src/keys/chat.rs)" && echo "chat.rs Chat context: $(grep -c 'context: Context::Chat' src/keys/chat.rs)" && echo "chat.rs Main context: $(grep -c 'context: Context::Main' src/keys/chat.rs)" && echo "shell.rs Row blocks: $(grep -c '    Row {' src/keys/shell.rs)"
chat.rs Row blocks: 59
chat.rs Chat context: 48
chat.rs Main context: 11
shell.rs Row blocks: 67
```

The in-flight behavior is read from code, with the line citations in `plan.md`. This planning phase ran no cargo command, because a build writes `target/` inside `bots-tui`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Make `waiting` crate-visible and route `is_open` and `open_count` through it, so an answer in flight counts as not waiting in the tab bar, the Inbox row and the status count.
- Add two Typing rows for PgUp and PgDn that scroll the transcript and leave the draft and caret alone.
- Add one Inbox row for Alt+T, so the theme list opens on Inbox and the Inbox command menu lists it.
- Update the pinned row counts and regenerate the golden key and panel files after each change is reviewed.

### Out of Scope
- The chat status line and Alt+N counts: both already count `waiting_items`, so they need no change.
- The terminal title count: it reads the cached `open_count` from the last Inbox read. Section 7 records the operator's decision to accept the lag until the next poll, so this build does not change it.
- Phase 006 (answer drafts and send notices) and phase 010 (terminal polish): other build sets own them.
- Any new action, key or footer line beyond the three named rows: the request names two Typing rows and one Inbox row, and the footer keeps its lines.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `TUI/src/state/attention.rs` | Modify | Make `fn waiting` `pub(crate)` (line 43) and add the in-flight unit test to its tests module (line 422). |
| `TUI/src/state/mod.rs` | Modify | Re-export `waiting` through a `pub(crate) use` line for `attention::waiting`, because `mod attention` is private and the component cannot reach it. |
| `TUI/src/components/inbox_row.rs` | Modify | Make `is_open` (lines 51-54) return `waiting(state, item)`. |
| `TUI/src/state/status.rs` | Modify | Make `open_count` (lines 145-153) count the items that `waiting` accepts. |
| `TUI/src/keys/chat.rs` | Modify | Add two `Context::Chat` rows, PageUp and PageDown, under `When::Typing` after line 55, with `FooterLine::Help`. |
| `TUI/src/update/chat.rs` | Modify | Give the Typing arm of `chat_action` (line 541) a PageUp and PageDown branch that scrolls the transcript and leaves the draft and caret alone. |
| `TUI/src/keys/shell.rs` | Modify | Add a `Context::Inbox` row for `Alt('t')` mapped to `Action::OpenThemes`, directly after the Main row at lines 137-145. |
| `TUI/src/keys/tests.rs` | Modify | Update `every_row_has_a_label` (shell rows 67 to 68, line 327) and `chat_rows_keep_their_count` (chat rows 59 to 61 and Chat-context rows 48 to 50, line 878). |
| `TUI/tests/chat.rs` | Modify | Add a reducer test for PgUp and PgDn from a focused composer, beside tx_26 (line 2899). |
| `TUI/tests/panes.rs` | Modify | Add a reducer test for Alt+T on Inbox, beside tx_17 (line 2293). |
| `TUI/tests/golden/keys.txt` | Regenerate | Renumbered key-table indexes and the new Chat and Inbox rows. Regenerate with `BOTS_GOLDEN_WRITE=1` only after review. |
| `TUI/tests/golden/panels.txt` | Regenerate | Help and palette frames that list the new rows. Review before regenerating. |
| `TUI/tests/golden/chat.txt` | Regenerate (conditional) | Only if a composer frame changes. |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | `open_count` and `waiting_items` agree on an answer in flight. | With one open item whose id is in `pending_answers`, `open_count(&state)` and `waiting_items(&state).len()` both return 0. A unit test in `TUI/src/state/attention.rs` asserts both. |
| REQ-002 | The Inbox row stops marking an answer in flight as open. | `is_open` returns the value of `waiting` for that item. The same unit test asserts `is_open` is false, and `rg -n "waiting\(state, item\)" TUI/src/components/inbox_row.rs` prints one line. |
| REQ-003 | PgUp and PgDn scroll the transcript from a focused composer and leave the draft alone. | A reducer test in `TUI/tests/chat.rs` types a draft, presses PgUp and asserts `scroll_from_bottom` rises above 0 with the draft and caret unchanged. It then presses PgDn and asserts the scroll falls back. |
| REQ-004 | Alt+T on the Inbox tab opens the theme list. | A reducer test in `TUI/tests/panes.rs` presses Alt+T on Inbox and asserts `state.themes.is_some()`. |
| REQ-005 | The one cargo test run passes. | `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` prints `0 failed` on every `test result:` line. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-006 | The Inbox command menu lists the Alt+T row. | The test for REQ-004 also asserts that `palette_listed(&state)` on Inbox includes the label `Alt+T theme`. |
| REQ-007 | The pinned counts and the golden files change only where the new rows require. | `TUI/src/keys/tests.rs` asserts 61 chat rows with 50 Chat-context rows and 68 shell rows. The golden diff holds only renumbered key-table indexes, the new Chat and Inbox rows and the Help or palette lines that list them. |
| REQ-008 | No added source line carries a change-set id or a phase number. | The diff of `.skilled/skills/system-skilled-bots/runtime/bots-tui/src` adds no line that names C14, C15, C16 or screen-cues. The check reads added lines only, because `Tier::C16` already exists in the crate. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: One `cargo test` run passes with the new unit and reducer tests and the updated pins, and every `test result:` line reads `0 failed`.
- **SC-002**: With one answer pending, `open_count` and `waiting_items().len()` are both 0, so the tab bar count, the chat status line and Alt+N agree.
- **SC-003**: PgUp from a focused composer scrolls the transcript, and the draft is the same before and after.
- **SC-004**: Alt+T on Inbox opens the theme list, and the Inbox command menu lists the Alt+T row.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `006-answer-send-safety` also edits `TUI/src/update/chat.rs` (change set D). | If 006 has not landed, the Typing arm edit conflicts with its changes. | Land 006 first or rebase onto it, then rerun the one cargo run before this phase hands off. |
| Risk | The golden files absorb an unintended drawn change, because every key-table row after an insert moves. | High: a regenerated frame can hide a regression the change did not mean to make. | Regenerate only after the unit and reducer tests pass. Accept only the kinds REQ-007 names. Revert the file and stop on any other hunk. |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Should an answer in flight leave the Waiting group for Closed, lose its needs-you mark and let the detail page show the next open ask? Routing `is_open` through `waiting`, as the request names, causes all three. The plan builds that as written, so confirm it before the build. Decision: build as planned, so an answer in flight moves to Closed and loses its needs-you mark, operator accepted the recommended default.
- The terminal title reads the cached `state.open_count`, which `TUI/src/update/reads.rs` sets at line 214. It keeps the old count until the next Inbox read. Refresh the cache when an answer goes out, or accept the lag until the next poll? Decision: accept the lag until the next poll, operator accepted the recommended default.
<!-- /ANCHOR:questions -->

---
