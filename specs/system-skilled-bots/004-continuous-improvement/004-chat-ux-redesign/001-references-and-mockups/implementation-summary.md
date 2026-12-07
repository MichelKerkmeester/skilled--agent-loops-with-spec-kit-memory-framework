---
title: "Implementation Summary"
description: "Open with a hook: what changed and why it matters. One paragraph, impact first."
trigger_phrases:
  - "references and mockups implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/001-references-and-mockups"
    last_updated_at: "2026-12-07T12:55:00Z"
    last_updated_by: "claude-opus-5-5"
    recent_action: "Operator picked direction C and four-terminal detection (Q186)"
    next_safe_action: "Fill and goal-bind child 002, then build direction C"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-references-and-mockups"
      parent_session_id: null
    completion_pct: 100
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 001-references-and-mockups |
| **Completed** | 2026-12-07 |
| **Level** | 2 |
| **Status** | Complete |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->
The operator picked direction C for the chat, the hybrid of Claude Code's open transcript with a framed input and a status line, after seeing it beside today's chat and two other directions. They also chose to open the app's window in whichever of Ghostty, WezTerm, kitty or Terminal.app is installed, and Ghostty is now installed on this Mac.

### Phase 1: references-and-mockups

Claude Code was captured in a tmux pane in eight states. Warp's terminal source was read for fourteen patterns, each listed with its file, lines and AGPL licence as a pattern only. Today's chat was captured from the release binary at both sizes. Three directions were then drawn as cell frames in JetBrainsMono NF: each at 132x30 and 80x24, plus five edge frames.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `scratch/references/claude-code/*.ans` | Created | Claude Code's eight captured states |
| `scratch/references/today/` | Created | Today's chat at both sizes, and the capture harness copy that drew them |
| `scratch/references/index.md` | Created | The pattern table with sources and licences |
| `scratch/mockups/render.py`, `render_cells.py` | Created | The renderer switched to JetBrainsMono NF, and the unchanged cell renderer it loads |
| `scratch/mockups/frames.py`, `sheets.py` | Created | The frame builder and the sheet layout |
| `scratch/mockups/frames/`, `scratch/mockups/*.png`, `index.md` | Created | The frames, the seven pictures and the comparison |
| `../decision-record.md` | Modified | Q186, the operator's pick |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->
`tmux capture-pane -e` saved Claude Code's states. A copy of the 008 capture harness, with a chat-only shot list, ran the release binary against the stub. `frames.py`, then `render.py`, then `sheets.py` drew the pictures, and they were sent to the operator, who answered two questions (Q186).
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->
| Decision | Why |
|----------|-----|
| Reuse the 009 visual redesign's cell renderer, unchanged, behind a wrapper | It already draws block geometry as terminals do. The wrapper only swaps every face for JetBrainsMono NF, whose 0.6 em advance keeps the 18 pixel cell |
| Draw all three directions from one conversation | So the pictures differ only in how the chat looks |
| Recommend C | It keeps A's calm transcript and gives the input and the needs-you count a clear place, at A's row budget plus two rows of sample |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->
| Check | Result |
|-------|--------|
| `ls scratch/references/claude-code/*.ans \| wc -l` | 8 |
| `ls scratch/references/today/*.ans \| wc -l` | 8 |
| `rg -c '^\| ' scratch/references/index.md` | 31 |
| `ls scratch/mockups/*.png \| wc -l` | 7 |
| Edge PNGs per direction in `scratch/mockups/frames/` | 5, 5 and 5 |
| `rg -c '^## ' scratch/mockups/index.md` | 5 |
| `ghostty +list-fonts --family='JetBrainsMono NF'` | Regular and Bold listed |
| `validate.sh --strict` on this phase | `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->
1. **The font's family name is "JetBrainsMono NF".** The installed Nerd Font registers that name, not "JetBrainsMono Nerd Font", so child 002 must pass it to every terminal's font option, and the launch flags written from memory in Q186's question still need checking against each terminal's docs.
2. **The installed Nerd Font has no italic.** Italic cells in the pictures use the upright face.
<!-- /ANCHOR:limitations -->

---


