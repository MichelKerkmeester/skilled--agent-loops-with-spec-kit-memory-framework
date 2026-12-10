---
title: "Implementation Summary"
description: "Build record for build set G of the bots refinement research: one in-flight-aware waiting count, PgUp and PgDn from the composer and Alt+T on the Inbox tab, with the cargo results that proved them."
trigger_phrases:
  - "screen cues implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/009-screen-cues"
    last_updated_at: "2026-12-10T13:39:08Z"
    last_updated_by: "dispatched-worker"
    recent_action: "Build finished, tests run, golden files regenerated and reviewed"
    next_safe_action: "Commit the twelve files this phase changed"
    blockers:
      - "Two pty_smoke tests fail on this branch at the baseline and stay outside this phase's file list"
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "build-009-screen-cues"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions:
      - "An answer in flight moves to Closed and loses its needs-you mark, built as planned"
      - "The terminal title keeps its cached count until the next Inbox read, accepted"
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
| **Spec Folder** | 009-screen-cues |
| **Status** | Complete |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

One predicate now answers "does this item still wait on an answer" for every screen surface, and the composer and the Inbox tab gained the two keys the request named.

### Phase 9: screen-cues

`attention::waiting` became `pub(crate)` and the `state` module re-exported it, because the `attention` module is private and a component cannot name it. The Inbox row mark (`inbox_row::is_open`) and the tab bar count (`status::open_count`) both read it now, so an answer that is out stops counting in the tab bar, stops marking its row and stops filling the detail page's open ask, all on the same draw. The chat status line and Alt+N already walked `waiting_items`, so those two needed no change.

`CHAT_ROWS` gained two `Context::Chat` rows for PageUp and PageDown under `When::Typing`, and the Typing arm of `chat_action` gained the branch that calls `scroll_page`. A page key therefore scrolls the transcript while the composer keeps focus, and the draft and the caret keep their values.

