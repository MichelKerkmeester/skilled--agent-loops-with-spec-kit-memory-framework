---
title: "Acceptance Criteria: Review scope rules: describing-doc sweep and round records"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "describing doc sweep acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Met every criterion"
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
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Review scope rules: describing-doc sweep and round records

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `005-review-scope-rules`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-09
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a first review of a spec folder, When scope discovery runs, Then it seeds terms from changed paths, public symbols and visible labels, searches an allowlisted surface and writes `scope-sweep.md` | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-scope-rules.vitest.ts:37` and `:45` pass against the resolve rule | Met | - |
| AC-002 | REQ-002 | Given any iteration, When its prompt renders, Then it carries the ROUND RECORDS rule and keeps acceptance conditions and completion claims in scope | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-scope-rules.vitest.ts:57` passes against the template | Met | - |
| AC-003 | REQ-003 | Given a re-review generation, When scope discovery runs, Then the sweep is skipped; generic terms are dropped and at most 20 files are added | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-scope-rules.vitest.ts:45` checks the first-generation rule and the generic-term rule | Met | - |
| AC-004 | REQ-004 | Given the skill boundary, When read, Then it names the sweep as the one widening of scope | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-scope-rules.vitest.ts:51` passes | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes

Every criterion is met with observed evidence.
<!-- /ANCHOR:closure -->
