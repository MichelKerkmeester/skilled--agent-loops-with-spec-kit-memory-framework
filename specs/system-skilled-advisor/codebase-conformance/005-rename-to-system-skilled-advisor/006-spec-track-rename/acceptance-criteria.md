---
title: "Acceptance Criteria: Phase 6: spec-track-rename"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "spec track rename acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/006-spec-track-rename"
    last_updated_at: "2026-11-29T20:24:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Met every criterion with cited evidence"
    next_safe_action: "Operator decides the push and merge, then rebuilds specs/descriptions.json on main"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "006-spec-track-rename"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 6: spec-track-rename

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 006-spec-track-rename
**Level:** 2
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the 14,843 tracked files under the old track, When the move commit lands, Then `git ls-files specs/system-skill-advisor` prints nothing and git records each file as a rename | `scratch/rg/after-counts.txt:2` prints 0 tracked files at the old path; `scratch/evidence.txt:9` shows 14,838 renames and `scratch/evidence.txt:6` the 16 add and delete pairs that make up the rest of the 14,854 moved files | Met | - |
| AC-002 | REQ-002 | Given the moved track, When the rewrite runs again as a dry run, Then it reports zero identity edits and zero pointer edits | `scratch/rg/after-counts.txt:3` prints every count 0, and `scratch/rg/after-counts.txt:6` prints 0 packet-level pointers naming the old track | Met | - |
| AC-003 | REQ-003 | Given the moved parent, When the recursive strict validate runs, Then every folder prints `RESULT: PASSED` | `scratch/evidence.txt:31` through `scratch/evidence.txt:37` hold the seven `RESULT: PASSED` lines | Met | - |
| AC-004 | REQ-004 | Given the baseline in `scratch/rg/`, When the historical rows of `plan.md` section 5 run, Then each prints its baseline count | `scratch/rg/after-counts.txt:9` (91 and 91), `scratch/rg/after-counts.txt:11` (19,936 and 19,936) and `scratch/rg/after-counts.txt:12` (26,643 and 26,643) | Met | - |
| AC-005 | REQ-005 | Given the regenerated indexes, When they are searched for an old-track path, Then nothing is found and the index check exits 0 | `scratch/rg/after-counts.txt:4` prints 0 and `scratch/evidence.txt:17` records the check's exit 0 | Met | - |
| AC-006 | REQ-006 | Given the moved tree, When the parity test and the two vitest files run, Then they pass as they did before the move | `scratch/evidence.txt:21`, `scratch/evidence.txt:24` and `scratch/evidence.txt:27` | Met | - |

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

Every criterion is met with the evidence its row cites.
<!-- /ANCHOR:closure -->
