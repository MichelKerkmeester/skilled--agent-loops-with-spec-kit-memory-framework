---
title: "Implementation Summary: Rate documentation drift by what a reader does with it"
description: "Descriptive doc drift is P2; drift a reader acts on stays P1, stated once."
trigger_phrases:
  - "doc drift severity rule implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/007-doc-drift-severity-rule"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Stated the documentation drift severity rule once and pointed both deep-review surfaces at it"
    next_safe_action: "Build phase 008-dispatch-gate-preamble"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "007-doc-drift-severity-rule-build"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Rate documentation drift by what a reader does with it

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 007-doc-drift-severity-rule |
| **Status** | Complete |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Reviewers kept rating stale wording and counts as P1, which held loops open on findings nobody acts on. The review doctrine now says where the line is, once, and the deep-review surfaces point to it.

### Rate documentation drift by what a reader does with it

`review-core.md` §2 has a Documentation Drift section: an outdated explanation, a stale count or example output, a history note or wording that changes nothing a reader does is P2. A documented step or command, an accepted contract such as a flag, schema, config key or exit code, and an expected value or user-visible behavior a reviewer checks by running the code stay P1. A changed file missing from scope is a scope gap, not drift. The deep-review severity table and the iteration prompt each carry the rule in one line and name the section.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/sk-code/sk-code-review/references/review-core.md` | Modified | Documentation Drift section |
| `.skilled/skills/system-deep-loop/deep-review/SKILL.md`, `.skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl` | Modified | Pointer lines |
| `.skilled/skills/system-deep-loop/runtime/tests/fixtures/golden-review-default/prompt-pack.md` | Modified | Same line in the baseline |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/doc-drift-severity-rule.vitest.ts`, test README | Created / Modified | Two cases and a row |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The two cases came first and failed. The section went into §2 next to the reach calibration, and the pointer lines carry both sides so a reviewer who never opens the doctrine still applies the rule.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Keep expected values a reviewer verifies by running the code at P1 | Research section 10: a broad P2 rule would hide wrong expected UI behavior |
| Name a scope gap as not drift | Round 24's third P1 was missing scope, which the rule must not lower |
| Point to the doctrine instead of copying it | One statement of the rule; the test keeps the pointers in step |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Rule and pointer cases | PASS: 2 tests |
| Review golden tests | PASS: 14 of 14 |
| Full runtime suite | PASS: 240 files, 4,151 passed, 11 skipped with phases 007 to 009 applied (baseline 237 and 4,140) |
| Runtime typecheck | PASS: exit 0 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The rule would not have closed round 24.** Its three P1s were two expected UI values and a scope gap, which stay P1. The rule removes descriptive P1s; it does not end loops by itself.
2. **Only round 24 was checked against the rule.** Earlier rounds were not re-rated.
<!-- /ANCHOR:limitations -->

---
