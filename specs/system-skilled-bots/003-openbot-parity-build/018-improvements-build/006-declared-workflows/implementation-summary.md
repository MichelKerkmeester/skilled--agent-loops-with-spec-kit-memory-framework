---
title: "Implementation Summary"
description: "Planned state of phase 6: nothing is built yet."
trigger_phrases:
  - "declared workflows implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows"
    last_updated_at: "2026-11-29T18:41:02Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-declared-workflows"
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
| **Spec Folder** | 006-declared-workflows |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 6: declared-workflows

This phase lets you declare a workflow file, its steps and an event start, and check all three through the one checker, with no step starting a run. Everything that can be declared and checked before any new runtime behaviour lands in this one phase: the workflow file, the step with its precheck, the event start and the `workflow.*` checks.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/workflow.ts`, `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts` | Planned | The workflow file reader and its tests |
| `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts`, `routine.ts`, `request-record.ts` | Planned | The read verb, the `event` trigger kind and the event start |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `fixtures/workflow-*`, `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts`, `definition.vitest.ts`, `routine.vitest.ts` | Planned | The `workflow.*` checks, one fixture per hard id and the row tests |
| `.skilled/skills/system-skilled-bots/assets/bot-template.txt`, `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md` | Planned | The step and its precheck |
| `.skilled/commands/doctor/bots.md`, `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | Planned | The workflow findings block |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `cli-json.md`, `refusals.md` | Planned | The event start fields, the verb's output and its refusal |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Planned | The new `workflow.ts` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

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
| This child owns the whole workflow file shape, `needs` included | `needs` is parsed and checked here and has no runtime effect until 011 |
| `bots workflow check` is a pure read through the existing checker | There is no second checker |
| No step starts a run | A step names a bot and the precheck that bot's `BOT.md` declares |
| `TRIGGER_KINDS` gains `event` | An event start is the routine's one start, renders no launchd job and is fed by the queue, and an unknown source is refused `routine-event-source-unknown` |
| Seven hard ids and two advisory ids | The hard ids are `workflow.file-invalid`, `workflow.duplicate-id`, `workflow.step-bot-unknown`, `workflow.step-precheck-mismatch`, `workflow.needs-unknown`, `workflow.needs-cycle` and `workflow.event-source-unknown`, and the advisory ids are `workflow.quarantined-events` and `workflow.seen-folder-large` |
| Each hard id has a defect fixture | Seven hard ids, so seven fixtures, and REQ-006 counts them |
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

1. **The line estimate.** The Level 3 rating rests on an inferred estimate of about 1080 lines with tests, not a measurement. The phase diff line count at Z4 confirms or corrects it.
2. **The W22 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

