---
title: "Tasks: Phase 9: screen-cues"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "screen cues tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 9: screen-cues

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation

Paths are relative to the repository root. `TUI` is `.skilled/skills/system-skilled-bots/runtime/bots-tui`. Every `cargo test` verify clause runs the whole crate through `--manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`, and a filter name narrows it to one test.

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

- [ ] T001 Record the baseline by running the whole crate suite before any edit (`TUI/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` prints `0 failed` on every `test result:` line. If a baseline line shows a failure, stop and report it before editing.
- [ ] T002 Confirm the pinned counts that T013 changes (`TUI/src/keys/tests.rs`, lines 327 and 878). Verify: `rg -n "SHELL_ROWS.len\(\), 67|CHAT_ROWS.len\(\), 59" TUI/src/keys/tests.rs` prints two lines.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 Make `fn waiting` crate-visible (`TUI/src/state/attention.rs`, line 43). Verify: `rg -n "pub\(crate\) fn waiting" TUI/src/state/attention.rs` prints one line.
- [ ] T004 Re-export `waiting` through a `pub(crate) use` line for `attention::waiting` beside the existing re-export (`TUI/src/state/mod.rs`, lines 53-57). Verify: `rg -n "pub\(crate\) use attention::waiting" TUI/src/state/mod.rs` prints one line.
- [ ] T005 Make `is_open` return `waiting(state, item)` (`TUI/src/components/inbox_row.rs`, lines 51-54). Verify: `rg -n "waiting\(state, item\)" TUI/src/components/inbox_row.rs` prints one line.
- [ ] T006 Make `open_count` count the items that `waiting` accepts (`TUI/src/state/status.rs`, lines 145-153). Verify: `rg -n "waiting\(state, item\)" TUI/src/state/status.rs` prints one line.
- [ ] T007 Add the unit test `open_count_ignores_an_answer_in_flight` to the tests module (`TUI/src/state/attention.rs`, module at line 422). It sets one open item whose id is in `pending_answers` and asserts that `open_count`, `waiting_items().len()` are 0 and `is_open` is false. Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml open_count_ignores_an_answer_in_flight` prints `1 passed` and `0 failed` for the library unit tests.
- [ ] T008 Add the two Typing rows, PageUp and PageDown, to `CHAT_ROWS` after the Main PageDown row (`TUI/src/keys/chat.rs`, after line 55). Each row has `Context::Chat`, `when: &[When::Typing]`, the action `Action::PageUp` or `Action::PageDown`, the label `PgUp/PgDn page` and `FooterLine::Help`. Verify: `grep -c 'context: Context::Chat' TUI/src/keys/chat.rs` prints 50.
- [ ] T009 Handle PageUp and PageDown in the Typing arm of `chat_action` (`TUI/src/update/chat.rs`, arm at line 541, no-op wildcard at line 784). Call `scroll_page` and leave the draft and caret unchanged, or copy the mode swap in `transcript_search_key` (lines 184-203). Verify: the test in T010 prints `1 passed` and `0 failed`.
- [ ] T010 Add the reducer test `composer_page_keys_scroll_and_keep_the_draft` to `TUI/tests/chat.rs`, beside tx_26 (line 2899). It types a draft, presses PageUp and asserts that `scroll_from_bottom` rises above 0 while the draft and caret stay the same, then presses PageDown and asserts that the scroll falls back. Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml composer_page_keys_scroll_and_keep_the_draft` prints `1 passed` and `0 failed`.
- [ ] T011 Add the Inbox Alt+T row to `SHELL_ROWS` directly after the Main Alt+T row (`TUI/src/keys/shell.rs`, after line 145). The row has `Context::Inbox`, `KeyMatch::Exact(Key::Alt('t'))`, `when: &[]`, `Action::OpenThemes`, the label `Alt+T theme` and `FooterLine::Help`. Verify: `grep -c "Key::Alt('t')" TUI/src/keys/shell.rs` prints 2.
- [ ] T012 Add the reducer test `alt_t_opens_the_theme_list_on_inbox` to `TUI/tests/panes.rs`, beside tx_17 (line 2293). It presses Alt+T on the Inbox tab, asserts `state.themes.is_some()`, and asserts that `palette_listed(&state)` includes the label `Alt+T theme`. Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml alt_t_opens_the_theme_list_on_inbox` prints `1 passed` and `0 failed`.
- [ ] T013 Update the pinned counts in `TUI/src/keys/tests.rs`: `every_row_has_a_label` (line 327) from 67 to 68 shell rows, and `chat_rows_keep_their_count` (line 878) from 59 to 61 chat rows and from 48 to 50 Chat-context rows. Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml keys::tests` prints `0 failed` on every `test result:` line.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T014 Regenerate the golden files with `BOTS_GOLDEN_WRITE=1` (`TUI/tests/golden.rs`, the `WRITE` constant at line 63), then read the diff and revert any hunk outside the kinds REQ-007 names (`TUI/tests/golden/keys.txt`, `TUI/tests/golden/panels.txt` and `TUI/tests/golden/chat.txt` only if a frame changes). Verify: `git diff --stat -- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden` lists only the accepted files, and the next `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` run without the variable prints `0 failed` on every `test result:` line.
- [ ] T015 Scan the added lines of the changed source for ephemeral ids (`TUI/src`). Verify: `git diff -U0 -- TUI/src | rg -n "^\+.*(C14|C15|C16|screen-cues)"` prints no line.
- [ ] T016 Run the whole crate suite once from the final state (`TUI/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` prints `0 failed` on every `test result:` line.
- [ ] T017 Confirm the change touches only the files in the spec's Files to Change table and this packet (repository root). Verify: `git status --short` lists no path outside that table and `specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues`.
- [ ] T018 Write `implementation-summary.md` last, with the files changed and the output that proved them, then validate the packet (`specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Implementation summary**: See `implementation-summary.md`
<!-- /ANCHOR:cross-refs -->

---
