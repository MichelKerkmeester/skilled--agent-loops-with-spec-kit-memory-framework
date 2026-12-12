---
title: "Implementation Summary"
description: "A goal Loop row the lint bounds, a loop.md table and loop.cjs check, which refuses a broken loop contract before any round runs."
trigger_phrases:
  - "contract implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/002-contract"
    last_updated_at: "2026-12-10T18:18:35Z"
    last_updated_by: "generate-context"
    recent_action: "Phase shipped and verified"
    next_safe_action: "None; the phase is complete"
    packet_purpose: "Purpose: A packet can declare a list, rotation or graph loop that a checker validates and the goal lint bounds."
    blockers: []
    key_files:
      - "spec.md"
      - "goal.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-contract"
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
| **Spec Folder** | 002-contract |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A packet can now declare a loop that a script checks and the goal lint bounds. A goal.md Decisions row such as `Loop: rotation. Round cap: at most 3 rotations. No-progress exit: ...` is a loop declaration, and `loop.cjs check` refuses a `loop.md` that breaks the contract.

### Phase 2: contract

You describe a loop in two small files beside the goal. The `Loop:` row names the shape (list, rotation or graph), the round cap and the no-progress exit. `loop.md` holds one six-column table of items plus an optional `repeat:` line for rotations. `loop.cjs check` prints one JSON line and exits 0 on a valid contract, 1 on a broken one and 2 on a usage error, so a broken loop is caught before any round runs.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` | Modified | A `Loop: list|rotation|graph` row counts as a loop, and `rotations` counts as a cap unit |
| `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs` | Modified | Three tests: an uncapped `Loop:` row, a capped row and the rotations unit |
| `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md` | Modified | One paragraph in section 4 on the `Loop:` row |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Created | The contract format with one example per shape |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Created | The `check` subcommand |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Created | One valid case per shape and one failing case per rule |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The workspace lint baseline was recorded first (`loop_cap_violations=1`, a pre-existing goal in 019-memory-decommission-branch-landing). Two cli-codex workers (GPT Luna, xhigh, fast tier) built the lint change and the checker in parallel, and a third added the authoring paragraph. The orchestrator read every diff, reran both test suites and reran the lint. The checker's no-progress test was later widened to the lint's own exit wording so a goal that passes the lint cannot fail `check`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The lint treats a `Loop:` row as a loop even without until-clean wording | A rotation or graph declared another way would otherwise pass uncapped |
| `loop.cjs` copies the lint's exit pattern instead of requiring the lint | A goal that passes the lint must pass `check`, and the deep-loop packet should not import a sk-doc script |
| One shared script with subcommands | The runner phase adds next, record and status to the same parser without a second contract reader |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/` | PASS, 47 tests, 0 failed |
| `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` | PASS, 28 tests at the end of this phase (later phases raised the count) |
| Workspace `loop_cap_violations` before and after | 1 and 1, unchanged |
| `rg -n 'repeat:' .../deep-loop/references/loop-contract.md` | Prints matching lines |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A list loop cannot carry a prerequisite.** The bots 005-011 trial found a list item that waits on others. Declare such a loop as a graph instead.
2. **The lint accepts a cap anywhere in Decisions or Completion Criteria.** The authoring guidance asks for it on the `Loop:` row itself, which `loop.cjs check` enforces.
<!-- /ANCHOR:limitations -->

---


