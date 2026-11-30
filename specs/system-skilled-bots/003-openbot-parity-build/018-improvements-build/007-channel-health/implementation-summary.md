---
title: "Implementation Summary"
description: "Planned state of phase 7: nothing is built yet."
trigger_phrases:
  - "channel health implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health"
    last_updated_at: "2026-11-29T18:41:03Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-007-channel-health"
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
| **Spec Folder** | 007-channel-health |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 7: channel-health

This phase keeps channel listeners alive, shows whether each is up and prints the channel signals an operator lacks. A listener survives a reboot and says whether it is up, and the small channel signals an operator lacks are printed where the operator lists, links and answers.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `plist-render.ts`, `label.ts`, `channel.ts`, `channel-link.ts`, the four chat transports, `status.ts`, `.skilled/bin/bots.cjs` | Planned | The kept-alive job, the lease read, the warning, the receipt and the additive fields |
| `.skilled/crates/bots-tui/src/view/header.rs`, `model.rs`, `.skilled/crates/bots-tui/tests/render_keys.rs` | Planned | The header draws the listener state |
| `.skilled/crates/bots-tui/tests/fixtures/payloads/status.json` and `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json` | Planned | Both copies carry the additive fields |
| `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts`, `channel-link.vitest.ts`, `channel-conformance.vitest.ts`, `cli-channel.vitest.ts` | Planned | The five row tests |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md`, `refusals.md` | Planned | The additive fields and the unchanged rules |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: afe33607c635d14e5f25215c5c313c38866d63d3

T000 confirmed on that base that 018.017 (`aa8a3bbb016`), 018.001 (`9cf3ad843fa`) and 018.002 (`ba90ffa9651`) have merged into `system-skilled-bots`, and that 018.003 and 018.004 have not. Both Measured Behavior checks still show the gap: `rg -c listenLeaseFile` on `channel.ts` printed `3` and `rg -c KeepAlive` on `plist-render.ts` printed nothing (exit 1). Parked at open, per the hold table row for 018.007: the WhatsApp brief of T004 until 018.003 merges, the `status.ts` brief of T005 and T007 until 018.004 merges, and the `bots.cjs` briefs of T005, T006, T008, Z1 and Z5 until the surface set reaches this unit.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 3 | T000 ran in the orchestrator, not a worker | T000 names no executor, and it is a read of merge state plus one `Base:` line |
| 4 | One assertion in `runtime/tests/channel-transports.vitest.ts`, a file outside Files to Change, now expects the receipt line | Its test `starts a run for the addressed bot` asserted that a run start queues no reply, which D4 reverses. It failed after the transports changed and passes with the one-line change |
| 5 | The receipt line is the exported constant `RUN_RECEIPT_REPLY` in `channel.ts`, not a new key in the `REPLIES` table | `runtime/tests/channel.vitest.ts`, outside Files to Change, pins the exact `REPLIES` key list and a golden file per key |
| 6 | Only the Telegram transport sends a typing action, through `sendChatAction` | Slack's Web API gives a bot no typing method. Signal (`sendTyping` on signal-cli) and WhatsApp (a typing indicator tied to a read message) have one and send none in this build. Open for the review to rule on |
| 7 | The group link warning rides on `pairChat`'s `linked` outcome through a new `isGroup` input, and no transport passes `isGroup` today | Each chat transport drops a code sent from a group before it calls `pairChat`, and WhatsApp cannot tell a group. Changing that drop is a rule change D3 bars, so no live link from a group reaches the warning. Open for the review to rule on |
| 8 | `bots enable listen:<channel>` is refused by the CLI until the surface turn | `installer.ts` enables and disables a listener job (tested), but `.skilled/bin/bots.cjs` looks for a bot definition for any id but `drain`. Routing the listener id there belongs to the parked `bots.cjs` briefs |

### Progress at HANDOFF SURFACE

| Task | State | Executor | Verify |
|------|-------|----------|--------|
| T000 | Done | Orchestrator | `Base:` written, both Measured Behavior gaps shown |
| T001 | Done | Vibe (`label.ts`, `installer.ts`, `installer.vitest.ts`), cli-devin (`plist-render.ts`) | `vt installer.vitest.ts IO-13` printed `1` |
| T002 | Done | cli-pi | `vt channel-conformance.vitest.ts IO-19` printed `1` |
| T003 | Done | Vibe | `vt channel-link.vitest.ts IO-20` printed `1` |
| T004 | Open | Vibe (Telegram receipt and test, typing test), cli-devin (Slack receipt, Telegram typing), cli-pi (Signal receipt, the `channel-transports` assertion) | `vt channel-conformance.vitest.ts IO-19` printed `1` over Telegram, Slack and Signal. The WhatsApp brief waits for 018.003 |
| T005 to T008, Z1 to Z5 | Parked | - | See the hold row above |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| A kept-alive job through the existing plist renderer | `bots schedule install listen:<channel>` renders it, and health is read from the listen lease, so no new store is added |
| Up-since or down in `channel list`, `status` and the screen header | All three surfaces print up-since or down, so the state is visible wherever an operator reads it |
| One warning line when a link completes from a group | No rule changes, so the warning line is the whole change |
| One receipt line before the run's reply | A typing action is sent only where the platform has one, so no transport gains a call it cannot make |
| `held` and `notApprover` with `lastAttemptAt` are additive | The fields are additive, so `PAYLOAD_CONTRACT` stays 1 and `schemaVersion` stays `'2'` |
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

1. **The line estimate.** The Level 3 rating rests on an inferred estimate of about 660 lines with tests, not a measurement. The phase diff line count at Z4 confirms or corrects it.
2. **The W24 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

