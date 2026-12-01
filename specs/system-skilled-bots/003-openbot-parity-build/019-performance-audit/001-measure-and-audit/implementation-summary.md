---
title: "Implementation Summary"
description: "Planned state of phase 19.1: nothing has run yet."
trigger_phrases:
  - "measure and audit implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit"
    last_updated_at: "2026-12-01T14:00:00Z"
    last_updated_by: "019-plan"
    recent_action: "Planned the phase"
    next_safe_action: "Run tasks.md from its first task"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-001-summary"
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
| **Spec Folder** | 001-measure-and-audit |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 019 plan unit wrote this folder's docs on 2026-12-01.

### Phase 19.1: measure-and-audit

A harness and a baseline of RAM and CPU over the runtime, the long-lived jobs, the screen and the suites, then thirteen research iterations, twelve on Vibe and one on Fable 5.2 high, rank the improvements by value and cost.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `scratch/harness/measure.mjs` and `scratch/harness/cases.json` | Planned | The harness and its case table |
| `scratch/baseline.jsonl` and `scratch/baseline.md` | Planned | The baseline over four surfaces |
| `research/` | Planned | The fan-out's lineages, merged registry and ranked `research.md`, written by the workflow |
| `spec.md`, `tasks.md`, `acceptance-criteria.md` and `implementation-summary.md` | Planned | The workflow's note and findings block, the ticks, the Met rows and the close |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The close fills this section.

### Deviations

The plan unit wrote these docs from the 019 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | No dry-run `topic_digest` is recorded in the plan | The 016 precedent recorded one at plan time. This plan unit runs no workflow, so T013 records it before the run |
| 2 | Acceptance checks hold no shell pipe and no regex alternation inside a table cell | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe. Process substitutions, `-e` patterns and `if` blocks stand in |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Measure before research | Every finding stands on a baseline number with its command, head, load and repeat count (phase goal D2) |
| Vibe x12 beside Fable 5.2 high x1 | The operator's answer of Q054. The 12 is the coordinator's revisable default, three per surface |
| Lineages measure nothing | A single run is never a finding, so a number a lineage wants becomes a harness case for 002 |
| The Signal daemon and the tunnel are read, not run | They are third-party binaries that need the network, which phase goal D1 rules out |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Not run. Each fails today, because nothing has run. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Fable model id rests on a probe.** The `cli-claude-code` roster doc names `claude-fable-5-1`, while a probe on 2026-12-01 answered `OK` for `claude-fable-5-2` at `high`. T002 probes it again before the run.
2. **No dry-run digest was recorded at plan time.** T013 records it right before the run.
<!-- /ANCHOR:limitations -->

---
