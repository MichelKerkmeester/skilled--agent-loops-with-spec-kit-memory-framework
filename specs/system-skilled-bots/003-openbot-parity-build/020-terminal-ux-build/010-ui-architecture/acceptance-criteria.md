---
title: "Acceptance Criteria: Phase 10: ui-architecture"
description: "The criteria the ui-architecture child must satisfy before it may close: the research, the design and its approval."
trigger_phrases:
  - "ui architecture acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture"
    last_updated_at: "2026-12-02T22:28:47Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-010-ui-architecture"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 10: ui-architecture

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture`
**Level:** 2
**Status:** Draft
**Date:** 2026-12-02
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the fan-out finished, When `research/research.md` is read, Then each of the three parts has one ranked options table | `rg -c '^## .*Ranked options' $C/research/research.md` prints `3` | Unmet | - |
| AC-002 | REQ-002 | Given the crate at the research head, When the inventory table is checked, Then every row's file and line resolves | The check of every row is recorded in `implementation-summary.md`, and `rg -c '^## .*Component inventory' $C/research/research.md` prints `1` | Unmet | - |
| AC-003 | REQ-003 | Given the synthesis, When each kept citation is opened, Then it resolves or is marked unverified | The counts checked and dropped are in `implementation-summary.md` | Unmet | - |
| AC-004 | REQ-004 | Given the design, When its last line is read, Then it is the approval line and reads Met only after the operator approves | `tail -n 1 $C/design/ui-architecture.md` prints `\| **Approved** \| Met \|` | Unmet | - |
| AC-005 | REQ-005 | Given the final state, When the validator runs, Then it passes | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED` | Unmet | - |

Every command runs from the repository root with `C` as this folder.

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

**Closeable:** No

The design has not been written, so AC-004 blocks closure.
<!-- /ANCHOR:closure -->
