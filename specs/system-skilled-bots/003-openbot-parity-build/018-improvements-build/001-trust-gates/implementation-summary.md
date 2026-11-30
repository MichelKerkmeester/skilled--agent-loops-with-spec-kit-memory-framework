---
title: "Implementation Summary"
description: "Planned state of phase 1: nothing is built yet."
trigger_phrases:
  - "trust gates implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates"
    last_updated_at: "2026-11-29T18:40:56Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 has merged. 016.004 and 017 have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-trust-gates"
      parent_session_id: null
    completion_pct: 0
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
| **Spec Folder** | 001-trust-gates |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 1: trust-gates

Three paths let someone other than the operator shape a run, or let an operator approve unread. After this phase only a roster actor starts a run from a chat, event text reaches a bot as untrusted data, and the approval overlay shows the whole question.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `channel-signal.ts`, `dispatch.ts`, `request-record.ts` | Planned | Roster gate, untrusted label and allow-list renderer |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts`, `channel-conformance.vitest.ts`, `dispatch.vitest.ts`, `request-record.vitest.ts` | Planned | One named test per row |
| `.skilled/crates/bots-tui/src/view/overlay.rs`, `.skilled/crates/bots-tui/src/keys.rs`, `.skilled/crates/bots-tui/src/state.rs`, `.skilled/crates/bots-tui/tests/answer_flow.rs` | Planned | The prompt's numbered list, typed-answer row, wrap and scroll, with the `io_01_`, `ui_05_`, `ui_03_` and `ui_04_` tests |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md` | Planned | Names `REQUEST_UNTRUSTED_LABEL` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: 91571882eb4d80b8af5b6a9d2bd696427e9fff86

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | `channel-signal.ts` is in scope as fact, not inference | `rg -n 'enqueueFromCheckout\(' $RT/lib/channel-*.ts` lists `channel-signal.ts:456` |
| 2 | The terminal transport is not gated, and D1 names the four chat transports | `channel-terminal.ts:357` also calls `enqueueFromCheckout(`, and its header says a line is answered "with the OS user as the actor", which is the operator |
| 3 | Z1 waits for 018.015 inside W20 | Both write feature catalog, playbook and `runtime/lib/README.md` pages, and no two workers may write one file |
| 4 | `ct io_01_` is joined to S1 | A child goal holds three to seven criteria (`check-goal.cjs` `criteria-count`), and the plan listed eight |
| 5 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 6 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| `mayStartFromChat` in `channel-link.ts` gates every chat transport | Every `enqueueFromCheckout(` call in Telegram, Slack, WhatsApp and Signal calls it first, and a refusal queues nothing and sends `M24`, or `M17` when the host has no roster. The terminal transport stays ungated because its actor is the OS user, which is the operator |
| `unlinkChannel` drops the channel's pending link code | The pending code is the only thing unlink drops, because a lockout stays |
| Roster writes hold the lock that `links.json` writes hold | Two roster writes at once both land |
| `REQUEST_UNTRUSTED_LABEL` in `dispatch.ts` wraps the request text of every queued request whose `source` is not `answer` | Its wording copies the second sentence of `MEMORY_LABEL` |
| `renderEventFields(fields, allowList)` in `request-record.ts` is the only way an event field reaches a prompt | One path means a field off the allow-list never appears in the rendered text |
| D6 is superseded by section 7 of `016.004`'s `design/interaction-spec.md`. The prompt builds UI-05, UI-03 and UI-04 and binds the keys `016.004`'s `design/key-map.md` lists for them | The prompt's context binds no movement key today, so wrap and scroll need `PgUp` and `PgDn`, and the numbered list needs its cursor keys |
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

1. **The line estimate.** The Level 2 rating rests on an inferred estimate of about 270 lines with tests, not a measurement. The diff size after the build confirms or corrects it.
2. **The terminal transport's actor.** D1 leaves `channel-terminal.ts:357` ungated because its header says a line is answered with the OS user as the actor, which is the operator. That is a reading of a header comment, not a test. A test that shows the terminal transport's actor is the OS user confirms it.
3. **The prompt's keys.** D6 is superseded, so the prompt binds the keys `016.004`'s `design/key-map.md` lists for UI-05, UI-03 and UI-04. That map's approval is an AUTO-DECISION the operator is to confirm. The `ui_05_`, `ui_03_` and `ui_04_` tests confirm the keys at build time.
<!-- /ANCHOR:limitations -->

---

