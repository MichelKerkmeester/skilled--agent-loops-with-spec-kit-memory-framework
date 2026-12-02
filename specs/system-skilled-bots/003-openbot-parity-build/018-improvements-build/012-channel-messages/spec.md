---
title: "Feature Specification: Phase 12: channel-messages"
description: "WhatsApp knows its window, an answered prompt says so in place, and one Slack thread holds a run."
trigger_phrases:
  - "channel messages"
  - "phase 12 channel messages"
  - "message life in a chat"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 12: channel-messages

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An operator cannot see the WhatsApp customer service window per linked chat, an answered prompt stays as it was and a run's messages sit apart instead of in one Slack thread. The last inbound instant is recorded per WhatsApp chat so a send outside 24 hours ends `failed` with `whatsapp-window-closed` before any network call, and Slack and Telegram declare `edit: true` so a prompt is rewritten on any answer, with the first Slack message's `ts` carried as `thread_ts` on later messages of the run. The proof is that each of IO-28, IO-27 and IO-38 has a named test and the filtered runtime run reports at least one passing test.

**Key Decisions**: D1 WhatsApp window tracked per chat, D2 Slack and Telegram edit prompts, D3 First Slack `ts` threads a run

**Critical Dependencies**: 018.017, which has merged. 018.007 and 018.008 are file order on `channel.ts` and the transports, which this child's first waves write, so it opens once both have merged. 018.011 is file order only on `bots.cjs` and two contract pages, and does not gate the start.

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 12 of 19 |
| **Predecessor** | `011-declared-chain` |
| **Successor** | `013-grants-and-skills` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 12** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: A message's life in a chat: the WhatsApp window, a prompt that says it was answered, and one Slack thread per run. Rows: IO-28, IO-27, IO-38.

**Dependencies**:
- `018.017`: the architecture map, which builds first and shows every connection this child adds.
- `018.007`: file order on `channel.ts`, the Slack, Telegram and WhatsApp transports, `channel-conformance.vitest.ts` and `cli-channel.vitest.ts`. This child's first waves write them, so it opens once this unit has merged.
- `018.008`: file order on the Slack, Telegram and WhatsApp transports. This child's first waves write them, so it opens once this unit has merged.
- `018.011`: file order only, on `.skilled/bin/bots.cjs`, `contracts/records.md` and `contracts/refusals.md`. This child's edits there wait for its merge, which parks T005 and T006. Nothing else waits.

**Deliverables**:
- `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`, `channel-whatsapp.ts`, `channel-slack.ts`, `channel-telegram.ts`, `channel-approval.ts` and `channel-queue.ts`.
- `.skilled/bin/bots.cjs`.
- The runtime tests `channel-transports`, `channel-conformance` and `cli-channel`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` section 14 and `refusals.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator cannot see the WhatsApp customer service window per linked chat, so a send outside it fails without a named refusal. An answered prompt stays as it was, so nobody can tell who answered or how. A run's prompt, answer receipt and outcome sit as separate Slack messages instead of one thread.

