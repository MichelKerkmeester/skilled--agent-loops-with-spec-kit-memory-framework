---
title: "Implementation Summary"
description: "Planning only. No file under system-skilled-bots has changed for Phase 8 yet. The phase covers one quarantine paragraph in the guide and three router phrases and the line 82 anchors in the architecture doc."
trigger_phrases:
  - "docs and router implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/008-docs-and-router"
    last_updated_at: "2026-12-10T10:54:01Z"
    last_updated_by: "template-author"
    recent_action: "Initialize continuity block"
    next_safe_action: "Replace template defaults on first save"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-docs-and-router"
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
| **Spec Folder** | 008-docs-and-router |
| **Status** | Planned |
| **Completed** | Not started |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Not started. This packet holds the plan for change set F of the bots refinement build, and no file under `.skilled/skills/system-skilled-bots/` has changed for it yet.

### Phase 8: docs-and-router

Planned only. The plan removes the three ROUTER-only phrases from `ROUTER.md` line 54 and leaves `hub-router.json` alone, because adding those phrases to the hub file would move live routes. It re-points the line 82 anchors in `ARCHITECTURE.md` to the current `bots.cjs` lines. It adds one guide paragraph about quarantined answers once Open question 1 has a decision.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| None yet | Not changed | The planned targets and their lines are listed in `plan.md` section 3 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered. The planning pass re-opened each cited line on the current tree, traced how the scorer matches keywords and how the answer path handles a quarantined resume, and ran `validate.sh` with `--strict` on this packet. The result appears under Verification.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Delete the three ROUTER-only phrases instead of adding them to `hub-router.json` | Adding "bots runs" would tie the status and run modes at 4 each, so the phrase would route to both modes. Deleting them moves no live route. |
| Write "after the four bars and before the other child refusals" on line 82 | The four bars run before the parse, and the early returns come after it, so "before the refusals" misstated the order of the code. |
| Write the guide paragraph as state only until Open question 1 is decided | `bots answer` prints `duplicate` for a quarantined resume, and the manual enqueue route sends no answer text, so the paragraph must not promise a resend. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `rg` phrase check over both router files, on the current tree | Finds the three phrases on `ROUTER.md:54` and none in `hub-router.json` |
| Anchor command over `bots.cjs` in the Measured Behavior block of `spec.md` | Prints 25 lines, from the setup refusal at 2197 to `loadRuntime` at 3976 |
| `validate.sh --strict` on this packet | `RESULT: PASSED`, with 0 errors and 0 warnings, after one `repair-derived.cjs --apply` run that re-derived the graph metadata and the packet pointer |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A quarantined resume cannot be sent again yet.** `bots answer` prints `duplicate` for it, and the queue has no verb that sends it again. Workaround: none verified. The guide already says to read the reason, then fix the request or the bot.
2. **The verb table below `ARCHITECTURE.md` line 82 drifted too.** Its anchors, from line 84 down, now point at unrelated lines. Open question 2 in `spec.md` decides whether a later change fixes them.
3. **`bots runs` reaches the run mode.** The scorer sends this read verb to the run mode today. Open question 3 in `spec.md` covers the follow-up.
<!-- /ANCHOR:limitations -->

---
