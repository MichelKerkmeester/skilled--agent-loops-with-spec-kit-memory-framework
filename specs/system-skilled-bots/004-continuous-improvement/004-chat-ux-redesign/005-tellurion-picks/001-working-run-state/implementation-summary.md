---
title: "Implementation Summary: Phase 1: working-run-state"
description: "A working run on the bots screen now says how long it has worked, names a quiet spell past five minutes and shows the runtime's leftover-child reason, where it used to read `now` and look healthy."
trigger_phrases:
  - "working run state implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/001-working-run-state"
    last_updated_at: "2026-12-08T12:00:00Z"
    last_updated_by: "close-out"
    recent_action: "Fixed the review gate's three suggestions and closed the phase"
    next_safe_action: "Start 002-menu-and-failure-draft"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-working-run-state"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 001-working-run-state |
| **Completed** | 2026-12-08 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A working run on the Activity tab now reads `43m` where it read `now`, and the bots column reads `Working 43m`. A run that died while its executor child still holds the bot reads `leftover-child` in the warn ink and `Needs a look` in the column, and a run whose output has been still for more than five minutes leads its progress line with `quiet 6m`.

### Phase 1: working-run-state

You can now tell from a glance at the Activity tab or the bots column how long each run has worked and whether it went quiet or died. Every value comes from the activity read the screen already polls: a working row's `at` is the run's dispatch time, its `reason` is `leftover-child` when a dead run's child holds the bot, and `progress.lastOutputAt` is the stdout log's last growth. A payload missing any of these draws the line the screen drew before: `?` for an `at` that does not parse, `Working` alone in the column, and the progress line unchanged.

The detail column and the dock draw `working · 43m`, the same age the row draws. The bots column states a working bot's age once, on its second line, and leaves the first line's edge clear above it, the way a finished run's age stands only on its second line. A bot that needs a look says no age on its second line, so its first line carries the run's age, the way an open item's age stands above its question.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs` | Modified | Adds `QUIET_MS`, `working_row` (the row `bot_working` now builds on) and `quiet_for`, with their tests |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs` | Modified | Re-exports `working_row`, `quiet_for` and `QUIET_MS` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/README.md` | Modified | Names the three new exports in the attention row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs` | Modified | `working_age` in the time column, a working row's reason in place of its progress, and the `quiet <span>` word judged once per row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | Modified | `Working <span>` and `Needs a look` on the second line, the first line's time slot to match, and the tests that pin both |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs` | Modified | Dates a working row through `activity_time`, as the dock already did |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/activity.rs` | Modified | Spells the working row's `24s` cell in its own assertion |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden.rs` | Modified | Gives the `status row working count` fixture's working rows a dispatch instant |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/lists.txt`, `tiers.txt` | Modified | Rewritten with `BOTS_GOLDEN_WRITE=1` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md` and `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md` | Modified | Regenerated by `write-frames.sh`: six `now` cells now read `24s` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The baseline suite ran green first (library `623 passed`). The state questions landed in `attention.rs`, then each component change with a test beside it, then `write-frames.sh` and the golden rewrite, the playbook search, the crate suite and clippy. The review gate then returned APPROVED with three P2 suggestions, and all three were fixed before close:

1. `activity_row.rs` read the last output's instant up to three times for one working row in one frame, past the two parses NFR-P01 allows. `activity_row_line` now judges the quiet word once and passes that judgement into `progress`, which no longer calls `quiet` itself. The drawn lines did not change.
2. `sidebar.rs` still drew `now` on a working bot's first line above `Working 43m` or `Needs a look`. A working bot's first line now leaves its edge clear, and a bot that needs a look carries its run's age there, or nothing when the start does not parse. Both read cleanly at the 26-column frame width and the 29-column test width.
3. `tests/golden.rs` built the `status row working count` fixture's working rows with no `at`, so the golden showed the `?` fallback. The rows now carry dispatch instants and the golden reads `3m` and `42s`.

Deviation from the plan: the plan listed five crate files; the change also touched `state/mod.rs`, `state/README.md`, the pane test, `tests/golden.rs` and the goldens, now listed in `plan.md` section 3. No skill document needed an update: the playbook search found no leaf quoting a changed cell. The screen is a terminal UI, so there is no browser test; the frame tests and the regenerated frames stand in for it. Next: 002-menu-and-failure-draft.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| `QUIET_MS` is five minutes | It is a third of the executor's default 900-second timeout, so a quiet run is named while most of its budget is left. It is thirty times the ten-second quiet poll and ten times `FRESH_MS`, so a late read alone never calls a run quiet. |
| A run with no output yet is never called quiet | Several executor kinds print nothing until they end, and the existing `no output yet` already says it. |
| The warnings reuse the `flag_stale` role | It is the one ink the sheet keeps for a reading not to be trusted as it stands, so the dead-run word and the quiet word need no new colour and read the same on every tier. |
| The word is `quiet`, never `stalled` | An executor can think or wait on one tool call that long, and the row keeps its working glyph, so the screen names the silence without judging the run. |
| The bots column states a working bot's age once | The second line's `Working 43m` carries it, so a first-line age above it would say the same span twice; `Needs a look` says no age, so the first line carries the run's age there. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Review gate (post-execution) | APPROVED, advisory score 93/100, no P0 or P1; the three P2 suggestions are fixed as listed above |
| `cargo test --release --locked --manifest-path C/Cargo.toml 2>&1 \| grep -E '^test result\|FAILED\|panicked'` | PASS: 16 `test result: ok` lines, library `633 passed; 0 failed`, no `FAILED` or `panicked` line; exit 0 |
| `cargo clippy --release --locked --manifest-path C/Cargo.toml --all-targets -- -D warnings` | PASS: exit 0, no warning |
| `bash C/design/write-frames.sh` | PASS: exit 0, no `still failing:` line, no frame document changed by the fixes |
| `BOTS_GOLDEN_WRITE=1 cargo test --release --locked --test golden`, then the diff read | PASS: `8 passed`; the only changes were `3m` and `42s` in the two working-count goldens and the clear first-line edge in the two `tiers: activity 140x40` frames |
| `rustfmt --check --edition 2021` over the changed Rust files | PASS: exit 0 |
| Playbook search for a working row's `now` or the bots column's bare `Working` | PASS: printed nothing, exit 1 |
| `validate-playbook-package.cjs --package system-skilled-bots` | PASS: `scenarios=165 ... violations=0 warnings=0`, exit 0 |
| `acceptance-criteria.md` | 8 criteria, 8 Met, none waived or superseded; tasks.md checklist P0 12/12, P1 13/13, P2 1/1 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Quiet counts stdout only.** `lastOutputAt` tracks the stdout log, while the runtime's stall watchdog also counts stderr, so a run that reports only on stderr can read `quiet`. The word stays `quiet` and the row keeps its working glyph, so no action follows from it; check `bots activity --json` or the run's stderr log before stopping such a run.
2. **The bots column has no quiet word.** A quiet run reads `Working 43m` in the column, because its second line keeps one fact. The Activity row says `quiet`.
3. **The age floors at zero.** A screen clock behind the runtime's draws `0s` for a run dispatched ahead of it rather than a span that runs the wrong way.
<!-- /ANCHOR:limitations -->
