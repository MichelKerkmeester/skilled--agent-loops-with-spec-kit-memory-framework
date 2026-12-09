---
title: "Implementation Summary: Review scope rules: describing-doc sweep and round records"
description: "A first review now finds the docs that describe what changed, and round records stop drawing findings."
trigger_phrases:
  - "describing doc sweep implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Built the first-review describing-doc sweep and the round-record rule"
    next_safe_action: "Build phase 006-finished-lineage-reap"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "005-review-scope-rules-build"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Review scope rules: describing-doc sweep and round records

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 005-review-scope-rules |
| **Status** | Complete |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Two scope gaps kept the audited review going for rounds: describing docs nobody had touched stayed out of scope until round 20, and almost half the blocking findings were about the packet's own records of earlier rounds. A first review now sweeps describing docs into scope and records why each entered, and every iteration is told that a record of an earlier round is history.

### Review scope rules: describing-doc sweep and round records

Spec-folder scope discovery gains a seventh step. On a first review it seeds search terms from the paths, backticked symbols and quoted interface labels the packet docs already name, drops generic ones, searches an allowlisted doc surface, adds at most 20 matching files and writes `review/scope-sweep.md` with every term and added file. A re-review generation skips it, because its plan names its scope. The iteration prompt gains a ROUND RECORDS section, and the skill boundary names the sweep as its one widening of scope.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/deep/assets/deep-review.yaml` | Modified | Sweep step |
| `.skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl`, `.skilled/skills/system-deep-loop/deep-review/SKILL.md` | Modified | Round-record rule and boundary |
| `.skilled/skills/system-deep-loop/deep-review/manual-testing-playbook/initialization-and-state-setup/scope-discovery-and-dimension-ordering.md` | Modified | Scenario |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/review-scope-rules.vitest.ts` | Created | Contract checks |
| Compiled contract | Modified | Regenerated |
| Review golden prompt-pack baseline | Modified | The new section only; the baseline was not regenerated |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The contract checks were written first and failed. The sweep went into the spec-folder resolve rule, which the fan-out root already runs, so no runner change was needed. The round rule went into the prompt template every executor renders.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Round records are handled by a prompt rule, not by excluding files or sections | Whole-file exclusion hides changed acceptance conditions, and the scope file is a plain path list that cannot name sections |
| The sweep is workflow text, not a resolver module | The research found scope discovery already lives in the workflow and the fan-out root runs the same rule |
| The sweep runs on the first generation only | A re-review generation's plan already scopes it to what changed plus the prior findings' files |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Contract checks | PASS: 4 tests |
| Contract compile and drift check | PASS: `OK commands=2` |
| Full runtime suite | PASS: 237 files, 4,140 passed, 11 skipped (baseline 235 and 4,132); the 2 review golden cases that read the prompt pack failed until its baseline gained the new section, then 14 of 14 passed |
| Runtime typecheck | PASS: exit 0 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The sweep is model-executed.** Its terms and matches depend on the orchestrator following the step; the record makes each choice visible, not automatic.
2. **The counterfactual is unproven.** The archive shows the late docs would have entered scope earlier, not which findings reviewers would then have filed.
<!-- /ANCHOR:limitations -->

---
