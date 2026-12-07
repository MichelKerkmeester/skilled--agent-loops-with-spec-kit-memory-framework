---
title: "Acceptance Criteria: Stop a chat send and show its progress"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "stop and progress acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/002-stop-and-progress"
    last_updated_at: "2026-12-07T15:20:43Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-stop-and-progress"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Stop a chat send and show its progress

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/002-stop-and-progress
**Level:** 2
**Status:** Draft
**Date:** 2026-12-07
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given two live runs of one bot, When `requestStop` is given one run id, Then only that run has a stop file | The run-control test | Unmet | - |
| AC-002 | REQ-002 | Given a chat send to a stub executor that sleeps, When it gets SIGTERM, Then the executor group is gone, the run record says stopped by the operator and the send exits non-zero | The chat send test | Unmet | - |
| AC-003 | REQ-003 | Given a pending send, When Esc is pressed, Then the child gets SIGTERM, is killed with its group if it outlives the stop wait, and the turn is drawn as stopped | The send stop test and the stopped turn golden | Unmet | - |
| AC-004 | REQ-004 | Given no pending send, When Esc is pressed while typing, Then the input is left and the draft kept | The key test | Unmet | - |
| AC-005 | REQ-005 | Given both suites, When `npm test`, `npm run typecheck` and `cargo test --locked` run, Then each exits 0 | The suite outputs with their counts | Unmet | - |
| AC-006 | REQ-006 | Given a stub run with three event types, When the chat send waits on it, Then it writes three step lines, at most one a second | The step line test | Unmet | - |
| AC-007 | REQ-007 | Given a step line, When the working line is drawn, Then it shows the step beside the seconds, and `working…` before any step | The working line goldens | Unmet | - |
| AC-008 | REQ-008 | Given a stderr with step lines and one warning, When the send ends, Then the notice carries only the warning | The filter test | Unmet | - |
| AC-009 | REQ-009 | Given the stop and progress scenarios, When an external executor CLI runs them, Then each verdict is PASS and recorded | The executor run logs and `goal.md` section 4 | Unmet | - |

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

Nothing is built yet. Every row is Unmet.
<!-- /ANCHOR:closure -->
