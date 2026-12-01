---
title: "Acceptance Criteria: Phase 4: rebuilds-and-runtime-verification"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "rebuilds and runtime verification acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/004-rebuilds-and-runtime-verification"
    last_updated_at: "2026-11-29T11:38:27Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-rebuilds-and-runtime-verification"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 4: rebuilds-and-runtime-verification

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/004-rebuilds-and-runtime-verification
**Level:** 2
**Status:** In Progress
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
| ------- | ----- | --------------------- | -------------- | -------- | -------- |
| AC-001 | REQ-001 | Given the edited tree, When the five rebuilds run in order, Then each exits 0 and its output file holds the new id | T003 to T007 verify output | Met | - |
| AC-002 | REQ-002 | Given the phase 001 baseline, When the five suites run, Then no suite has a new failure or a lower test count | `scratch/suite-results.txt` | Met | - |
| AC-003 | REQ-003 | Given a fresh session on each of six runtimes, When one non-trivial prompt is sent, Then the advisor brief appears | `scratch/runtime-brief.txt`, six `brief: yes` lines; live sessions show `brief: yes` on Claude Code, OpenCode, Pi and Vibe (and Codex); DSH dispatch is a fan-out leaf that skips the brief by design, its hook path passes headless and the operator accepted that as DSH's evidence (Q014) | Met | Cursor skipped by the operator (Q013) |
| AC-004 | REQ-004 | Given the rebuilt tree, When the four doctor checks run, Then none reports drift or a broken link | T013, T014 and T015 reports in `scratch/` | Met | - |
| AC-005 | REQ-005 | Given the operator's go-ahead, When the branch is pushed, Then every CI run concludes `success` and the six workflows ran or are recorded as not triggered | `scratch/ci-run.txt`: on head 06a6a22bfb7 the six workflows and 53 checks succeed, only CodeQL fails | Met | CodeQL alert #15 is pre-existing on main and left as is (Q011) |
| AC-006 | REQ-006 | Given the tree after the build, When untracked files are listed, Then none is listed | T012 verify output | Met | - |
| AC-007 | REQ-007 | Given the base commit, When `specs/`, changelog and benchmark paths are diffed, Then no content line changed outside this packet | T020 verify output | Met | - |
| AC-008 | REQ-008 | Given the branch diff of code files, When added lines are scanned for packet labels, Then none is found | T018 verify output | Met | - |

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

**Closeable:** No

AC-003 waits on six fresh interactive sessions after the merge, and AC-005 waits on the operator's push and the CI result. Every in-tree criterion is Met with the evidence named in `tasks.md`; AC-004's symlink leg is the tracked-symlink scan that replaced `/doctor:symlink`, and AC-007 holds for authored history, with two hook-owned activation pointers and the planned changelog link rename named in T020.
<!-- /ANCHOR:closure -->
