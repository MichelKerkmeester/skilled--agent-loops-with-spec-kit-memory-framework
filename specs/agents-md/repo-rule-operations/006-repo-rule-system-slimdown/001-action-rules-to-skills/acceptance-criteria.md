---
title: "Acceptance Criteria: Phase 1: action-rules-to-skills"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "action rules to skills acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown/001-action-rules-to-skills"
    last_updated_at: "2026-12-09T08:18:05Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-action-rules-to-skills"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 1: action-rules-to-skills

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** agents-md/repo-rule-operations/006-repo-rule-system-slimdown/001-action-rules-to-skills
**Level:** 2
**Status:** Complete
**Date:** 2026-12-09
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the seven moved files, When `validate_document.py` runs on each, Then each prints VALID with 0 issues | `validate_document.py` on all seven: `✅ VALID`, `Total issues: 0` | Met | - |
| AC-002 | REQ-002 | Given the worktree, When grepping live files for `repo-rules/<moved rule>`, Then only manifest history bodies and synthetic test fixtures match | `rg` over non-spec, non-changelog files: hits only in `agents-md-manifest.json` history bodies and three test fixtures | Met | - |
| AC-003 | REQ-003 | Given the edited router and AGENTS.md, When the corpus checker and manifest check run, Then both pass | `check-repo-rules.cjs`: `RESULT: PASSED (11/11 checks)`; `agents-md-manifest.cjs --check`: `PASS: 44 sections, 31 pins` | Met | - |
| AC-004 | REQ-004 | Given each moved file, When its normalized lines are compared with the HEAD original, Then no line is missing or added | Normalized comparison: `missing=[] extra=[]` for all seven | Met | - |
| AC-005 | REQ-005 | Given the retargeted pointers, When the manifest budget prints, Then the prefix is at most 16,384 bytes | `Budget: 16298 / 16384 bytes to the last anchor` | Met | - |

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
<!-- FILL: Write Yes or No and one sentence. Name a criterion by its id only when it blocks closure. Never write a count of criteria or an id range, because every added row makes it wrong. GOOD: No. AC-002 is unmet. WEAK: All eight criteria AC-001 to AC-008 are met. -->

**Closeable:** Yes

Every criterion is Met with observed command output.
<!-- /ANCHOR:closure -->
