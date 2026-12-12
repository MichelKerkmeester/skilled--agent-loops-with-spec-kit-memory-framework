---
title: "Acceptance Criteria: Alignment residuals for the bots work"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "bots alignment residuals acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/015-alignment-residuals"
    last_updated_at: "2026-12-12T06:54:35Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-015-alignment-residuals"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Alignment residuals for the bots work

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 015-alignment-residuals
**Level:** 2
**Status:** Complete
**Date:** 2026-12-12
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the bots runtime with the five fixes, When it typechecks and its suite runs, Then both pass, and the P2-2, P2-3 and P2-4 tests fail against main's files | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:469` explains why new words replace a grant's. `npm run typecheck` exited 0, and `npx vitest run --no-coverage` printed 1975 passed in 104 files. With main's `answer.ts`, `request-queue.ts` and `status-index.ts` restored, the three new or extended tests failed and the same-words test passed. | Met | - |
| AC-002 | REQ-002 | Given the scorer change, When `bots grants list` is scored and the advisor gates rerun, Then it routes to the bots hub and no gate falls below its baseline | `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts:90` defines the edge verb test the lift uses. `advisor_recommend` returned `system-skilled-bots` at 0.8676 after the rebuild. vitest printed 3593 passed against 3591, every eval metric equalled its baseline with an identical miss list, and the regression suite printed 88/88 against 86/86. | Met | - |
| AC-003 | REQ-003 | Given a scope that changes a `.rs` file, When the battery runs surface S17, Then three rows resolve their CI steps and pass, and a scope with no Rust file plans none | `.skilled/commands/assets/local-skilled-alignment/surface-map.yaml:579` opens S17. `run-battery.cjs --surfaces S17` printed `fired=S17 pass=3 fail=0` on `df6c66b8245..4f16ec7e229`, each row `ci-gated`, and planned 0 rows on `2d3831608f5~1..2d3831608f5`. | Met | - |
| AC-004 | REQ-004 | Given P2-1 and P2-5, When the existing tests run, Then they pass unchanged | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:397` is the early return under the bound. The done-bound tests and the runner suite passed with no edit to them, inside the 1975 passed above. | Met | - |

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

Every criterion is Met with evidence observed in this session, so nothing blocks closure.
<!-- /ANCHOR:closure -->
