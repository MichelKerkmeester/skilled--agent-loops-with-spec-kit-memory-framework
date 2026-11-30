---
title: "Implementation Summary"
description: "Planned state of phase 9: nothing is built yet."
trigger_phrases:
  - "screen commands implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands"
    last_updated_at: "2026-11-29T18:41:04Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-009-screen-commands"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 009-screen-commands |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 9: screen-commands

The screen runs operator verbs from its command menu, filters and drills into its lists and greets a new repository with a check page. It becomes a place to act: a palette that runs those verbs, lists you can drive, a first-run page and a conversation picker.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/keys.rs`, `state.rs`, `cli.rs`, `data.rs`, `view/panes.rs`, `view/footer.rs`, `view/mod.rs` | Planned | The new keys, the list state, the palette verbs and the check page |
| `.skilled/crates/bots-tui/tests/render_keys.rs`, `panes.rs`, `chat.rs` | Planned | One named test per row |
| `.skilled/crates/bots-tui/README.md` | Planned | The key table |
| `.skilled/crates/bots-tui/design/chat-mockups.md` and its 010 packet copy | Planned | The frame change, in one commit |
| `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` and the `cli-chat` and `conversation` tests | Planned | The `chat --list` read |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Planned | The `chat --list` output |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/design/key-map-delta.md` | Unchanged | The record of the earlier approval of Q040. `016.004`'s `design/key-map.md` replaces it (Q042) |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: 9f9968b1d35a9b7af0361baeac409a0ca06cfa10

T000 confirmed on 2026-11-30 that 018.017 (merge `aa8a3bbb016`) and 018.003 (merge `abbbca6e780`) are in this base, and that 016.004's key map still holds its Approved row. The Measured Behavior checks still show the gap. `rg -n 'label: "Enter' .skilled/crates/bots-tui/src/keys.rs` now prints seven lines, at 216, 292, 365, 389, 465, 489 and 553, because 018.003 added `Enter pick` to the overlay picker. No line binds `Enter` to a drill-in on Activity or Routines, no `io_` or `ui_` row test of this child exists in the crate, no `IO-33` describe exists in the runtime tests and V-012 prints `1`.

Parked at open, with the merge that frees each: the crate wave T003 to T006 and T008 waits for 018.007. The `bots.cjs` brief of T002, the `cli-chat.vitest.ts` test that runs `bots.cjs`, T007, Z1 and Z5 wait for the surface set.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | W1 builds IO-33 alone, and T001 waits for the parity key map | The operator answered "Approve as listed (Recommended)" on 2026-11-29 (Q040) for 009's own delta. Q042 replaced that delta with the parity key map of `016.004`, which merged as `7abc37ddf0d` and reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is"), so REQ-006 passes today |
| 2 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 3 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The new keys are listed in the parity key map before the crate wave opens. It follows the approved parity key map and interaction spec of `016.004` | The crate wave opens only when the parity key map holds a row `\| **Approved** \| Met \|`. `016.004`'s `design/key-map.md` replaces 009's approved delta (Q042), and keeps every key it approved |
| Palette verbs call the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker | Each verb sits behind a confirm line |
| The first-run page draws only when the repository has no bot | The page is for a new repository, so a repository that already has a bot does not draw it |
| `bots chat <id> --list [--json]` is a read | It stays open inside a bot run |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Not run. Each fails today, because nothing is built. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W26 bound of 2 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---
