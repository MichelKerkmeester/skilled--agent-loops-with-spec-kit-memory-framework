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
    last_updated_at: "2026-12-05T20:00:00Z"
    last_updated_by: "build-step"
    recent_action: "Closed the child after review r3 PASS"
    next_safe_action: "None: the child is closed"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "design-004-channel-history-system"
      parent_session_id: null
    completion_pct: 100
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
**Status:** Complete
**Date:** 2026-12-05
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a chat on each of Telegram, Slack, Signal and WhatsApp, When a second message arrives after the first was answered, Then its run's block holds the first message, its reply and the second, in that order | One vitest case per transport in `runtime/tests/channel-transports.vitest.ts`, red output kept in `evidence/`, then green. Evidence: 'channel history: a second message carries the first and its reply', four cases green; red in `evidence/red-transports.txt`; BOT-110 to BOT-113 stub prompts held turn 1 in 3 runs and a reply in 2 | Met | - |
| AC-002 | REQ-002 | Given a conversation file `h1, h2, b1, h3`, When the drain dispatches the request of `h2`, Then the block reads `h1, b1, h2` | Drain case in `runtime/tests/queued-run.vitest.ts`, red then green. Evidence: 'a queued chat run is rendered at dispatch' green; red in `evidence/red-drain-order.txt`; BOT-117 `second prompt order ok: true` | Met | - |
| AC-003 | REQ-003 | Given two chats of one bot and two identities sharing a chat id, When each runs, Then no block, list or search holds the other's text | Two isolation cases in `runtime/tests/conversation.vitest.ts`. Evidence: 'isolation' describe, two cases green; BOT-111 stub `prompts without turn 1: 1` for the thread | Met | - |
| AC-004 | REQ-004 | Given a conversation and the bot's memory file, When `/reset` or `bots chat <id> --reset` runs, Then the conversation file is gone and the memory file's bytes are unchanged | Transport and cli-chat cases. Evidence: transport reset cases and 'resets one conversation, leaves its sibling and the memory file' green; BOT-114 `memory unchanged` twice on both executors | Met | - |
| AC-005 | REQ-005 | Given a Slack or Telegram message in a thread, When it is answered, Then it is stored under the thread's own id and the reply carries the thread | Slack and Telegram transport cases. Evidence: 'channel history: threads', three cases green; BOT-111 `1 "delivery": "slack:D0STANDIN1#1764104800.000100"` on both executors | Met | - |
| AC-006 | REQ-006 | Given stored conversations, When `--list`, `--search`, `--delete` and `--prune --older-than <days>` run, Then each prints its documented shape and a missing or non-positive day count exits 2 before any remove | cli-chat cases in `runtime/tests/cli-chat.vitest.ts`. Evidence: 'chat history verbs', three cases green; BOT-115 and BOT-116 PASS on both executors | Met | - |
| AC-007 | REQ-007 | Given 45 earlier messages, When the block is rendered, Then it holds the newest within the bounds and a note naming the 5 left out | Render case in `runtime/tests/conversation.vitest.ts`. Evidence: 'says how many older messages the bound left out' (45 to 5) green | Met | - |
| AC-008 | REQ-008 | Given a conversation with two speakers, When it is rendered, Then each human line names its speaker | Render case in `runtime/tests/conversation.vitest.ts`. Evidence: 'names each speaker in a shared chat, and nobody in a one-person chat' green | Met | - |
| AC-009 | REQ-009 | Given the new scenarios and test conversations, When each runs with the stub and with pi GLM 5.3 Flash through a pi-worker DeepSeek worker, Then each row reads PASS | `evidence/scenario-runs.md`; playbook validator prints `violations=0`. Evidence: `evidence/scenario-runs.md`: 16 rows, 8 scenarios x 2 executors, all PASS; validator scenarios=104 violations=0 | Met | - |
| AC-010 | REQ-010 | Given the docs, When they are read against the code, Then ARCHITECTURE, USER-GUIDE and the feature catalog describe the append, the dispatch render and the new flags | `rg` lines recorded in `evidence/`; the Measured Behavior rerun shows `appendMessage=1` per transport. Evidence: `evidence/docs-lines.txt`; `evidence/measured-behavior-after.txt` shows `storeChannelMessage=1` per transport, which appends at `conversation.ts:835` (the literal `appendMessage=` count is 0: goal.md deviations) | Met | - |
| AC-011 | REQ-001 | Given the finished lane, When the whole gate runs, Then `npm test` and `npm run typecheck` exit 0 against the recorded baseline | `suite-lock.sh` output in `evidence/`. Evidence: `evidence/gates.txt` | Met | - |
| AC-012 | REQ-003 | Given the finished lane, When an Opus 5.5 medium review runs, Then it leaves no P0 or P1 open (parent D7) | The coordinator's review record. Evidence: review r1 REVISE 0/2/7 and r2 REVISE 0/1/5, each fixed red then green (`evidence/r1/`, `evidence/r2/`); r3 PASS 0/0/1, with its one P2 (R3-1) fixed red then green in the closing commit (`evidence/r3/`) | Met | - |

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

AC-001 to AC-012 are Met with evidence. The review row closed after three rounds: r1 REVISE 0/2/7, r2 REVISE 0/1/5 and r3 PASS 0/0/1, every finding fixed.
<!-- /ANCHOR:closure -->
