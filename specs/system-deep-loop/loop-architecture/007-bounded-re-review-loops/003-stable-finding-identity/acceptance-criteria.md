---
title: "Acceptance Criteria: Stable finding identity across lineage rows"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "stable finding identity acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Met every criterion"
    next_safe_action: "Build phase 004-bounded-re-review-mode"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "003-stable-finding-identity-build"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Stable finding identity across lineage rows

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `003-stable-finding-identity`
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
| AC-001 | REQ-001 | Given round 14's four AC-003 rows, When they are grouped, Then they form one identity, and a distinct AC-006 row on the same file stays apart | `.skilled/skills/system-deep-loop/runtime/tests/unit/finding-identity.vitest.ts:31` and `.skilled/skills/system-deep-loop/runtime/tests/unit/finding-identity.vitest.ts:39` pass. Archive measurement: round 14 reads 11 raw and 8 distinct P1 | Met | - |
| AC-002 | REQ-002 | Given three lineages filing one P1 under three ids, When the review merge runs, Then `activeP1` is 3, `distinctActiveP1` is 1 and the verdict is unchanged | `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-merge.vitest.ts:594` passes. `.skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs:1271` computes the counts | Met | - |
| AC-003 | REQ-003 | Given the same rows in reverse order, When grouped, Then the key is equal; given a P1 and a P0 rewording, Then the identity counts as P0 | `.skilled/skills/system-deep-loop/runtime/tests/unit/finding-identity.vitest.ts:67` and `.skilled/skills/system-deep-loop/runtime/tests/unit/finding-identity.vitest.ts:57` pass | Met | - |
| AC-004 | REQ-004 | Given two untitled rows on one file, When grouped, Then they stay two identities | `.skilled/skills/system-deep-loop/runtime/tests/unit/finding-identity.vitest.ts:75` passes | Met | - |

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
