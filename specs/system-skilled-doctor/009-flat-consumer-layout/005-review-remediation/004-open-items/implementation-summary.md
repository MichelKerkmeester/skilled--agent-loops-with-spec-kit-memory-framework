---
title: "Implementation Summary: 004-open-items"
description: "Not started. Every deep-review self-check row will reach the ledger, scenario SKD-015 will cover the repository-root re-pin stage, and staged re-pin requests will route to system-skilled-doctor while sk-git keeps its own requests."
trigger_phrases:
  - "open items implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/005-review-remediation/004-open-items"
    last_updated_at: "2026-12-08T20:30:00Z"
    last_updated_by: "orchestrator"
    recent_action: "Phase planned from the review report's process deviations and alignment findings B-2 and D-2"
    next_safe_action: "Wait for phase 3 to merge, then run /speckit:implement on this folder"
    blockers: []
    key_files:
      - ".skilled/commands/deep/assets/deep-review.yaml"
      - ".skilled/skills/system-skilled-doctor/manual-testing-playbook/manual-testing-playbook.md"
      - ".skilled/commands/doctor/_routes.yaml"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "plan-005-004-open-items"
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
| **Spec Folder** | 004-open-items |
| **Completed** | Not started |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing yet. This phase is planned and starts after phase 3 merges.

### 004-open-items

A deep review's self-check will record every adjudication it makes, not only the first. An operator will have a scenario for staging a re-pin of a tree vendored at the repository root. A request to stage that re-pin will reach the doctor skill.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `spec.md`, `plan.md`, `tasks.md` | Created | The phase plan |
| `scratch/selfcheck-loop-probe.cjs` | Created | Runs the YAML's self-check block with two rows and counts the gateway calls |
| `scratch/repin-routing-probes.json`, `scratch/sk-git-control-probes.json` | Created | The routing probes and the sk-git controls |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not started. `tasks.md` holds the ordered steps and the check for each one.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Redirect the gateway's stdin, not the loop's input | `</dev/null` on the one node call is the smallest change, and a copy of the YAML with it printed `fed=2 reached=2` |
| Put the loop test in the bookkeeping emission vitest | That file already tests what `deep-review.yaml` hands the gateway |
| Tune routing through `/doctor:skill-advisor tune` | It is the advisor's own route, it limits writes to triggers and boosts, and it runs the advisor suite after |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Planning docs: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` | Run at the end of planning. Phase work not started |
| Baselines on 2026-12-08 | Self-check probe `fed=2 reached=1`, playbook `scenarios=80 violations=0`, re-pin probes `pass=2 fail=5`, sk-git controls `pass=5 fail=0`, bookkeeping vitest 2 passed |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Planned, not built.** Every line in `tasks.md` is still open.
2. **The D-2 item needs the operator.** `tune` asks for approval at each phase boundary, so an unattended run stops there.
<!-- /ANCHOR:limitations -->

---
