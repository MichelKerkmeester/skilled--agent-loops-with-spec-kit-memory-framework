---
title: "Implementation Summary"
description: "Planned state of phase 8: nothing is built yet."
trigger_phrases:
  - "record provenance implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance"
    last_updated_at: "2026-11-29T18:41:03Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-record-provenance"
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
| **Spec Folder** | 008-record-provenance |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 8: record-provenance

Records will name the surface, run, event and workflow they came from, and the runs and lost events an operator reads by hand today will get a verb and a line. A chat answer and a terminal answer will differ, a stored fact will trace back to its run and a run row will print its duration.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts`, `answer.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts`, `channel-terminal.ts`, `run-record.ts`, `request-drain.ts`, `status.ts`, `status-index.ts`, `request-queue.ts`, `memory.ts`, `runner.ts`, new `run-history.ts` | Planned | The new fields and the run history read |
| `.skilled/bin/bots.cjs` | Planned | The `runs` verb |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts`, `run-record.vitest.ts`, `status.vitest.ts`, `status-index.vitest.ts`, `memory.vitest.ts`, `request-queue.vitest.ts`, new `run-history.vitest.ts` | Planned | One named test per row |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` sections 2, 4 and 7, `cli-json.md` | Planned | The new fields and the verb's output |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Planned | The new `run-history.ts` and the fields |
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
| Optional `surface` on a stored answer | It reads `terminal` or `channel:<name>`, and the screen answers through the CLI and reads `terminal` |
| `bots runs` is a pure read over `run-history.ts` | It reads the history newest first |
| `status` lists quarantined requests by reason | The intake's 2xx half is 010's |
| Optional `runId` as a sixth memory field | A five-field line still reads |
| `durationMinutes` on a status row | It is null when none was measured |
| Nullable `workflow` and `request.eventKey` on the run record | `workflow` stays null until 011 sets it |
| `status --unregister` prints the count of rows it hid | The operator reads how many rows the flag hid |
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
2. **The W25 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---
