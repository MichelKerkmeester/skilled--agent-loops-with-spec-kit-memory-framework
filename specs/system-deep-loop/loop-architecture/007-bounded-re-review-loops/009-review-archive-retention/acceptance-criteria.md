---
title: "Acceptance Criteria: Strip bulk from older review archives"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "review archive retention acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/009-review-archive-retention"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Met every criterion"
    next_safe_action: "Close the parent packet"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "009-review-archive-retention-build"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Strip bulk from older review archives

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `009-review-archive-retention`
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
| AC-001 | REQ-001 | Given three archives, When retention runs, Then the newest stays whole, the older two lose only the bulk and each gets a manifest | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts:51` passes | Met | - |
| AC-002 | REQ-002 | Given `--keep-whole 0` or a missing root, When retention runs, Then it exits 3 refused or exits 0 with nothing pruned | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts:118` passes | Met | - |
| AC-003 | REQ-003 | Given a symlinked bulk folder, When retention runs, Then the link goes and its target stays | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts:82` passes | Met | - |
| AC-004 | REQ-004 | Given the review workflow, When read, Then retention runs after the lifecycle archive and re-review plan and in the confirm restart path | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts:133` passes; drift check exit 0 | Met | - |
| AC-005 | REQ-005 | Given an older archive whose `vibe-home` holds read-only folders, When retention runs, Then `vibe-home` is gone and the iterations stay | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts:99` failed with `ENOTEMPTY` before the fix and passes after it; on the chat UX review archive the fixed script pruned 26 archives and freed 7.34 GiB, 9.4 GB down to 989 MB | Met | - |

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
