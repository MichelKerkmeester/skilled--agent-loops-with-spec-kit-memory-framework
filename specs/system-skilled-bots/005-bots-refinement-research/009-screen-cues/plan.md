---
title: "Implementation Plan: Phase 9: screen-cues"
description: "Routes one in-flight-aware waiting predicate into the tab bar count and the Inbox mark, adds two composer rows for PgUp and PgDn and one Inbox row for Alt+T in the Rust bots terminal app."
trigger_phrases:
  - "screen cues plan"
  - "one waiting count plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 9: screen-cues

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust 2021, crate `bots-tui`, `rust-version` 1.92 |
| **Framework** | ratatui 0.30 with crossterm 0.29, an Elm-style reducer (`update` over `Msg`) |
| **Storage** | None. The screen reads the inbox payload the CLI writes and changes no stored state |
| **Testing** | `cargo test` over the unit tests in `src/` and the integration tests in `tests/`, including the golden files in `tests/golden/` |

### Overview

Build set G adds one call site per reader and two key-table row groups. It makes `attention::waiting` crate-visible, routes `is_open` and `open_count` through it, and adds two Typing rows for PgUp and PgDn whose branch scrolls the transcript and leaves the draft alone. It also adds one Inbox row for Alt+T. The change is proven by one `cargo test` run with new unit and reducer tests, updated pinned counts and golden files regenerated after review.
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
- [ ] `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` prints `0 failed` on every `test result:` line
- [ ] Docs updated (spec/plan/tasks/implementation-summary)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern

Other: a reducer over a key table, with one predicate read at each screen surface. The paths below are relative to the repository root, and `TUI` means `.skilled/skills/system-skilled-bots/runtime/bots-tui`.

### Key Components

- **`attention::waiting`** (`TUI/src/state/attention.rs:43-47`): the one predicate for "waits on an answer", which is open, not answered from here and with no answer out. `TUI/src/state/attention.rs:51-64` (`waiting_items`) and `:68-69` (`next_needs_you`) already read it. The change makes `waiting` `pub(crate)`. The module is private (`TUI/src/state/mod.rs:8`), so the change adds a `pub(crate) use` line for `attention::waiting` beside the re-export at `TUI/src/state/mod.rs:53-57`.
- **`status::open_count`** (`TUI/src/state/status.rs:145-153`): the count the tab bar draws (`TUI/src/components/tab_bar.rs:193`). It counts open and unanswered items, so an answer in flight is counted. The change filters on `waiting`.
- **`inbox_row::is_open`** (`TUI/src/components/inbox_row.rs:51-54`): feeds the needs-you mark (`inbox_row.rs:81`), the Inbox group (`TUI/src/screens/inbox.rs:169-181`, with the check at `:173`) and the detail page's open ask (`TUI/src/components/detail_block.rs:133`, `:523`, `:593`). The change makes it return `waiting`.
- **Chat Typing rows** (`TUI/src/keys/chat.rs`): the Main PageUp and PageDown rows sit at lines 38-55 and bind only with `Context::Main`. While the composer is typing, the stack is `[Context::Chat]` (`TUI/src/state/context.rs:105`), so those rows never resolve from the composer. The change adds two `Context::Chat` rows under `When::Typing` after line 55.
- **Typing arm** (`TUI/src/update/chat.rs:541`): PageUp and PageDown have no branch here. The wildcard at line 784 returns `Vec::new()`, which is why the key does nothing today. The change adds a PageUp and PageDown branch.
- **Transcript-search remap** (`TUI/src/update/chat.rs:184-203`): the model for the new branch. It swaps the mode to Main around `apply` so that the scroll runs as it does at rest. `scroll_page` (`TUI/src/update/chat.rs:145-171`) only moves `scroll_from_bottom` through the chat scroll helpers. The build may copy the swap or call `scroll_page` from the Typing arm. Either way the draft is not touched.
- **Inbox Alt+T row** (`TUI/src/keys/shell.rs`): the Main Alt+T row sits at lines 137-145. The Inbox stack is `[Context::Inbox, Context::List]` (`TUI/src/state/context.rs:101`), so that Main row never resolves on Inbox. The Inbox rows start at line 182. The new row goes after the Main row, which sits after `SHELL_SPLIT` (`TUI/src/keys/shell.rs:626`, value 11), so the split stays at index 11. The command menu lists rows whose context is Main, Inbox or List (`TUI/src/state/palette.rs:221-226`).
- **Readers that need no change**: `TUI/src/components/chat_status.rs:75` counts `waiting_items(state)`, and `next_needs_you` walks the same list. Both already leave out an answer in flight.
- **Cached count**: `TUI/src/update/reads.rs:214` stores `open_count` in `state.open_count` on each Inbox read, and `TUI/src/app.rs:636-644` reads that cache for the terminal title. The change does not touch it, because the operator accepted the lag until the next poll (spec section 7).

