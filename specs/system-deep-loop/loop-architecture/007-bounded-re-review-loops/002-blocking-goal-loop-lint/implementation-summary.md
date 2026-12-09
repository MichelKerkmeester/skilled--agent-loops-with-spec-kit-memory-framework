---
title: "Implementation Summary: Blocking goal lint for uncapped review loops"
description: "The goal linter now blocks a review loop that has no round cap or no no-progress exit."
trigger_phrases:
  - "blocking goal loop lint implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/002-blocking-goal-loop-lint"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Built and verified the blocking loop-cap lint"
    next_safe_action: "Build phase 003-stable-finding-identity"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "002-blocking-goal-loop-lint-build"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Blocking goal lint for uncapped review loops

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-blocking-goal-loop-lint |
| **Status** | Complete |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A goal can no longer ask for "review again until 0 active P1" without saying when to stop. The goal linter flags that loop, exits 1, and the create-goal workflow refuses to hand the goal off until it names a round cap and a no-progress exit.

### Blocking goal lint for uncapped review loops

The rule reads the goal's Decisions and Completion Criteria, because the audited loop sat in a decision, not a criterion. It masks quoted text first, so a goal that quotes the unsafe wording as a warning is not flagged, and it never reads the log. A cap must count rounds or generations: "10 iterations" limits one review run, not how often it repeats. A cap or exit stated on any line of those two sections counts, since goals often put the cap in a separate criterion.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` | Modified | Loop-cap reader, `loop_cap` rows, exit 1 |
| `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs` | Modified | Eight loop cases and the exit codes |
| `.skilled/commands/create/assets/create-goal-auto.yaml`, `create-goal-confirm.yaml` | Modified | Blocking `step_loop_cap` |
| `sk-create-goal/references/authoring-standards.md` | Modified | The rule, its failure and its reader check |
| `sk-create-goal` SKILL, READMEs and playbook SCG-009 | Modified | Advisory rules 4 and 5, blocking loop cap |
| `system-spec-kit/templates/addons/acceptance-criteria.md.tmpl` | Modified | Fill guidance for loop rows |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Tests first: seven new cases failed, then the reader and exit code made them pass. A whole-repo census over 1,289 goals found one false positive, "a /deep:review loop ... reports 0 P0", so bare "loop" left the repeat words and that line became a negative test. The census then flagged only the 019 goal, whose D4 reruns a 10-iteration review "until a pass reports no P0 or P1". The audited goal as amended, with round 28 named the last, passes.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Blocking exit 1 only for `loop_cap`, rules 4 and 5 stay advisory | An advisory row is what let the audited loop through. Rules 4 and 5 have no measured precision yet, so blocking them would stop goals on guesses |
| The rule lives in the linter, not in check-goal.cjs | The research named the linter, and keeping check-goal's five checks unchanged leaves its RESULT line and every packet that passes it today alone |
| Cap and exit may sit anywhere in the two sections | Goals often state the cap in a separate criterion. Requiring it on the loop line would flag correct goals |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| lint-goal-criteria suite | PASS: 20 pass, 0 fail (12 before) |
| check-goal and template-parity suites | PASS: 20 and 4, unchanged |
| sk-create-skill typo-flags suite | PASS: 16 |
| system-spec-kit template cli tests (golden snapshots, own gate, phrase cleanup) | PASS: 35 |
| Playbook package validator | PASS, scenarios=10, violations=0 |
| Census `lint-goal-criteria.cjs --all` | goals_scanned=1289, loop_cap_violations=1 (the 019 goal), exit 1 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Paraphrases escape the pattern.** "Continue after each fix until the latest pass is clean" carries the same loop with none of the matched words. The authoring standard states the rule in words for a reviewer to apply.
2. **`--all` now exits 1 on this repository** because the completed 019 goal has an uncapped loop. No CI job runs `--all`. Amending that goal is left to its owner.
<!-- /ANCHOR:limitations -->

---
