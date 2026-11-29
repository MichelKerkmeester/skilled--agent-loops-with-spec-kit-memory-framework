---
title: "Implementation Summary"
description: "Planned state of phase 17: nothing is built yet."
trigger_phrases:
  - "architecture map implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map"
    last_updated_at: "2026-11-29T19:49:44Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once Depends on has merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-017-architecture-map"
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
| **Spec Folder** | 017-architecture-map |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 17: architecture-map

This phase gives you one place where the whole of skilled bots and how it connects is planned and documented, before any other 018 child builds, and kept current by each of them. It documents how every part connects as built and as the 018 children will leave it, in one `ARCHITECTURE.md` with ASCII diagrams and one HTML system map.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `.skilled/skills/system-skilled-bots/assets/architecture-map.html` | Planned | Architecture doc and HTML system map |
| `.skilled/skills/system-skilled-bots/README.md`, `.skilled/skills/system-skilled-bots/SKILL.md` | Planned | One link line each |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/` | Planned | Opus high review record and the writer's plan conflicts, covering `018-channel-setup` and `019-first-run-setup` and reading the parity interaction spec and key map of `016.004` |
| Later children's spec docs named in `plan-conflicts.md` | Planned | One fix per named conflict |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The whole child is new: the 018 plan held sixteen children and no architecture map | Operator request and three AskUserQuestion answers of 2026-11-29, recorded in Q040 |
| 2 | It is numbered 017 but builds first, in W19 alone, and every later wave shifts by one | "First 018 step, kept current (Recommended)". Taking the next free number renames no folder |
| 3 | `ARCHITECTURE.md` is validated as `readme` | `validate_document.py` lists no architecture class, and on `system-deep-loop/ARCHITECTURE.md` it warns `document_type_fallback` without `--type` and exits 0 with `--type readme` |
| 4 | Planned connections carry a child slug, not a child number | A number such as `018.010` is a spec id, which the product voice rules keep out of a skill doc |
| 5 | There is no Z1, Z2 or Z3 | The Opus high review replaces the Fable medium pass, by the operator's answer "Fable high writes, Opus reviews (Recommended)" |
| 6 | Z2, a Fable 5.2 medium review of the link lines and the plan-conflict edits, is added | 018's D5 asks for a Fable medium review of each child before it merges, and the Opus high review covers only the two architecture files. An orchestrator auto-decision of 2026-11-29, for operator review |
| 7 | D9 is deleted | The rename child 015 owns the rename in both architecture files, and in W19 the mode folder is still `bots-author/`, which D5's `path:line` rule must be free to cite (plan review ruling, 2026-11-29) |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| `ARCHITECTURE.md` follows sk-doc's skill architecture template with its eight fixed sections, and its diagrams are ASCII in fenced `text` blocks | The template fixes the eight sections, and the diagrams are ASCII with no Mermaid |
| The HTML map is one standalone file built through `/design:diagram` with `--output-format html-svg` | It opens with `<!doctype html>` and draws the map as inline SVG |
| Fable 5.2 high writes both files and a fresh Opus high agent checks every claimed connection against the code | On `REVISE` Fable high makes one revision pass and Opus high re-checks, and the record's last line reads `Final verdict: PASS` |
| The writing tasks stop at `HANDOFF ARCHITECTURE`, and Vibe writes only the link lines and the packet docs | The unit orchestrator cannot dispatch agents, so the top orchestrator dispatches the writer and the reviewer |
| A planned connection is tagged `[planned: <child slug>]` and a built one `[built: <child slug>]` | A `Waived` row shows no connection, and every current-state claim cites `path:line` |
| The docs are in product voice, as 017's guides are | No spec id, no `specs/` path, no phase talk and no use of the word "packet", so a mode lives in a "mode folder" |
| The writer lists every wrong connection in `evidence/plan-conflicts.md`, one row per conflict ending `\| open \|` or `\| fixed \|`. It also covers `018-channel-setup` and `019-first-run-setup`, and reads the parity interaction spec and key map of `016.004` | Each is fixed in that child's spec docs through a Vibe brief before that child builds |
| The skill-root entry follows `.skilled/repo-rules/skill-hub-routing.md` as 017 did | No mode, router or manifest file changes, so `generate-leaf-manifest.cjs --check` and `parent-skill-check.cjs` still pass |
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

1. **The line estimate.** The Level 2 rating rests on an inferred estimate, not a measurement: an S row is about 90 lines with tests and an M row about 300, and this phase holds one of each. The diff size after the build confirms or corrects it.
2. **The module and verb counts.** The module check reads 51 modules in `runtime/lib` and the verb check reads 19 verbs in `bots --help`, both at `ba5e43cfd1b`. Every 018 child adds a module or a verb, so both counts move. Re-running the two loops on the merged code confirms the doc still names every one.
3. **The conflict list.** D7 rests on one read of the code by the writer, so a wrong connection that read misses stays in that child's spec docs. A later child's build that hits a connection its docs get wrong confirms a miss.
<!-- /ANCHOR:limitations -->

---