`SHELL_ROWS` gained one `Context::Inbox` row for `Alt('t')` mapped to `Action::OpenThemes`, directly after the Main row. The Inbox stack is `[Inbox, List]`, so the Main row never resolved there before. The key now opens the theme list on Inbox and the Inbox command menu lists it.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs` | Modified | `waiting` made `pub(crate)` with a note on why every surface reads it, and the unit test `open_count_ignores_an_answer_in_flight` added |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs` | Modified | `pub(crate) use attention::waiting` beside the existing `history_preview` re-export |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs` | Modified | `is_open` returns `waiting(state, item)`, and the `ItemState` import moved into the test module where its one remaining use lives |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs` | Modified | `open_count` filters on `waiting`, and the dropped `ItemState` import left the `use` list |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | Modified | Two `Context::Chat` rows for PageUp and PageDown under `When::Typing` with `FooterLine::Help` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | Modified | The Typing arm of `chat_action` calls `scroll_page` for PageUp and PageDown and touches nothing else |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs` | Modified | The `Context::Inbox` row for `Alt('t')` to `Action::OpenThemes`, after the Main row so `SHELL_SPLIT` stays 11 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/tests.rs` | Modified | Pinned counts moved to 68 shell rows, 61 chat rows and 50 Chat-context rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | Modified | Reducer test `composer_page_keys_scroll_and_keep_the_draft` beside tx_26 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes.rs` | Modified | Reducer test `alt_t_opens_the_theme_list_on_inbox` beside the theme tests |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/keys.txt` | Regenerated | Three added rows and the renumbered indexes after them |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/panels.txt` | Regenerated | The Inbox help line for `Alt+T theme` and the palette entries that list it, with the row shifts they cause |

`tests/golden/chat.txt` was not regenerated, because no composer frame changed. That was the conditional row in the spec's file table and the condition did not hold.
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

1. The baseline cargo run came first and it was not green. Two `pty_smoke` tests, `tx_15_ctrl_g_edits_the_draft_in_editor_and_leaves_no_file` and `tx_26_mouse_capture_by_default_off_under_no_mouse_and_the_wheel_moves_a_row`, failed before any edit. They reproduce when run alone, and every file they exercise (`src/lib.rs`, `src/event.rs`, `src/update/mod.rs`, `tests/pty_smoke.rs`) carried no working-tree diff, so they belong to this branch and not to this phase. `tests/pty_smoke.rs` is outside the spec's file table, so the build left them alone and reports them instead.
2. The three source changes went in first: the predicate, the re-export that lets a component name it and the two counts routed through it. Each was checked with a `cargo build`, which stayed warning free after the unused `ItemState` import moved.
3. The unit test came next, then the two key rows and the Typing branch, then the two reducer tests. Each test was run alone with its own name filter before the next change started.
4. The pinned counts moved last, then the golden files were regenerated once and read before they were accepted.
5. The golden diff was reviewed by stripping the leading index from every `keys.txt` line and diffing the rest. That left three added rows and no changed row text. The `panels.txt` diff holds one new help line per Inbox help frame, one new palette row per Inbox menu frame, the `1 of 16` to `1 of 17` count and the row shifts those two cause.
6. The ephemeral id scan ran over the added source lines and found nothing.
7. The packet validation ran last. The first run failed on two generated metadata fields that the doc edits made stale, so `repair-derived.cjs --apply` re-derived the graph metadata and the second run passed with no error and no warning.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Route `is_open` and `open_count` through the existing `waiting` predicate instead of writing a third predicate | One predicate keeps the tab bar count, the Inbox mark and Alt+N from disagreeing about one item again. |
| Re-export `waiting` from the `state` module for the component | The `attention` module is private to `state`, so the component cannot name it without a re-export. |
| Add the PageUp and PageDown rows under `When::Typing` and reuse `Action::PageUp` and `Action::PageDown` | The Typing arm dropped both keys, and a new action would open a second scroll path beside `scroll_page`. |
| Call `scroll_page` from the Typing arm rather than copy the mode swap in `transcript_search_key` | The scroll helpers read the size and the transcript alone, so the swap would buy nothing, and a straight call is the smaller change. |
| Insert the two Chat rows directly after the Main PageDown row, as the spec and the task named | The spec gave that line, and the row order within the Chat rows is not asserted anywhere. |
| Insert the Inbox Alt+T row after the Main row, which sits past `SHELL_SPLIT` | The split index stays at 11, so the existing split test keeps its meaning. |
| Put the two Typing rows and the Inbox Alt+T row on `FooterLine::Help` | The footer lines keep their text, so only the help lists, the palette and the golden key table change. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Command | Result |
|-------|---------|--------|
| Baseline suite | `cargo test --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` | Every binary before `tests/pty_smoke.rs` reported `0 failed`, that one reported `35 passed; 2 failed`, and the run stopped there. Both cases fail alone too |
| Pinned counts found | `rg -n "SHELL_ROWS.len\(\), 67\|CHAT_ROWS.len\(\), 59" .../src/keys/tests.rs` | Two lines, at 347 and 879 |
| Predicate made visible | `rg -n "pub\(crate\) fn waiting" .../src/state/attention.rs` | One line, at 46 |
| Re-export added | `rg -n "pub\(crate\) use attention::waiting" .../src/state/mod.rs` | One line, at 66 |
| Inbox mark routed | `rg -n "waiting\(state, item\)" .../src/components/inbox_row.rs` | One line, at 56 |
| Count routed | `rg -n "waiting\(state, item\)" .../src/state/status.rs` | One line, at 153 |
| Unit test | `cargo test ... open_count_ignores_an_answer_in_flight` | `1 passed; 0 failed` for the library unit tests |
| Chat row count | `grep -c 'context: Context::Chat' .../src/keys/chat.rs` | 50 |
| Composer page test | `cargo test ... --test chat composer_page_keys_scroll_and_keep_the_draft` | `1 passed; 0 failed` |
| Inbox row count | `grep -c "Key::Alt('t')" .../src/keys/shell.rs` | 2 |
| Inbox Alt+T test | `cargo test ... --test panes alt_t_opens_the_theme_list_on_inbox` | `1 passed; 0 failed` |
| Pinned count tests | `cargo test ... keys::tests` | `30 passed; 0 failed` |
| Golden regeneration | `BOTS_GOLDEN_WRITE=1 cargo test ... --test golden` | `8 passed; 0 failed`, then `git diff --stat` over `tests/golden` listed `keys.txt` and `panels.txt` alone |
| Golden check without the variable | `cargo test ... --test golden` | `8 passed; 0 failed` |
| Ephemeral id scan | `git diff -U0 -- .../src \| rg -n "^\+.*(C14\|C15\|C16\|screen-cues)"` | No line, `rg` exit status 1 |
| Full suite from the final state | `cargo test --no-fail-fast --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` | Every binary green except `pty_smoke`, which holds the same two pre-existing failures, so the delta is zero new failures |
| Scope of the change | `git status --short -- .../bots-tui` | Every path this phase touched sits in the spec's file table |
| Packet validation, first run | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues --strict` | `RESULT: FAILED` with two errors, both generated metadata left stale by the doc edits: `SOURCE_FINGERPRINT_MISMATCH` and a `description` drift in `graph-metadata.json` |
| Generated metadata repair | `node .skilled/skills/system-spec-kit/runtime/cli/spec/repair-derived.cjs --folder specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues --apply` | `repaired=1 failed=0`, one change, the re-derived graph metadata |
| Packet validation | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues --strict` | `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED` |

The one verify clause this phase could not satisfy is the `0 failed` on every `test result:` line, which the two pre-existing `pty_smoke` failures block. The whole-suite gate is therefore read as a comparison with the baseline, not as zero failures: the same two cases failed before the first edit and after the last one, and no other line moved off `0 failed`.
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **An answer in flight leaves the Waiting group.** Routing `is_open` through `waiting` moves the in-flight row to the Closed group, removes its needs-you mark and changes what the detail page shows until the answer lands. `spec.md` section 7 records the operator's decision to build it this way.
2. **The terminal title keeps the last count.** The title reads the cached `state.open_count`, which `src/update/reads.rs` refreshes only on an Inbox read. `spec.md` section 7 records the accepted lag until the next poll.
3. **Two `pty_smoke` tests fail on this branch.** `tx_15_ctrl_g_edits_the_draft_in_editor_and_leaves_no_file` and `tx_26_mouse_capture_by_default_off_under_no_mouse_and_the_wheel_moves_a_row` failed before the first edit of this phase and still fail. The files they exercise carry no diff from this phase, and `tests/pty_smoke.rs` is outside the spec's file table, so they are reported rather than repaired here.
<!-- /ANCHOR:limitations -->

---
