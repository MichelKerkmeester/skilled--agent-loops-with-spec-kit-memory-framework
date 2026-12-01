---
title: "Implementation Summary"
description: "Planned state of phase 11: nothing is built yet."
trigger_phrases:
  - "declared chain implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain"
    last_updated_at: "2026-11-29T18:41:06Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-011-declared-chain"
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
| **Spec Folder** | 011-declared-chain |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 11: declared-chain

The drain follows a chain the operator approved, under a stored hash, a step cap and no re-entry. No bot run touches the queue.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts`, `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts` | Planned | The chain reader and planner, with the row tests |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts`, `installer.ts`, `state-root.ts`, `run-record.ts` | Planned | The drain hook, the approval store and the `workflow` group |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` and its fixture | Planned | The chain fixture |
| `.skilled/bin/bots.cjs` | Planned | The approve verb |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `refusals.md` | Planned | The `workflow` group and the refusal |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Planned | The new `chain.ts` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Base: 384f58ee72311c20d31817b734388c1efbc9a53f

The unit opened on 2026-12-01 in its own worktree, cut from `system-skilled-bots` at the base above, which already holds 017, 015, 001 to 008. The Measured Behavior checks still showed the gap there: `ls $RT/lib/chain.ts` failed and `rg -c 'workflow approve' $B` printed nothing. `CHILD_REFUSED_VERBS` sits at line 235 now, not 211, with the same ten verbs. Z4 fills the rest of this section after the build.

### Parked Tasks

| Task | Waits for |
|------|-----------|
| T002, the approval store in `installer.ts` and `state-root.ts` | 018.010 merged |
| T006, the approve verb in `bots.cjs` | The surface set |
| T007, the contracts and `lib/README.md` | The surface set |
| Z1 and Z5 | The surface set |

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
| The drain is the actor that enqueues a chain step | On a `completed` outcome it enqueues each step whose `needs` are all complete, with source `chain` |
| `bots workflow approve <workflow-id>` stores the sha256 of the workflow file under the state root | It is refused inside a bot run with `child-write-refused: workflow runs no write inside a bot run` |
| A hash that differs from the approved one stops the drain | A file whose hash differs from the approved one makes the drain enqueue nothing |
| `CHAIN_STEP_CAP` is 8 | A step runs at most once per chain run |
| `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS` | No bot run touches the queue |
| The drain hook sets the run record's `workflow` group | It does so on the runs it queued |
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

1. **The line estimate.** The Level 3 rating rests on an inferred estimate of about 800 lines with tests, not a measurement. The phase diff line count at Z4 confirms or corrects it.
2. **The W28 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---
