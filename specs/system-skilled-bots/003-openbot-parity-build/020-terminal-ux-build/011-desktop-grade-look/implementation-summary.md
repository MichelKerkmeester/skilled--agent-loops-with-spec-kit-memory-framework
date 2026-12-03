---
title: "Implementation Summary"
description: "Stage 1 of the desktop-grade look: the child is scaffolded, the 020 parent and epic row 20 name it, and one 12-iteration DeepSeek research run through cli-pi has written its state to research/."
trigger_phrases:
  - "desktop grade look implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look"
    last_updated_at: "2026-12-03T20:00:00Z"
    last_updated_by: "020-011-stage-1"
    recent_action: "Scaffolded the child, amended the parents and ran the research"
    next_safe_action: "Coordinator dispatches the Fable synthesis of stage 2"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-011-stage-1"
      parent_session_id: null
    completion_pct: 20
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
| **Spec Folder** | 011-desktop-grade-look |
| **Completed** | Not yet. Stage 1 handed off on 2026-12-03, stages 2 and 3 on 2026-12-04, awaiting the operator's design approval |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Stages 1 to 3. The child exists, the 020 parent and the epic's row 20 name it, the research run gathered cited opportunities, the synthesis ranked them and was fixed after its peer review, and the design turns them into values, rules, 12 mockups and 14 build rows. Nothing in the crate has changed.

### Desktop-grade look for the terminal app

You get a research base for making the terminal app read like a dedicated desktop app: one lineage of 12 DeepSeek flash max iterations over our crate, Warp, the context repos and an online survey of desktop-grade TUIs and terminal protocols. The synthesis, the design and the build follow in stages 2 to 4.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md`, `decision-record.md`, `implementation-summary.md` | Created | The Level 3 child docs |
| `research/` | Created | The research topic, matrix, frontier seed, root config and the `pi` lineage's state |
| `../spec.md` | Modified | Phase map row 11, PD-1's crate order and eleven children |
| `../../spec.md` | Modified | Row 20's Focus names 011 and eleven children |
| `research/research.md` | Modified | The nine peer review findings fixed |
| `research/review.md` | Created | One row per finding with its fix and status |
| `design/visual-spec.md` | Created | The design: surface pairs, the scoped look, the background query, sync output, chrome, fills, selection, chips and links |
| `design/mockups/` | Created | `frames.md`, `build.py`, the renderer copy and the frames D01 to D12 |
| `decision-record.md` | Modified | ADR-002 to ADR-009 under Q110 |
| `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md` | Modified | The DL build rows, the stage 4 order and the stage 4 acceptance rows |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

`recommend-level.sh` set the level and `create.sh` scaffolded the child. `fanout-run.cjs --preview --only-lineage pi` showed the lineage command before the real run, and the run then went in the background with `PI_BLACKHOLE_PASSIVE=true`. Strict validation and the epic goal counts ran before the handoff commit.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The seven open questions settled under the overnight order Q110 (ADR-002 to ADR-008) | The coordinator's rulings, each the recommendation of the synthesis and its review, saved for the operator at 07:00 |
| Frames laid over 009's built bodies by a script (ADR-009) | No word or glyph can drift from 009, so the mockups show only the fills |
| One `pi` lineage through `--only-lineage` (ADR-001) | It keeps 019.001's lineage layout the coordinator asked for, and this stage stops before the synthesis Fable writes |
| Six seed nodes over our crate, Warp, two halves of the context repos, the online survey and the protocols | Each context repo sits in exactly one node, and every topic the order names has a node |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Research run | `ls research/lineages/pi/iterations/iteration-*.md \| wc -l` printed `12`; the runner exited 0 with `succeeded`, and `findings-registry.json` reads `COMPLETE` with 117 key findings |
| Strict validation of this child and the 020 parent | `validate.sh --strict --quiet` printed `RESULT: PASSED` for each at the handoff commit |
| Epic goal counts | The counts command of the epic goal printed `20`, `20`, `20` and `19` |
| Synthesis review | `rg -c '\| (P0\|P1) \|.*\| open \|' research/review.md` printed nothing, and the nine rows read `fixed` |
| Mockups | `/usr/bin/python3 design/mockups/build.py --check` printed `checked=12 stale=0` |
| Build rows | `rg -c '^\| DL-[0-9]{2} \|' spec.md` printed `14` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Nothing is rendered in a real window.** The contrast figures are computed, and macOS Terminal was not checked (ADR-007).
2. **The frontier cannot grow past depth 1.** The six seed nodes fill the node cap of six at 12 iterations, so leaves record follow-up questions without new nodes. The synthesis reads them from the registry.
<!-- /ANCHOR:limitations -->
