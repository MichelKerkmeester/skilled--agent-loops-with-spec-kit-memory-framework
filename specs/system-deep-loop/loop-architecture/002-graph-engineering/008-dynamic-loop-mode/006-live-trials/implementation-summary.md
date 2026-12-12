---
title: "Implementation Summary"
description: "The bots loops pass check as contracts, and two real loops reached a recorded stop, one of them fixing 15 real findings in the mode."
trigger_phrases:
  - "live trials implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials"
    last_updated_at: "2026-12-10T18:15:01Z"
    last_updated_by: "template-author"
    recent_action: "Phase shipped and verified"
    next_safe_action: "None; the phase is complete"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-live-trials"
      parent_session_id: null
    completion_pct: 100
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 006-live-trials |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The loop contract held up on real work. The three bots loops were written as contracts and all pass `check`, and two real `/deep:loop` runs reached a recorded stop: a list loop over five build gates ended `done`, and a review rotation over the new code ended `capped` after fixing 15 real findings.

### Phase 6: live trials

Run 1 checked the whole build as five read-only gates and recorded each one with its real exit code. Run 2 reviewed three areas (the runner, the command and the packet docs) for two rotations, with DeepSeek V4.1 Flash max as the reviewer and a fixer after each review. It found and fixed 1 P0 and 5 P1 in round 1 and 9 P1 in round 2, and the runner suite grew from 39 to 51 tests along the way.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `scratch/trials/bots-004-rotation/`, `bots-005-graph/`, `bots-005-011-list/` | Created | The three bots loops as contracts |
| `scratch/trials/contracts-run.md` | Created | `check` and `next` output for each, and the contract gaps found |
| `scratch/trials/run-1-verify-build/` | Created | Contract, `loop-state.jsonl` and log of run 1 |
| `scratch/trials/run-2-review-rotation/` | Created | Contract, `loop-state.jsonl`, log and per-round findings and fix reports of run 2 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

A cli-codex worker wrote the three bots contracts from the bots packets. The orchestrator ran both real loops strictly through `loop.cjs`: `next`, dispatch, verify, `record`, then `status`. In run 2 the cli-codex fixer hit its ChatGPT usage limit. The driver had recorded two fixes as verified because the unchanged test suite still passed. The orchestrator stopped the run, appended `failed` rows to correct them, and on the operator's choice recorded `repaired` rows that swap the fixer to DeepSeek before resuming. The driver now counts a fix only when the fixer exits 0 and reports its `FIXED` line.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Correct the false rows with new rows instead of editing the file | The state file is append-only, so the record shows both the mistake and its correction |
| Swap the fixer through a `repaired` row | The contract's repair status exists for exactly this case: the old command, the reason and the new command stay on record |
| Run 2 reviews the mode's own code | A real loop on live code tests the contract and improves the build in the same pass |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `loop.cjs check` on the three bots contracts | Exit 0 for the rotation, the graph and the list |
| `loop.cjs next` on each | A ready set: `review-area`, `t001` and `t002` |
| `loop.cjs status` on run 1 | `stop: done`, 5 of 5 rows verified with exit 0 |
| `loop.cjs status` on run 2 | `stop: capped`, 6 of 6 units verified in round 2 |
| Runner suite after run 2 and the count guard | 51 passed, 0 failed |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A list loop cannot carry a prerequisite.** The bots 005-011 list has one item that waits on three others. Write such a loop as a graph.
2. **A nested convergence loop needs its own packet.** The bots 005-011 item that runs a six-area review to convergence cannot be one row. Give it a child packet with its own rotation contract.
3. **A verify command that only reruns tests cannot prove a fixer ran.** Run 2 showed it. Check the executor's own exit and report line as well.
<!-- /ANCHOR:limitations -->

---


