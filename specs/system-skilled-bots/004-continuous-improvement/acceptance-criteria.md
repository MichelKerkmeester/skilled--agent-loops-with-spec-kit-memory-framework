---
title: "Acceptance Criteria: Continuous improvement loop for system-skilled-bots"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "continuous improvement acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement"
    last_updated_at: "2026-12-04T00:00:00Z"
    last_updated_by: "cycle-01"
    recent_action: "Wrote the criteria and marked the ones cycle 01 proved"
    next_safe_action: "Each later cycle re-proves AC-001, AC-004, AC-005 and AC-006 on its head"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "ci-loop-cycle-01"
      parent_session_id: null
    completion_pct: 15
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Continuous improvement loop for system-skilled-bots

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** system-skilled-bots/004-continuous-improvement
**Level:** 2
**Status:** In Progress
**Date:** 2026-12-04
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a cycle's head, When `suite-lock.sh <runtime> npm test` and `npm run typecheck` run, Then both exit 0 | The test and typecheck numbers in that cycle's `cycles.md` row | Unmet | - |
| AC-002 | REQ-002 | Given the branch at 07:00, When `git diff --name-only 587f2cb0707..HEAD` runs, Then no path under `.skilled/crates/`, `specs/system-skilled-bots/003-openbot-parity-build/`, `THIRD_PARTY_NOTICES.md`, `terminal-screen.md` or `assets/screenshots/` is listed | The diff listing at the last cycle | Unmet | - |
| AC-003 | REQ-003 | Given a behavior fix commit, When its new test runs against the parent commit's code, Then it fails, and on the fix it passes | The before and after lines in each cycle's row | Unmet | - |
| AC-004 | REQ-004 | Given a finished cycle, When `cycles.md` is read, Then it holds one row for that cycle with area, executors, findings, fixed, held, commits and gates | `rg -n '^\| NN ' cycles.md` per cycle | Unmet | - |
| AC-005 | REQ-005 | Given a cycle's head, When the playbook validator runs on the bots playbook, Then it prints `violations=0` | The validator line in that cycle's row | Unmet | - |
| AC-006 | REQ-006 | Given a cycle's end, When `validate.sh <packet> --strict --quiet` runs, Then it prints `RESULT: PASSED` | The validator line in that cycle's row | Unmet | - |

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

The loop runs until 07:00, and every criterion is judged across all cycles, so each stays open until the last cycle proves it.
<!-- /ANCHOR:closure -->
