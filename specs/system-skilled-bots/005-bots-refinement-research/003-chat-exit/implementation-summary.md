---
title: "Implementation Summary: Phase 3: chat-exit"
description: "Planning only for change set A. Implementation has not started, and no code for this phase has changed yet."
trigger_phrases:
  - "chat exit implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/003-chat-exit"
    last_updated_at: "2026-12-10T11:02:17Z"
    last_updated_by: "markdown-agent"
    recent_action: "Planning documents authored, implementation not started"
    next_safe_action: "Settle OQ-1 in spec.md, then run T001 in tasks.md"
    blockers: []
    key_files:
      - ".skilled/bin/bots.cjs"
      - ".skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-chat-exit"
      parent_session_id: null
    completion_pct: 0
    open_questions:
      - "OQ-1: wording of the lost-claim notice on exit 6"
      - "OQ-2: the lost-claim branch has no spawned-CLI test"
    answered_questions: []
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
| **Spec Folder** | 003-chat-exit |
| **Completed** | Not completed. Planned 2026-12-10, implementation not started |
| **Level** | 1 |
| **Status** | Planned |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. This packet plans change set A, which makes `bots chat` report a line that is saved and queued as a waiting exit (6), and which writes the cause of a quarantined chat send to stderr. Implementation has not started, and no file for this phase has changed.

### Phase 3: chat-exit

A user who types a line into a busy bot's chat can have that line saved and queued, yet the CLI reports a failed run and the screen puts the line back in the draft. Pressing Enter then queues the same message again, and the bot answers each copy. The planned change makes the two saved-and-waiting cases exit 6, the code the screen already draws as a waiting notice, and it writes one cause line to stderr for a quarantined send, so the status row says why the send failed.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/bots.cjs` | Planned: modify, not yet changed | The not-drained and lost-claim returns of `sendMessage` become `waiting`, and one quarantine cause line is added before the final return. |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Planned: modify, not yet changed | Adds the held-line and quarantine cause cases, with the imports they need. |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered. The only checks so far are reads of the cited code. Every location that the C1 and R13 entries of the combined synthesis cite matched its claim at the current line numbers. The implementation checks are tasks T002 and T010 to T013 in `tasks.md`, and this summary is rewritten with their real counts once they pass.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Both saved-and-waiting branches return exit 6 | The line is saved and another drain or a later pass runs it, which is what exit 6 already means for a deferred line and what the user guide promises for `--message`. |
| The quarantine cause uses the drain's own words behind the `bots:` prefix | The drain already reports `<id> quarantined: <reason>` on its stdout, so the status row reads the same cause in the same words. |
| The lost-claim sentence stays as it is until OQ-1 is settled | Its text sits outside the change set as written, and exit 6 turns it into the screen's notice, so the operator decides the wording. |
| The held-line test plants a chat claim that names `manual-ok` and an owner sidecar with the test process pid | The drain holds a later line only when an earlier claim names its conversation, and the owner sidecar makes the claim read as live. Copying the webhook claim from the orphan-triage case would not hold the line. If the claim read as orphaned, the test would fail instead of passing by accident. |
| The TUI is not changed | Exit 6 already draws a waiting notice with no restored draft, so the screen needs no edit. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Citations in the C1 and R13 entries re-opened at the current line numbers | Every cited location matched its claim. Two corrections. First, held claims are live or within the five-minute claim grace (`request-queue.ts:91`), not only live owners, because orphan triage (`request-drain.ts:610`) runs before the hold loop (`:671`). Second, the planted-claim recipe in the orphan-triage case names no conversation, so the held-line case copies the chat recipe at `cli-chat.vitest.ts:246` instead. |
| Packet validator, `validate.sh --strict` | Pending. The result is recorded here after the authoring run. |
| cli-chat baseline | Not captured yet (T002). |
| Implementation checks | Not run yet (T004 to T013). |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The lost-claim branch has no spawned-CLI test.** The request id is assigned at enqueue, so no test can plant the competing claim first. Its check is the read in T005, and OQ-2 records the gap.
2. **The lost-claim notice reads as jargon.** On exit 6 the screen shows the CLI's first `bots:` line, so `bots: <requestId> lost-claim` appears as a waiting notice until OQ-1 is settled.
3. **A quarantine cause can be hidden in one rare case.** The screen reads only the first `bots:` line on stderr. If the last-chat record fails to write, its warning prints before the cause, so the notice names the warning instead. This needs that record write to fail.
<!-- /ANCHOR:limitations -->

---