### Data Flow

A key reaches `keys::resolve` with the stack that `stack_of` builds (`TUI/src/state/context.rs`). In the composer, the new Chat Typing rows match PageUp and PageDown and return `Action::PageUp` or `Action::PageDown`. `chat_action` scrolls the transcript and returns, so the draft and caret keep their values. On the Inbox tab, the new shell row sends Alt+T to `Action::OpenThemes`. Both counts run `waiting` when they draw. The tab bar calls `open_count` at draw time, and the Inbox row calls `is_open` at draw time. An answer that is in flight is therefore absent from both counts and from the Inbox mark on the next draw.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

- **Setup** records the baseline `cargo test` run and confirms the pinned counts before any edit (`tasks.md` T001 and T002).
- **Implementation** makes `waiting` crate-visible, routes `is_open` and `open_count` through it, adds the two Typing rows and their branch, adds the Inbox Alt+T row, and adds the reducer and unit tests and updates the pinned counts (`tasks.md` T003 to T013).
- **Verification** regenerates the golden files after review, scans the changed source for ephemeral ids, runs the full suite once from the final state and validates the packet (`tasks.md` T014 to T018).

Follow the ordered tasks in `tasks.md`. It owns the task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The checks are four, and all four run in the one cargo run.

- **Unit test** in `TUI/src/state/attention.rs` (REQ-001, REQ-002): one open item whose id sits in `pending_answers` (`TUI/src/state/mod.rs:315`). It asserts that `open_count` and `waiting_items(...).len()` are 0 and that `is_open` is false.
- **Reducer tests** in `TUI/tests/chat.rs` (REQ-003) and `TUI/tests/panes.rs` (REQ-004, REQ-006): PageUp from the composer scrolls and leaves the draft and caret alone, PageDown returns the scroll, and Alt+T on Inbox opens the theme list and appears in the palette listing.
- **Pinned counts** in `TUI/src/keys/tests.rs` (REQ-007): `every_row_has_a_label` at line 327 moves from 67 to 68 shell rows. `chat_rows_keep_their_count` at line 878 moves from 59 to 61 chat rows and from 48 to 50 Chat-context rows.
- **Golden files** (`TUI/tests/golden`, written by `BOTS_GOLDEN_WRITE=1`, see `TUI/tests/golden.rs:63`): the expected changes are the renumbered global indexes in `keys.txt` (rows 13 and 14 keep their text, and every later index moves by the rows inserted before it), the new Chat and Inbox rows, and the Help or palette lines that list them. Any other changed hunk blocks the phase.

Run command: `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`. Expected output: every `test result:` line ends with `0 failed`.

This planning phase ran no cargo command. A build writes `target/` inside `bots-tui`, which is outside this packet.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

- `006-answer-send-safety` (change set D) also edits `TUI/src/update/chat.rs`. Land it first, or rebase this change onto it, before the Typing arm edit (`tasks.md` T009).
- No new crate, tool or runtime. The build uses the existing `Cargo.toml` and its dependencies.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a REQ check fails after the build, or a golden hunk falls outside the kinds REQ-007 names. Revert the phase's commit. The golden files and the pinned counts revert with it. No stored state, migration or CLI change needs undoing.
<!-- /ANCHOR:rollback -->

---
