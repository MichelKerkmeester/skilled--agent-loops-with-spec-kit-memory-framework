---
title: "Implementation Summary"
description: "Planning record for build set C of the bots refinement. No code or asset has changed yet. This folder holds the spec, plan and ordered tasks for seven command asset fixes and a two-way VERB_SPECS comparator."
trigger_phrases:
  - "command assets drift test implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test"
    last_updated_at: "2026-12-10T10:53:59Z"
    last_updated_by: "template-author"
    recent_action: "Initialize continuity block"
    next_safe_action: "Replace template defaults on first save"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-command-assets-drift-test"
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
| **Spec Folder** | 005-command-assets-drift-test |
| **Completed** | Not started. This is the planning record, dated 2026-12-10. |
| **Level** | 1 |
| **Status** | Planned |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. Implementation has not started, and no file outside this folder has changed. This folder holds the plan for build set C of the bots refinement: seven fixes to the command assets of `/bots:run`, `/bots:create` and `/bots:schedule`, plus a two-way comparator test that checks those routes against the CLI.

### Phase 5: command-assets-drift-test

When this phase is built, a request to forget a fact through `/bots:run` stops with STATUS=FAIL and names the CLI form, instead of appending the sentence as a new fact. A successful chat reply or schedule preview shows its output. A healthy drain that leaves a request for the next pass ends STATUS=OK. A standing grant can be recorded with `--scope always --expires`, and the grant, workflow approve and stop remedies have a route. The combined synthesis finds that the two-way comparator catches three of these drifts (C3, C10 and C18), and the rest are prose-only items that the manual checks cover.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| None yet | Not started | The planned files are listed in spec.md section 3 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not started. The planned order is recorded in tasks.md: the baseline and a clean-tree check, then the asset edits, then the CLI export, then the comparator last. The manual checks and `validate.sh --strict` come after that. The planning pass re-opened the cited lines in the combined synthesis. Its findings are recorded in spec.md section 7 and plan.md section 1.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The comparator lands after the asset edits | Its first run then starts green, so a later red run shows a real drift |
| Refusal steps name each CLI form with the command prefix | The reverse check counts a named form as declared, so deleting the refusal fails the test for those flags |
| The forward check judges grammar, not values | `parseArgs` also enforces value rules, and a generic bot id cannot satisfy the intake-only flags |
| The status template quotes stdout and stderr | The O12 read failures are written to stderr, so a stdout-only field does not close O12 |
| The status is Planned, as the brief asked | The sibling phases say Draft, and this choice is an open question for the operator |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Cited lines in the combined synthesis, for set C | Most hold as cited. Three claims need correcting. They are the O12 closure with stdout only, the C12 smallest change and the CLI-only verb list. The C9 remain line is on stderr, which the synthesis does not state. spec.md section 7 and plan.md section 1 carry the detail. |
| CLI export list, measured at the repository root | `VERB_SPECS` is absent, as the Measured Behavior block of spec.md shows |
| Runtime suite baseline | Pending: T002 |
| `validate.sh --strict` on this folder | Pending: T036 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Nothing has run.** No test, typecheck, host run or manual check ran during planning. Every check in tasks.md is pending.
2. **Four items have no automated check.** C8, C9, C12 and C17 rest on the manual checks in T032 to T034, which need a disposable checkout with a drain job.
3. **The waiver list is a judgment.** A hand count gives about 35 waivers, most on pass-through routes. The strict rule is the operator's call (spec.md section 7). The inventory task records the exact count.
<!-- /ANCHOR:limitations -->

---
