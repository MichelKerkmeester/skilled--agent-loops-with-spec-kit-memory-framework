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
    last_updated_at: "2026-11-29T19:48:47Z"
    last_updated_by: "claude-opus"
    recent_action: "Authored the acceptance criteria for the track move"
    next_safe_action: "Move the track, then meet the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "006-spec-track-rename"
      parent_session_id: null
    completion_pct: 10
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
**Status:** In Progress
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the 14,843 tracked files under the old track, When the move commit lands, Then `git ls-files specs/system-skill-advisor` prints nothing and git records each file as a rename | `git ls-files specs/system-skill-advisor \| wc -l` and `git show --stat -M` on the move commit | Unmet | - |
| AC-002 | REQ-002 | Given the moved track, When the rewrite runs again as a dry run, Then it reports zero identity edits and zero pointer edits | `node scratch/rewrite-track-locators.mjs --root specs/system-skilled-advisor --from system-skill-advisor --to system-skilled-advisor` | Unmet | - |
| AC-003 | REQ-003 | Given the moved parent, When the recursive strict validate runs, Then every folder prints `RESULT: PASSED` | `validate.sh specs/system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor --strict --recursive` | Unmet | - |
| AC-004 | REQ-004 | Given the baseline in `scratch/rg/`, When the historical rows of `plan.md` section 5 run, Then each prints its baseline count | `scratch/rg/after-counts.txt` beside `scratch/rg/before-counts-all.txt` | Unmet | - |
| AC-005 | REQ-005 | Given the regenerated indexes, When they are searched for an old-track path, Then nothing is found and the index check exits 0 | `generate-trigger-index.mjs --check` and the live `git grep` row of `plan.md` section 5 | Unmet | - |
| AC-006 | REQ-006 | Given the moved tree, When the parity test and the two vitest files run, Then they pass as they did before the move | `test_readme_verdict_parity.py` and the two vitest runs | Unmet | - |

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

The track has not moved yet, so every criterion is still open.
<!-- /ANCHOR:closure -->
