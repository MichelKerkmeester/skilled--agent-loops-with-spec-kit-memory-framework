---
title: "Implementation Summary"
description: "Planned state of phase 12: nothing is built yet."
trigger_phrases:
  - "channel messages implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-012-channel-messages"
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
| **Spec Folder** | 012-channel-messages |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 12: channel-messages

WhatsApp knows its window, an answered prompt says so in place, and one Slack thread holds a run. The phase follows a message's life in a chat: the WhatsApp window, a prompt that says it was answered and one Slack thread per run.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`, `channel-whatsapp.ts`, `channel-slack.ts`, `channel-telegram.ts`, `channel-approval.ts`, `channel-queue.ts` | Planned | The window record, the edit flag and the thread `ts` |
| `.skilled/bin/bots.cjs` | Planned | `channel list` shows the closed window |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts`, `channel-conformance.vitest.ts`, `cli-channel.vitest.ts` | Planned | One named test per row, and the shared edit and thread shapes |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` section 14, `refusals.md` | Planned | The closed-window failure and the `whatsapp-window-closed` refusal |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: 384f58ee72311c20d31817b734388c1efbc9a53f

At open on that base, 018.017, 018.007 and 018.008 had merged, and both Measured Behavior checks still showed the gap: `rg -c -e thread_ts -e "chat\.update" $RT/lib` found nothing with exit 1, and `rg -c 'edit: false' $RT/lib/channel.ts` printed `5`. T000 to T004 run at open. T005, T006, Z1 and Z5 are parked until the surface set reaches this unit, which takes the merges of 018.018, 018.009, 018.010 and 018.011 ahead of it in the surface order, or a pass the parallel rules allow.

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
| The last inbound instant is recorded per WhatsApp chat | A send outside 24 hours ends `failed` with `whatsapp-window-closed` before any network call, and a template fallback is not built |
| Slack and Telegram declare `edit: true` | A prompt is rewritten on any answer, a terminal answer included |
| The first Slack message's `ts` is stored per run | Later messages of that run carry it as `thread_ts` |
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
2. **The W29 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

