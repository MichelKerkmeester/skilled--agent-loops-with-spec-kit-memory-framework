---
title: "Implementation Summary: Bounded re-review mode"
description: "Review-until-clean is now a capped chain of scoped generations with a named stop."
trigger_phrases:
  - "bounded re-review implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/004-bounded-re-review-mode"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Built and verified the bounded re-review mode"
    next_safe_action: "Build phase 005-review-scope-rules"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "004-bounded-re-review-mode-build"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Bounded re-review mode

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 004-bounded-re-review-mode |
| **Status** | Complete |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

`/deep:review --rereview` replaces "review again until clean". Each generation reviews only what changed since the last one plus the files of its open P0 and P1 findings, must replay those findings before it stops, and ends with one of five named outcomes. The chain stops at three generations unless the operator raises the cap, and stops early when the distinct finding count stops falling.

### Bounded re-review mode

Every review run now records a snapshot of the reviewed tree at its start and a decision after synthesis. `--rereview` archives the packet as a restart does, then plans from the archived packet: it refuses when that generation did not finish through the workflow, was clean, ran no iteration, stalled, left nothing to review, or when the next generation would pass the cap, and the refusal puts the archive back. The plan's scope replaces scope discovery, and its generation and prior finding count go into the config, where the fix replay gate reads them on every executor path. The decision is appended to the review report as a Re-review Decision section.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs` | Created | Snapshot, plan and decide |
| `.skilled/commands/deep/assets/deep-review.yaml` | Modified | Plan, snapshot, scope, config and decision steps |
| `.skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs`, `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs`, `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs` | Modified | Replay gate, lineage values and generation stop reasons |
| `.skilled/commands/deep/review.md`, `.skilled/commands/deep/assets/deep-review-presentation.txt`, `.skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md`, compiled contract | Modified | Flags, bindings and protocol |
| Tests and READMEs | Created or modified | Two new test files and cases in three others |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The script and its tests came first, written against a temp git repository. The replay gate, lineage value and workflow wiring each started as failing tests. The workflow test runs the plan step's own shell against temp folders, so the archive rollback is shown working rather than read. A two-generation chain through the CLI then ran fixAndRerun, a two-file scope, stalled and a refused plan.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Generation stop reasons sit in a new `GENERATION_STOP_REASONS` enum, and the session `STOP_REASONS` and the ledger schema stay unchanged | Deviation from the research, which said to register the new reasons there. Each generation's own session still ends on an ordinary stop reason such as converged; the cap and stall outcomes say why no further generation opens, so adding them to the session enum would let a session claim a stop it never made |
| `--rereview` reads the packet the restart just archived, instead of the research's `--rereview-of=<prior generation>` | The prior generation is always the packet being archived, so asking for its path again only adds a way to name the wrong one |
| The logic lives in a new `rereview.cjs`, not in `workflow-steps.cjs` | Snapshot, plan and decide share state files and refusal handling; one script with tests keeps them together |
| Each generation is an explicit run, never automatic | Findings must be fixed between generations, and an automatic chain would multiply archive growth, which reached 7.7 GB in the audited run |
| Clean needs a PASS verdict and no failed required gate as well as 0/0 | Round 12 of the audited run reached 0/0 with failed coverage |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Script and workflow wiring tests | PASS: 18 tests |
| Contract compile and drift check | PASS: `OK commands=2` |
| Full runtime suite | PASS: 235 files, 4,132 passed, 11 skipped (baseline 234 and 4,120); the only failures were 4 test-first cases of the next phase, in a file not part of this commit |
| Runtime typecheck | PASS: exit 0 |
| Two-generation CLI chain | fixAndRerun, scope of 2 files, stalled, refused plan at exit 3 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The cap of 3 is a judgment.** It was not measured against past chains; `--rereview-cap` changes it per chain.
2. **Pre-existing packets have no snapshot or decision.** A packet reviewed before this change cannot open a chain until it is reviewed once more.
3. **Replay rows are counted by the orchestrator.** The gate enforces the required count; whether each replay row is genuine is still the reviewer's evidence.
<!-- /ANCHOR:limitations -->

---
