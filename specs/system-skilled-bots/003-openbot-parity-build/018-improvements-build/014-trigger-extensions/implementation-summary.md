---
title: "Implementation Summary"
description: "Planned state of phase 14: nothing is built yet."
trigger_phrases:
  - "trigger extensions implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions"
    last_updated_at: "2026-11-29T18:41:08Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-014-trigger-extensions"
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
| **Spec Folder** | 014-trigger-extensions |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 14: trigger-extensions

A polling bot resumes from its cursor, the intake reconciles by poll under one key, and a routine holds several cron starts. The phase gives the operator more ways to start a run without a new actor: a poll cursor, a reconcile leg that shares the webhook's key and several cron starts.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts`, `state-root.ts`, `runner.ts`, `routine.ts`, `cron-translator.ts`, `slot-lister.ts`, `slot-accounting.ts`, `installer.ts`, `event-intake.ts` | Planned | The cursor, the merged cron slots and the reconcile leg |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` and its fixtures | Planned | The checker accepts two cron starts |
| `.skilled/skills/system-skilled-bots/assets/bot-template.txt` | Planned | The template carries the `cursor: true` key |
| `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md` | Planned | The definition reference documents `cursor: true` |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts`, `routine.vitest.ts`, `cron-translator.vitest.ts`, `installer.vitest.ts`, `bot-check.vitest.ts`, `event-intake.vitest.ts` | Planned | One named test per row |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Planned | The cursor and the shared key in the record contract |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions/decision-record.md` | Planned | The shared-key decision T001 writes |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: c794be3a0e7482113102506b3b3e514a98461ed2

T000 ran on 2026-12-01 in the worktree cut from `system-skilled-bots` at that commit. 018.017 merged as `e96dc2fa237` and 018.010 merged as `c794be3a0e7`, and both are ancestors of the base. The Measured Behavior check still shows the gap: `rg -c 'routine-starts-multiple-cron' .skilled/skills/system-skilled-bots/runtime/lib/routine.ts` prints `1`.

Parked at open, by the hold table of the parent `spec.md`:

| Parked brief | What frees it |
|--------------|---------------|
| T002, the cursor in `definition.ts`, `state-root.ts` and `runner.ts` | 018.011 and 018.013 merged |
| T004, the merged cron entries in `installer.ts` | 018.011 and 018.013 merged |
| T005, `bot-check.cjs`, its fixtures and `bot-template.txt` | 018.011 and 018.013 merged |
| The `records.md` brief of T007, Z1 and Z5 | The surface set |

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | `bot-definition.md` is `$SK/skilled-bot-creation/references/bot-definition.md` | The plan's bare name sat after `$SK/assets/`, but the file lives in the packet's `references/` folder: `ls $SK/bots-author/references/bot-definition.md` exits 0 at `ba5e43cfd1b` |
| 2 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 3 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| A cron bot with `cursor: true` gets `SKILLED_BOT_CURSOR` | Its last `[CURSOR] <value>` line is stored only on a completed run, and the polling bot queues nothing |
| T001 settles the shared key before any poller | It names which ClickUp field identifies one entry into a status, and whether the poll can rebuild 010's key |
| The poller runs inside the operator-side intake | Never in a precheck and never in a bot |
| The one-start rule lifts for cron beside cron and for one cron beside one event start | Calendar entries merge into one job, and the 15-minute floor is measured over the merged slots |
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

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. This phase's M, L and M rows come to about 1400 lines. The phase diff line count at Z4 would confirm or correct the level.
2. **The W31 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

