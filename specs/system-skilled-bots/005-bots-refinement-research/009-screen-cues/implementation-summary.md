---
title: "Implementation Summary"
description: "Planning record for build set G of the bots refinement research: one in-flight-aware waiting count, PgUp and PgDn from the composer and Alt+T on the Inbox tab. Nothing is built yet."
trigger_phrases:
  - "screen cues implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/009-screen-cues"
    last_updated_at: "2026-12-10T10:54:01Z"
    last_updated_by: "template-author"
    recent_action: "Planning docs written, implementation not started"
    next_safe_action: "Run tasks.md T001, the baseline cargo test, before any edit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-009-screen-cues"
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
| **Spec Folder** | 009-screen-cues |
| **Status** | Planned |
| **Completed** | Not completed: implementation not started |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. This folder holds the plan for build set G of the bots refinement research: one needs-you count that leaves out an answer in flight, PgUp and PgDn that scroll the transcript while the composer has focus and Alt+T that opens the theme list on the Inbox tab. Terminal users see no change until the build runs.

### Phase 9: screen-cues

The packet is planning only. `spec.md` holds the problem, the scope, the requirements and two open questions. `plan.md` holds the code map with line citations and the three phases. `tasks.md` holds eighteen ordered build tasks, all unchecked, each with the verify command it needs.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues/spec.md` | Created | Problem, scope, requirements, success criteria, risks and open questions for this phase |
| `specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues/plan.md` | Modified | Approach, code map with citations, phases, testing strategy and rollback |
| `specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues/tasks.md` | Modified | Ordered build tasks with verify commands |
| `specs/system-skilled-bots/005-bots-refinement-research/009-screen-cues/implementation-summary.md` | Modified | This record, with no build output yet |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered. The build checks are in `tasks.md`: the baseline run (T001), the unit and reducer tests (T007, T010, T012), the pinned counts (T013), the golden review (T014), the ephemeral id scan (T015) and one cargo run from the final state (T016). The planning phase ran no cargo command, because a build writes `target/` inside the `bots-tui` folder, which is outside this packet.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Route `is_open` and `open_count` through the existing `waiting` predicate, and do not write a third predicate | One predicate keeps the tab bar count, the Inbox mark and Alt+N from disagreeing again. |
| Re-export `waiting` from the `state` module for the component | The `attention` module is private to `state`, so the component cannot name it without a re-export. |
| Add the PageUp and PageDown rows under `When::Typing` and reuse `Action::PageUp` and `Action::PageDown` | The Typing arm drops both keys today (`TUI/src/update/chat.rs:784`), and a new action would open a second scroll path. |
| Put the two Typing rows and the Inbox Alt+T row on `FooterLine::Help` | The footer lines keep their text, so only the help lists and the golden key table change. |
| Insert the Inbox Alt+T row after the Main row, which sits past `SHELL_SPLIT` | The split index stays at 11, so the existing split test keeps its meaning. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Source citations re-opened at the planning commit | Confirmed for every cited path except one line range, which drifted by two lines (`TUI/src/update/chat.rs:186-203` starts at 184), as `plan.md` section 3 records |
| `validate.sh --strict` on this folder at planning | `RESULT: PASSED`, with 0 errors and 0 warnings |
| DQI from `extract_structure.py` at planning | spec 87, plan 87, tasks 75, implementation summary 79 |
| Cargo suite, golden review and ephemeral id scan | Not run: implementation not started |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **An answer in flight leaves the Waiting group.** Routing `is_open` through `waiting` moves the in-flight row to the Closed group, removes its needs-you mark and changes what the detail page shows until the answer lands. Workaround: confirm `spec.md` open question 1 before the build.
2. **The terminal title keeps the last count.** The title reads the cached `open_count`, which refreshes only on an Inbox read. Workaround: decide `spec.md` open question 2 before the build.
<!-- /ANCHOR:limitations -->

---
