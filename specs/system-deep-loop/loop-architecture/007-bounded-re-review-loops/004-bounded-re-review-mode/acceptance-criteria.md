---
title: "Acceptance Criteria: Bounded re-review mode"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "bounded re-review acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/004-bounded-re-review-mode"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Met every criterion"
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
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Bounded re-review mode

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `004-bounded-re-review-mode`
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
| AC-001 | REQ-001 | Given a prior generation past the cap, clean, notRun, stalled, with nothing left to review or with no decision, When the plan runs, Then it refuses, and the workflow step puts the archive back | `.skilled/skills/system-deep-loop/runtime/tests/unit/rereview.vitest.ts:130`, `:147`, `:155` and `:123` pass. `.skilled/skills/system-deep-loop/runtime/tests/unit/rereview-workflow-wiring.vitest.ts:69` runs the step's shell: exit 3 and the archive back in place | Met | - |
| AC-002 | REQ-002 | Given 0/0 with a failed coverage gate, When decided, Then it is not clean; given the last generation the cap allows, Then it is capReached with follow-ups | `.skilled/skills/system-deep-loop/runtime/tests/unit/rereview.vitest.ts:170` and `:176` pass | Met | - |
| AC-003 | REQ-003 | Given a distinct P0 plus P1 count that did not fall, When decided, Then the outcome is stalled with stop reason `rereviewStalled`, and repeated rows count once | `.skilled/skills/system-deep-loop/runtime/tests/unit/rereview.vitest.ts:184` and `.skilled/skills/system-deep-loop/runtime/tests/unit/lifecycle-taxonomy.vitest.ts:42` pass. The CLI chain stalled at generation 2 and refused the next plan | Met | - |
| AC-004 | REQ-004 | Given a committed fix and a prior P1 on another file, When generation 2 is planned, Then its scope is the changed file plus the finding file, and a deleted file is left out | `.skilled/skills/system-deep-loop/runtime/tests/unit/rereview.vitest.ts:105`, `:69`, `:84` and `:93` pass | Met | - |
| AC-005 | REQ-005 | Given a generation 2 config with 4 prior findings, When the stop decision runs, Then 4 replay rows are required and fewer block the stop; the fan-out root hands the block to each lineage | `.skilled/skills/system-deep-loop/runtime/tests/unit/stop-decision.vitest.ts:664` and `:1143` pass. `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run.vitest.ts:704` passes | Met | - |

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
