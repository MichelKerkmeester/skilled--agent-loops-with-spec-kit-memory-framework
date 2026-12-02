---
title: "Acceptance Criteria: Phase 1: skill-folder-move-and-identity"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "skill folder move and identity acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/001-skill-folder-move-and-identity"
    last_updated_at: "2026-11-29T11:38:17Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-skill-folder-move-and-identity"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 1: skill-folder-move-and-identity

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/001-skill-folder-move-and-identity
**Level:** 3
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
| ------- | ----- | --------------------- | -------------- | -------- | -------- |
| AC-001 | REQ-001 | Given the workspace after T008, When the old paths are tested, Then none exists and the three new paths exist | T006, T007 and T008 verify output | Met | - |
| AC-002 | REQ-002 | Given the workspace after T009, When every tracked symlink is resolved, Then 11 links print `ok` and none prints `BROKEN` | T017 verify output | Met | - |
| AC-003 | REQ-003 | Given the moved folder, When `name`, `skill_id` and the package name are read, Then each prints the new id | T010 verify output and `rg -n '^name:' $R/SKILL.md` | Met | - |
| AC-004 | REQ-004 | Given the phase scope, When the residue command runs, Then every printed line is recorded with a keep class | T016 verify output and `scratch/kept-lines.txt` | Met | - |
| AC-005 | REQ-005 | Given a clean workspace before T006, When the five suites run, Then `scratch/baseline.txt` holds one `suite:` line each | T004 verify output | Met | - |
| AC-006 | REQ-006 | Given the base commit, When the frozen files are diffed with rename detection, Then no content line changed | T018 verify output | Met | - |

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
