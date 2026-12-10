---
title: "Implementation Summary: Phase 2: Terminal app and UX follow-up research"
description: "Five Opus medium iterations read the bots screen as a whole and added seven ranked fixes, led by a resend key that sends the wrong draft into the wrong conversation."
trigger_phrases:
  - "tui ux followup implementation summary"
importance_tier: "normal"
contextType: "research"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/002-tui-ux-followup"
    last_updated_at: "2026-12-10T12:14:26Z"
    last_updated_by: "generate-context"
    recent_action: "Combined 40 iterations into combined-synthesis.md and published the recommendations page"
    next_safe_action: "Decide O7 schedule approvals text, then commit 005 or plan change set A"
    packet_purpose: "Purpose: A ranked list of terminal app and UX changes, each with a concrete failure, `path:line` evidence and the smallest fix, or a finding that an area holds."
    blockers:
      - "O7 schedule approvals text needs an operator call"
    key_files:
      - "specs/system-skilled-bots/005-bots-refinement-research/research/combined-synthesis.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/research/research.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/001-opus-followup/research/research.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/002-tui-ux-followup/research/research.md"
    session_dedup:
      fingerprint: "sha256:917b12cc1cb5d0e7e3f966dc61514972836653860451582d1022ed3abfcd84ae"
      session_id: "scaffold-002-tui-ux-followup"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "4f6a06d2-2153-4731-a807-4f2a7910af92"
      workspace: "/Users/michelkerkmeester/worktrees/public/671-bots-refinement-research"
      savedAt: "2026-12-10T12:14:26Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Phase 2: Terminal app and UX follow-up research

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-tui-ux-followup |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The ranked list now has seven terminal app recommendations, R20 to R26, and ten observations, O13 to O22. The most serious is R20: after a send to one conversation fails while another is shown, the notice row offers `Enter sends it again`, and Enter sends the shown conversation's own draft.

### Phase 2: tui-ux-followup

You get a read of the screen in five areas: navigation, the chat screen, the inbox and answer flow, layout robustness, and feedback and first run. Resize, wide characters, the approve gate, empty states and first-run wording hold. The gaps are cues that read one piece of state differently and keys that outlive their context. R1 and R13 stand, R7 gains an extension (R21), and R12's fix is widened (R22). Every recommendation carries the five-part bar and an orchestrator re-read of its cited lines.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `research/` | Created | The five-iteration run, its state and `research/research.md` |
| `spec.md`, `plan.md`, `tasks.md` | Modified | Child scope, the research context note and the generated findings fence |
| `../spec.md`, `../001-opus-followup/spec.md` | Modified | Phase map row and the phase back-reference |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

`/deep:research` ran one `cli-claude-code` executor on `claude-opus-5-5` at medium effort, with stop policy max-iterations. Each iteration took 202 to 237 seconds and passed `verify-iteration.cjs`. The orchestrator then re-opened the cited code for every recommendation, corrected one smallest change, and wrote the synthesis.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Run as child phase 002 rather than extend 001 | The focus differs from 001's, so a separate synthesis keeps each run's verdicts apart. 005 was already a phase parent. |
| Set `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1` on each dispatch | The recursion guard refuses a `claude -p` child of this Claude Code session. The switch is the documented operator choice and relaxes only the ancestry and env layers. |
| Correct R25's smallest change | The leaf's fix kept the failed turn regardless of the shown bot, but `drop_stale_failed_turn` clears it on the next view change, so the fix names the bot and the line in the refusal instead. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `verify-iteration.cjs` for iterations 1 to 5 | PASS: `OK iteration N complete: narrative + route-proof + delta` for each |
| Orchestrator re-read of R20 to R26 and O15 | PASS: every failure confirmed; R25's fix corrected, see `research/research.md` section 18 |
| `validate.sh <this folder> --strict` | PASS: `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No live screen.** Nothing ran the terminal app, and no golden frame was regenerated. O13, O14 and O20 each rest on one unread step.
2. **History checks are vocabulary-bound.** Every decision-record check was a lexical grep, so a ruling worded differently would not show.
<!-- /ANCHOR:limitations -->

---
