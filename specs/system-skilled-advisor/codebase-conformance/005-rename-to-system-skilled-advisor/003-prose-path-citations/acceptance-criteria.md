---
title: "Acceptance Criteria: Phase 3: prose-path-citations"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "prose path citations acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/003-prose-path-citations"
    last_updated_at: "2026-11-29T11:38:27Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-prose-path-citations"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 3: prose-path-citations

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/003-prose-path-citations
**Level:** 2
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
| ------- | ----- | --------------------- | -------------- | -------- | -------- |
| AC-001 | REQ-001 | Given `AGENTS.md` after T003, When line 64 is read, Then it names the new hook doc path and `test -f` on that path exits 0 | T003 verify output | Met | - |
| AC-002 | REQ-002 | Given the prose scope, When the residue command runs, Then every printed line is recorded with a keep class | T008 verify output and `scratch/kept-lines.txt` | Met | - |
| AC-003 | REQ-003 | Given the manifest edited in phase 002, When it is searched for the old and new hook doc path, Then the new one is found and the old one is not | T009 verify output | Met | - |
| AC-004 | REQ-004 | Given the short-token counts taken before T003, When they are recounted after T007, Then the two files do not differ | T010 verify output | Met | - |

### Status values

| Value | Meaning |
| ------- | --------- |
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

All criteria were verified on 2026-11-29 with the evidence named in `tasks.md`.
<!-- /ANCHOR:closure -->
