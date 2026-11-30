---
title: "Implementation Summary"
description: "Planned state of phase 2: nothing is built yet."
trigger_phrases:
  - "cli clarity implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity"
    last_updated_at: "2026-11-29T18:40:57Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-cli-clarity"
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
| **Spec Folder** | 002-cli-clarity |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |

Base: bd3433033eecb576ba3edd9bc6aa927480fd0431

<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 2: cli-clarity

This phase makes a checker refusal name its invariant, turns a `--json` failure into one object, remembers the Skilled tree and lets the CLI tell a failed read from an empty list. Refusals name themselves and reach scripts, the tree is remembered and reads tell failure from empty.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/bots.cjs` | Planned | Refusal lines, empty states and the JSON error |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Planned | Refusal reason and tree resolution |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Planned | The `skilledTree` key |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Planned | The error class reads the existing `REFUSAL_CAUSES` export |
| `.skilled/skills/system-skilled-bots/runtime/tests/` | Planned | Row tests, including new `cli-json-error.vitest.ts` |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Planned | The error object section |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Planned | The new refusal details |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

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
| One invariant names the refusal reason | Two or more keep `checker-failed`, exit codes do not change and the floor case is already named and stays |
| `skilledTree` is an optional config key | The order is the flag, the key, then today's resolution |
| The two refusals name the path and the fix | Both details name the path tried and the fix |
| A failed read prints its own line | It prints `bots: read failed: <what>` and never the empty-state line, and a row built from a damaged file shows `unknown` |
| Four empty states gain one teaching line | The line is copied from the screen's pane copy |
| A `--json` refusal writes one object to stderr | No prose line is written and the class comes from the runner's taxonomy |
| The two `ui` refusals name the CLI reads | Each gains one sentence naming `bots status`, `bots activity`, `bots inbox` and `bots routines` |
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
2. **The W21 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---


