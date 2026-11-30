---
title: "Implementation Summary"
description: "Planned state of phase 4: nothing is built yet."
trigger_phrases:
  - "routine clock implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock"
    last_updated_at: "2026-11-29T18:40:59Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-routine-clock"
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
| **Spec Folder** | 004-routine-clock |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 4: routine-clock

Each routine shows its next fire, last run and missed slots, sends one failure notice per streak and can be previewed before it is live. The operator sees when a routine fires and what happened, and a failure is announced once and then quiet, with a schedule checkable before it is live.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/` | Planned | Routine state, slot accounting, cron translation, delivery and config |
| `.skilled/bin/bots.cjs` | Planned | The `schedule preview` verb, the routines text row and the routines row and payload `routinesVerb` builds |
| `.skilled/crates/bots-tui/src/model.rs` and `src/view/panes.rs` | Planned | The routines row fields and the Routines tab |
| `.skilled/crates/bots-tui/tests/panes.rs` | Planned | The Routines tab test |
| `.skilled/crates/bots-tui/tests/fixtures/payloads/routines.json` and `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/routines.json` | Planned | The fixture and its packet copy, changed in one commit |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` and `contracts/records.md` section 6 | Planned | The new fields and the state file record |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| One failure message per streak | It goes out only when the failure streak is one, and a local-only bot gets one inbox notice |
| The state file records the last run | It holds the run id, instant and outcome, and a skipped slot is reported as missed and never fired |
| Four fields join each routines row | `nextFireAt`, `lastRun`, `lastFire` and `missed` are additive on each routines row |
| `bots schedule preview <id>` is a pure read | `schedule` stays in `CHILD_REFUSED_VERBS` |
| `fatigueThreshold` defaults to 10 | The fatigue question names the most frequent failure reason |
| The text row prints `what` | The streak is computed from one records read per call |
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
2. **The W23 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---


