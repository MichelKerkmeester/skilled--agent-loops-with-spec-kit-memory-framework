---
title: "Implementation Summary"
description: "Planned state of phase 13: nothing is built yet."
trigger_phrases:
  - "grants and skills implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017, 018.001, 018.008, 018.009 and 018.012 are merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-013-grants-and-skills"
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
| **Spec Folder** | 013-grants-and-skills |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 13: grants-and-skills

Approvals that stick: an approved skill lands as a skill, and the operator can give one bot a standing grant for one action kind that always expires. The phase gives you a skill file the loader reads and a grant you can list and revoke.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts`, `skills.ts`, `answer.ts`, `approval-ladder.ts`, `needs-you.ts`, `runner.ts`, `state-root.ts` | Planned | The draft install, the loader check, the grant store and the ladder rung |
| `.skilled/bin/bots.cjs` | Planned | `--scope always --expires`, `grants list` and `grants revoke` |
| `.skilled/crates/bots-tui/src/keys.rs`, `src/state.rs`, `src/model.rs`, `src/cli.rs`, `src/view/overlay.rs`, `tests/answer_flow.rs` | Planned | The grant row of UI-30 and its confirm line |
| `.skilled/skills/system-skilled-bots/runtime/tests/skill-proposal.vitest.ts`, `answer.vitest.ts`, `approval-ladder.vitest.ts` | Planned | One named test per row |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `refusals.md` | Planned | The grant record and the two expiry refusals |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/decision-record.md` | Planned | The IO-31 record T001 writes from the recorded answer |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | IO-31 is built in full, D2 to D4 are replaced and REQ-004 has no `Waived` branch | Operator answer "Bot + kind, with expiry" of 2026-11-29 (Q040), which overrides `006-approval-grants/spec.md:204` |
| 2 | REQ-005 to REQ-008 are added, one per part of the answer the plan did not test | The answer needs an expiry on every grant, a cap, list and revoke verbs refused inside a bot run and a numbered grant option in the approval prompt |
| 3 | The grant verbs, `--scope always --expires`, the two refusals and the 24-hour cap are the orchestrator's defaults, and the grant is a numbered option in the approval prompt | The operator chose the scope (Q040) and the numbered prompt (Q042), not these names. `bots grants list\|revoke` follows `006-approval-grants/spec.md:204` |
| 4 | REQ-003's check joins S1 | A child goal holds three to seven criteria |
| 5 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 6 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The draft lands in its skill folder and the loader reads it | An over-budget draft is refused by name, and the draft body holds the run's recorded steps rather than a stub line |
| The decision record is written from the recorded answer, not a new question | The answer "Bot + kind, with expiry" (Q040) overrides the scope `006-approval-grants/spec.md:204` recorded as too wide |
| One bot, one action kind and an expiry on every grant | There is no grant without an expiry, and the 24-hour cap is the orchestrator's default, so the record marks it revisable |
| A grant store, a ladder rung, the two grant verbs and the grant row with its confirm line and no letter key. It follows the approved parity key map and interaction spec of `016.004` | The names and the refusals `grant-expiry-required` and `grant-expiry-over-cap` are the orchestrator's defaults, revisable in the record |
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
2. **The grant verbs, the `--expires` flag and the 24-hour cap are the orchestrator's defaults.** The operator chose the scope, not these names, and T001 records them as revisable in `decision-record.md`. The operator's answer at Q040 would confirm the scope, and the record's own rows would confirm the names.
3. **The two refusals are the orchestrator's defaults.** T001 records them as revisable in `decision-record.md`.
4. **The W30 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

