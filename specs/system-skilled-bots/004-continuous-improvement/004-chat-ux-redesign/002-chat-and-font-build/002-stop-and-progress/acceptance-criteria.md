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
**Status:** Complete
**Date:** 2026-12-07
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given two live runs of one bot, When `requestStop` is given one run id, Then only that run has a stop file | `run-control.vitest.ts`: two fabricated live leases, a stop with one run id writes one stop file; 1889 of 1889 passed in the clean-env run | Met | - |
| AC-002 | REQ-002 | Given a chat send to a stub executor that sleeps, When it gets SIGTERM, Then the executor group is gone, the run record says stopped by the operator and the send exits non-zero | `cli-chat.vitest.ts` "a SIGTERM ends the run the send started…": the stub's pid is gone, the record says `stopped-by-operator`, the send exits non-zero; passed in the same run | Met | - |
| AC-003 | REQ-003 | Given a pending send, When Esc is pressed, Then the child gets SIGTERM, is killed with its group if it outlives the stop wait, and the turn is drawn as stopped | `a_stop_flag_ends_a_send_that_honours_sigterm`, `a_send_that_ignores_sigterm_is_killed_after_the_grace`, `esc_stops_a_pending_send_and_a_second_esc_does_nothing`, `a_stopped_reply_reads_stopped_by_you_and_is_not_red`, and the golden `chat: a run stopped by you` (one dim run, no red); 1260 crate tests passed | Met | - |
| AC-004 | REQ-004 | Given no pending send, When Esc is pressed while typing, Then the input is left and the draft kept | `esc_leaves_when_no_send_is_out` passes, and the draft-keeping Esc row is unchanged when no send is out | Met | - |
| AC-005 | REQ-005 | Given both suites, When `npm test`, `npm run typecheck` and `cargo test --locked` run, Then each exits 0 | Clean env: `npm test` 1889 passed, `npm run typecheck` exit 0; `cargo test --locked` 1260 passed 0 failed | Met | - |
| AC-006 | REQ-006 | Given a stub run with three event types, When the chat send waits on it, Then it writes three step lines, at most one a second | `cli-chat.vitest.ts` "writes one step line per new event type…": `working`, `starting`, `writing`, `finishing` from a stub with three event types; passed in the clean-env run (the earlier session mutation-checked it) | Met | - |
| AC-007 | REQ-007 | Given a step line, When the working line is drawn, Then it shows the step beside the seconds, and `working…` before any step | Goldens `chat: a send at the tool step` (`using a tool… 14s · Esc to stop`) and the sending frames (`working… 3s · Esc to stop`); `the_working_line_names_the_step_the_run_reached` passes | Met | - |
| AC-008 | REQ-008 | Given a stderr with step lines and one warning, When the send ends, Then the notice carries only the warning | `every_step_line_is_dropped_and_a_warning_stays` passes; BOT-187 printed `progress rows: 0` on both variants | Met | - |
| AC-009 | REQ-009 | Given the stop and progress scenarios, When an external executor CLI runs them, Then each verdict is PASS and recorded | BOT-186 and BOT-187 each PASS on the stub and on cli-pi llmgateway `glm-5.3-flash`, run by a cli-pi DeepSeek V4.1 Flash worker (`scratch/bot-186-verdict.md`, `scratch/bot-187-verdict.md`, `goal.md` section 4) | Met | - |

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

Every row is Met on evidence observed on 2026-12-07 at `b179b35245d`: both suites, the typecheck, the goldens, the live stop in the release binary and both scenarios on an external executor.
<!-- /ANCHOR:closure -->
