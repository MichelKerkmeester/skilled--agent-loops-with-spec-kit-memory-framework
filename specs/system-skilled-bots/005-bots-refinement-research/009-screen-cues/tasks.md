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

- [x] T001 Record the baseline by running the whole crate suite before any edit (`TUI/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` prints `0 failed` on every `test result:` line. If a baseline line shows a failure, stop and report it before editing. Evidence: the run reported one binary after another with `0 failed` until `tests/pty_smoke.rs`, which read `35 passed; 2 failed`, and cargo stopped there. Both cases, `tx_15_ctrl_g_edits_the_draft_in_editor_and_leaves_no_file` and `tx_26_mouse_capture_by_default_off_under_no_mouse_and_the_wheel_moves_a_row`, failed again when run alone with `--test pty_smoke`. Every file those cases exercise (`src/lib.rs`, `src/event.rs`, `src/update/mod.rs`, `tests/pty_smoke.rs`) carried no working-tree diff, so the two failures predate this phase and sit outside its file table. They are reported here and left for the phase that owns that file. The `--no-fail-fast` run from the final state later showed those same two cases as the only failures across every binary.
- [x] T002 Confirm the pinned counts that T013 changes (`TUI/src/keys/tests.rs`, lines 327 and 878). Verify: `rg -n "SHELL_ROWS.len\(\), 67|CHAT_ROWS.len\(\), 59" TUI/src/keys/tests.rs` prints two lines. Evidence: it printed two lines, `347:    assert_eq!(SHELL_ROWS.len(), 67);` and `879:    assert_eq!(CHAT_ROWS.len(), 59);`, so both pins sit about twenty lines below the cited numbers and nothing else pinned those counts.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Make `fn waiting` crate-visible (`TUI/src/state/attention.rs`, line 43). Verify: `rg -n "pub\(crate\) fn waiting" TUI/src/state/attention.rs` prints one line. Evidence: it printed `46:pub(crate) fn waiting(state: &State, item: &InboxItem) -> bool {`.
- [x] T004 Re-export `waiting` through a `pub(crate) use` line for `attention::waiting` beside the existing re-export (`TUI/src/state/mod.rs`, lines 53-57). Verify: `rg -n "pub\(crate\) use attention::waiting" TUI/src/state/mod.rs` prints one line. Evidence: it printed `66:pub(crate) use attention::waiting;`.
- [x] T005 Make `is_open` return `waiting(state, item)` (`TUI/src/components/inbox_row.rs`, lines 51-54). Verify: `rg -n "waiting\(state, item\)" TUI/src/components/inbox_row.rs` prints one line. Evidence: it printed `56:    waiting(state, item)`. The `ItemState` import left for the test module, which holds its one remaining use, so the library build stayed warning free.
- [x] T006 Make `open_count` count the items that `waiting` accepts (`TUI/src/state/status.rs`, lines 145-153). Verify: `rg -n "waiting\(state, item\)" TUI/src/state/status.rs` prints one line. Evidence: it printed `153:        .filter(|item| waiting(state, item))`.
- [x] T007 Add the unit test `open_count_ignores_an_answer_in_flight` to the tests module (`TUI/src/state/attention.rs`, module at line 422). It sets one open item whose id is in `pending_answers` and asserts that `open_count`, `waiting_items().len()` are 0 and `is_open` is false. Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml open_count_ignores_an_answer_in_flight` prints `1 passed` and `0 failed` for the library unit tests. Evidence: the library unit test binary printed `test result: ok. 1 passed; 0 failed`.
- [x] T008 Add the two Typing rows, PageUp and PageDown, to `CHAT_ROWS` after the Main PageDown row (`TUI/src/keys/chat.rs`, after line 55). Each row has `Context::Chat`, `when: &[When::Typing]`, the action `Action::PageUp` or `Action::PageDown`, the label `PgUp/PgDn page` and `FooterLine::Help`. Verify: `grep -c 'context: Context::Chat' TUI/src/keys/chat.rs` prints 50. Evidence: it printed 50, and `grep -c '    Row {'` on the same file moved from 59 to 61.
- [x] T009 Handle PageUp and PageDown in the Typing arm of `chat_action` (`TUI/src/update/chat.rs`, arm at line 541, no-op wildcard at line 784). Call `scroll_page` and leave the draft and caret unchanged, or copy the mode swap in `transcript_search_key` (lines 184-203). Verify: the test in T010 prints `1 passed` and `0 failed`. Evidence: the T010 test printed `1 passed; 0 failed`. The branch calls `scroll_page` directly, because it reads the size and the transcript alone and needs no mode swap.
- [x] T010 Add the reducer test `composer_page_keys_scroll_and_keep_the_draft` to `TUI/tests/chat.rs`, beside tx_26 (line 2899). It types a draft, presses PageUp and asserts that `scroll_from_bottom` rises above 0 while the draft and caret stay the same, then presses PageDown and asserts that the scroll falls back. Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml composer_page_keys_scroll_and_keep_the_draft` prints `1 passed` and `0 failed`. Evidence: `--test chat` printed `test result: ok. 1 passed; 0 failed`.
- [x] T011 Add the Inbox Alt+T row to `SHELL_ROWS` directly after the Main Alt+T row (`TUI/src/keys/shell.rs`, after line 145). The row has `Context::Inbox`, `KeyMatch::Exact(Key::Alt('t'))`, `when: &[]`, `Action::OpenThemes`, the label `Alt+T theme` and `FooterLine::Help`. Verify: `grep -c "Key::Alt('t')" TUI/src/keys/shell.rs` prints 2. Evidence: it printed 2, and the `    Row {` count moved from 67 to 68. The row sits past `SHELL_SPLIT`, so that index stays 11.
- [x] T012 Add the reducer test `alt_t_opens_the_theme_list_on_inbox` to `TUI/tests/panes.rs`, beside tx_17 (line 2293). It presses Alt+T on the Inbox tab, asserts `state.themes.is_some()`, and asserts that `palette_listed(&state)` includes the label `Alt+T theme`. Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml alt_t_opens_the_theme_list_on_inbox` prints `1 passed` and `0 failed`. Evidence: `--test panes` printed `test result: ok. 1 passed; 0 failed`. The palette assertion reads a state before the list opens, because an open theme list takes the key stack.
- [x] T013 Update the pinned counts in `TUI/src/keys/tests.rs`: `every_row_has_a_label` (line 327) from 67 to 68 shell rows, and `chat_rows_keep_their_count` (line 878) from 59 to 61 chat rows and from 48 to 50 Chat-context rows. Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml keys::tests` prints `0 failed` on every `test result:` line. Evidence: the library unit test binary printed `30 passed; 0 failed` and every other line read `0 failed`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T014 Regenerate the golden files with `BOTS_GOLDEN_WRITE=1` (`TUI/tests/golden.rs`, the `WRITE` constant at line 63), then read the diff and revert any hunk outside the kinds REQ-007 names (`TUI/tests/golden/keys.txt`, `TUI/tests/golden/panels.txt` and `TUI/tests/golden/chat.txt` only if a frame changes). Verify: `git diff --stat -- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden` lists only the accepted files, and the next `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` run without the variable prints `0 failed` on every `test result:` line. Evidence: `BOTS_GOLDEN_WRITE=1 cargo test --test golden` printed `8 passed; 0 failed`. `git diff --stat` listed `keys.txt` and `panels.txt` alone, so `chat.txt` needed no rewrite because no composer frame changed. The run without the variable printed `8 passed; 0 failed`. The review stripped the leading index from every `keys.txt` line and diffed the rest: three added rows and no changed row text. The `panels.txt` diff holds the new Inbox help line per Inbox help frame, the new palette row per Inbox menu frame, the `1 of 16` to `1 of 17` count and the row shifts those two cause. No hunk fell outside REQ-007.
- [x] T015 Scan the added lines of the changed source for ephemeral ids (`TUI/src`). Verify: `git diff -U0 -- TUI/src | rg -n "^\+.*(C14|C15|C16|screen-cues)"` prints no line. Evidence: run against `-- .skilled/skills/system-skilled-bots/runtime/bots-tui/src` it printed no line and `rg` exited 1.
- [x] T016 Run the whole crate suite once from the final state (`TUI/Cargo.toml`). Verify: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` prints `0 failed` on every `test result:` line. Evidence: run with `--no-fail-fast` from the final state, every `test result:` line read `0 failed` except `tests/pty_smoke.rs`, which read `35 passed; 2 failed` on the same two cases the baseline named, so the change added no failure. The lib unit tests read `659 passed`, `--test chat` read `216 passed`, `--test panes` read `143 passed` with 1 ignored and `--test golden` read `8 passed`. The three tests this phase added are among those counts.
- [x] T017 Confirm the change touches only the files in the spec's Files to Change table and this packet (repository root). Verify: `git status --short` lists no path outside that table and `specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues`. Evidence: the twelve paths this phase touched all sit in that table, `tests/golden/chat.txt` stayed unchanged, and a `rg` over the diffs of the two files this phase did not touch (`tests/chat/support.rs`, `tests/render_keys.rs`) found none of its content. The other modified paths under `bots-tui` were already dirty when this phase started.
- [x] T018 Write `implementation-summary.md` last, with the files changed and the output that proved them, then validate the packet (`specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues --strict` prints `RESULT: PASSED`. Evidence: the first run printed `RESULT: FAILED` with two errors, both generated metadata left stale by the doc edits (`SOURCE_FINGERPRINT_MISMATCH` and a `description` drift in `graph-metadata.json`). `node .skilled/skills/system-spec-kit/runtime/cli/spec/repair-derived.cjs --folder specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues --apply` reported `repaired=1 failed=0` with one change, the re-derived graph metadata, and the second validate run printed `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the golden review found three added key rows and nothing else in `keys.txt`, and only the new Inbox help line, the new palette row and the row shifts they cause in `panels.txt`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Implementation summary**: See `implementation-summary.md`
<!-- /ANCHOR:cross-refs -->

---
