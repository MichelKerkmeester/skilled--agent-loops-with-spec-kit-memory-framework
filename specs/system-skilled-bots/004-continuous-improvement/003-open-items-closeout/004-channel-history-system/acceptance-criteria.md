---
title: "Acceptance Criteria: Phase 4: channel-history-system"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "channel history acceptance"
  - "network chat history acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/004-channel-history-system"
    last_updated_at: "2026-12-05T17:40:00Z"
    last_updated_by: "design-step"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "design-004-channel-history-system"
      parent_session_id: null
    completion_pct: 10
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 4: channel-history-system

<!-- SPECKIT_LEVEL: 3 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 004-channel-history-system
**Level:** 3
**Status:** In Progress
**Date:** 2026-12-05
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a chat on each of Telegram, Slack, Signal and WhatsApp, When a second message arrives after the first was answered, Then its run's block holds the first message, its reply and the second, in that order | One vitest case per transport in `runtime/tests/channel-transports.vitest.ts`, red output kept in `evidence/`, then green | Unmet | - |
| AC-002 | REQ-002 | Given a conversation file `h1, h2, b1, h3`, When the drain dispatches the request of `h2`, Then the block reads `h1, b1, h2` | Drain case in `runtime/tests/queued-run.vitest.ts`, red then green | Unmet | - |
| AC-003 | REQ-003 | Given two chats of one bot and two identities sharing a chat id, When each runs, Then no block, list or search holds the other's text | Two isolation cases in `runtime/tests/conversation.vitest.ts` | Unmet | - |
| AC-004 | REQ-004 | Given a conversation and the bot's memory file, When `/reset` or `bots chat <id> --reset` runs, Then the conversation file is gone and the memory file's bytes are unchanged | Transport and cli-chat cases | Unmet | - |
| AC-005 | REQ-005 | Given a Slack or Telegram message in a thread, When it is answered, Then it is stored under the thread's own id and the reply carries the thread | Slack and Telegram transport cases | Unmet | - |
| AC-006 | REQ-006 | Given stored conversations, When `--list`, `--search`, `--delete` and `--prune --older-than <days>` run, Then each prints its documented shape and a missing or non-positive day count exits 2 before any remove | cli-chat cases in `runtime/tests/cli-chat.vitest.ts` | Unmet | - |
| AC-007 | REQ-007 | Given 45 earlier messages, When the block is rendered, Then it holds the newest within the bounds and a note naming the 5 left out | Render case in `runtime/tests/conversation.vitest.ts` | Unmet | - |
| AC-008 | REQ-008 | Given a conversation with two speakers, When it is rendered, Then each human line names its speaker | Render case in `runtime/tests/conversation.vitest.ts` | Unmet | - |
| AC-009 | REQ-009 | Given the new scenarios and test conversations, When each runs with the stub and with pi GLM 5.3 Flash through a pi-worker DeepSeek worker, Then each row reads PASS | `evidence/scenario-runs.md`; playbook validator prints `violations=0` | Unmet | - |
| AC-010 | REQ-010 | Given the docs, When they are read against the code, Then ARCHITECTURE, USER-GUIDE and the feature catalog describe the append, the dispatch render and the new flags | `rg` lines recorded in `evidence/`; the Measured Behavior rerun shows `appendMessage=1` per transport | Unmet | - |
| AC-011 | REQ-001 | Given the finished lane, When the whole gate runs, Then `npm test` and `npm run typecheck` exit 0 against the recorded baseline | `suite-lock.sh` output in `evidence/` | Unmet | - |
| AC-012 | REQ-003 | Given the finished lane, When an Opus 5.5 medium review runs, Then it leaves no P0 or P1 open (parent D7) | The coordinator's review record | Pending | - |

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

Only the design is done; the build criteria are all unmet and the review row waits for the coordinator.
<!-- /ANCHOR:closure -->