### Purpose
WhatsApp knows its window, an answered prompt says so in place, and one Slack thread holds a run.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ rg -c -e thread_ts -e "chat\.update" $RT/lib
exit=1
$ rg -n "edit: false" $RT/lib/*.ts | head -4
.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:149:    edit: false,
.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:159:    edit: false,
.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:169:    edit: false,
.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:179:    edit: false,
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-28: Track the WhatsApp customer service window per linked chat and name the refusal when it is closed
- IO-27: Edit an answered prompt in place on Slack and Telegram to show who answered and how
- IO-38: Thread a run's prompt, answer receipt and outcome in Slack

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-28 | Track the WhatsApp customer service window per linked chat and name the refusal when it is closed | Medium | M | 37 |
| IO-27 | Edit an answered prompt in place on Slack and Telegram to show who answered and how | Medium | M | 40 |
| IO-38 | Thread a run's prompt, answer receipt and outcome in Slack | Low | M | 56 |

### Decisions

| D | Decision |
|---|---|
| D1 | The last inbound instant is recorded per WhatsApp chat. A send outside 24 hours ends `failed` with `whatsapp-window-closed` before any network call. A template fallback is not built |
| D2 | Slack and Telegram declare `edit: true`. A prompt is rewritten on any answer, a terminal answer included |
| D3 | The first Slack message's `ts` is stored per run, and later messages of that run carry it as `thread_ts` |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- A template fallback is not built (D1)

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts` | Modify | Slack and Telegram declare `edit: true` (D2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts` | Modify | The last inbound instant is recorded per chat (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts` | Modify | The prompt is rewritten on any answer and the first `ts` is carried as `thread_ts` (D2, D3) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts` | Modify | The prompt is rewritten on any answer (D2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts` | Modify | A terminal answer rewrites the prompt in place (D2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts` | Modify | A send outside 24 hours ends `failed` before any network call (D1) |
| `.skilled/bin/bots.cjs` | Modify | `channel list` shows the closed window (REQ-002), and the channel drain hooks pass `beforePass` so a prompt answered on the host is rewritten (D2) |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts` | Modify | `vt channel-transports.vitest.ts IO-28`, `IO-27` and `IO-38` (REQ-001, REQ-003, REQ-004) |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts` | Modify | The transports agree on the edit and thread shapes (D2, D3) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts` | Modify | `vt cli-channel.vitest.ts IO-28` (REQ-002) |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel.vitest.ts` and `tests/channel-support.ts` | Modify | Added at build: D2 flips the Slack and Telegram `edit` rows these two pin, so the matrix check and the conformance design table and fake platform follow it (D2) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | Section 14 records the closed-window failure (D1) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modify | The `whatsapp-window-closed` refusal (D1) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | IO-28 | With the last inbound 25 hours ago the entry ends `failed` with `whatsapp-window-closed` and no fetch call | `vt channel-transports.vitest.ts IO-28` prints `1` |
| REQ-002 | IO-28 | `channel list` shows the closed window | `vt cli-channel.vitest.ts IO-28` prints `1` |
| REQ-003 | IO-27 | A terminal answer makes the Slack adapter receive one `chat.update` for the prompt's message id | `vt channel-transports.vitest.ts IO-27` prints `1` |
| REQ-004 | IO-38 | The second post of a run carries the first post's `ts` as `thread_ts` | `vt channel-transports.vitest.ts IO-38` prints `1` |
| REQ-005 | IO-27 | A terminal answer makes the Telegram adapter receive one `editMessageText` for the prompt's message id (D2) | `vt channel-transports.vitest.ts "IO-27 telegram"` prints `1` |

Each `vt` check prints `1`.

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Each of IO-28, IO-27 and IO-38 has a named test and the filtered runtime run reports at least one passing test.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: Each write verb is refused `child-write-refused` inside a bot run marker.
- **SC-004**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-005**: One Fable medium review records a pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` (`017-architecture-map`), the architecture map, which builds first and shows every connection this child adds | High: this child cannot start until it merges | Held until 018.017 merges, in the wave order the 018 plan sets |
| Dependency | `018.007` (`007-channel-health`), which needs 018.001, 018.002 and 018.004 | File order on `channel.ts`, the Slack, Telegram and WhatsApp transports, `channel-conformance.vitest.ts` and `cli-channel.vitest.ts`, which this child's first waves write | This child opens once it has merged |
| Dependency | `018.008` (`008-record-provenance`), which needs 018.004 and 018.007 | File order on the Slack, Telegram and WhatsApp transports, which this child's first waves write | This child opens once it has merged |
| Dependency | `018.011` (`011-declared-chain`), which needs 018.006, 018.008 and 018.010 | File order only, on `.skilled/bin/bots.cjs`, `contracts/records.md` and `contracts/refusals.md`. One owner writes at a time | This child opens before it merges and parks T005 and T006 until it has |
| Risk | A Vibe worker invents a line or flag | Med | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | Med | One wave each. A held runtime unit holds every later one |
| Risk | CLI usage checks run before the child bar | Low | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: A send outside the 24-hour window ends `failed` with `whatsapp-window-closed` before any network call, so the refusal costs no round trip.

### Security
- **NFR-S01**: N/A: the 018 plan sets no new auth requirement for a channel send.

### Reliability
- **NFR-R01**: A prompt is rewritten on any answer, a terminal answer included, so an answered prompt says so in place.

---

## 8. EDGE CASES

- Empty input: REQ-004, a run whose first post is its only post stores the first `ts` and has no later message to carry it as `thread_ts`.
- Maximum input: REQ-003, a terminal answer, the last answer a prompt can receive, still makes the Slack adapter receive one `chat.update` for the prompt's message id.
- Failure path: REQ-001, with the last inbound 25 hours ago the entry ends `failed` with `whatsapp-window-closed` and no fetch call.

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 22/25 | Files: 12, LOC: ~900, Systems: 3, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
| Risk | 20/25 | Auth: N, API: Y, Breaking: Y |
| Research | 4/20 | No task reads outside the docs first |
| Multi-Agent | 13/15 | Workstreams: 3 |
| Coordination | 13/15 | Dependencies: 3 |
| **Total** | **72/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | A Vibe worker invents a line or flag | M | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-002 | `bots.cjs` has twelve owners across W21 to W33 | M | M | One wave each. A held runtime unit holds every later one |
| R-003 | CLI usage checks run before the child bar | L | L | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |

---

## 11. USER STORIES

### US-001: WhatsApp window tracked per chat (Priority: P1)

**As an** operator, **I want** the WhatsApp customer service window tracked per linked chat and the refusal named when it is closed, **so that** a message's life in a chat is known before a send.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: Answered prompt edited in place (Priority: P1)

**As an** operator, **I want** an answered prompt edited in place on Slack and Telegram to show who answered and how, **so that** a message's life in a chat says it was answered.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: One Slack thread per run (Priority: P2)

**As an** operator, **I want** a run's prompt, answer receipt and outcome threaded in Slack, **so that** a message's life in a chat is one thread per run.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

None block the plan.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Parent Spec**: See `../spec.md`
- **Goal**: See `goal.md`

---


