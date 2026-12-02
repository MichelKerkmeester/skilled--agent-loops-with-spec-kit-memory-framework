---
title: "Implementation Summary"
description: "Planned state of phase 19.3: nothing has run yet."
trigger_phrases:
  - "improvements build implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build"
    last_updated_at: "2026-12-01T14:00:00Z"
    last_updated_by: "019-plan"
    recent_action: "Planned the twelve approved rows"
    next_safe_action: "Build the waves of plan.md section 3"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-003-summary"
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
| **Spec Folder** | 003-improvements-build |
| **Status** | In Progress |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 019 plan unit wrote this folder's docs on 2026-12-01 and the build unit planned the twelve rows on 2026-12-02.

### Probes

| Probe | Result |
|-------|--------|
| Head at the plan | `b4ee6a8b2598e9ea52660d82f7918e3ff171d1f6` |
| 018.009 follow-up merge | `aada42b8ac7`, an ancestor of the head |
| 018.012, 018.013, 018.014 and 018.019 merges | `3e2c50b5f88`, `811950ffaf9`, `ce58a78e8d9` and `64bb8395946`, each an ancestor of the head |
| T000 | Review verdict count 1, approval line count 1, no `Unmet` row in 002 or in the four 018 units |
| Crate per-binary split at the head, load 5 to 8, whole `cargo test` 32 s | `answer_flow` 12.69 s, lib 8.14 s, `chat` 6.34 s, `cli_client` 3.06 s, `pty_smoke` 1.48 s, `end_to_end` 0.18 s, `panes` 0.13 s, `render_keys` 0.07 s |
| Slowest single crate tests alone | `quit_starts_a_queued_answer_detached` 12.56 s, `answer_jumps_queued_reads` 8.17 s, `worker_reads_go_on_while_a_send_is_out` 6.36 s |
| `runner.vitest.ts` alone, load 8 | 129.8 s for 77 tests, the `IO-31` describe 57.8 s and one of its tests 42.5 s |
| `installer.vitest.ts` alone | 39.0 s for 110 tests |
| PF-02 worker cap 4, one `npm test` through the lock | wall 287 s, 72 files and 1577 tests passed, 1-minute load 5.18 before and 7.05 after |
| PF-02 worker cap 6, one `npm test` through the lock | wall 270 s, 72 files and 1577 tests passed, 1-minute load 7.05 before and 8.03 after |
| PF-02 worker cap 8, one `npm test` through the lock | wall 327 s, 72 files and 1577 tests passed, 1-minute load 8.03 before and 4.28 after |
| PF-02 cap chosen | 6, the lowest wall, 5.9 percent under the wall of 4, so the 5 percent tie rule does not apply. No run failed or timed out and every load was under 10 |
| Hang-up poll on this macOS, a C program | A closed pty gives `POLLHUP` only when `events` holds it. `isatty` still reads 1 after the hang-up |

### Phase 19.3: improvements-build

The PF rows the operator approves are built, each with its own test, and each is shown better than 002's re-measure past the noise margin by the same harness case, with 001's baseline kept beside it.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| The product files each approved row names | Planned | Named in `tasks.md` by T002 once rows are approved |
| Tests named after each row | Planned | One per row, Vitest or cargo |
| `scratch/harness/` | Planned | The harness copy |
| `scratch/after.jsonl`, `scratch/after.md` and the other readings | Planned | The measurements |
| `evidence/review.md` | Planned | The review rows |
| `spec.md`, `tasks.md`, `acceptance-criteria.md` and `implementation-summary.md` | Planned | The rows table, the build tasks, the Met rows and the close |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The close fills this section.

### Deviations

The plan unit wrote these docs from the 019 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Phase 2 held no task line at plan time | Its rows depended on the operator's approval in 002, so T002 added them on 2026-12-02 |
| 2 | Seeds corrected on this head | The table `Seeds corrected on this head` in `plan.md` |
| 3 | Every reading uses the harness copy and not 001's own file | `ADR-001`, `ADR-002` |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Opens after every 018 code unit | No shared file with a unit in flight. The coordinator's reading of Q054 |
| Same harness case before and after | Phase goal D4: each row's gain is shown better than 002's re-measure past the noise margin, with 001's baseline kept beside it |
| Vibe workers, at most 4 at once | The unit brief's executor and cap |
| `cargo test --frozen` in the crate gates | `--frozen` is `--locked` plus `--offline`, so the gate still fails on a stale `Cargo.lock` and also never reaches the network, which this child's goal D4 bars, and it matches the `--frozen` of 001's harness |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Not run. Each fails today, because nothing is built. |
| T000 to T002, read again at the plan commit | `rg -c '^- \[ \] T1[0-9]{2} ' $C/tasks.md` prints `12`, the T001 `diff` in `tasks.md` prints nothing, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **PF-07 may end at its own stop rule.** It then reads `waived` against an ADR with its numbers.
<!-- /ANCHOR:limitations -->

---
