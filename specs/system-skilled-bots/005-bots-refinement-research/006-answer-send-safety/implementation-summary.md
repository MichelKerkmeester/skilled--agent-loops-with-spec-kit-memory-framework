---
title: "Implementation Summary"
description: "Planning record for Phase 6 answer-send-safety. Implementation has not started, so this summary records the planned change and the checks that will prove it."
trigger_phrases:
  - "answer send safety implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/006-answer-send-safety"
    last_updated_at: "2026-12-10T10:53:59Z"
    last_updated_by: "template-author"
    recent_action: "Initialize continuity block"
    next_safe_action: "Replace template defaults on first save"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-answer-send-safety"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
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
| **Spec Folder** | 006-answer-send-safety |
| **Status** | Planned |
| **Completed** | Not completed: implementation has not started |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. This folder holds the plan for Phase 6 of the bots refinement build, which covers two send and answer fixes in the `bots-tui` reducer, with four reducer cases and the fixture updates that the change forces.

### Phase 6: answer-send-safety

Typed answers and failed sends currently lose text or point the resend key at the wrong conversation. The planned change keeps a typed answer on Esc and after a refusal on a closed panel, draws the resend key only on the conversation the line was written for, and names the bot and the first words of a line that another bot refused. The operator keeps typed text, and no resend key appears over a draft that it would not send.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| None yet | Not started | The planned file list is in `spec.md` section 3, Files to Change |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered. The order is fixed in `tasks.md`: record the baseline first (T001), make the C4 change, make the C6 change, then verify. The four named reducer cases and the whole-suite comparison against the baseline are the proof.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Store `notice_target` only when the refused text went back into the shared draft | A store on every refusal would let a refusal on another conversation draw "Enter sends it again" over a draft that never held the line, once the operator returns to that conversation. |
| Share one `stash_answer_draft` helper between Close and the refusal arm, and leave the next-item walk's inline code as it is | Two call sites justify one helper. The walk is outside this phase, so `update/lists.rs` does not change. |
| Keep the bare reason on a refusal on the shown view | `chat_notice_row` hides the row when the status text equals the failed turn's reason, so rewriting the same-view line would repeat the reason. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Baseline whole-suite run before any edit (T001) | Not run: implementation has not started |
| Four named reducer cases in one cargo invocation (T019) | Not run: implementation has not started |
| Whole-suite comparison with the baseline (T020) | Not run: implementation has not started |
| Spec folder validator, `--strict`, on the planning packet (T024) | See the planning run record below |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Drafts for items that stop being open are kept.** `answer_drafts` has no pruning, and the next-item walk already keeps such drafts. The cost is memory only. Q3 in `spec.md` decides whether pruning belongs in a later phase.
2. **The resend key stays after an edit in the same conversation.** The key names the send that failed, and the shared draft may have changed since then. The spec keeps this behavior, because a fix would need its own rule for draft edits.
<!-- /ANCHOR:limitations -->

---

