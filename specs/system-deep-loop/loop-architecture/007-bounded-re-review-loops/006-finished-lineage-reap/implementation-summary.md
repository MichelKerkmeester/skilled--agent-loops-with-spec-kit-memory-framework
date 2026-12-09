---
title: "Implementation Summary: Reap a finished lineage that does not exit"
description: "A lineage that finished but will not exit is now reaped and counted."
trigger_phrases:
  - "finished lineage reap implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/006-finished-lineage-reap"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Built the finished-lineage reap in the fan-out runner"
    next_safe_action: "Build phase 007-doc-drift-severity-rule"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "006-finished-lineage-reap-build"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Reap a finished lineage that does not exit

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 006-finished-lineage-reap |
| **Status** | Complete |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A lineage that wrote its report and logged its stop, then hung, used to hold its slot until someone killed it, and the kill threw its findings away. The runner now reaps such a lineage once everything it wrote in this attempt checks out and stops changing for two minutes, and its findings count.

### Reap a finished lineage that does not exit

While a lineage runs, the runner asks every 15 seconds whether it has finished in this attempt: a complete config, a legal stop and a completed synthesis in its state log after the attempt started, and a report written after the attempt started. Once that holds and the lineage's files stay unchanged for 120 seconds, it ends the process group, with SIGKILL 10 seconds later if needed. The result reads as a clean exit, so the usual completion checks decide success, and a `lineage_reaped` warning goes on the status ledger.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs` | Modified | Readiness, reap path, wiring and ledger row |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run-reap.vitest.ts` | Created | Seven cases |
| `.skilled/skills/system-deep-loop/deep-review/feature-catalog/loop-lifecycle/fanout-dispatch.md`, test README | Modified | Describe the reap |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The cases came first and failed. The readiness check reuses the runner's own post-exit completion check with the attempt's window, so a reap and a normal exit apply the same rules. The process cases run a real child that never exits.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| A reaped lineage succeeds through the normal path, with a note | The merge accepts every status other than failed, so a new status would need merge handling for no gain |
| Readiness is bound to this attempt's start | A report or stop row from an earlier attempt must never make a live lineage look finished |
| The grace window needs one unchanged artifact signature | A lineage still writing its synthesis must not be cut off |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Reap cases | PASS: 7 tests |
| Fan-out run tests | PASS: 256 tests with the reap and scope files |
| Full runtime suite | PASS: 237 files, 4,140 passed, 11 skipped (baseline 235 and 4,132), the 2 golden failures belonging to the prior phase and fixed there |
| Runtime typecheck | PASS: exit 0 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The reap waits at least two minutes.** A finished lineage still holds its slot for the grace window plus up to one poll.
2. **The full suite ran before the SIGKILL case and its delay override were added.** That case and the reap file were rerun on their own, 7 of 7.
<!-- /ANCHOR:limitations -->

---
