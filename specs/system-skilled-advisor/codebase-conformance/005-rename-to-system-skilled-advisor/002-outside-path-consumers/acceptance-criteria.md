---
title: "Acceptance Criteria: Phase 2: outside-path-consumers"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "outside path consumers acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/002-outside-path-consumers"
    last_updated_at: "2026-11-29T11:38:26Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-outside-path-consumers"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 2: outside-path-consumers

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/002-outside-path-consumers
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
| AC-001 | REQ-001 | Given the phase scope without the four regenerated files, When the residue command runs, Then every printed line is recorded with a keep class | T017 verify output and `scratch/kept-lines.txt` | Met | - |
| AC-002 | REQ-002 | Given the new runtime paths, When `git check-ignore -q` runs on a dist file and the graph database, Then it exits 0 | T019 verify output | Met | - |
| AC-003 | REQ-003 | Given the six workflows, the setup action and the move drill, When each is counted for the old id, Then each prints 0 | T007 verify output | Met | - |
| AC-004 | REQ-004 | Given both cleanup scripts, When each is searched for the new launcher name, Then it is found and `bash -n` exits 0 | T006 verify output | Met | - |
| AC-005 | REQ-005 | Given the two open research items, When Setup ends, Then each has a non-empty record naming the reader or the searches that found none | T003 and T004 verify output | Met | - |
| AC-006 | REQ-006 | Given the short-token paths, When they are listed after the phase, Then all three exist and the route name occurs once in `_routes.yaml` | T011 and T018 verify output | Met | - |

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

All six criteria were verified on 2026-11-29 with the evidence named in `tasks.md`.
<!-- /ANCHOR:closure -->
